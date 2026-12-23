use lib 'perl/lib'; use Math::RiceMath::Nufft;
use Math::RiceMath::Nufft;
no strict 'refs';
sub hx { my ($f,@v)=@_; join ' ', map { unpack 'H*', pack($f eq 'f' ? 'f>' : 'd>', $_) } @v }
for my $f (qw(d f)) {
  my $s = $f eq 'f' ? '_f32' : '';
  my $N = 'Math::RiceMath::Nufft::';
  for my $in (1,2) {
    my $pts = $in==1 ? [0.25,-1.5,2.0] : [0.5,1.0,-0.75];
    my $st = $in==1 ? [[1,2],[3,-1],[0.5,0.25]] : [[2,1],[-1,0.5],[0.75,-0.5]];
    my $sd = {strengths=>[[0.1,0.2],[0.3,0.1],[0.05,0.05]], points=>[0.01,0.02,0.03]};
    my $sign = $in==1 ? 1 : -1;
    my $p = &{$N."polar$s"}({re=>3*$in,im=>4},{re=>0.5,im=>0.25*$in,covariance=>0.125});
    print "$f $in polar ", hx($f,@{$p}{qw(amplitude amplitude_std_dev phase phase_std_dev)}), "\n";
    my $o=[(0)x4]; &{$N."nudft1_direct$s"}($pts,$st,$sign,$o); print "$f $in nudft1 ", hx($f,map {@$_} @$o),"\n";
    my ($o2,$v)=([(0)x4],[(0)x4]); &{$N."nudft1_direct_u$s"}($pts,$st,$sd,$sign,$o2,$v); print "$f $in nudft1u ", hx($f,map {@$_} @$o2,@$v),"\n";
    $o=[(0)x4]; &{$N."nudft2_direct$s"}($pts,[[1,0],[0.5,0.5],[0,1],[1,1]],$sign,[]) if 0;
    my $m=[[1,0],[0.5,0.5],[0,1],[1,1]];
    my $o3=[(0)x3]; &{$N."nudft2_direct$s"}($pts,$m,$sign,$o3); print "$f $in nudft2 ", hx($f,map {@$_} @$o3),"\n";
    my $len = &{$N."nufft_scratch_len$s"}(4,1e-6); print "$f $in len $len\n";
    my $sc=[(0)x$len]; $o=[(0)x4]; &{$N."nufft1$s"}($pts,$st,$sign,1e-6,$o,$sc); print "$f $in nufft1 ", hx($f,map {@$_} @$o),"\n";
    $sc=[(0)x$len]; $o3=[(0)x3]; &{$N."nufft2$s"}($pts,$m,$sign,1e-6,$o3,$sc); print "$f $in nufft2 ", hx($f,map {@$_} @$o3),"\n";
    $sc=[(0)x$len]; ($o2,$v)=([(0)x4],[(0)x4]); &{$N."nufft1_u$s"}($pts,$st,$sd,$sign,1e-6,$o2,$v,$sc); print "$f $in nufft1u ", hx($f,map {@$_} @$o2,@$v),"\n";
    my $sd2 = {strengths=>[[0.1,0.2],[0.3,0.1],[0.05,0.05],[0.1,0.1]], points=>[0.01,0.02,0.03]};
    $sc=[(0)x$len]; ($o2,$v)=([(0)x3],[(0)x3]); &{$N."nufft2_u$s"}($pts,$m,$sd2,$sign,1e-6,$o2,$v,$sc); print "$f $in nufft2u ", hx($f,map {@$_} @$o2,@$v),"\n";
  }
}
