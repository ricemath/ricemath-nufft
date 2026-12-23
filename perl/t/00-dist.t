package main;

use strict;
use warnings;
use Carp       qw(croak);
use File::Find ();
use Test2::V0;

my $root = -d 'perl' ? 'perl' : q{.};

my %on_disk;
my $collect = sub {
    return if !-f $File::Find::name;
    my $rel = $File::Find::name;
    $rel =~ s{\A\Q$root\E/}{}xms;
    $on_disk{$rel} = 1;
    return;
};
File::Find::find( { no_chdir => 1, wanted => $collect }, $root );

open my $manifest, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
my @lines = grep {/\S/xms} <$manifest>;
close $manifest or croak "MANIFEST: $!";
chomp @lines;
my %listed = map { ( $_ => 1 ) } @lines;

is( [ sort grep { !$listed{$_} } keys %on_disk ],  [], 'every file is in MANIFEST' );
is( [ sort grep { !-e "$root/$_" } keys %listed ], [], 'every MANIFEST line exists' );

open my $cargo_fh, '<', "$root/../Cargo.toml" or croak "Cargo.toml: $!";
my @versions = grep {defined} map { /^version\s*=\s*"([^"]+)"/xms ? $1 : undef } <$cargo_fh>;
close $cargo_fh or croak "Cargo.toml: $!";

require lib;
lib->import("$root/lib");
my $loaded = eval { require Math::RiceMath::Nufft; 1 };
ok( $loaded, "module loads" );
is( $Math::RiceMath::Nufft::VERSION, $versions[0], 'VERSION equals Cargo.toml' );

done_testing;

1;
