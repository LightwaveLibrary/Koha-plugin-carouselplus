#!/usr/bin/perl
# Tests for the translation catalogues and how a language is picked.
# The same checks as Koha Yellow Sticky's t/i18n.t, plus the front end's keys.
# Run from plugin/: prove -I. -It/lib t/
use strict;
use warnings;
use utf8;
use Test::More;
use JSON ();
use FindBin;
use File::Find;

use Koha::Plugin::Pro::Koha::CarouselPlus::I18N;

my $I     = 'Koha::Plugin::Pro::Koha::CarouselPlus::I18N';
my $DIR   = "$FindBin::Bin/../Koha/Plugin/Pro/Koha/CarouselPlus";
my $FRONT = "$FindBin::Bin/../../frontend/src";
my @codes = map { $_->{code} } @{ $I->can('languages')->() };

sub slurp { open my $fh, '<:raw', shift or die $!; local $/; <$fh> }
sub placeholders { my %p = map { $_ => 1 } ( shift // '' ) =~ /\{(\w+)\}/g; join ',', sort keys %p }

subtest 'picking a language' => sub {
    my $r = $I->can('resolve');
    is $r->('es-ES'), 'es', 'region falls back to the base language';
    is $r->('fr_CA'), 'fr', 'underscore tags work';
    is $r->('cy-GB'), 'cy';
    is $r->('de-DE'), 'en', 'unknown languages use English';
    is $r->(undef),   'en';
    is $r->('../en'), 'en', 'no path tricks';
    is $codes[0], 'en', 'English is listed first';
    is_deeply [ sort grep { $_ ne 'en' } @codes ], [qw(cy es fr ga gd)], 'ships es fr cy gd ga, like Yellow Sticky';
};

my $en = JSON->new->utf8->decode( slurp("$DIR/i18n/en.json") );

subtest 'every catalogue' => sub {
    for my $code (@codes) {
        my $t = JSON->new->utf8->decode( slurp("$DIR/i18n/$code.json") );
        ok length $t->{_language}, "$code names itself";
        for my $k ( sort keys %$t ) {
            ok exists $en->{$k}, "$code: $k is a key English has";
            is placeholders( $t->{$k} ), placeholders( $en->{$k} ), "$code: $k keeps its placeholders";
        }
        my @missing = grep { !exists $t->{$_} } sort keys %$en;
        is "@missing", '', "$code has every key";
    }
};

subtest 'English fills the gaps' => sub {
    my $es = $I->new('es-MX');
    is $es->code, 'es';
    is $es->t('next'), 'Siguiente';
    is $es->t( 'by_author', author => 'Cervantes' ), 'de Cervantes';
    is $es->t('no_such_key'), 'no_such_key', 'unknown keys show the key';
};

# Keys the front end builds from a prefix, e.g. T('layout_' + carousel.layout).
my %DYNAMIC = (
    color_  => [qw(background text accent)],
    layout_ => [qw(ring row coverflow grid featured)],
    mode_   => [qw(theme colors wallpaper)],
    source_ => [qw(newest_with_covers newest list report)],
    status_ => [qw(building pending error never ok)],
    wp_     => [qw(aquarium city_night city_sunset snowfall northern_lights)],
    theme_  => [ map { $_->{id} } do { require Koha::Plugin::Pro::Koha::CarouselPlus::Appearance; Koha::Plugin::Pro::Koha::CarouselPlus::Appearance::themes() } ],
);

subtest 'the front end and the API use only keys English has' => sub {
    plan skip_all => 'frontend/ not present' unless -d $FRONT;
    my %used;
    find(
        sub {
            return unless /\.(svelte|js)$/ && !/\.test\.js$/;
            my $src = slurp($File::Find::name);
            $used{$_} = 1 for $src =~ /\bT\('(\w+)'(?!\s*\+)/g;
            for my $prefix ( $src =~ /\bT\('(\w+_)'\s*\+/g ) {
                ok $DYNAMIC{$prefix}, "prefix $prefix is listed in this test";
                $used{"$prefix$_"} = 1 for @{ $DYNAMIC{$prefix} || [] };
            }
        },
        $FRONT
    );
    my $perl = slurp("$DIR/Controller.pm");
    $used{$_} = 1 for $perl =~ /->t\('(\w+)'/g;

    ok scalar( keys %used ) > 60, 'finds the keys';
    is join( ',', grep { !exists $en->{$_} } sort keys %used ), '', 'all in en.json';
    is join( ',', grep { !$used{$_} && !/^_/ } sort keys %$en ), '', 'and en.json has no unused keys';
};

done_testing;
