package Koha::Plugin::Pro::Koha::CarouselPlus;

# This file is part of CarouselPlus.
#
# CarouselPlus is free software; you can redistribute it and/or modify it
# under the terms of the GNU General Public License as published by
# the Free Software Foundation; either version 3 of the License, or
# (at your option) any later version.

use Modern::Perl;

use base qw(Koha::Plugins::Base);

use C4::Context;
use JSON ();
use Mojo::JSON qw(decode_json encode_json);

use Koha::Plugin::Pro::Koha::CarouselPlus::Builder;
use Koha::Plugin::Pro::Koha::CarouselPlus::I18N;
use Koha::Plugin::Pro::Koha::CarouselPlus::Appearance;

our $VERSION         = '0.1.0';
our $MINIMUM_VERSION = '23.11.00.000';

our $metadata = {
    name            => 'CarouselPlus',
    author          => 'Koha CarouselPlus contributors',
    date_authored   => '2026-12-20',
    date_updated    => '2026-12-20',
    minimum_version => $MINIMUM_VERSION,
    maximum_version => undef,
    version         => $VERSION,
    description     => 'Fast, configurable OPAC book carousels with Amazon cover images. '
        . 'Writes nothing into news or HTML customizations.',
    namespace => 'carouselplus',
};

our $API_BASE = '/api/v1/contrib/carouselplus';

sub new {
    my ( $class, $args ) = @_;

    $args->{metadata} = $metadata;
    $args->{metadata}->{class} = $class;

    return $class->SUPER::new($args);
}

=head1 Plugin hooks

=head2 opac_js

Adds a loader of a few hundred bytes. Koha calls this on every OPAC page, so the
loader only fetches the carousel's script and stylesheet on the OPAC home page.

Koha 25.05 and later can send a Content-Security-Policy that blocks inline
scripts without the page's nonce, so the loader carries the nonce when there is
one. The script and stylesheet it adds come from this Koha ('self').

=cut

sub opac_js {
    my ($self) = @_;
    my $nonce = csp_nonce();
    my $attr  = defined $nonce ? qq{ nonce="$nonce"} : '';
    return <<"JS";
<script$attr>
(function () {
  if (!document.body || document.body.id !== 'opac-main') return;
  var css = document.createElement('link');
  css.rel = 'stylesheet';
  css.href = '$API_BASE/static/dist/carousel.css?v=$VERSION';
  document.head.appendChild(css);
  var s = document.createElement('script');
  s.type = 'module';
  s.src = '$API_BASE/static/dist/carousel.js?v=$VERSION';
  s.dataset.api = '$API_BASE';
  document.head.appendChild(s);
})();
</script>
JS
}

=head2 csp_nonce

The nonce of this page's Content-Security-Policy, or undef when Koha sends none
(CSP off, or a Koha older than 25.05).

=cut

sub csp_nonce {
    my $nonce = eval {
        require Koha::ContentSecurityPolicy;
        my $csp = Koha::ContentSecurityPolicy->new;
        $csp->is_enabled ? $csp->get_nonce : undef;
    };
    return defined $nonce && $nonce =~ /^[A-Za-z0-9+\/=_-]+$/ ? $nonce : undef;
}

=head2 configure

Staff settings page. The page is a Svelte app that reads and saves settings
through the plugin's REST routes.

=cut

sub configure {
    my ( $self, $args ) = @_;

    my $template = $self->get_template( { file => 'templates/configure.tt' } );
    my $setup = JSON->new->canonical->encode(
        {
            api     => $API_BASE,
            version => $VERSION,
            themes  => [ $self->themes ],
            i18n    => $self->catalogues,
            choices => $self->choices,
            csp_blocks_covers => csp_blocks_covers() ? \1 : \0,
        }
    );
    s{</}{<\\/}g for $setup;    # keep "</script>" inside the JSON from ending the tag

    $template->param(
        api_base  => $API_BASE,
        setup     => $setup,
        csp_nonce => csp_nonce(),
        version  => $VERSION,
    );
    $self->output_html( $template->output() );
}

=head2 install / upgrade / uninstall

The plugin keeps everything in its own cache table and in plugin_data.
Uninstall removes both, so nothing is left behind.

=cut

