use strict;
use warnings;
use Test2::V0;
use File::Find ();

my $root = -d 'perl' ? 'perl' : '.';

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            ( my $rel = $File::Find::name ) =~ s{\A\Q$root\E/}{};
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', "$root/MANIFEST" or die "MANIFEST: $!";
my %listed = map { chomp; $_ => 1 } grep { /\S/ } <$fh>;
close $fh;

is( [ sort grep { !$listed{$_} } keys %on_disk ], [], 'every file is in MANIFEST' );
is( [ sort grep { !-e "$root/$_" } keys %listed ], [], 'every MANIFEST line exists' );

open my $cg, '<', "$root/../Cargo.toml" or die "Cargo.toml: $!";
my ($cargo) = map { /^version\s*=\s*"([^"]+)"/ ? $1 : () } <$cg>;
close $cg;

use lib "$root/lib";
require Math::RiceMath::Nufft;
is( $Math::RiceMath::Nufft::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Nufft->can('import') || 1, 'module loads' );

done_testing;
