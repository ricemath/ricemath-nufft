import sys; sys.path.insert(0,'python')
import pyrmathnufft as r
print(r.nufft1([0.0],[1.0],3))
print(r.nufft1([0.0,1.0],[1.0,2j],4,std_dev=0.1))
print(r.nufft2_2d([(0.0,0.0)],[1.0]*4,(2,2),std_dev=0.1,point_std_dev=0.01))
print(r.nufft3([0.0],[1.0],[0.0,1.0],std_dev=0.0))
print(r.nufft1_batch([0.0],[1.0,2.0],3,count=2, precision=32, eps=1e-4))
print(r.nufft2_batch([0.0],[1.0]*6,count=2))
print(r.polar(3+4j,(0.0,0.0,0.0)))
p=r.Plan1(3);p.set_points([0.0]);print(p.execute1([1.0]))
for f in (lambda:r.nufft1([float('nan')],[1.0],3), lambda:r.nufft1([0.0],[1.0],3,std_dev=-1), lambda:r.nufft1([0.0],[1.0],2**70)):
    try: f()
    except ValueError as e: print(type(e).__name__, e.kind,e.name,e.reason, isinstance(e,OverflowError))