sub install {
    my ( $self, $args ) = @_;

    my $table = $self->get_qualified_table_name('cache');
    C4::Context->dbh->do(
        qq{
        CREATE TABLE IF NOT EXISTS $table (
            `carousel_id` VARCHAR(64) NOT NULL,
            `items`       LONGTEXT    NULL,
            `status`      VARCHAR(16) NOT NULL DEFAULT 'pending',
            `message`     TEXT        NULL,
            `built_at`    DATETIME    NULL,
            PRIMARY KEY (`carousel_id`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
    }
    );

    $self->store_data(
        {
            carousels => encode_json( [ $self->default_carousel ] ),
        }
    ) unless $self->retrieve_data('carousels');

    return 1;
}

sub upgrade {
    my ( $self, $args ) = @_;
    return $self->install($args);
}

sub uninstall {
    my ( $self, $args ) = @_;

    my $table = $self->get_qualified_table_name('cache');
    C4::Context->dbh->do("DROP TABLE IF EXISTS $table");

    # plugin_data rows are removed by Koha when the plugin is uninstalled.
    return 1;
}

=head2 cronjob_nightly

Rebuilds every carousel once a night so the first visitor of the day gets warm data.

=cut

sub cronjob_nightly {
    my ($self) = @_;
    Koha::Plugin::Pro::Koha::CarouselPlus::Builder->new( { plugin => $self } )->run( { wait => 1 } );
    return;
}

=head2 api_routes / api_namespace / static_routes

=cut

sub api_namespace {
    my ($self) = @_;
    return 'carouselplus';
}

sub api_routes {
    my ($self) = @_;
    return decode_json( $self->mbf_read('api/openapi.json') );
}

sub static_routes {
    my ($self) = @_;
    return decode_json( $self->mbf_read('api/staticapi.json') );
}

=head1 Helpers

=head2 carousels

Returns the configured carousels as an arrayref of hashrefs.

=cut

sub carousels {
    my ($self) = @_;
    my $json = $self->retrieve_data('carousels');
    return [] unless $json;
    return decode_json($json);
}

sub save_carousels {
    my ( $self, $carousels ) = @_;
    $self->store_data( { carousels => encode_json($carousels) } );
    return $carousels;
}

=head2 default_carousel

The carousel a fresh install starts with: the newest 30 titles that have a cover.

=cut

sub default_carousel {
    return {
        id          => 'newest',
        # A title per language; a missing language uses English, then the default name.
        title       => { en => 'New arrivals' },
        enabled     => \1,
        source      => { type => 'newest_with_covers' },
        limit       => 30,
        layout      => 'ring',
        show_titles => 'below',
        autoplay    => { enabled => \1, delay_seconds => 4, direction => 'left' },
        missing_cover => 'hide',
        placement   => { position => 'below_main' },
        libraries   => [],
        cache_hours => 24,
        appearance  => {
            mode      => 'theme',          # theme | colors | wallpaper
            theme     => 'opac',           # one of themes() below
            colors    => { background => '#ffffff', text => '#1f2933', accent => '#2b6cb0' },
            wallpaper => { url => '', fit => 'cover', dim => 0.35, text => '#ffffff' },
        },
    };
}

=head2 csp_blocks_covers

True when the OPAC sends a Content-Security-Policy whose img-src (or default-src)
doesn't allow Amazon's image host, so browsers would refuse every cover. Koha
25.05 and later can turn this policy on in koha-conf.xml; the settings page then
says which line to change.

=cut

sub csp_blocks_covers {
    my $policy = eval {
        require Koha::ContentSecurityPolicy;
        my $csp = Koha::ContentSecurityPolicy->new;
        $csp->is_enabled( { interface => 'opac' } ) ? $csp->header_value( { interface => 'opac' } ) : undef;
    };
    return 0 unless $policy;
    my ($img) = $policy =~ /(?:^|;)\s*img-src\b([^;]*)/;
    ($img) = $policy =~ /(?:^|;)\s*default-src\b([^;]*)/ unless defined $img;
    return 0 unless defined $img;
    my $ok = qr{(?:\*|https:|https://images-na\.ssl-images-amazon\.com|https://\*\.ssl-images-amazon\.com)};
    return $img =~ /(?:^|\s)$ok(?:\s|$)/ ? 0 : 1;
}

=head2 choices

The libraries, item types, collection codes and saved reports this Koha has, for
the settings page's dropdowns: { libraries => [{code, name}], itemtypes, ccodes, reports }.
Collection codes are the CCODE authorised values; many libraries have none, and
the page then offers only "Any". A failed query gives an empty list, never an error.

=cut

sub choices {
    my ($self) = @_;
    my $dbh = C4::Context->dbh;
    my %sql = (
        libraries => 'SELECT branchcode, branchname FROM branches ORDER BY branchname',
        itemtypes => 'SELECT itemtype, description FROM itemtypes ORDER BY description',
        ccodes    => q{SELECT authorised_value, lib FROM authorised_values WHERE category = 'CCODE' ORDER BY lib},
        reports   => 'SELECT id, report_name FROM saved_sql ORDER BY report_name',
    );
    my %out;
    for my $key ( keys %sql ) {
        my $rows = eval { $dbh->selectall_arrayref( $sql{$key} ) } || [];
        $out{$key} = [ map { { code => $_->[0], name => ( defined $_->[1] && length $_->[1] ? $_->[1] : $_->[0] ) } } @$rows ];
    }
    return \%out;
}

=head2 themes

Preset looks; see Appearance.pm.

=cut

sub themes { return Koha::Plugin::Pro::Koha::CarouselPlus::Appearance::themes() }

=head2 catalogues

Every shipped language, each filled in with English where it has gaps.

=cut

my $CATALOGUES;

sub catalogues {
    return $CATALOGUES //= {
        map { $_->{code} => Koha::Plugin::Pro::Koha::CarouselPlus::I18N->new( $_->{code} )->table }
            @{ Koha::Plugin::Pro::Koha::CarouselPlus::I18N::languages() }
    };
}

1;
