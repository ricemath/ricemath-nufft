package Math::RiceMath::Nufft::Error;

use strict;
use warnings;
use overload
    q{""}    => sub { my ($self) = @_; return $self->message },
    fallback => 1;

our $VERSION = '0.1.0';

my %KIND_CLASS = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

sub throw {
    my ( $class, %args ) = @_;
    my $self = bless {%args}, $class;
    die $self;    ## no critic (ErrorHandling::RequireCarping) -- the object is the exception
}

sub class_for_status {
    my ( $class, $status ) = @_;
    my $name = $KIND_CLASS{$status} // 'Internal';
    return "Math::RiceMath::Nufft::Error::$name";
}

sub status    { my ($self) = @_; return $self->{status} }
sub kind      { my ($self) = @_; return $self->{kind} }
sub kind_name { my ($self) = @_; return $self->{kind_name} }
sub field     { my ($self) = @_; return $self->{field} }       ## no critic (Subroutines::ProhibitBuiltinHomonyms) -- the C detail names this field "field"
sub reason    { my ($self) = @_; return $self->{reason} }
sub position  { my ($self) = @_; return $self->{position} }
sub expected  { my ($self) = @_; return $self->{expected} }
sub found     { my ($self) = @_; return $self->{found} }

sub message {
    my ($self) = @_;
    my $text   = join q{: }, grep { defined && length } $self->{kind_name}, $self->{field},
        $self->{reason};
    if ( defined $self->{expected} && ( $self->{kind} // 0 ) == 2 ) {
        $text .= " (expected $self->{expected}, found $self->{found})";
    }
    return $text;
}

for my $name ( values %KIND_CLASS, 'LibraryNotFound' ) {
    my $package = "Math::RiceMath::Nufft::Error::$name";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the classes
    @{"${package}::ISA"} = ('Math::RiceMath::Nufft::Error');
}

1;

__END__

=head1 NAME

Math::RiceMath::Nufft::Error - exceptions of Math::RiceMath::Nufft

=head1 SYNOPSIS

    my $ok = eval { Math::RiceMath::Nufft::polar( $value, $variance ); 1 };
    print $@->field if !$ok && ref $@;

=head1 DESCRIPTION

A function of L<Math::RiceMath::Nufft> throws an object of a subclass of this class when the C
library returns a status that is not 0. The object gives the text of the message when it is used as
a string.

=head1 METHODS

=head2 throw

Class method. Makes the object from its named fields and dies with it.

=head2 class_for_status

Class method. Gives the name of the subclass of a C status.

=head2 status

The C status code.

=head2 kind

The C kind from the detail.

=head2 kind_name

The name of the kind, for example C<InvalidInput>.

=head2 field

The name of the argument that the error names.

=head2 reason

The rule that the argument breaks.

=head2 expected

For a length error, the smallest correct length. Else C<undef>.

=head2 found

For a length error, the length that the caller gave. Else C<undef>.

=head2 position

The position of the bad item. The C detail has no position: it is C<undef>.

=head2 message

The text of the message.

=head1 CLASSES

C<InvalidInput>, C<Length>, C<Overflow>, C<NullPointer> and C<Internal> are the classes of the C
status 1 to 5. C<LibraryNotFound> is thrown when the shared library is not found.

=head1 LICENSE

MIT OR Apache-2.0

=cut
