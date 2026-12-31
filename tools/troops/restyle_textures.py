# Step 1 of the troops: gives the soldiers in art/NAME/*.glb this game's own colours and half-size textures.
#   python3 tools/troops/restyle_textures.py archer        (numpy, scipy, pillow, zstandard, texture2ddecoder)
# Reads the BC7 textures, turns the blue cloth into STYLE's colour, paints out lions, stars, crosses and stripes, darkens
# the steel, and writes art/_work/NAME/*.glb with PNG textures for step 2, tools/troops/restyle_models.py.
import sys,os,struct,json,io,numpy as np,zstandard,texture2ddecoder as t
from PIL import Image, ImageFilter
from scipy import ndimage as nd
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','art','')
sys.path.insert(0,os.path.join(R,'..','tools')); import validate_glb as v
def image(d,level=1):
    h=struct.unpack("<9I",d[12:48]); w,hh=h[2]>>level,h[3]>>level
    o,l,u=struct.unpack("<3Q",d[80+24*level:80+24*level+24])
    raw=zstandard.ZstdDecompressor().decompress(d[o:o+l],max_output_size=u) if h[8]==2 else d[o:o+l]
    return Image.frombytes("RGBA",(w,hh),t.decode_bc7(raw,w,hh),"raw","BGRA")

hexc=lambda h: np.array([int(h[i:i+2],16) for i in (0,2,4)])/255
def livery(im,cloth,pale,steel=1.0,wood=False):
    a=np.asarray(im.convert("RGB")).astype(float)/255; o=a.copy(); lum=a@[.3,.59,.11]
    r,g,b=a[...,0],a[...,1],a[...,2]; mx,mn=a.max(-1),a.min(-1); sat=(mx-mn)/np.maximum(mx,.02)
    blue=(b>r*1.25)&(b>g*1.15)&(sat>.3)
    near=nd.binary_dilation(nd.binary_opening(blue,iterations=1),iterations=48)
    blue|=(b>r*1.06)&(b>g*1.04)&(sat>.15)&near       # faded blue at the hems
    # a mark shut in by blue (a star, a lion, a stripe) becomes cloth as bright as the cloth round it; skin stays
    lab,n=nd.label(nd.binary_fill_holes(nd.binary_closing(blue,iterations=2))&~blue)
    mark=np.isin(lab,1+np.flatnonzero(nd.sum(lab>0,lab,range(1,n+1))<9000)) if n else np.zeros_like(blue)
    skin=(r>b*1.18)&(b>r*.5)&(g<r*.86)&(sat>.17)
    bright=mark&~skin&(lum>.3)
    mark&=nd.binary_dilation(bright,iterations=3)&~skin
    white=(mn>.40)&(sat<.17)&~blue&blue.any()
    white=nd.binary_dilation(nd.binary_opening(white,iterations=3),iterations=5)&(mn>.3)&(sat<.24)&~blue&(nd.binary_dilation(blue,iterations=150))
    white&=~mark&~skin
    bl=lum[blue].mean() if blue.any() else .2
    # blue cloth: the new colour with the old folds; pale marks within it (emblems, stripes): nearly the same colour
    shade=np.clip(lum/bl,.35,1.9)[...,None]
    o[blue]=(hexc(cloth)*shade)[blue]
    o[mark]=hexc(cloth)*.98
    ws=np.clip(lum/ (lum[white].mean() if white.any() else .8),.6,1.2)[...,None]
    o[white]=(hexc(pale)*ws)[white]
    m=(blue|white|mark).astype(float); m=nd.gaussian_filter(m,.8)[...,None]
    o=a*(1-m)+o*m if not (blue|white|mark).all() else o
    grey=(sat<.14)&~(white|mark)
    o[grey]*=steel
    if wood:       # the lance: plain wood in place of the red and white
        w=(r>.35)&(r>b*1.12)&(r>g*1.12); o[w]=(hexc('6b4a2c')*np.clip(.7+.5*lum/max(lum[w].mean(),.01) if w.any() else 1,.7,1.3)[...,None])[w]
    return Image.fromarray((np.clip(o,0,1)*255).astype(np.uint8))
STYLE={ # cloth, what was white in it, steel
 "archer":("4a5a34","5d5034",.8),"pikeman":("8a6430","7d5a2c",.72),"swordsman":("7c3a26","a08a66",.72),"cavalier":("33503f","4a4030",.62)}
def run(path,out,style):
    js,b,_=v.load(path); b=bytes(b); parts=[]; off=0; views=js["bufferViews"]; img={}
    for i in js["images"]:
        bv=views[i["bufferView"]]; d=b[bv.get("byteOffset",0):][:bv["byteLength"]]; w=struct.unpack("<9I",d[12:48])[2]
        im=image(d,1 if w>=1024 else 0).convert("RGB")
        if i["name"].endswith("_BC"): im=livery(im,*style,wood='Lance' in i['name'])
        f=io.BytesIO(); im.save(f,"PNG"); img[i["bufferView"]]=f.getvalue(); i["mimeType"]="image/png"
    for k,bv in enumerate(views):
        d=img.get(k) or b[bv.get("byteOffset",0):][:bv["byteLength"]]; bv["byteOffset"]=off; bv["byteLength"]=len(d); d+=b"\0"*(-len(d)%4); parts.append(d); off+=len(d)
    B=b"".join(parts); js["buffers"]=[{"byteLength":len(B)}]; J=json.dumps(js).encode(); J+=b" "*(-len(J)%4)
    open(out,"wb").write(struct.pack("<4sII",b"glTF",2,28+len(J)+len(B))+struct.pack("<I4s",len(J),b"JSON")+J+struct.pack("<I4s",len(B),b"BIN\0")+B)
    return js,B
if __name__=="__main__":
    n=sys.argv[1]; out=R+'_work/'+n; os.makedirs(out,exist_ok=True); W=[]
    for f in sorted(x for x in os.listdir(R+n) if x.endswith('.glb')):
        js,B=run(R+n+"/"+f,f"{out}/{f}",STYLE[n])
        for i in js["images"]:
            if i["name"].endswith("_BC"):
                bv=js["bufferViews"][i["bufferView"]]; W.append(Image.open(io.BytesIO(B[bv["byteOffset"]:][:bv["byteLength"]])).resize((512,512)))
    S=Image.new("RGB",(512*len(W),512)); [S.paste(x,(512*k,0)) for k,x in enumerate(W)]; S.save(f"{out}/colours.jpg")
