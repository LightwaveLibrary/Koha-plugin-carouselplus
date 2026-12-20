package Koha::Plugin::Pro::Koha::CarouselPlus::Builder;

# Runs the bundled Rust builder program. The builder reads the carousel
# settings from plugin_data, queries Koha's database, checks Amazon covers and
# writes ready-made JSON into the plugin's cache table.

use Modern::Perl;

use POSIX qw(setsid);

use C4::Context;

sub new {
    my ( $class, $args ) = @_;
    return bless { plugin => $args->{plugin} }, $class;
}

=head2 binary

Path to the builder built for this server's CPU, or undef if none ships for it.

=cut

sub binary {
    my ($self) = @_;

    my $machine = `uname -m`;
    chomp $machine;
    my %arch = (
        x86_64  => 'x86_64',
        amd64   => 'x86_64',
        aarch64 => 'aarch64',
        arm64   => 'aarch64',
    );
    my $arch = $arch{$machine} or return;

    my $path = $self->{plugin}->bundle_path . "/bin/carouselplus-builder-$arch";
    return unless -f $path;

    # Zip archives (.kpz) do not always keep the executable bit.
    chmod 0755, $path unless -x $path;

    return $path;
}

=head2 log_file

carouselplus.log in Koha's log folder (logdir in koha-conf.xml).

=cut

sub log_file {
    my $dir = C4::Context->config('logdir') || '/tmp';
    return "$dir/carouselplus.log";
}

=head2 run

  $builder->run( { carousel_id => 'newest', wait => 0 } );

Rebuilds one carousel, or all of them when carousel_id is omitted. By default
it starts the builder in the background and returns at once; pass wait => 1
to block (used by the nightly cron job).

=cut

sub run {
    my ( $self, $args ) = @_;
    $args //= {};

    my $bin = $self->binary
        or return { ok => 0, error => 'No CarouselPlus builder for this server (uname -m: ' . `uname -m` . ')' };

    my @cmd = (
        $bin,
        '--koha-conf',    $ENV{KOHA_CONF},
        '--plugin-class', $self->{plugin}->{class} // ref( $self->{plugin} ),
        '--cache-table',  $self->{plugin}->get_qualified_table_name('cache'),
    );
    push @cmd, '--carousel', $args->{carousel_id} if $args->{carousel_id};

    if ( $args->{wait} ) {
        my $rc = system(@cmd);
        return { ok => $rc == 0, exit => $rc >> 8 };
    }

    my $pid = fork();
    return { ok => 0, error => "fork failed: $!" } unless defined $pid;

    if ( $pid == 0 ) {

        # Double fork: detach from the Plack worker so it is not held up by
        # the build and never collects a zombie.
        setsid();
        my $grandchild = fork();
        POSIX::_exit(0) if !defined $grandchild || $grandchild;
        # The builder's messages go to Koha's log folder, so a failed build can be traced.
        my $log = $self->log_file;
        open STDIN,  '<',  '/dev/null';
        open STDOUT, '>',  '/dev/null';
        open STDERR, '>>', $log or open STDERR, '>', '/dev/null';
        exec(@cmd) or POSIX::_exit(127);
    }

    waitpid( $pid, 0 );
    return { ok => 1, started => 1 };
}

1;
