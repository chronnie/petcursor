# SPDX-License-Identifier: GPL-3.0-or-later
# Folds the ears of the calico cat and rounds its face.
# usage: fold_ears.py <folder with upright ears> <output folder>
# Every ear is: tip, left base, right base, in a 200x200 view around the head,
# where 2px are one unit of the 240x240 landmark grid of recolor.py.
import sys,os,numpy as np
from PIL import Image,ImageDraw,ImageOps
from scipy import ndimage as ndi
IN,OUT=sys.argv[1],sys.argv[2]
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'recolor.py')).read(); exec(src[src.index('G="65'):src.index("HS=")])
E={
'right':"72 56 40 108 98 98 123 57 98 78 128 92|72 62 40 110 98 100 120 62 98 82 127 97|73 62 42 110 98 100 120 62 98 82 128 97|78 63 45 112 103 102 125 63 103 84 132 98",
'down-right':"60 45 38 88 90 78 127 45 100 75 148 95|52 45 28 90 82 80 120 45 95 77 142 95|56 38 33 90 88 78 128 38 98 68 150 95|53 44 30 92 85 80 128 44 97 75 148 90",
'north-northeast':"67 50 42 108 105 82 157 60 108 82 168 120|63 48 40 95 105 78 158 56 112 78 168 118|60 50 38 100 103 78 158 60 107 80 168 118|78 60 48 108 110 88 168 72 112 90 174 128",
'south-southeast':"50 60 42 112 92 90 137 60 108 90 152 108|55 60 47 108 95 88 138 60 110 88 152 108|52 58 45 108 92 86 138 58 108 88 155 108|55 60 43 108 92 88 140 60 110 90 152 110",
'up-right':"85 63 60 105 105 88 135 68 103 145 155 125|67 63 45 105 92 88 118 68 90 145 138 125|77 62 52 105 100 85 130 67 98 145 150 125|78 62 52 105 100 88 132 68 98 145 152 125",
'down':"52 60 46 110 85 90 150 60 120 90 165 110|52 60 43 110 88 88 150 60 118 90 163 110|48 60 38 108 85 88 145 60 115 88 160 108|50 58 42 108 85 85 145 60 115 88 158 110",
'up':"42 88 40 140 88 112 150 88 105 112 162 140|40 82 38 135 88 108 150 82 103 108 162 135|38 80 38 130 88 108 145 80 102 108 162 130|52 80 40 130 90 105 155 80 105 105 165 130",
'groom':"86 46 50 98 113 88 149 48 118 70 158 97|84 44 47 98 110 88 147 48 112 70 152 97|95 44 58 98 120 88 156 48 123 70 163 97|106 43 65 95 130 85 165 52 132 70 170 103|113 44 65 98 135 88 174 57 138 76 176 108|95 50 50 95 115 98 159 72 122 88 160 114|87 47 50 105 112 92 157 56 118 77 165 100|76 47 42 100 103 88 143 48 108 73 153 98",
'happy-pet':"79 57 38 115 95 100 139 60 95 82 150 105|55 65 35 115 88 102 133 62 92 82 143 102|50 70 38 125 88 100 108 62 90 90 135 95|38 53 32 118 92 92 112 53 90 82 125 75|22 65 25 118 75 90 95 52 75 82 118 75|48 72 40 128 88 105 118 62 85 90 140 100|50 60 38 110 92 92 113 45 88 78 145 87|58 52 42 112 102 95 130 43 98 72 152 83",
'held':"70 50 42 108 100 92 128 50 100 75 142 92|80 50 48 110 110 95 140 51 108 74 152 93",
'hunt':"65 70 48 102 88 95 102 70 85 85 117 100|77 71 57 105 98 98 117 73 96 87 126 104|77 67 57 100 100 95 119 70 98 84 127 98|85 80 65 115 107 108 125 80 105 95 135 110|81 62 58 102 104 95 124 68 101 82 132 98|80 58 57 98 103 90 120 62 100 77 136 97|78 60 57 98 102 90 123 64 102 78 132 92|80 60 57 98 105 90 125 62 103 75 133 92|72 79 55 110 97 100 112 83 93 95 122 112|83 93 62 125 105 118 120 95 102 108 130 125|85 85 65 118 108 110 122 88 102 100 133 118|82 88 62 120 105 112 122 88 102 103 130 120|85 85 63 118 105 110 122 88 102 100 130 118|83 88 62 122 105 114 122 90 102 105 130 122",
'jump':"30 65 33 125 85 90 145 52 100 85 158 110|20 72 28 130 80 88 123 52 90 85 146 90|28 60 25 108 82 85 126 55 95 84 148 118|5 82 15 140 62 90 100 53 70 85 125 85|20 82 25 138 72 95 118 62 88 95 140 98|30 60 30 118 82 82 128 50 92 82 148 98|22 60 30 118 78 80 125 45 85 78 148 98|28 65 35 132 85 85 138 48 95 82 158 115",
'pet':"|||||43 65 30 118 90 90 118 60 92 85 130 90|45 65 30 118 90 90 118 60 90 85 130 90|45 65 30 118 90 90 115 60 88 85 130 90",
'sad':"|",
'sleep':"71 52 52 108 112 85 169 70 122 84 162 122|75 52 55 108 113 85 171 72 118 84 160 122",
'sleep-ear':"71 52 52 108 112 85 169 70 122 84 162 122|78 65 60 115 110 90 167 82 120 92 158 130|88 48 58 110 108 92 165 87 115 95 158 132|77 50 55 110 110 90 165 87 115 95 158 132|75 68 58 115 108 95 163 85 115 95 158 130",
'roll':"33 66 38 135 90 85 148 52 98 84 164 115|13 76 28 142 72 84 114 37 80 78 148 86|22 87 35 140 82 92 112 58 80 92 140 95|98 47 65 92 125 92 197 116 150 104 164 158|88 55 60 95 118 92 197 84 140 88 164 140|10 88 28 150 65 90 100 48 70 85 132 90|12 76 30 138 72 80 101 38 72 78 140 92|31 66 37 135 85 84 139 50 92 82 158 114",
'stretch':"83 54 62 112 113 88 161 66 110 84 157 125|83 50 52 110 108 95 137 50 106 73 150 94|78 60 48 118 108 100 135 60 103 80 145 100|55 58 33 112 92 98 120 58 90 80 135 98|57 59 38 112 95 98 122 58 92 77 138 97|75 60 55 105 108 95 130 53 105 76 148 90|42 72 33 120 80 100 100 65 80 87 125 88|55 78 45 130 92 108 100 75 78 92 130 95|52 70 42 122 92 108 107 62 85 85 128 92|70 48 45 108 103 90 119 45 100 67 146 88|83 56 55 110 108 98 133 52 104 75 148 92|82 58 55 112 110 98 132 52 108 77 152 94",
'swipe':"38 63 42 133 92 84 149 49 90 84 162 115|24 68 33 133 80 84 134 49 88 82 155 118|23 70 38 140 82 84 133 46 90 82 156 88|30 81 46 147 84 95 141 56 92 92 158 86|24 89 42 152 82 97 133 62 90 97 155 105|27 88 40 150 82 97 135 62 88 97 158 108|20 87 37 148 76 97 133 62 85 95 155 105|35 88 42 148 92 97 149 62 95 96 165 98",
'tumble':"41 52 38 123 96 80 161 52 108 80 169 121|28 73 48 142 88 85 145 48 95 84 170 92|22 60 35 124 82 72 131 38 90 68 158 95|8 79 28 141 65 84 112 42 82 75 142 90|3 95 36 153 66 88 111 47 78 83 146 94|5 100 32 145 68 85 105 55 72 84 138 95|12 79 28 137 66 86 129 52 90 80 150 104|59 53 40 102 106 93 190 99 125 98 174 152",
'turn':"85 67 60 115 110 105 135 67 108 85 143 102|76 57 50 98 105 90 129 62 103 80 142 99|60 58 40 98 90 90 122 60 90 82 133 101|87 48 58 98 115 90 139 52 113 72 153 97|65 52 43 112 100 82 145 55 108 82 165 110|89 56 72 95 118 88 158 70 120 88 165 125|54 53 45 94 85 75 117 50 88 88 146 92|80 72 62 105 98 90 122 68 95 108 150 115"}
BACK={'north-northeast','up','up-right'}; SS=6; K=.8*SS
INK=(52,24,20); BLACK=(94,85,92); ORANGE=(226,130,42)
def bez(a,b,c,n=14): t=np.linspace(0,1,n)[:,None]; return (1-t)**2*a+2*t*(1-t)*b+t*t*c
def fold(name,i):
    im=Image.open(f'{IN}/{name}-{i}.png').convert('RGBA'); v=E[name].split('|')[i].split()
    if not v: return round_face(np.asarray(im).astype(float),np.array(list(map(float,M[name][i].split()))[:2]),name,i)
    orig=np.asarray(im).astype(float); a=orig.copy()
    h=np.array(list(map(float,M[name][i].split()))[:2]); v=np.array(list(map(float,v))).reshape(2,3,2)/2+h-np.array([50,65])
    flip=name=='turn' and i>=5; ears=[(v[0],flip),(v[1],not flip)]      # True = ginger ear
    side=not(np.linalg.norm(v[0][1]-v[0][2])*.8<np.linalg.norm(v[1][1]-v[1][2])<np.linalg.norm(v[0][1]-v[0][2])*1.25)
    shapes=[]
    for (T,L,R),org in ears:
        B=(L+R)/2; ax=T-B; H=np.linalg.norm(ax); u=ax/H; w=R-L; w=w/np.linalg.norm(w)
        cut=.20 if name in BACK else .40; CL=L+(T-L)*cut-w*1.6; CR=R+(T-R)*cut+w*1.6; CM=(CL+CR)/2
        shapes.append((T,L,R,B,u,w,H,CL,CR,CM,org))
    def mask(polys,ss=SS):
        m=Image.new('L',(192*ss,192*ss),0); d=ImageDraw.Draw(m)
        for p in polys: d.polygon([tuple(q*.8*ss) for q in p],fill=255)
        return np.asarray(m.resize((192,192),Image.BOX)).astype(float)/255
    behind=name in('down','south-southeast','sleep','sleep-ear') or (name,i) in {('jump',5),('jump',6),('stretch',0),('stretch',1)}
    m7=6.5 if behind else 7
    # erase the tips, and fill with the nearest background outside the ears and the head
    gone=mask([[CL-w*m7,CL-w*m7+(T-CL)*.6,T-w*m7*.8+u*4,T+w*m7*.8+u*4,CR+w*m7+(T-CR)*.6,CR+w*m7] for T,L,R,B,u,w,H,CL,CR,CM,o in shapes])>.02
    headside=mask([[CL-w*9,CL-w*9-u*60,CR+w*9-u*60,CR+w*9] for T,L,R,B,u,w,H,CL,CR,CM,o in shapes])>.02
    ink=(orig[...,:3].max(-1)<95)&(orig[...,3]>40)
    edge=(orig[...,3]>5)&(orig[...,3]<250)
    good=~gone&~headside&~ndi.binary_dilation(ink&ndi.binary_dilation(gone,iterations=3),iterations=1)&~edge
    idx=ndi.distance_transform_edt(~good,return_distances=False,return_indices=True)
    fill=a[idx[0],idx[1]]; a[gone]=fill[gone] if behind else 0
    if name=='roll' and i in(3,4):
        T,L,R=shapes[1][:3]; far=mask([[L+(T-L)*.4-(R-L)*.3,T-(R-L)*.8+shapes[1][4]*12,T+(R-L)*.8+shapes[1][4]*12,R+(T-R)*.4+(R-L)*.3]])>.02; a[far]=0
    canvas=Image.new('RGBA',(192*SS,192*SS),(0,0,0,0)); d=ImageDraw.Draw(canvas)
    if name=='up-right':                                                  # close the gap between the ears
        a_,b_=shapes; Lb,Rb,CLb=b_[1],b_[2],b_[7]; CRa,Ra,CMa=a_[8],a_[2],a_[9]
        d.polygon([tuple(q*K) for q in (a_[1],a_[7],CMa,CRa,(CRa+CLb)/2+np.array([0,2]),CLb,(CLb+Rb)/2,Lb,a_[1]+np.array([6,14]))],fill=(74,66,72,255))
        d.line([tuple(q*K) for q in bez(CRa,(CRa+CLb)/2+np.array([0,3]),CLb)],fill=INK+(255,),width=int(2.2*K))
    order=sorted(shapes,key=lambda s:np.linalg.norm(s[2]-s[1]))          # the smaller, farther ear first
    for T,L,R,B,u,w,H,CL,CR,CM,org in order:
        top=bez(CL,CM+u*H*(.42 if name in BACK else .20),CR)
        if name in BACK:
            y,x=np.clip(((B+T)/2*.8).astype(int),0,191)[::-1]; col=tuple(int(c) for c in np.median(orig[max(0,y-2):y+3,max(0,x-2):x+3,:3].reshape(-1,3),axis=0))
            tipd=np.vstack([bez(CR,(CR+R)/2+w*1.2,R-u*H*.02),bez(R-u*H*.02,B-u*H*.12,L-u*H*.02),bez(L-u*H*.02,(CL+L)/2-w*1.2,CL)])
        else:
            col=ORANGE if org else BLACK
            toface=np.sign((h-CM)@w)*w; F=CM-u*H*.50+toface*H*.06
            wd=np.linalg.norm(CR-CL)
            tipd=np.vstack([bez(CR,CR-u*H*.30-w*wd*.02,F),bez(F,CL-u*H*.30+w*wd*.02,CL)])
        pts=[tuple(q*K) for q in np.vstack([top,tipd])]
        d.polygon(pts,fill=col+(255,))
        # a light edge along the fold
        if name not in BACK:
            hi=tuple(min(255,int(c*1.13)) for c in col); band=np.vstack([top,bez(CR,CM-u*H*.02,CL)]); d.polygon([tuple(q*K) for q in band],fill=hi+(255,))
        lw=int((1.9 if name!='hunt' else 1.6)*K*1.25)
        path=pts+[pts[0]] if name not in BACK else [tuple(q*K) for q in np.vstack([bez(L-u*H*.02,(CL+L)/2-w*1.2,CL),top,bez(CR,(CR+R)/2+w*1.2,R-u*H*.02)])]
        d.line(path,fill=INK+(255,),width=lw,joint='curve')
        for q in (path[0],path[-1]): d.ellipse((q[0]-lw/2,q[1]-lw/2,q[0]+lw/2,q[1]+lw/2),fill=INK+(255,))
    pm=np.asarray(canvas).astype(float); al=pm[...,3:]/255
    sh=lambda z:z.reshape(192,SS,192,SS,-1).mean((1,3))
    A=sh(al); C=sh(pm[...,:3]*al)/np.maximum(A,1e-6)
    ba=a[...,3:]/255; oa=A+ba*(1-A); rgb=(C*A+a[...,:3]*ba*(1-A))/np.maximum(oa,1e-6)
    out=np.dstack([rgb,oa*255])
    if name in('happy-pet','pet'):                                                # the hand is always above the ears
        r,g,b=orig[...,0],orig[...,1],orig[...,2]; yy,xx=np.mgrid[0:192,0:192]*1.25
        s=(r>215)&(g>130)&(g<205)&(b>75)&(b<165)&(yy<h[1]-(2 if name=='happy-pet' else 20))&(xx>h[0]-14)&(orig[...,3]>200)
        lab,n=ndi.label(s); s=np.isin(lab,[k for k in range(1,n+1) if (lab==k).sum()>60]); s=ndi.binary_dilation(ndi.binary_closing(s,iterations=2),iterations=2)&(orig[...,3]>0)
        out[s]=orig[s]
    lab,n=ndi.label(out[...,3]>60,structure=np.ones((3,3)))                # drop loose bits next to the cut
    near=ndi.binary_dilation(gone,iterations=3)
    for k in range(1,n+1):
        q=lab==k
        if q.sum()<70 and (q&near).any(): out[ndi.binary_dilation(q)&(lab<=0)|q]=0
    op=out[...,3]>60; thin=op&~ndi.binary_dilation(ndi.binary_opening(op,structure=np.ones((3,3)),iterations=1),iterations=1)
    flap=ndi.binary_dilation(A[...,0]>.05,iterations=1)
    out[ndi.binary_dilation(thin&near)&~flap&~ndi.binary_erosion(op,iterations=2)]=0
    # strands of the old outline, 2-3px thick, still attached to the body
    if behind:
        thin=op&~ndi.binary_dilation(ndi.binary_erosion(op,iterations=2),iterations=2); out[thin&near&~flap]=0
    return round_face(out,h,name,i)
