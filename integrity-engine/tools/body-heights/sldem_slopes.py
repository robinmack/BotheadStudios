#!/usr/bin/env python3
"""Slope statistics of SLDEM2015 about Tycho, for docs/46 row 116: two-point slopes by baseline
and axis, the facets an eastern Sun does not reach by their own tilt, and the shape of those
patches. Reads the tile 60S-30S, 315E-360E; alters nothing. Needs Pillow (OpenJPEG) and numpy.

    sldem_slopes.py SLDEM2015_512_60S_30S_315_360.JP2
"""
import sys, numpy as np
from PIL import Image
Image.MAX_IMAGE_PIXELS=None
src=sys.argv[1]  # SLDEM2015_512_60S_30S_315_360.JP2 (Barker et al. 2016; not in the repository)
im=Image.open(src)
ppd=512; R=1737400.0
def part(lat_c,lon_c,half_deg):
    # tile: lat -30 (row 0) to -60, lon 315..360E
    lonE=lon_c%360
    x0=int(round((lonE-half_deg-315)*ppd)); y0=int(round((-30-(lat_c+half_deg))*ppd)); n=int(round(2*half_deg*ppd))
    p=im.crop((x0,y0,x0+n,y0+n)); p.load()
    return (np.asarray(p).astype(np.float64)-32768)*0.5
def stats(h,lat_c,label):
    px_ns=2*np.pi*R/360/ppd; px_ew=px_ns*np.cos(np.radians(lat_c))
    print(f"{label}: {h.shape}, heights {h.min():.0f}..{h.max():.0f} m; pixel {px_ns:.1f} m N-S, {px_ew:.1f} m E-W")
    print(" baseline_m  axis   median_deg  mean_deg  rms_slope  p90_deg  p99_deg  frac>21.6deg  var")
    for k in (1,2,4,8,16,32):
        for ax,px,name in ((0,px_ns,'N-S'),(1,px_ew,'E-W')):
            # bidirectional (two-point) slope over baseline k px, on heights averaged over k px (detrended like a k-px DEM)
            if ax==0: d=(h[k:,:]-h[:-k,:])/(k*px)
            else: d=(h[:,k:]-h[:,:-k])/(k*px)
            a=np.degrees(np.arctan(np.abs(d)))
            print(f" {k*px:9.1f}  {name}  {np.median(a):9.2f} {a.mean():9.2f} {np.sqrt((d**2).mean()):9.4f} {np.percentile(a,90):8.2f} {np.percentile(a,99):8.2f} {(a>21.6).mean():10.4f} {(d**2).mean():.5f}")
for lat,lon,half,label in ((-43.3,-11.4,0.25,'Tycho centre 0.5 deg box (floor+central peak)'),(-43.3,-11.4,1.5,'Tycho 3 deg box (whole crater + rim)'),(-36.0,-25.0,1.5,'highland control 3 deg box at 36S 25W')):
    stats(part(lat,lon,half),lat,label)
print("--- like for like: the 96 x 96 samples about the site (5.7 km N-S)")
x0=int(round((348.6-315)*ppd))-48; y0=int(round((-30+43.3)*ppd))-48
p=im.crop((x0,y0,x0+96,y0+96)); p.load()
stats((np.asarray(p).astype(np.float64)-32768)*0.5,-43.3,'site box')
print("--- facets the Sun (east 0.7947, north 0.0255, up 0.6064) does not reach by their own tilt, SLDEM2015")
sun=(0.7947348,0.0255234,0.6064199)
def unlit(h,lat_c,k):
    px_ns=2*np.pi*R/360/ppd; px_ew=px_ns*np.cos(np.radians(lat_c))
    ge=(h[:-k,k:]-h[:-k,:-k])/(k*px_ew); gn=(h[:-k,:-k]-h[k:,:-k])/(k*px_ns)
    return float(np.mean(-ge*sun[0]-gn*sun[1]+sun[2]<0))
hs=(np.asarray(p).astype(np.float64)-32768)*0.5
for k in (1,2,4): print(f" site box 5.7 km, {k} px ({59.2*k:.0f} m N-S, {43.1*k:.0f} m E-W): {unlit(hs,-43.3,k):.4f}")
for lat,lon,half,label in ((-43.3,-11.4,0.25,'Tycho centre 0.5 deg'),(-43.3,-11.4,1.5,'Tycho 3 deg'),(-36.0,-25.0,1.5,'highland control 3 deg')):
    h=part(lat,lon,half); print(f" {label}: 1 px {unlit(h,lat,1):.4f}, 2 px {unlit(h,lat,2):.4f}, 8 px {unlit(h,lat,8):.4f}")
# equal-baseline anisotropy: resample E-W to the N-S baseline by linear interpolation along rows
print("--- N-S against E-W slope variance at one baseline (E-W interpolated to the N-S spacing), SLDEM2015")
for lat,lon,half,label in ((-43.3,-11.4,0.25,'Tycho centre 0.5 deg'),(-43.3,-11.4,1.5,'Tycho 3 deg'),(-36.0,-25.0,1.5,'highland control 3 deg')):
    h=part(lat,lon,half); c=np.cos(np.radians(lat)); px=2*np.pi*R/360/ppd
    for k in (1,8,32):
        dns=(h[k:,:]-h[:-k,:])/(k*px)
        x=np.arange(h.shape[1]); sh=k/c
        xi=x[x+sh<=h.shape[1]-1]+sh
        hi=np.stack([np.interp(xi,x,row) for row in h])
        dew=(hi-h[:,:len(xi)])/(k*px)
        print(f" {label} at {k*px:.0f} m: N-S var {np.mean(dns**2):.5f}, E-W var {np.mean(dew**2):.5f}, E-W / N-S {np.mean(dew**2)/np.mean(dns**2):.3f}")
print("--- run lengths of unlit facets, SLDEM2015 site box, 1 px")
h=hs; px_ns=2*np.pi*R/360/ppd; px_ew=px_ns*np.cos(np.radians(-43.3))
ge=(h[:-1,1:]-h[:-1,:-1])/px_ew; gn=(h[:-1,:-1]-h[1:,:-1])/px_ns
m=(-ge*sun[0]-gn*sun[1]+sun[2]<0)
def runs(mm):
    tot=cnt=0
    for row in mm:
        l=0
        for v in list(row)+[False]:
            if v: l+=1
            elif l: tot+=l; cnt+=1; l=0
    return tot/max(cnt,1)
print(f" mean run {runs(m):.2f} px east-west ({runs(m)*px_ew:.0f} m), {runs(m.T):.2f} px north-south ({runs(m.T)*px_ns:.0f} m)")
