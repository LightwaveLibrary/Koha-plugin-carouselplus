package Koha::Plugin::Pro::Koha::CarouselPlus::Appearance;

# How a carousel looks: preset themes, custom colors, or a wallpaper, turned into the
# CSS variables the carousel's stylesheet reads. Only values that pass these checks
# reach the page, so staff input can't inject CSS.
#
# No Koha dependencies, so this module is unit tested in t/appearance.t.
# frontend/src/lib/style.js makes the same choices for the settings page preview.

use Modern::Perl;
use Exporter qw(import);

our @EXPORT_OK = qw(themes style_vars valid_wallpaper_url pick_title);

=head2 themes

Preset looks. Each one is a set of CSS variables; the "opac" theme sets none, so the
carousel takes the OPAC's own colors.

=cut

sub themes {
    return (
        { id => 'opac',     vars => {} },    # inherit the OPAC's own colors
        { id => 'light',    vars => { background => '#ffffff', text => '#1f2933', accent => '#2b6cb0' } },
        { id => 'dark',     vars => { background => '#111827', text => '#f9fafb', accent => '#60a5fa' } },
        { id => 'warm',     vars => { background => '#fdf6ec', text => '#3d2c1e', accent => '#c05621' } },
        { id => 'forest',   vars => { background => '#f0f7f1', text => '#1c3324', accent => '#2f855a' } },
        { id => 'contrast', vars => { background => '#000000', text => '#ffffff', accent => '#ffd400' } },
    );
}

my $HEX = qr/^#[0-9a-fA-F]{6}$/;

# The CSS variables a carousel is drawn with, from its appearance setting. Only values
# that pass these checks reach the page, so staff input can't inject CSS.
sub style_vars {
    my ($appearance) = @_;
    $appearance ||= {};
    my $mode = $appearance->{mode} // 'theme';
    my %vars;

    if ( $mode eq 'colors' ) {
        my $colors = $appearance->{colors} || {};
        for my $k (qw(background text accent)) {
            $vars{$k} = $colors->{$k} if ( $colors->{$k} // '' ) =~ $HEX;
        }
    } elsif ( $mode eq 'wallpaper' ) {
        my $w   = $appearance->{wallpaper} || {};
        my $url = $w->{url} // '';
        if ( valid_wallpaper_url($url) ) {
            $vars{wallpaper} = $url;
            $vars{fit}       = ( $w->{fit} // '' ) =~ /^(cover|contain|tile)$/ ? $w->{fit} : 'cover';
            my $dim = $w->{dim} // 0.35;
            $vars{dim}  = ( $dim =~ /^(?:0(?:\.\d+)?|1(?:\.0+)?)$/ ) ? 0 + $dim : 0.35;
            $vars{text} = $w->{text} if ( $w->{text} // '' ) =~ $HEX;
        }
    } else {
        my $id = $appearance->{theme} // 'opac';
        my ($theme) = grep { $_->{id} eq $id } themes();
        %vars = %{ $theme->{vars} } if $theme;
    }

    return \%vars;
}

# https:// URLs, or paths on this Koha (such as a file from Tools > Upload:
# /cgi-bin/koha/opac-retrieve-file.pl?id=...). No quotes, parentheses or spaces.
sub valid_wallpaper_url {
    my ($url) = @_;
    return 0 unless defined $url && length $url <= 2000;
    return 0 if $url =~ /["'()\s\\<>]/;
    return $url =~ m{^(?:https://[^/]+/|/(?!/))};
}

# A title is either a string or { lang => text }. Pick the reader's language like I18N does.
sub pick_title {
    my ( $title, $lang ) = @_;
    return $title unless ref $title eq 'HASH';
    my $l = lc( $lang // '' );
    $l =~ s/_/-/g;
    while ( length $l ) {
        return $title->{$l} if length( $title->{$l} // '' );
        last unless $l =~ s/-[^-]*$//;
    }
    return $title->{en} // '';
}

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

1;
