package Koha::Plugin::Pro::Koha::CarouselPlus::Controller;

# REST controller for CarouselPlus. Public routes only read the cache table;
# staff routes read and save settings and start rebuilds.

use Modern::Perl;

use Mojo::Base 'Mojolicious::Controller';
use Mojo::JSON qw(decode_json);
use Try::Tiny qw(catch try);

use C4::Context;

use Koha::Plugin::Pro::Koha::CarouselPlus;
use Koha::Plugin::Pro::Koha::CarouselPlus::Builder;
use Koha::Plugin::Pro::Koha::CarouselPlus::I18N;
use Koha::Plugin::Pro::Koha::CarouselPlus::Appearance qw(style_vars valid_wallpaper_url pick_title);

my @SETTING_KEYS = qw(
    id title enabled source limit layout show_titles autoplay
    missing_cover placement libraries cache_hours appearance
);

sub _plugin {
    return Koha::Plugin::Pro::Koha::CarouselPlus->new;
}

sub _cache_rows {
    my ($plugin) = @_;
    my $table = $plugin->get_qualified_table_name('cache');
    my $rows  = C4::Context->dbh->selectall_hashref(
        "SELECT carousel_id, items, status, message, built_at FROM $table",
        'carousel_id'
    );
    return $rows || {};
}

=head2 list_public

GET /carousels: enabled carousels with their cached items, for the OPAC.

=cut

sub list_public {
    my $c = shift->openapi->valid_input or return;

    return try {
        my $plugin  = _plugin();
        my $cache   = _cache_rows($plugin);
        my $library = $c->param('library');
        my $lang    = $c->param('lang');
        my $i18n    = Koha::Plugin::Pro::Koha::CarouselPlus::I18N->new($lang);

        my @out;
        for my $carousel ( @{ $plugin->carousels } ) {
            next unless $carousel->{enabled};

            my $libraries = $carousel->{libraries} || [];
            next if $library && @$libraries && !grep { $_ eq $library } @$libraries;

            my $row   = $cache->{ $carousel->{id} } or next;
            my $items = $row->{items} ? decode_json( $row->{items} ) : [];
            next unless @$items;

            my %public = map { $_ => $carousel->{$_} }
                grep { !/^(?:source|libraries|appearance|title)$/ } @SETTING_KEYS;

            push @out, {
                %public,
                title    => pick_title( $carousel->{title}, $lang ) || $i18n->t('default_title'),
                style    => style_vars( $carousel->{appearance} ),
                items    => $items,
                built_at => $row->{built_at},
            };
        }

        $c->res->headers->cache_control('public, max-age=300');
        return $c->render(
            status  => 200,
            openapi => { lang => $i18n->code, i18n => $i18n->table, carousels => \@out }
        );
    } catch {
        $c->unhandled_exception($_);
    };
}

=head2 get_config

GET /config (staff): all carousels plus their build status.

=cut

sub get_config {
    my $c = shift->openapi->valid_input or return;

    return try {
        my $plugin = _plugin();
        my $cache  = _cache_rows($plugin);
        my @status = map {
            {
                carousel_id => $_->{carousel_id},
                status      => $_->{status},
                message     => $_->{message},
                built_at    => $_->{built_at},
                item_count  => scalar @{ $_->{items} ? decode_json( $_->{items} ) : [] },
            }
        } values %$cache;

        return $c->render(
            status  => 200,
            openapi => {
                carousels     => $plugin->carousels,
                status        => \@status,
                amazon_covers => C4::Context->preference('OPACAmazonCoverImages') ? \1 : \0,
                builder_found => Koha::Plugin::Pro::Koha::CarouselPlus::Builder->new( { plugin => $plugin } )->binary ? \1 : \0,
            }
        );
    } catch {
        $c->unhandled_exception($_);
    };
}

=head2 put_config

PUT /config (staff): save carousels, then rebuild them in the background.

=cut

sub put_config {
    my $c = shift->openapi->valid_input or return;

    return try {
        my $plugin = _plugin();
        my $body   = $c->req->json;
        my $list   = ref $body eq 'HASH' ? $body->{carousels} : $body;

        return $c->render( status => 400, openapi => { error => 'Expected a list of carousels' } )
            unless ref $list eq 'ARRAY';

        my %seen;
        my @clean;
        for my $carousel (@$list) {
            my $id = $carousel->{id} // '';
            return $c->render( status => 400, openapi => { error => "Invalid carousel id '$id'" } )
                unless $id =~ /^[a-z0-9_-]{1,64}$/;
            return $c->render( status => 400, openapi => { error => "Duplicate carousel id '$id'" } )
                if $seen{$id}++;
            my $w = ( $carousel->{appearance} || {} )->{wallpaper} || {};
            return $c->render( status => 400, openapi => { error => "Wallpaper must be an https:// link or a path on this Koha" } )
                if length( $w->{url} // '' ) && !valid_wallpaper_url( $w->{url} );
            push @clean, { map { $_ => $carousel->{$_} } grep { exists $carousel->{$_} } @SETTING_KEYS };
        }

        $plugin->save_carousels( \@clean );

        # Forget cache rows for carousels that were removed.
        my $table = $plugin->get_qualified_table_name('cache');
        my @ids   = map { $_->{id} } @clean;
        if (@ids) {
            my $placeholders = join ',', ('?') x @ids;
            C4::Context->dbh->do( "DELETE FROM $table WHERE carousel_id NOT IN ($placeholders)", undef, @ids );
        } else {
            C4::Context->dbh->do("DELETE FROM $table");
        }

        my $result = Koha::Plugin::Pro::Koha::CarouselPlus::Builder->new( { plugin => $plugin } )->run;

        return $c->render( status => 200, openapi => { carousels => \@clean, rebuild => $result } );
    } catch {
        $c->unhandled_exception($_);
    };
}

=head2 rebuild

POST /carousels/{carousel_id}/rebuild (staff)

=cut

sub rebuild {
    my $c = shift->openapi->valid_input or return;

    return try {
        my $plugin = _plugin();
        my $id     = $c->param('carousel_id');

        return $c->render( status => 404, openapi => { error => 'Carousel not found' } )
            unless grep { $_->{id} eq $id } @{ $plugin->carousels };

        my $result = Koha::Plugin::Pro::Koha::CarouselPlus::Builder->new( { plugin => $plugin } )
            ->run( { carousel_id => $id } );

        return $c->render( status => $result->{ok} ? 202 : 500, openapi => $result );
    } catch {
        $c->unhandled_exception($_);
    };
}

1;
