package main;

use strict;
use warnings;
use Carp       qw(croak);
use FindBin    qw($Bin);
use File::Spec ();
use Test2::V0;

my $root        = File::Spec->catdir( $Bin, File::Spec->updir );
my $doc_path    = File::Spec->catfile( $root, File::Spec->updir, 'docs', 'perl.md' );
my $script_path = File::Spec->catfile( $root, 'examples', 'example.pl' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $doc    = slurp($doc_path);
my $script = slurp($script_path);

# The block of a given kind after an optional marker.
my ($perl_block) = $doc =~ /^```perl\n(.*?)^```\n/xmsd;
is( $perl_block, $script, 'the perl block of docs/perl.md equals perl/examples/example.pl' );

my $marker     = '<!-- expected output of perl/examples/example.pl -->';
my $at         = index $doc, $marker;
my ($expected) = $at < 0 ? () : substr( $doc, $at ) =~ /```text\n(.*?)^```\n/xms;
ok( defined $expected, 'the document has the marker and a text block' );

my $lib = File::Spec->catdir( $root, 'lib' );
open my $run, '-|', $^X, "-I$lib", $script_path or croak "run: $!";
my $got = do { local $/ = undef; <$run> };
close $run;

is( $? >> 8, 0, 'the example exits with 0' );

my @want = split /\n/xms, $expected // q{};
my @have = split /\n/xms, $got;
for my $i ( 0 .. ( $#want > $#have ? $#want : $#have ) ) {
    is( $have[$i], $want[$i], 'output line ' . ( $i + 1 ) . ' equals the document' );
}

require lib;
lib->import($lib);
require Math::RiceMath::Nufft;
for my $name ( sort @Math::RiceMath::Nufft::EXPORT_OK ) {
    like( $doc, qr/`\Q$name\E`|\Q$name\E_f32/xms, "the document names $name" );
}

done_testing;

1;
