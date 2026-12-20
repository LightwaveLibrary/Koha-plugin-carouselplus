#!/usr/bin/perl
# Tests for themes, custom colors, wallpaper checks and per-language titles.
# Run from plugin/: prove -I. -It/lib t/
use strict;
use warnings;
use utf8;
use Test::More;

use Koha::Plugin::Pro::Koha::CarouselPlus::Appearance qw(themes style_vars valid_wallpaper_url pick_title);

subtest 'themes' => sub {
    my @t = themes();
    is $t[0]{id}, 'opac', 'the OPAC theme comes first';
    is_deeply style_vars( { mode => 'theme', theme => 'opac' } ), {}, 'and sets no colors';
    is style_vars( { mode => 'theme', theme => 'dark' } )->{background}, '#111827';
    is_deeply style_vars( { mode => 'theme', theme => 'nope' } ), {}, 'unknown themes set nothing';
    is_deeply style_vars(undef), {}, 'no appearance at all';
};

subtest 'custom colors' => sub {
    my $v = style_vars( { mode => 'colors', colors => { background => '#ABCDEF', text => 'red;}body{x:y', accent => '#12345' } } );
    is_deeply $v, { background => '#ABCDEF' }, 'only six-digit hex colors pass';
};

subtest 'wallpaper' => sub {
    ok valid_wallpaper_url('https://example.org/shelves.jpg'),                    'https link';
    ok valid_wallpaper_url('/cgi-bin/koha/opac-retrieve-file.pl?id=abc123'),      'path on this Koha';
    ok !valid_wallpaper_url('http://example.org/a.jpg'),                          'no plain http';
    ok !valid_wallpaper_url('//evil.example/a.jpg'),                              'no protocol-relative';
    ok !valid_wallpaper_url('javascript:alert(1)'),                               'no javascript:';
    ok !valid_wallpaper_url('https://x.org/a.jpg") ; background:url(evil'),      'no quotes or parentheses';
    ok !valid_wallpaper_url(undef),                                               'nothing';

    my $v = style_vars( { mode => 'wallpaper', wallpaper => { url => 'https://example.org/a.jpg', fit => 'tile', dim => '0.5', text => '#ffffff' } } );
    is_deeply $v, { wallpaper => 'https://example.org/a.jpg', fit => 'tile', dim => 0.5, text => '#ffffff' };

    $v = style_vars( { mode => 'wallpaper', wallpaper => { url => 'https://example.org/a.jpg', fit => 'weird', dim => '7' } } );
    is $v->{fit}, 'cover', 'unknown fit becomes cover';
    is $v->{dim}, 0.35,    'out of range dim falls back';

    is_deeply style_vars( { mode => 'wallpaper', wallpaper => { url => 'javascript:x' } } ), {}, 'a bad URL sets nothing';
};

subtest 'titles per language' => sub {
    my $t = { en => 'New arrivals', es => 'Novedades', 'fr-ca' => 'Nouveautés (Québec)' };
    is pick_title( $t, 'es-MX' ), 'Novedades';
    is pick_title( $t, 'fr-CA' ), 'Nouveautés (Québec)';
    is pick_title( $t, 'fr-FR' ), 'New arrivals', 'falls back to English';
    is pick_title( 'Staff picks', 'cy' ), 'Staff picks', 'a plain string works';
    is pick_title( { es => 'X', en => '' }, 'de' ), '', 'empty English gives empty, so the default name is used';
};

done_testing;
