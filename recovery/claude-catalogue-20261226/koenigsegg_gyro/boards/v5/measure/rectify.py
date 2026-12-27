import cv2, numpy as np, sys
R="D:/FH6/dashes/koenigsegg_gyro/references/"
def rect(src, quad, W, H, pad, out):
    im=cv2.imread(R+src)
    dst=np.float32([[pad,pad],[pad+W,pad],[pad+W,pad+H],[pad,pad+H]])
    M=cv2.getPerspectiveTransform(np.float32(quad),dst)
    o=cv2.warpPerspective(im,M,(int(W+2*pad),int(H+2*pad)),flags=cv2.INTER_CUBIC)
    cv2.imwrite(out,o); return M
# ref_02: screen corners in full-image px: from the 1x crop at (900,120)
# TL (long edge start) near (303,122), TR (725,488), BR(512,742), BL(85,383) in the crop
q=[[303+900,122+120],[728+900,490+120],[512+900,742+120],[84+900,383+120]]
rect("ref_02_02_jesko_wheel_turned.jpg",q,1320,792,220,"rect02.png")
# ref_03: crop 4x at (450,85): TL(122,128) TR(905,128) BR(908,592) BL(118,590)
q3=[[450+122/4,85+128/4],[450+905/4,85+128/4],[450+908/4,85+592/4],[450+118/4,85+590/4]]
rect("ref_03_03_jesko_wheel_front.jpg",q3,1320,792,220,"rect03.png")