def round_face(out,h,name,i):
    # The original face is wider than tall: stretch it up and fill the jaw to make it rounder
    s=.74 if name=='hunt' else 1; f=-1 if name=='turn' and i>=5 else 1
    side=name in('right','down-right','up-right','groom','happy-pet','held','hunt','stretch') or (name=='turn' and i!=4)
    c=(h+np.array([-3*f*s if side else 0,3*s]))*.8; yy,xx=np.mgrid[0:192,0:192].astype(float)
    dx,dy=xx-c[0],yy-c[1]; rr=np.hypot(dx/(1.0),dy/(.92))/(.8*s)
    t=np.clip((rr-34)/(64-34),0,1); wgt=1-t*t*(3-2*t)
    jaw=np.clip(dy/(20*.8*s),0,1); jaw=jaw*jaw*(3-2*jaw)          # fuller jaw, same width at eye level
    sx,sy=1+(KX+KJ*jaw)*wgt,1+KY*wgt; X,Y=c[0]+dx/sx,c[1]+dy/sy
    pre=out.copy(); pre[...,:3]*=pre[...,3:]/255
    z=np.dstack([ndi.map_coordinates(pre[...,k],[Y,X],order=3,mode='constant') for k in range(4)]); z=np.clip(z,0,255)
    A=np.maximum(z[...,3:],1e-3)/255; z[...,:3]=np.where(z[...,3:]>1,z[...,:3]/A,0)
    return Image.fromarray(np.clip(z,0,255).astype('uint8'))
KX,KY,KJ=.0,.21,.17
os.makedirs(OUT,exist_ok=True)
MIR={'right':'left','down-right':'down-left','north-northeast':'north-northwest','south-southeast':'south-southwest','up-right':'up-left'}; n=0
for name,l in M.items():
    assert len(E[name].split('|'))==len(l),name
    for i in range(len(l)):
        im=fold(name,i); im.save(f'{OUT}/{name}-{i}.png',optimize=True); n+=1
        if name in MIR: ImageOps.mirror(im).save(f'{OUT}/{MIR[name]}-{i}.png',optimize=True); n+=1
print(n, 'images')
