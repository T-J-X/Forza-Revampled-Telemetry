import cv2, numpy as np
im=cv2.imread("rect02.png")
c=(865.5,620.0)
# band tilt in rect02: from its lower-left tip to its upper-right tip
a=np.degrees(np.arctan2(615,415))
M=cv2.getRotationMatrix2D(c,-a,1.6)
M[0,2]+=700-c[0]; M[1,2]+=700-c[1]
o=cv2.warpAffine(im,M,(1400,1400),flags=cv2.INTER_CUBIC)
cv2.imwrite("core02_level.png",o)
im3=cv2.imread("rect03.png")
M=cv2.getRotationMatrix2D((875.5,620.0),2.2,1.6)
M[0,2]+=700-875.5; M[1,2]+=700-620
cv2.imwrite("core03_level.png",cv2.warpAffine(im3,M,(1400,1400),flags=cv2.INTER_CUBIC))
