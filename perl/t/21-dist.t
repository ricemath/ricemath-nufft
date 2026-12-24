package main;

use strict;
use warnings;
use Carp       qw(croak);
use Cwd        qw(getcwd);
use File::Copy ();
use File::Find ();
use File::Path qw(make_path);
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Test2::V0;

my $make = $ENV{MAKE} // 'make';
skip_all("$make is not installed")
    if !grep { -x File::Spec->catfile( $_, $make ) } File::Spec->path;

my $source = File::Spec->catdir( $Bin, File::Spec->updir );
my $temp   = tempdir( CLEANUP => 1 );
my $copy   = File::Spec->catdir( $temp, 'perl' );
make_path($copy);

my $copier = sub {
    my $from = $File::Find::name;
    return if !-f $from;
    my $rel = File::Spec->abs2rel( $from, $source );
    my $to  = File::Spec->catfile( $copy, $rel );
    make_path( ( File::Spec->splitpath($to) )[1] );
    File::Copy::copy( $from, $to ) or croak "copy $from: $!";
    return;
};
File::Find::find( { no_chdir => 1, wanted => $copier }, $source );

# The version comes from the Cargo file: put a copy next to the dist copy.
my $cargo = File::Spec->catfile( $source, File::Spec->updir, 'Cargo.toml' );
File::Copy::copy( $cargo, File::Spec->catfile( $temp, 'Cargo.toml' ) );

my $here = getcwd();
chdir $copy or croak "chdir: $!";
my $quiet = $^O eq 'MSWin32' ? '>nul 2>&1' : '>/dev/null 2>&1';
is( system("\"$^X\" Makefile.PL $quiet"), 0, 'perl Makefile.PL works' );
is( system("$make distcheck $quiet"),     0, "$make distcheck works" );
is( system("$make dist $quiet"),          0, "$make dist works" );
my @tarballs = glob 'Math-RiceMath-Nufft-*.tar.gz';
is( scalar @tarballs, 1, 'make dist made one tarball' );
chdir $here or croak "chdir: $!";

done_testing;

1;
