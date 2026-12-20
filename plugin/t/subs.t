#!/usr/bin/perl
# Every plugin function called by its bare name, e.g. _plugin(), must be defined in the
# same file or imported there. Perl only notices a missing one when the line runs, so
# without this check the mistake shows up as an HTTP 500 on a live Koha (it did, in 0.1.0).
# Run from plugin/: prove -I. -It/lib t/
use strict;
use warnings;
use Test::More;
use File::Find;
use FindBin;

my $ROOT = "$FindBin::Bin/../Koha";
my %src;
find( sub { $src{$File::Find::name} = do { local ( @ARGV, $/ ) = $_; <> } if /\.pm$/ }, $ROOT );

sub code_only {
    my $s = shift;
    $s =~ s/^=\w.*?^=cut\s*$//msg;     # POD
    $s =~ s/^__END__.*//ms;
    $s =~ s/<<"?(\w+)"?;.*?^\1$//msg;  # heredocs
    $s =~ s/#[^\n]*//g;                # comments (good enough for this codebase)
    return $s;
}

# Every function our modules define, by name.
my %ours;
for my $file ( keys %src ) {
    $ours{$_} = 1 for code_only( $src{$file} ) =~ /^\s*sub\s+(\w+)/mg;
}
ok scalar( keys %ours ) > 15, 'finds the plugin functions (' . scalar( keys %ours ) . ')';

for my $file ( sort keys %src ) {
    my $code = code_only( $src{$file} );
    my %here = map { $_ => 1 } $code =~ /^\s*sub\s+(\w+)/mg;
    my %imported;
    for my $list ( $code =~ /^\s*use\s+[\w:]+\s+qw\(([^)]*)\)/mg ) {
        $imported{$_} = 1 for split ' ', $list;
    }

    my %called;
    while ( $code =~ /(?<![\w:>\$&])(\w+)\s*\(/g ) {
        my $name = $1;
        next unless $ours{$name};
        next if $name =~ /^(?:new|t|run|code|name|dir|table)$/;    # also method names / Perl-ish words
        $called{$name} = 1;
    }
    my @missing = grep { !$here{$_} && !$imported{$_} } sort keys %called;
    ( my $short = $file ) =~ s{.*/Koha/}{Koha/};
    is "@missing", '', "$short: every bare call is defined or imported";
}

done_testing;
