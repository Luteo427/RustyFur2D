# Записи 713001–714000

[По модулям](README.md) · [Предыдущий том](symbols-0713.md) · [Следующий том](symbols-0715.md)

<a id="sym-713001"></a>

## cv::gapi::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 745 · prototype

```
GAPI_EXPORTS GMat cv::gapi::mul(const GMat & src1,const GMat & src2,double scale=1.0,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the per-element scaled product of two matrices.

The function mul calculates the per-element product of two matrices:

\f[\texttt{dst} (I)= \texttt{saturate} ( \texttt{scale} \cdot \texttt{src1} (I)  \cdot \texttt{src2} (I))\f]

If src1.depth() == src2.depth(), ddepth can be set to the default -1. In this case, the output matrix will have
the same depth as the input matrices. The matrices can be single or multi channel.
Output matrix must have the same size as input matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.mul"
@param src1 first input matrix.
@param src2 second input matrix of the same size and the same depth as src1.
@param scale optional scale factor.
@param ddepth optional depth of the output matrix.
@sa add, sub, div, addWeighted
```

<a id="sym-713002"></a>

## cv::gapi::mulC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 763 · prototype

```
GAPI_EXPORTS GMat cv::gapi::mulC(const GMat & src,double multiplier,int ddepth=-1)
```

Комментарий исходника

```
@brief Multiplies matrix by scalar.

The function mulC multiplies each element of matrix src by given scalar value:

\f[\texttt{dst} (I)= \texttt{saturate} (  \texttt{src1} (I)  \cdot \texttt{multiplier} )\f]

The matrices can be single or multi channel. Output matrix must have the same size as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.mulC"
@param src input matrix.
@param multiplier factor to be multiplied.
@param ddepth optional depth of the output matrix. If -1, the depth of output matrix will be the same as input matrix depth.
@sa add, sub, div, addWeighted
```

<a id="sym-713003"></a>

## cv::gapi::mulC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 765 · prototype

```
GAPI_EXPORTS GMat cv::gapi::mulC(const GMat & src,const GScalar & multiplier,int ddepth=-1)
```

Комментарий исходника

```
! @overload
```

<a id="sym-713004"></a>

## cv::gapi::mulC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 767 · prototype

```
GAPI_EXPORTS GMat cv::gapi::mulC(const GScalar & multiplier,const GMat & src,int ddepth=-1)
```

Комментарий исходника

```
! @overload
```

<a id="sym-713005"></a>

## cv::gapi::div

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 790 · prototype

```
GAPI_EXPORTS GMat cv::gapi::div(const GMat & src1,const GMat & src2,double scale,int ddepth=-1)
```

Комментарий исходника

```
@brief Performs per-element division of two matrices.

The function divides one matrix by another:
\f[\texttt{dst(I) = saturate(src1(I)*scale/src2(I))}\f]

For integer types when src2(I) is zero, dst(I) will also be zero.
Floating point case returns Inf/NaN (according to IEEE).

Different channels of
multi-channel matrices are processed independently.
The matrices can be single or multi channel. Output matrix must have the same size and depth as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.div"
@param src1 first input matrix.
@param src2 second input matrix of the same size and depth as src1.
@param scale scalar factor.
@param ddepth optional depth of the output matrix; you can only pass -1 when src1.depth() == src2.depth().
@sa  mul, add, sub
```

<a id="sym-713006"></a>

## cv::gapi::divC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 811 · prototype

```
GAPI_EXPORTS GMat cv::gapi::divC(const GMat & src,const GScalar & divisor,double scale,int ddepth=-1)
```

Комментарий исходника

```
@brief Divides matrix by scalar.

The function divC divides each element of matrix src by given scalar value:

\f[\texttt{dst(I) = saturate(src(I)*scale/divisor)}\f]

When divisor is zero, dst(I) will also be zero. Different channels of
multi-channel matrices are processed independently.
The matrices can be single or multi channel. Output matrix must have the same size and depth as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.divC"
@param src input matrix.
@param divisor number to be divided by.
@param ddepth optional depth of the output matrix. If -1, the depth of output matrix will be the same as input matrix depth.
@param scale scale factor.
@sa add, sub, div, addWeighted
```

<a id="sym-713007"></a>

## cv::gapi::divRC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 832 · prototype

```
GAPI_EXPORTS GMat cv::gapi::divRC(const GScalar & divident,const GMat & src,double scale,int ddepth=-1)
```

Комментарий исходника

```
@brief Divides scalar by matrix.

The function divRC divides given scalar by each element of matrix src and keep the division result in new matrix of the same size and type as src:

\f[\texttt{dst(I) = saturate(divident*scale/src(I))}\f]

When src(I) is zero, dst(I) will also be zero. Different channels of
multi-channel matrices are processed independently.
The matrices can be single or multi channel. Output matrix must have the same size and depth as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.divRC"
@param src input matrix.
@param divident number to be divided.
@param ddepth optional depth of the output matrix. If -1, the depth of output matrix will be the same as input matrix depth.
@param scale scale factor
@sa add, sub, div, addWeighted
```

<a id="sym-713008"></a>

## cv::gapi::mask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 845 · prototype

```
GAPI_EXPORTS GMat cv::gapi::mask(const GMat & src,const GMat & mask)
```

Комментарий исходника

```
@brief Applies a mask to a matrix.

The function mask set value from given matrix if the corresponding pixel value in mask matrix set to true,
and set the matrix value to 0 otherwise.

Supported src matrix data types are @ref CV_8UC1, @ref CV_16SC1, @ref CV_16UC1. Supported mask data type is @ref CV_8UC1.

@note Function textual ID is "org.opencv.core.math.mask"
@param src input matrix.
@param mask input mask matrix.
```

<a id="sym-713009"></a>

## cv::gapi::mean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 858 · prototype

```
GAPI_EXPORTS_W GScalar cv::gapi::mean(const GMat & src)
```

Комментарий исходника

```
@brief Calculates an average (mean) of matrix elements.

The function mean calculates the mean value M of matrix elements,
independently for each channel, and return it.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.math.mean"
@param src input matrix.
@sa  countNonZero, min, max
```

<a id="sym-713010"></a>

## cv::gapi::polarToCart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 880 · prototype

```
GAPI_EXPORTS std::tuple<GMat,GMat> cv::gapi::polarToCart(const GMat & magnitude,const GMat & angle,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates x and y coordinates of 2D vectors from their magnitude and angle.

The function polarToCart calculates the Cartesian coordinates of each 2D
vector represented by the corresponding elements of magnitude and angle:
\f[\begin{array}{l} \texttt{x} (I) =  \texttt{magnitude} (I) \cos ( \texttt{angle} (I)) \\ \texttt{y} (I) =  \texttt{magnitude} (I) \sin ( \texttt{angle} (I)) \\ \end{array}\f]

The relative accuracy of the estimated coordinates is about 1e-6.

First output is a matrix of x-coordinates of 2D vectors.
Second output is a matrix of y-coordinates of 2D vectors.
Both output must have the same size and depth as input matrices.

@note Function textual ID is "org.opencv.core.math.polarToCart"

@param magnitude input floating-point @ref CV_32FC1 matrix (1xN) of magnitudes of 2D vectors;
@param angle input floating-point @ref CV_32FC1 matrix (1xN) of angles of 2D vectors.
@param angleInDegrees when true, the input angles are measured in
degrees, otherwise, they are measured in radians.
@sa cartToPolar, exp, log, pow, sqrt
```

<a id="sym-713011"></a>

## cv::gapi::cartToPolar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 904 · prototype

```
GAPI_EXPORTS std::tuple<GMat,GMat> cv::gapi::cartToPolar(const GMat & x,const GMat & y,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates the magnitude and angle of 2D vectors.

The function cartToPolar calculates either the magnitude, angle, or both
for every 2D vector (x(I),y(I)):
\f[\begin{array}{l} \texttt{magnitude} (I)= \sqrt{\texttt{x}(I)^2+\texttt{y}(I)^2} , \\ \texttt{angle} (I)= \texttt{atan2} ( \texttt{y} (I), \texttt{x} (I))[ \cdot180 / \pi ] \end{array}\f]

The angles are calculated with accuracy about 0.3 degrees. For the point
(0,0), the angle is set to 0.

First output is a matrix of magnitudes of the same size and depth as input x.
Second output is a matrix of angles that has the same size and depth as
x; the angles are measured in radians (from 0 to 2\*Pi) or in degrees (0 to 360 degrees).

@note Function textual ID is "org.opencv.core.math.cartToPolar"

@param x matrix of @ref CV_32FC1 x-coordinates.
@param y array of @ref CV_32FC1 y-coordinates.
@param angleInDegrees a flag, indicating whether the angles are measured
in radians (which is by default), or in degrees.
@sa polarToCart
```

<a id="sym-713012"></a>

## cv::gapi::phase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 922 · prototype

```
GAPI_EXPORTS GMat cv::gapi::phase(const GMat & x,const GMat & y,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates the rotation angle of 2D vectors.

The function cv::phase calculates the rotation angle of each 2D vector that
is formed from the corresponding elements of x and y :
\f[\texttt{angle} (I) =  \texttt{atan2} ( \texttt{y} (I), \texttt{x} (I))\f]

The angle estimation accuracy is about 0.3 degrees. When x(I)=y(I)=0 ,
the corresponding angle(I) is set to 0.
@param x input floating-point array of x-coordinates of 2D vectors.
@param y input array of y-coordinates of 2D vectors; it must have the
same size and the same type as x.
@param angleInDegrees when true, the function calculates the angle in
degrees, otherwise, they are measured in radians.
@return array of vector angles; it has the same size and same type as x.
```

<a id="sym-713013"></a>

## cv::gapi::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 933 · prototype

```
GAPI_EXPORTS GMat cv::gapi::sqrt(const GMat & src)
```

Комментарий исходника

```
@brief Calculates a square root of array elements.

The function cv::gapi::sqrt calculates a square root of each input array element.
In case of multi-channel arrays, each channel is processed
independently. The accuracy is approximately the same as of the built-in
std::sqrt .
@param src input floating-point array.
@return output array of the same size and type as src.
```

<a id="sym-713014"></a>

## cv::gapi::cmpGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 960 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpGT(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are greater compare to elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  > \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} > \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices/matrix.

Supported input matrix data types are @ref CV_8UC1, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpGT"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpLE, cmpGE, cmpLT
```

<a id="sym-713015"></a>

## cv::gapi::cmpGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 964 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpGT(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpGTScalar"
```

<a id="sym-713016"></a>

## cv::gapi::cmpLT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 986 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpLT(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are less than elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  < \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} < \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices/matrix.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpLT"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpLE, cmpGE, cmpGT
```

<a id="sym-713017"></a>

## cv::gapi::cmpLT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 990 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpLT(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpLTScalar"
```

<a id="sym-713018"></a>

## cv::gapi::cmpGE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1012 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpGE(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are greater or equal compare to elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  >= \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} >= \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpGE"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpLE, cmpGT, cmpLT
```

<a id="sym-713019"></a>

## cv::gapi::cmpGE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1016 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpGE(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpLGEcalar"
```

<a id="sym-713020"></a>

## cv::gapi::cmpLE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1038 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpLE(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are less or equal compare to elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  <=  \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} <= \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpLE"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpGT, cmpGE, cmpLT
```

<a id="sym-713021"></a>

## cv::gapi::cmpLE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1042 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpLE(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpLEScalar"
```

<a id="sym-713022"></a>

## cv::gapi::cmpEQ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1064 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpEQ(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are equal to elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  ==  \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} == \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpEQ"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpNE
```

<a id="sym-713023"></a>

## cv::gapi::cmpEQ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1068 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpEQ(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpEQScalar"
```

<a id="sym-713024"></a>

## cv::gapi::cmpNE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1090 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpNE(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two matrices checking if elements from first matrix are not equal to elements in second.

The function compares elements of two matrices src1 and src2 of the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  !=  \texttt{src2} (I)\f]

When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
\f[\texttt{dst} =   \texttt{src1} != \texttt{src2}\f]

Output matrix of depth @ref CV_8U must have the same size and the same number of channels as
the input matrices.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpNE"
@param src1 first input matrix.
@param src2 second input matrix/scalar of the same depth as first input matrix.
@sa min, max, threshold, cmpEQ
```

<a id="sym-713025"></a>

## cv::gapi::cmpNE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1094 · prototype

```
GAPI_EXPORTS GMat cv::gapi::cmpNE(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.compare.cmpNEScalar"
```

<a id="sym-713026"></a>

## cv::gapi::bitwise_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1112 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_and(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief computes bitwise conjunction of the two matrixes (src1 & src2)
Calculates the per-element bit-wise logical conjunction of two matrices of the same size.

In case of floating-point matrices, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel matrices, each channel is processed
independently. Output matrix must have the same size and depth as the input
matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.bitwise_and"

@param src1 first input matrix.
@param src2 second input matrix.
```

<a id="sym-713027"></a>

## cv::gapi::bitwise_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1118 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_and(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.bitwise_andS"
@param src1 first input matrix.
@param src2 scalar, which will be per-lemenetly conjuncted with elements of src1.
```

<a id="sym-713028"></a>

## cv::gapi::bitwise_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1136 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_or(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief computes bitwise disjunction of the two matrixes (src1 | src2)
Calculates the per-element bit-wise logical disjunction of two matrices of the same size.

In case of floating-point matrices, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel matrices, each channel is processed
independently. Output matrix must have the same size and depth as the input
matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.bitwise_or"

@param src1 first input matrix.
@param src2 second input matrix.
```

<a id="sym-713029"></a>

## cv::gapi::bitwise_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1142 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_or(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.bitwise_orS"
@param src1 first input matrix.
@param src2 scalar, which will be per-lemenetly disjuncted with elements of src1.
```

<a id="sym-713030"></a>

## cv::gapi::bitwise_xor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1161 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_xor(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief computes bitwise logical "exclusive or" of the two matrixes (src1 ^ src2)
Calculates the per-element bit-wise logical "exclusive or" of two matrices of the same size.

In case of floating-point matrices, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel matrices, each channel is processed
independently. Output matrix must have the same size and depth as the input
matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.bitwise_xor"

@param src1 first input matrix.
@param src2 second input matrix.
```

<a id="sym-713031"></a>

## cv::gapi::bitwise_xor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1167 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_xor(const GMat & src1,const GScalar & src2)
```

Комментарий исходника

```
@overload
@note Function textual ID is "org.opencv.core.pixelwise.bitwise_xorS"
@param src1 first input matrix.
@param src2 scalar, for which per-lemenet "logical or" operation on elements of src1 will be performed.
```

<a id="sym-713032"></a>

## cv::gapi::bitwise_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1188 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bitwise_not(const GMat & src)
```

Комментарий исходника

```
@brief Inverts every bit of an array.

The function bitwise_not calculates per-element bit-wise inversion of the input
matrix:
\f[\texttt{dst} (I) =  \neg \texttt{src} (I)\f]

In case of floating-point matrices, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel matrices, each channel is processed
independently. Output matrix must have the same size and depth as the input
matrix.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.bitwise_not"

@param src input matrix.
```

<a id="sym-713033"></a>

## cv::gapi::select

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1204 · prototype

```
GAPI_EXPORTS GMat cv::gapi::select(const GMat & src1,const GMat & src2,const GMat & mask)
```

[Одноимённые определения макроса](macros.md#macro-2340)

Комментарий исходника

```
@brief Select values from either first or second of input matrices by given mask.
The function set to the output matrix either the value from the first input matrix if corresponding value of mask matrix is 255,
or value from the second input matrix (if value of mask matrix set to 0).

Input mask matrix must be of @ref CV_8UC1 type, two other inout matrices and output matrix should be of the same type. The size should
be the same for all input and output matrices.
Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.pixelwise.select"

@param src1 first input matrix.
@param src2 second input matrix.
@param mask mask input matrix.
```

<a id="sym-713034"></a>

## cv::gapi::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1226 · prototype

```
GAPI_EXPORTS GMat cv::gapi::min(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Calculates per-element minimum of two matrices.

The function min calculates the per-element minimum of two matrices of the same size, number of channels and depth:
\f[\texttt{dst} (I)= \min ( \texttt{src1} (I), \texttt{src2} (I))\f]
where I is a multi-dimensional index of matrix elements. In case of
multi-channel matrices, each channel is processed independently.
Output matrix must be of the same size and depth as src1.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.min"
@param src1 first input matrix.
@param src2 second input matrix of the same size and depth as src1.
@sa max, cmpEQ, cmpLT, cmpLE
```

<a id="sym-713035"></a>

## cv::gapi::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1243 · prototype

```
GAPI_EXPORTS GMat cv::gapi::max(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Calculates per-element maximum of two matrices.

The function max calculates the per-element maximum of two matrices of the same size, number of channels and depth:
\f[\texttt{dst} (I)= \max ( \texttt{src1} (I), \texttt{src2} (I))\f]
where I is a multi-dimensional index of matrix elements. In case of
multi-channel matrices, each channel is processed independently.
Output matrix must be of the same size and depth as src1.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.max"
@param src1 first input matrix.
@param src2 second input matrix of the same size and depth as src1.
@sa min, compare, cmpEQ, cmpGT, cmpGE
```

<a id="sym-713036"></a>

## cv::gapi::absDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1260 · prototype

```
GAPI_EXPORTS GMat cv::gapi::absDiff(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Calculates the per-element absolute difference between two matrices.

The function absDiff calculates absolute difference between two matrices of the same size and depth:
\f[\texttt{dst}(I) =  \texttt{saturate} (| \texttt{src1}(I) -  \texttt{src2}(I)|)\f]
where I is a multi-dimensional index of matrix elements. In case of
multi-channel matrices, each channel is processed independently.
Output matrix must have the same size and depth as input matrices.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.absdiff"
@param src1 first input matrix.
@param src2 second input matrix.
@sa abs
```

<a id="sym-713037"></a>

## cv::gapi::absDiffC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1277 · prototype

```
GAPI_EXPORTS GMat cv::gapi::absDiffC(const GMat & src,const GScalar & c)
```

Комментарий исходника

```
@brief Calculates absolute value of matrix elements.

The function abs calculates absolute difference between matrix elements and given scalar value:
\f[\texttt{dst}(I) =  \texttt{saturate} (| \texttt{src1}(I) -  \texttt{matC}(I)|)\f]
where matC is constructed from given scalar c and has the same sizes and depth as input matrix src.

Output matrix must be of the same size and depth as src.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.absdiffC"
@param src input matrix.
@param c scalar to be subtracted.
@sa min, max
```

<a id="sym-713038"></a>

## cv::gapi::sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1289 · prototype

```
GAPI_EXPORTS GScalar cv::gapi::sum(const GMat & src)
```

Комментарий исходника

```
@brief Calculates sum of all matrix elements.

The function sum calculates sum of all matrix elements, independently for each channel.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.sum"
@param src input matrix.
@sa countNonZero, mean, min, max
```

<a id="sym-713039"></a>

## cv::gapi::countNonZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1302 · prototype

```
GAPI_EXPORTS GOpaque<int> cv::gapi::countNonZero(const GMat & src)
```

Комментарий исходника

```
@brief Counts non-zero array elements.

The function returns the number of non-zero elements in src :
\f[\sum _{I: \; \texttt{src} (I) \ne0 } 1\f]

Supported matrix data types are @ref CV_8UC1, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.countNonZero"
@param src input single-channel matrix.
@sa  mean, min, max
```

<a id="sym-713040"></a>

## cv::gapi::addWeighted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1325 · prototype

```
GAPI_EXPORTS GMat cv::gapi::addWeighted(const GMat & src1,double alpha,const GMat & src2,double beta,double gamma,int ddepth=-1)
```

Комментарий исходника

```
@brief Calculates the weighted sum of two matrices.

The function addWeighted calculates the weighted sum of two matrices as follows:
\f[\texttt{dst} (I)= \texttt{saturate} ( \texttt{src1} (I)* \texttt{alpha} +  \texttt{src2} (I)* \texttt{beta} +  \texttt{gamma} )\f]
where I is a multi-dimensional index of array elements. In case of multi-channel matrices, each
channel is processed independently.

The function can be replaced with a matrix expression:
\f[\texttt{dst}(I) =  \texttt{alpha} * \texttt{src1}(I) - \texttt{beta} * \texttt{src2}(I) + \texttt{gamma} \f]

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.addweighted"
@param src1 first input matrix.
@param alpha weight of the first matrix elements.
@param src2 second input matrix of the same size and channel number as src1.
@param beta weight of the second matrix elements.
@param gamma scalar added to each sum.
@param ddepth optional depth of the output matrix.
@sa  add, sub
```

<a id="sym-713041"></a>

## cv::gapi::normL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1348 · prototype

```
GAPI_EXPORTS GScalar cv::gapi::normL1(const GMat & src)
```

Комментарий исходника

```
@brief Calculates the  absolute L1 norm of a matrix.

This version of normL1 calculates the absolute L1 norm of src.

As example for one array consider the function \f$r(x)= \begin{pmatrix} x \\ 1-x \end{pmatrix}, x \in [-1;1]\f$.
The \f$ L_{1} \f$ norm for the sample value \f$r(-1) = \begin{pmatrix} -1 \\ 2 \end{pmatrix}\f$
is calculated as follows
\f{align*}
\| r(-1) \|_{L_1} &= |-1| + |2| = 3 \\
\f}
and for \f$r(0.5) = \begin{pmatrix} 0.5 \\ 0.5 \end{pmatrix}\f$ the calculation is
\f{align*}
\| r(0.5) \|_{L_1} &= |0.5| + |0.5| = 1 \\
\f}

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.norml1"
@param src input matrix.
@sa normL2, normInf
```

<a id="sym-713042"></a>

## cv::gapi::normL2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1370 · prototype

```
GAPI_EXPORTS GScalar cv::gapi::normL2(const GMat & src)
```

Комментарий исходника

```
@brief Calculates the absolute L2 norm of a matrix.

This version of normL2 calculates the absolute L2 norm of src.

As example for one array consider the function \f$r(x)= \begin{pmatrix} x \\ 1-x \end{pmatrix}, x \in [-1;1]\f$.
The \f$ L_{2} \f$  norm for the sample value \f$r(-1) = \begin{pmatrix} -1 \\ 2 \end{pmatrix}\f$
is calculated as follows
\f{align*}
\| r(-1) \|_{L_2} &= \sqrt{(-1)^{2} + (2)^{2}} = \sqrt{5} \\
\f}
and for \f$r(0.5) = \begin{pmatrix} 0.5 \\ 0.5 \end{pmatrix}\f$ the calculation is
\f{align*}
\| r(0.5) \|_{L_2} &= \sqrt{(0.5)^{2} + (0.5)^{2}} = \sqrt{0.5} \\
\f}

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
@note Function textual ID is "org.opencv.core.matrixop.norml2"
@param src input matrix.
@sa normL1, normInf
```

<a id="sym-713043"></a>

## cv::gapi::normInf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1393 · prototype

```
GAPI_EXPORTS GScalar cv::gapi::normInf(const GMat & src)
```

Комментарий исходника

```
@brief Calculates the absolute infinite norm of a matrix.

This version of normInf calculates the absolute infinite norm of src.

As example for one array consider the function \f$r(x)= \begin{pmatrix} x \\ 1-x \end{pmatrix}, x \in [-1;1]\f$.
The \f$ L_{\infty} \f$ norm for the sample value \f$r(-1) = \begin{pmatrix} -1 \\ 2 \end{pmatrix}\f$
is calculated as follows
\f{align*}
\| r(-1) \|_{L_\infty} &= \max(|-1|,|2|) = 2
\f}
and for \f$r(0.5) = \begin{pmatrix} 0.5 \\ 0.5 \end{pmatrix}\f$ the calculation is
\f{align*}
\| r(0.5) \|_{L_\infty} &= \max(|0.5|,|0.5|) = 0.5.
\f}

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.core.matrixop.norminf"
@param src input matrix.
@sa normL1, normL2
```

<a id="sym-713044"></a>

## cv::gapi::integral

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1413 · prototype

```
GAPI_EXPORTS std::tuple<GMat,GMat> cv::gapi::integral(const GMat & src,int sdepth=-1,int sqdepth=-1)
```

Комментарий исходника

```
@brief Calculates the integral of an image.

The function calculates one or more integral images for the source image as follows:

\f[\texttt{sum} (X,Y) =  \sum _{x<X,y<Y}  \texttt{image} (x,y)\f]

\f[\texttt{sqsum} (X,Y) =  \sum _{x<X,y<Y}  \texttt{image} (x,y)^2\f]

The function return integral image as \f$(W+1)\times (H+1)\f$ , 32-bit integer or floating-point (32f or 64f) and
integral image for squared pixel values; it is \f$(W+1)\times (H+)\f$, double-precision floating-point (64f) array.

@note Function textual ID is "org.opencv.core.matrixop.integral"

@param src input image.
@param sdepth desired depth of the integral and the tilted integral images, CV_32S, CV_32F, or
CV_64F.
@param sqdepth desired depth of the integral image of squared pixel values, CV_32F or CV_64F.
```

<a id="sym-713045"></a>

## cv::gapi::threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1442 · prototype

```
GAPI_EXPORTS GMat cv::gapi::threshold(const GMat & src,const GScalar & thresh,const GScalar & maxval,int type)
```

Комментарий исходника

```
@brief Applies a fixed-level threshold to each matrix element.

The function applies fixed-level thresholding to a single- or multiple-channel matrix.
The function is typically used to get a bi-level (binary) image out of a grayscale image ( cmp functions could be also used for
this purpose) or for removing a noise, that is, filtering out pixels with too small or too large
values. There are several types of thresholding supported by the function. They are determined by
type parameter.

Also, the special values cv::THRESH_OTSU or cv::THRESH_TRIANGLE may be combined with one of the
above values. In these cases, the function determines the optimal threshold value using the Otsu's
or Triangle algorithm and uses it instead of the specified thresh . The function returns the
computed threshold value in addititon to thresholded matrix.
The Otsu's and Triangle methods are implemented only for 8-bit matrices.

Input image should be single channel only in case of cv::THRESH_OTSU or cv::THRESH_TRIANGLE flags.
Output matrix must be of the same size and depth as src.

@note Function textual ID is "org.opencv.core.matrixop.threshold"

@param src input matrix (@ref CV_8UC1, @ref CV_8UC3, or @ref CV_32FC1).
@param thresh threshold value.
@param maxval maximum value to use with the cv::THRESH_BINARY and cv::THRESH_BINARY_INV thresholding
types.
@param type thresholding type (see the cv::ThresholdTypes).

@sa min, max, cmpGT, cmpLE, cmpGE, cmpLT
```

<a id="sym-713046"></a>

## cv::gapi::threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1447 · prototype

```
GAPI_EXPORTS_W std::tuple<GMat,GScalar> cv::gapi::threshold(const GMat & src,const GScalar & maxval,int type)
```

Комментарий исходника

```
@overload
This function applicable for all threshold types except CV_THRESH_OTSU and CV_THRESH_TRIANGLE
@note Function textual ID is "org.opencv.core.matrixop.thresholdOT"
```

<a id="sym-713047"></a>

## cv::gapi::inRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1464 · prototype

```
GAPI_EXPORTS GMat cv::gapi::inRange(const GMat & src,const GScalar & threshLow,const GScalar & threshUp)
```

Комментарий исходника

```
@brief Applies a range-level threshold to each matrix element.

The function applies range-level thresholding to a single- or multiple-channel matrix.
It sets output pixel value to OxFF if the corresponding pixel value of input matrix is in specified range,or 0 otherwise.

Input and output matrices must be CV_8UC1.

@note Function textual ID is "org.opencv.core.matrixop.inRange"

@param src input matrix (CV_8UC1).
@param threshLow lower boundary value.
@param threshUp upper boundary value.

@sa threshold
```

<a id="sym-713048"></a>

## cv::gapi::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1507 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::resize(const GMat & src,const Size & dsize,double fx=0,double fy=0,int interpolation=INTER_LINEAR)
```

Комментарий исходника

```
@brief Resizes an image.

The function resizes the image src down to or up to the specified size.

Output image size will have the size dsize (when dsize is non-zero) or the size computed from
src.size(), fx, and fy; the depth of output is the same as of src.

If you want to resize src so that it fits the pre-created dst,
you may call the function as follows:
@code
// explicitly specify dsize=dst.size(); fx and fy will be computed from that.
resize(src, dst, dst.size(), 0, 0, interpolation);
@endcode
If you want to decimate the image by factor of 2 in each direction, you can call the function this
way:
@code
// specify fx and fy and let the function compute the destination image size.
resize(src, dst, Size(), 0.5, 0.5, interpolation);
@endcode
To shrink an image, it will generally look best with cv::INTER_AREA interpolation, whereas to
enlarge an image, it will generally look best with cv::INTER_CUBIC (slow) or cv::INTER_LINEAR
(faster but still looks OK).

@note Function textual ID is "org.opencv.core.transform.resize"

@param src input image.
@param dsize output image size; if it equals zero, it is computed as:
\f[\texttt{dsize = Size(round(fx*src.cols), round(fy*src.rows))}\f]
Either dsize or both fx and fy must be non-zero.
@param fx scale factor along the horizontal axis; when it equals 0, it is computed as
\f[\texttt{(double)dsize.width/src.cols}\f]
@param fy scale factor along the vertical axis; when it equals 0, it is computed as
\f[\texttt{(double)dsize.height/src.rows}\f]
@param interpolation interpolation method, see cv::InterpolationFlags

@sa  warpAffine, warpPerspective, remap, resizeP
```

<a id="sym-713049"></a>

## cv::gapi::resizeP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1525 · prototype

```
GAPI_EXPORTS GMatP cv::gapi::resizeP(const GMatP & src,const Size & dsize,int interpolation=cv::INTER_LINEAR)
```

Комментарий исходника

```
@brief Resizes a planar image.

The function resizes the image src down to or up to the specified size.
Planar image memory layout is three planes laying in the memory contiguously,
so the image height should be plane_height*plane_number, image type is @ref CV_8UC1.

Output image size will have the size dsize, the depth of output is the same as of src.

@note Function textual ID is "org.opencv.core.transform.resizeP"

@param src input image, must be of @ref CV_8UC1 type;
@param dsize output image size;
@param interpolation interpolation method, only cv::INTER_LINEAR is supported at the moment

@sa  warpAffine, warpPerspective, remap, resize
```

<a id="sym-713050"></a>

## cv::gapi::merge4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1545 · prototype

```
GAPI_EXPORTS GMat cv::gapi::merge4(const GMat & src1,const GMat & src2,const GMat & src3,const GMat & src4)
```

Комментарий исходника

```
@brief Creates one 4-channel matrix out of 4 single-channel ones.

The function merges several matrices to make a single multi-channel matrix. That is, each
element of the output matrix will be a concatenation of the elements of the input matrices, where
elements of i-th input matrix are treated as mv[i].channels()-element vectors.
Output matrix must be of @ref CV_8UC4 type.

The function split4 does the reverse operation.

@note
- Function textual ID is "org.opencv.core.transform.merge4"

@param src1 first input @ref CV_8UC1 matrix to be merged.
@param src2 second input @ref CV_8UC1 matrix to be merged.
@param src3 third input @ref CV_8UC1 matrix to be merged.
@param src4 fourth input @ref CV_8UC1 matrix to be merged.
@sa merge3, split4, split3
```

<a id="sym-713051"></a>

## cv::gapi::merge3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1564 · prototype

```
GAPI_EXPORTS GMat cv::gapi::merge3(const GMat & src1,const GMat & src2,const GMat & src3)
```

Комментарий исходника

```
@brief Creates one 3-channel matrix out of 3 single-channel ones.

The function merges several matrices to make a single multi-channel matrix. That is, each
element of the output matrix will be a concatenation of the elements of the input matrices, where
elements of i-th input matrix are treated as mv[i].channels()-element vectors.
Output matrix must be of @ref CV_8UC3 type.

The function split3 does the reverse operation.

@note
- Function textual ID is "org.opencv.core.transform.merge3"

@param src1 first input @ref CV_8UC1 matrix to be merged.
@param src2 second input @ref CV_8UC1 matrix to be merged.
@param src3 third input @ref CV_8UC1 matrix to be merged.
@sa merge4, split4, split3
```

<a id="sym-713052"></a>

## cv::gapi::split4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1581 · prototype

```
GAPI_EXPORTS std::tuple<GMat,GMat,GMat,GMat> cv::gapi::split4(const GMat & src)
```

Комментарий исходника

```
@brief Divides a 4-channel matrix into 4 single-channel matrices.

The function splits a 4-channel matrix into 4 single-channel matrices:
\f[\texttt{mv} [c](I) =  \texttt{src} (I)_c\f]

All output matrices must be of @ref CV_8UC1 type.

The function merge4 does the reverse operation.

@note
- Function textual ID is "org.opencv.core.transform.split4"

@param src input @ref CV_8UC4 matrix.
@sa split3, merge3, merge4
```

<a id="sym-713053"></a>

## cv::gapi::split3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1598 · prototype

```
GAPI_EXPORTS_W std::tuple<GMat,GMat,GMat> cv::gapi::split3(const GMat & src)
```

Комментарий исходника

```
@brief Divides a 3-channel matrix into 3 single-channel matrices.

The function splits a 3-channel matrix into 3 single-channel matrices:
\f[\texttt{mv} [c](I) =  \texttt{src} (I)_c\f]

All output matrices must be of @ref CV_8UC1 type.

The function merge3 does the reverse operation.

@note
- Function textual ID is "org.opencv.core.transform.split3"

@param src input @ref CV_8UC3 matrix.
@sa split4, merge3, merge4
```

<a id="sym-713054"></a>

## cv::gapi::remap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1631 · prototype

```
GAPI_EXPORTS GMat cv::gapi::remap(const GMat & src,const Mat & map1,const Mat & map2,int interpolation,int borderMode=BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies a generic geometrical transformation to an image.

The function remap transforms the source image using the specified map:

\f[\texttt{dst} (x,y) =  \texttt{src} (map_x(x,y),map_y(x,y))\f]

where values of pixels with non-integer coordinates are computed using one of available
interpolation methods. \f$map_x\f$ and \f$map_y\f$ can be encoded as separate floating-point maps
in \f$map_1\f$ and \f$map_2\f$ respectively, or interleaved floating-point maps of \f$(x,y)\f$ in
\f$map_1\f$, or fixed-point maps created by using convertMaps. The reason you might want to
convert from floating to fixed-point representations of a map is that they can yield much faster
(\~2x) remapping operations. In the converted case, \f$map_1\f$ contains pairs (cvFloor(x),
cvFloor(y)) and \f$map_2\f$ contains indices in a table of interpolation coefficients.
Output image must be of the same size and depth as input one.

@note
- Function textual ID is "org.opencv.core.transform.remap"
- Due to current implementation limitations the size of an input and output images should be less than 32767x32767.

@param src Source image.
@param map1 The first map of either (x,y) points or just x values having the type CV_16SC2,
CV_32FC1, or CV_32FC2.
@param map2 The second map of y values having the type CV_16UC1, CV_32FC1, or none (empty map
if map1 is (x,y) points), respectively.
@param interpolation Interpolation method (see cv::InterpolationFlags). The methods #INTER_AREA
and #INTER_LINEAR_EXACT are not supported by this function.
@param borderMode Pixel extrapolation method (see cv::BorderTypes). When
borderMode=BORDER_TRANSPARENT, it means that the pixels in the destination image that
corresponds to the "outliers" in the source image are not modified by the function.
@param borderValue Value used in case of a constant border. By default, it is 0.
```

<a id="sym-713055"></a>

## cv::gapi::flip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1670 · prototype

```
GAPI_EXPORTS GMat cv::gapi::flip(const GMat & src,int flipCode)
```

Комментарий исходника

```
@brief Flips a 2D matrix around vertical, horizontal, or both axes.

The function flips the matrix in one of three different ways (row
and column indices are 0-based):
\f[\texttt{dst} _{ij} =
\left\{
\begin{array}{l l}
\texttt{src} _{\texttt{src.rows}-i-1,j} & if\;  \texttt{flipCode} = 0 \\
\texttt{src} _{i, \texttt{src.cols} -j-1} & if\;  \texttt{flipCode} > 0 \\
\texttt{src} _{ \texttt{src.rows} -i-1, \texttt{src.cols} -j-1} & if\; \texttt{flipCode} < 0 \\
\end{array}
\right.\f]
The example scenarios of using the function are the following:
  Vertical flipping of the image (flipCode == 0) to switch between
top-left and bottom-left image origin. This is a typical operation
in video processing on Microsoft Windows\* OS.
  Horizontal flipping of the image with the subsequent horizontal
shift and absolute difference calculation to check for a
vertical-axis symmetry (flipCode \> 0).
  Simultaneous horizontal and vertical flipping of the image with
the subsequent shift and absolute difference calculation to check
for a central symmetry (flipCode \< 0).
  Reversing the order of point arrays (flipCode \> 0 or
flipCode == 0).
Output image must be of the same depth as input one, size should be correct for given flipCode.

@note Function textual ID is "org.opencv.core.transform.flip"

@param src input matrix.
@param flipCode a flag to specify how to flip the array; 0 means
flipping around the x-axis and positive value (for example, 1) means
flipping around y-axis. Negative value (for example, -1) means flipping
around both axes.
@sa remap
```

<a id="sym-713056"></a>

## cv::gapi::crop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1684 · prototype

```
GAPI_EXPORTS GMat cv::gapi::crop(const GMat & src,const Rect & rect)
```

Комментарий исходника

```
@brief Crops a 2D matrix.

The function crops the matrix by given cv::Rect.

Output matrix must be of the same depth as input one, size is specified by given rect size.

@note Function textual ID is "org.opencv.core.transform.crop"

@param src input matrix.
@param rect a rect to crop a matrix to
@sa resize
```

<a id="sym-713057"></a>

## cv::gapi::concatHor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1712 · prototype

```
GAPI_EXPORTS GMat cv::gapi::concatHor(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Applies horizontal concatenation to given matrices.

The function horizontally concatenates two GMat matrices (with the same number of rows).
@code{.cpp}
GMat A = { 1, 4,
2, 5,
3, 6 };
GMat B = { 7, 10,
8, 11,
9, 12 };

GMat C = gapi::concatHor(A, B);
//C:
//[1, 4, 7, 10;
// 2, 5, 8, 11;
// 3, 6, 9, 12]
@endcode
Output matrix must the same number of rows and depth as the src1 and src2, and the sum of cols of the src1 and src2.
Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.imgproc.transform.concatHor"

@param src1 first input matrix to be considered for horizontal concatenation.
@param src2 second input matrix to be considered for horizontal concatenation.
@sa concatVert
```

<a id="sym-713058"></a>

## cv::gapi::concatHor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1720 · prototype

```
GAPI_EXPORTS GMat cv::gapi::concatHor(const std::vector<GMat> & v)
```

Комментарий исходника

```
@overload
The function horizontally concatenates given number of GMat matrices (with the same number of columns).
Output matrix must the same number of columns and depth as the input matrices, and the sum of rows of input matrices.

@param v vector of input matrices to be concatenated horizontally.
```

<a id="sym-713059"></a>

## cv::gapi::concatVert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1752 · prototype

```
GAPI_EXPORTS GMat cv::gapi::concatVert(const GMat & src1,const GMat & src2)
```

Комментарий исходника

```
@brief Applies vertical concatenation to given matrices.

The function vertically concatenates two GMat matrices (with the same number of cols).
@code{.cpp}
GMat A = { 1, 7,
2, 8,
3, 9 };
GMat B = { 4, 10,
5, 11,
6, 12 };

GMat C = gapi::concatVert(A, B);
//C:
//[1, 7;
// 2, 8;
// 3, 9;
// 4, 10;
// 5, 11;
// 6, 12]
@endcode

Output matrix must the same number of cols and depth as the src1 and src2, and the sum of rows of the src1 and src2.
Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.

@note Function textual ID is "org.opencv.imgproc.transform.concatVert"

@param src1 first input matrix to be considered for vertical concatenation.
@param src2 second input matrix to be considered for vertical concatenation.
@sa concatHor
```

<a id="sym-713060"></a>

## cv::gapi::concatVert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1760 · prototype

```
GAPI_EXPORTS GMat cv::gapi::concatVert(const std::vector<GMat> & v)
```

Комментарий исходника

```
@overload
The function vertically concatenates given number of GMat matrices (with the same number of columns).
Output matrix must the same number of columns and depth as the input matrices, and the sum of rows of input matrices.

@param v vector of input matrices to be concatenated vertically.
```

<a id="sym-713061"></a>

## cv::gapi::LUT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1779 · prototype

```
GAPI_EXPORTS GMat cv::gapi::LUT(const GMat & src,const Mat & lut)
```

Комментарий исходника

```
@brief Performs a look-up table transform of a matrix.

The function LUT fills the output matrix with values from the look-up table. Indices of the entries
are taken from the input matrix. That is, the function processes each element of src as follows:
\f[\texttt{dst} (I)  \leftarrow \texttt{lut(src(I))}\f]

Supported matrix data types are @ref CV_8UC1.
Output is a matrix of the same size and number of channels as src, and the same depth as lut.

@note Function textual ID is "org.opencv.core.transform.LUT"

@param src input matrix of 8-bit elements.
@param lut look-up table of 256 elements; in case of multi-channel input array, the table should
either have a single channel (in this case the same table is used for all channels) or the same
number of channels as in the input matrix.
```

<a id="sym-713062"></a>

## cv::gapi::convertTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1796 · prototype

```
GAPI_EXPORTS GMat cv::gapi::convertTo(const GMat & src,int rdepth,double alpha=1,double beta=0)
```

Комментарий исходника

```
@brief Converts a matrix to another data depth with optional scaling.

The method converts source pixel values to the target data depth. saturate_cast\<\> is applied at
the end to avoid possible overflows:

\f[m(x,y) = saturate \_ cast<rType>( \alpha (*this)(x,y) +  \beta )\f]
Output matrix must be of the same size as input one.

@note Function textual ID is "org.opencv.core.transform.convertTo"
@param src input matrix to be converted from.
@param rdepth desired output matrix depth or, rather, the depth since the number of channels are the
same as the input has; if rdepth is negative, the output matrix will have the same depth as the input.
@param alpha optional scale factor.
@param beta optional delta added to the scaled values.
```

<a id="sym-713063"></a>

## cv::gapi::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1818 · prototype

```
GAPI_EXPORTS GMat cv::gapi::normalize(const GMat & src,double alpha,double beta,int norm_type,int ddepth=-1)
```

Комментарий исходника

```
@brief Normalizes the norm or value range of an array.

The function normalizes scale and shift the input array elements so that
\f[\| \texttt{dst} \| _{L_p}= \texttt{alpha}\f]
(where p=Inf, 1 or 2) when normType=NORM_INF, NORM_L1, or NORM_L2, respectively; or so that
\f[\min _I  \texttt{dst} (I)= \texttt{alpha} , \, \, \max _I  \texttt{dst} (I)= \texttt{beta}\f]
when normType=NORM_MINMAX (for dense arrays only).

@note Function textual ID is "org.opencv.core.normalize"

@param src input array.
@param alpha norm value to normalize to or the lower range boundary in case of the range
normalization.
@param beta upper range boundary in case of the range normalization; it is not used for the norm
normalization.
@param norm_type normalization type (see cv::NormTypes).
@param ddepth when negative, the output array has the same type as src; otherwise, it has the same
number of channels as src and the depth =ddepth.
@sa norm, Mat::convertTo
```

<a id="sym-713064"></a>

## cv::gapi::warpPerspective

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1842 · prototype

```
GAPI_EXPORTS GMat cv::gapi::warpPerspective(const GMat & src,const Mat & M,const Size & dsize,int flags=cv::INTER_LINEAR,int borderMode=cv::BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies a perspective transformation to an image.

The function warpPerspective transforms the source image using the specified matrix:

\f[\texttt{dst} (x,y) =  \texttt{src} \left ( \frac{M_{11} x + M_{12} y + M_{13}}{M_{31} x + M_{32} y + M_{33}} ,
\frac{M_{21} x + M_{22} y + M_{23}}{M_{31} x + M_{32} y + M_{33}} \right )\f]

when the flag #WARP_INVERSE_MAP is set. Otherwise, the transformation is first inverted with invert
and then put in the formula above instead of M. The function cannot operate in-place.

@param src input image.
@param M \f$3\times 3\f$ transformation matrix.
@param dsize size of the output image.
@param flags combination of interpolation methods (#INTER_LINEAR or #INTER_NEAREST) and the
optional flag #WARP_INVERSE_MAP, that sets M as the inverse transformation (
\f$\texttt{dst}\rightarrow\texttt{src}\f$ ).
@param borderMode pixel extrapolation method (#BORDER_CONSTANT or #BORDER_REPLICATE).
@param borderValue value used in case of a constant border; by default, it equals 0.

@sa  warpAffine, resize, remap, getRectSubPix, perspectiveTransform
```

<a id="sym-713065"></a>

## cv::gapi::warpAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1867 · prototype

```
GAPI_EXPORTS GMat cv::gapi::warpAffine(const GMat & src,const Mat & M,const Size & dsize,int flags=cv::INTER_LINEAR,int borderMode=cv::BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies an affine transformation to an image.

The function warpAffine transforms the source image using the specified matrix:

\f[\texttt{dst} (x,y) =  \texttt{src} ( \texttt{M} _{11} x +  \texttt{M} _{12} y +  \texttt{M} _{13}, \texttt{M} _{21} x +  \texttt{M} _{22} y +  \texttt{M} _{23})\f]

when the flag #WARP_INVERSE_MAP is set. Otherwise, the transformation is first inverted
with #invertAffineTransform and then put in the formula above instead of M. The function cannot
operate in-place.

@param src input image.
@param M \f$2\times 3\f$ transformation matrix.
@param dsize size of the output image.
@param flags combination of interpolation methods (see #InterpolationFlags) and the optional
flag #WARP_INVERSE_MAP that means that M is the inverse transformation (
\f$\texttt{dst}\rightarrow\texttt{src}\f$ ).
@param borderMode pixel extrapolation method (see #BorderTypes);
borderMode=#BORDER_TRANSPARENT isn't supported
@param borderValue value used in case of a constant border; by default, it is 0.

@sa  warpPerspective, resize, remap, getRectSubPix, transform
```

<a id="sym-713066"></a>

## cv::gapi::kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1918 · prototype

```
GAPI_EXPORTS std::tuple<GOpaque<double>,GMat,GMat> cv::gapi::kmeans(const GMat & data,const int K,const GMat & bestLabels,const TermCriteria & criteria,const int attempts,const KmeansFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-713067"></a>

## cv::gapi::kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1927 · prototype

```
GAPI_EXPORTS_W std::tuple<GOpaque<double>,GMat,GMat> cv::gapi::kmeans(const GMat & data,const int K,const TermCriteria & criteria,const int attempts,const KmeansFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-713068"></a>

## cv::gapi::kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1934 · prototype

```
GAPI_EXPORTS_W std::tuple<GOpaque<double>,GArray<int>,GArray<Point2f>> cv::gapi::kmeans(const GArray<Point2f> & data,const int K,const GArray<int> & bestLabels,const TermCriteria & criteria,const int attempts,const KmeansFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-713069"></a>

## cv::gapi::kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1941 · prototype

```
GAPI_EXPORTS std::tuple<GOpaque<double>,GArray<int>,GArray<Point3f>> cv::gapi::kmeans(const GArray<Point3f> & data,const int K,const GArray<int> & bestLabels,const TermCriteria & criteria,const int attempts,const KmeansFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-713070"></a>

## cv::gapi::transpose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1956 · prototype

```
GAPI_EXPORTS GMat cv::gapi::transpose(const GMat & src)
```

Комментарий исходника

```
@brief Transposes a matrix.

The function transposes the matrix:
\f[\texttt{dst} (i,j) =  \texttt{src} (j,i)\f]

@note
- Function textual ID is "org.opencv.core.transpose"
- No complex conjugation is done in case of a complex matrix. It should be done separately if needed.

@param src input array.
```

<a id="sym-713071"></a>

## cv::gapi::streaming::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1967 · prototype

```
GAPI_EXPORTS_W GOpaque<Size> cv::gapi::streaming::size(const GMat & src)
```

Комментарий исходника

```
@brief Gets dimensions from Mat.

@note Function textual ID is "org.opencv.streaming.size"

@param src Input tensor
@return Size (tensor dimensions).
```

<a id="sym-713072"></a>

## cv::gapi::streaming::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1977 · prototype

```
GAPI_EXPORTS_W GOpaque<Size> cv::gapi::streaming::size(const GOpaque<Rect> & r)
```

Комментарий исходника

```
@overload
Gets dimensions from rectangle.

@note Function textual ID is "org.opencv.streaming.sizeR"

@param r Input rectangle.
@return Size (rectangle dimensions).
```

<a id="sym-713073"></a>

## cv::gapi::streaming::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/core.hpp, строка 1986 · prototype

```
GAPI_EXPORTS GOpaque<Size> cv::gapi::streaming::size(const GFrame & src)
```

Комментарий исходника

```
@brief Gets dimensions from MediaFrame.

@note Function textual ID is "org.opencv.streaming.sizeMF"

@param src Input frame
@return Size (frame dimensions).
```

<a id="sym-713074"></a>

## cv::gapi::core::cpu::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/core.hpp, строка 19 · prototype

```
GAPI_EXPORTS_W cv::gapi::GKernelPackage cv::gapi::core::cpu::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713075"></a>

## cv::gapi::cpu::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 69 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::cpu::backend()
```

Комментарий исходника

```
@brief Get a reference to CPU (OpenCV) backend.

This is the default backend in G-API at the moment, providing
broader functional coverage but losing some graph model
advantages. Provided mostly for reference and prototyping
purposes.

@sa gapi_std_backends
```

<a id="sym-713076"></a>

## cv::gapi::cpu::ocv_kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 76 · prototype

```
GOCVFunctor cv::gapi::cpu::ocv_kernel(const Callable & c)
```

[Разбор связанной реализации](symbols-0714.md#sym-713130)

Комментарий исходника

```
! @cond IGNORED
```

<a id="sym-713077"></a>

## cv::gapi::cpu::ocv_kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 79 · prototype

```
GOCVFunctor cv::gapi::cpu::ocv_kernel(Callable & c)
```

[Разбор связанной реализации](symbols-0714.md#sym-713129)

<a id="sym-713078"></a>

## cv::GCPUContext::inArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 92 · function

```
const T & cv::GCPUContext::inArg(int input)
```

Границы Ctags · строки 92–92

```
92 Возвращает m_args.at(input).get<T>()
```

<a id="sym-713079"></a>

## cv::GCPUContext::inMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 95 · prototype

```
const cv::Mat & cv::GCPUContext::inMat(int input)
```

Комментарий исходника

```
Syntax sugar
```

<a id="sym-713080"></a>

## cv::GCPUContext::outMatR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 96 · prototype

```
cv::Mat & cv::GCPUContext::outMatR(int output)
```

Реализация для этой записи пока не установлена.

<a id="sym-713081"></a>

## cv::GCPUContext::inVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 98 · prototype

```
const cv::Scalar & cv::GCPUContext::inVal(int input)
```

Реализация для этой записи пока не установлена.

<a id="sym-713082"></a>

## cv::GCPUContext::outValR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 99 · prototype

```
cv::Scalar & cv::GCPUContext::outValR(int output)
```

Реализация для этой записи пока не установлена.

<a id="sym-713083"></a>

## cv::GCPUContext::outFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 100 · prototype

```
cv::MediaFrame & cv::GCPUContext::outFrame(int output)
```

Реализация для этой записи пока не установлена.

<a id="sym-713084"></a>

## cv::GCPUContext::outVecR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 101 · function

```
std::vector<T> & cv::GCPUContext::outVecR(int output)
```

Границы Ctags · строки 101–104

```
103 Возвращает outVecRef(output).wref<T>()
```

<a id="sym-713085"></a>

## cv::GCPUContext::outOpaqueR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 105 · function

```
T & cv::GCPUContext::outOpaqueR(int output)
```

Границы Ctags · строки 105–108

```
107 Возвращает outOpaqueRef(output).wref<T>()
```

<a id="sym-713086"></a>

## cv::GCPUContext::state

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 110 · function

```
GArg cv::GCPUContext::state()
```

AST · строки 110–113

```
112 Возвращает m_state
```

<a id="sym-713087"></a>

## cv::GCPUContext::outVecRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 116 · prototype

```
detail::VectorRef & cv::GCPUContext::outVecRef(int output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 103](symbols-0714.md#sym-713084)

<a id="sym-713088"></a>

## cv::GCPUContext::outOpaqueRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 117 · prototype

```
detail::OpaqueRef & cv::GCPUContext::outOpaqueRef(int output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 107](symbols-0714.md#sym-713085)

<a id="sym-713089"></a>

## cv::GCPUKernel::GCPUKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 139 · prototype

```
cv::GCPUKernel::GCPUKernel()
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается GCPUKernel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713090"></a>

## cv::GCPUKernel::GCPUKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 140 · prototype

```
cv::GCPUKernel::GCPUKernel(const RunF & runF,const SetupF & setupF=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-713091"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 155 · function

```
cv::Mat cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

Возвращает результат ctx.inMat с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает ctx.inMat(idx)
```

<a id="sym-713092"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 159 · function

```
cv::Mat cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

AST · строки 159–159

```
159 Возвращает get_in<cv::GMat>::get(ctx, idx)
```

<a id="sym-713093"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 163 · function

```
cv::MediaFrame cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

AST · строки 163–163

```
163 Возвращает ctx.inArg<cv::MediaFrame>(idx)
```

<a id="sym-713094"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 167 · function

```
cv::Scalar cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

Возвращает результат ctx.inVal с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает ctx.inVal(idx)
```

<a id="sym-713095"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 171 · function

```
const std::vector<U> & cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

Границы Ctags · строки 171–171

```
171 Возвращает ctx.inArg<VectorRef>(idx).rref<U>()
```

<a id="sym-713096"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 175 · function

```
const U & cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

Границы Ctags · строки 175–175

```
175 Возвращает ctx.inArg<OpaqueRef>(idx).rref<U>()
```

<a id="sym-713097"></a>

## cv::detail::get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 205 · function

```
T cv::detail::get_in::get(GCPUContext & ctx,int idx)
```

AST · строки 205–205

```
205 Возвращает ctx.inArg<T>(idx)
```

<a id="sym-713098"></a>

## cv::detail::tracked_cv_mat::tracked_cv_mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 209 · function

```
cv::detail::tracked_cv_mat::tracked_cv_mat(cv::Mat & m)
```

AST · строки 209–209

```
209 Инициализирует — : r{m}, original_data{m.data}
209 Пустое тело функции.
```

<a id="sym-713099"></a>

## cv::detail::tracked_cv_mat::operator cv::Mat&

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 213 · function

```
cv::detail::tracked_cv_mat::operator cv::Mat&()
```

Границы Ctags · строки 213–213

```
213 Возвращает r
```

<a id="sym-713100"></a>

## cv::detail::tracked_cv_mat::validate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 214 · function

```
void cv::detail::tracked_cv_mat::validate() const
```

AST · строки 214–222

```
215 Если (r.data != original_data)
217   Вызывает util::throw_error (std::logic_error ("OpenCV kernel output parameter was reallocated. \n" "Incorrect meta data was provided ?"))
```

<a id="sym-713101"></a>

## cv::detail::postprocess

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 226 · function

```
void cv::detail::postprocess(Outputs &...outs)
```

AST · строки 226–237

```
228 Объявляет — struct { void operator()(tracked_cv_mat* bm) { bm->validate(); } void operator()(...) { } } validate;
235 Объявляет — int dummy[] = { 0, (validate(&outs), 0)... };
236 Вызывает cv::util::suppress_unused_warning(dummy)
```

<a id="sym-713102"></a>

## cv::detail::postprocess::__anon273e0ca30108::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 230 · function

```
void cv::detail::postprocess::__anon273e0ca30108::operator ()(tracked_cv_mat * bm)
```

Передаёт управление bm->validate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–230

```
230 Вызывает bm->validate()
```

<a id="sym-713103"></a>

## cv::detail::postprocess::__anon273e0ca30108::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 231 · function

```
void cv::detail::postprocess::__anon273e0ca30108::operator ()(...)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-713104"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 242 · function

```
tracked_cv_mat cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

AST · строки 242–246

```
244 Объявляет — auto& r = ctx.outMatR(idx);
245 Возвращает {r}
```

<a id="sym-713105"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 250 · function

```
tracked_cv_mat cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

AST · строки 250–253

```
252 Возвращает get_out<cv::GMat>::get(ctx, idx)
```

<a id="sym-713106"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 257 · function

```
cv::Scalar & cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

Возвращает результат ctx.outValR с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–260

```
259 Возвращает ctx.outValR(idx)
```

<a id="sym-713107"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 264 · function

```
cv::MediaFrame & cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

Возвращает результат ctx.outFrame с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает ctx.outFrame(idx)
```

<a id="sym-713108"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 271 · function

```
std::vector<U> & cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

Границы Ctags · строки 271–274

```
273 Возвращает ctx.outVecR<U>(idx)
```

<a id="sym-713109"></a>

## cv::detail::get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 289 · function

```
U & cv::detail::get_out::get(GCPUContext & ctx,int idx)
```

Границы Ctags · строки 289–292

```
291 Возвращает ctx.outOpaqueR<U>(idx)
```

<a id="sym-713110"></a>

## cv::detail::OCVSetupHelper::setup_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 309 · function

```
decltype(Impl::setup (detail::get_in_meta<Ins> (metaArgs,args,IIs)...,std::declval<typename std::add_lvalue_reference<std::shared_ptr<typename Impl::State>>::type> (),compileArgs),void ()) cv::detail::OCVSetupHelper::setup_impl(const GMetaArgs & metaArgs,const GArgs & args,GArg & state,const GCompileArgs & compileArgs,detail::Seq<IIs...>)
```

Границы Ctags · строки 309–326

```
323 Объявляет — std::shared_ptr<typename Impl::State> stPtr;
324 Вызывает Impl::setup(detail::get_in_meta<Ins>(metaArgs, args, IIs)..., stPtr, compileArgs)
325 Записывает в state значение GArg(stPtr)
```

<a id="sym-713111"></a>

## cv::detail::OCVSetupHelper::setup_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 330 · function

```
decltype(Impl::setup (detail::get_in_meta<Ins> (metaArgs,args,IIs)...,std::declval<typename std::add_lvalue_reference<std::shared_ptr<typename Impl::State>>::type> ()),void ()) cv::detail::OCVSetupHelper::setup_impl(const GMetaArgs & metaArgs,const GArgs & args,GArg & state,const GCompileArgs &,detail::Seq<IIs...>)
```

Границы Ctags · строки 330–345

```
342 Объявляет — std::shared_ptr<typename Impl::State> stPtr;
343 Вызывает Impl::setup(detail::get_in_meta<Ins>(metaArgs, args, IIs)..., stPtr)
344 Записывает в state значение GArg(stPtr)
```

<a id="sym-713112"></a>

## cv::detail::OCVSetupHelper::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 347 · function

```
void cv::detail::OCVSetupHelper::setup(const GMetaArgs & metaArgs,const GArgs & args,GArg & state,const GCompileArgs & compileArgs)
```

AST с фрагментами · строки 347–352

```
350 Фрагмент с неоднозначным синтаксисом — setup_impl(metaArgs, args, state, compileArgs, typename detail::MkSeq<sizeof...(Ins)>::type())
351 Операция — ;
```

<a id="sym-713113"></a>

## cv::detail::OCVCallHelper::call_and_postprocess::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 367 · function

```
void cv::detail::OCVCallHelper::call_and_postprocess::call(Inputs &&...ins,Outputs &&...outs)
```

AST · строки 367–373

```
371 Вызывает Impl::run(std::forward<Inputs>(ins)..., outs...)
372 Вызывает postprocess(outs...)
```

<a id="sym-713114"></a>

## cv::detail::OCVCallHelper::call_and_postprocess::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 376 · function

```
void cv::detail::OCVCallHelper::call_and_postprocess::call(Impl & impl,Inputs &&...ins,Outputs &&...outs)
```

AST · строки 376–379

```
378 Вызывает impl(std::forward<Inputs>(ins)..., outs...)
```

<a id="sym-713115"></a>

## cv::detail::OCVCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 383 · function

```
void cv::detail::OCVCallHelper::call_impl(GCPUContext & ctx,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 383–391

```
389 Вызывает call_and_postprocess<decltype(get_in<Ins>::get(ctx, IIs))...> ::call(get_in<Ins>::get(ctx, IIs)..., get_out<Outs>::get(ctx, OIs)...)
```

<a id="sym-713116"></a>

## cv::detail::OCVCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 394 · function

```
void cv::detail::OCVCallHelper::call_impl(cv::GCPUContext & ctx,Impl & impl,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 394–399

```
397 Вызывает call_and_postprocess<decltype(get_in<Ins>::get(ctx, IIs))...> ::call(impl, get_in<Ins>::get(ctx, IIs)..., get_out<Outs>::get(ctx, OIs)...)
```

<a id="sym-713117"></a>

## cv::detail::OCVCallHelper::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 401 · function

```
void cv::detail::OCVCallHelper::call(GCPUContext & ctx)
```

AST с фрагментами · строки 401–406

```
403 Фрагмент с неоднозначным синтаксисом — call_impl(ctx, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
405 Операция — ;
```

<a id="sym-713118"></a>

## cv::detail::OCVCallHelper::callFunctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 411 · function

```
void cv::detail::OCVCallHelper::callFunctor(cv::GCPUContext & ctx,Impl & impl)
```

AST с фрагментами · строки 411–416

```
413 Фрагмент с неоднозначным синтаксисом — call_impl(ctx, impl, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
415 Операция — ;
```

<a id="sym-713119"></a>

## cv::detail::OCVStCallHelper::call_and_postprocess::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 431 · function

```
void cv::detail::OCVStCallHelper::call_and_postprocess::call(typename Impl::State & st,Inputs &&...ins,Outputs &&...outs)
```

AST · строки 431–435

```
433 Вызывает Impl::run(std::forward<Inputs>(ins)..., outs..., st)
434 Вызывает postprocess(outs...)
```

<a id="sym-713120"></a>

## cv::detail::OCVStCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 439 · function

```
void cv::detail::OCVStCallHelper::call_impl(GCPUContext & ctx,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 439–444

```
441 Объявляет — auto& st = *ctx.state().get<std::shared_ptr<typename Impl::State>>();
442 Вызывает call_and_postprocess<decltype(get_in<Ins>::get(ctx, IIs))...> ::call(st, get_in<Ins>::get(ctx, IIs)..., get_out<Outs>::get(ctx, OIs)...)
```

<a id="sym-713121"></a>

## cv::detail::OCVStCallHelper::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 446 · function

```
void cv::detail::OCVStCallHelper::call(GCPUContext & ctx)
```

AST с фрагментами · строки 446–451

```
448 Фрагмент с неоднозначным синтаксисом — call_impl(ctx, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
450 Операция — ;
```

<a id="sym-713122"></a>

## cv::GCPUKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 464 · function

```
cv::gapi::GBackend cv::GCPUKernelImpl::backend()
```

Возвращает результат cv::gapi::cpu::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает cv::gapi::cpu::backend()
```

<a id="sym-713123"></a>

## cv::GCPUKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 465 · function

```
cv::GCPUKernel cv::GCPUKernelImpl::kernel()
```

Возвращает результат GCPUKernel с аргументами &CallHelper::call. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает GCPUKernel(&CallHelper::call)
```

<a id="sym-713124"></a>

## cv::GCPUStKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 478 · function

```
cv::gapi::GBackend cv::GCPUStKernelImpl::backend()
```

Возвращает результат cv::gapi::cpu::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает cv::gapi::cpu::backend()
```

<a id="sym-713125"></a>

## cv::GCPUStKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 479 · function

```
cv::GCPUKernel cv::GCPUStKernelImpl::kernel()
```

Возвращает результат GCPUKernel с аргументами &StCallHelper::call, &StSetupHelper::setup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–480

```
479 Возвращает GCPUKernel(&StCallHelper::call, &StSetupHelper::setup)
```

<a id="sym-713126"></a>

## cv::gapi::cpu::GOCVFunctor::GOCVFunctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 497 · function

```
cv::gapi::cpu::GOCVFunctor::GOCVFunctor(const char * id,const Meta & meta,const Impl & impl)
```

AST · строки 497–500

```
498 Инициализирует — : gapi::GFunctor(id), impl_{GCPUKernel(impl), meta}
499 Пустое тело функции.
```

<a id="sym-713127"></a>

## cv::gapi::cpu::GOCVFunctor::impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 502 · function

```
GKernelImpl cv::gapi::cpu::GOCVFunctor::impl() const
```

AST · строки 502–502

```
502 Возвращает impl_
```

<a id="sym-713128"></a>

## cv::gapi::cpu::GOCVFunctor::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 503 · function

```
gapi::GBackend cv::gapi::cpu::GOCVFunctor::backend() const
```

Возвращает результат gapi::cpu::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает gapi::cpu::backend()
```

<a id="sym-713129"></a>

## cv::gapi::cpu::ocv_kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 511 · function

```
gapi::cpu::GOCVFunctor cv::gapi::cpu::ocv_kernel(Callable & c)
```

Границы Ctags · строки 511–518

```
513 Операция — using P = cv::detail::OCVCallHelper<Callable, typename K::InArgs, typename K::OutArgs>;
514 Возвращает GOCVFunctor{ K::id() , &K::getOutMeta , std::bind(&P::callFunctor, std::placeholders::_1, std::ref(c)) }
```

<a id="sym-713130"></a>

## cv::gapi::cpu::ocv_kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/gcpukernel.hpp, строка 521 · function

```
gapi::cpu::GOCVFunctor cv::gapi::cpu::ocv_kernel(const Callable & c)
```

Границы Ctags · строки 521–528

```
523 Операция — using P = cv::detail::OCVCallHelper<Callable, typename K::InArgs, typename K::OutArgs>;
524 Возвращает GOCVFunctor{ K::id() , &K::getOutMeta , std::bind(&P::callFunctor, std::placeholders::_1, c) }
```

<a id="sym-713131"></a>

## cv::gapi::imgproc::cpu::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/imgproc.hpp, строка 19 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::imgproc::cpu::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713132"></a>

## cv::gapi::calib3d::cpu::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/stereo.hpp, строка 17 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::calib3d::cpu::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713133"></a>

## cv::gapi::calib3d::cpu::StereoInitParam::StereoInitParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/stereo.hpp, строка 21 · function

```
cv::gapi::calib3d::cpu::StereoInitParam::StereoInitParam(int nD,int bS,double bL,double f)
```

AST · строки 21–22

```
21 Инициализирует — : numDisparities(nD), blockSize(bS), baseline(bL), focus(f)
22 Пустое тело функции.
```

<a id="sym-713134"></a>

## cv::gapi::calib3d::cpu::StereoInitParam::StereoInitParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/stereo.hpp, строка 24 · prototype

```
cv::gapi::calib3d::cpu::StereoInitParam::StereoInitParam()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713135"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/stereo.hpp, строка 39 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 39–41

```
40 Возвращает "org.opencv.stereoInit"
```

<a id="sym-713136"></a>

## cv::gapi::video::cpu::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/cpu/video.hpp, строка 17 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::video::cpu::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713137"></a>

## cv::gapi::core::fluid::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/core.hpp, строка 16 · prototype

```
GAPI_EXPORTS_W cv::gapi::GKernelPackage cv::gapi::core::fluid::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713138"></a>

## cv::gapi::fluid::Border::Border

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 28 · function

```
cv::gapi::fluid::Border::Border(int _type,cv::Scalar _val)
```

AST · строки 28–28

```
28 Инициализирует — : type(_type), value(_val)
28 Пустое тело функции.
```

<a id="sym-713139"></a>

## cv::gapi::fluid::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 36 · prototype

```
bool cv::gapi::fluid::operator ==(const Border & b1,const Border & b2)
```

Реализация для этой записи пока не установлена.

<a id="sym-713140"></a>

## cv::gapi::fluid::View::Cache::linePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 49 · function

```
const uint8_t * cv::gapi::fluid::View::Cache::linePtr(int index) const
```

AST · строки 49–56

```
53 Вызывает GAPI_DbgAssert(index >= -m_border_size && index < -m_border_size + static_cast<int>(m_linePtrs.size()))
55 Возвращает m_linePtrs[index + m_border_size]
```

<a id="sym-713141"></a>

## cv::gapi::fluid::View::InLineB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 59 · function

```
const uint8_t * cv::gapi::fluid::View::InLineB(int index) const
```

Возвращает результат m_cache->linePtr с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает m_cache->linePtr(index)
```

<a id="sym-713142"></a>

## cv::gapi::fluid::View::InLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 64 · function

```
const T * cv::gapi::fluid::View::InLine(int i) const
```

AST · строки 64–68

```
66 Объявляет — const uint8_t* ptr = this->InLineB(i);
67 Возвращает reinterpret_cast<const T*>(ptr)
```

<a id="sym-713143"></a>

## cv::gapi::fluid::View::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 70 · function

```
cv::gapi::fluid::View::operator bool() const
```

Результат определяет оператор != для левого операнда m_priv и правого операнда nullptr.

Границы Ctags · строки 70–70

```
70 Возвращает m_priv != nullptr
```

<a id="sym-713144"></a>

## cv::gapi::fluid::View::ready

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 71 · prototype

```
bool cv::gapi::fluid::View::ready() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713145"></a>

## cv::gapi::fluid::View::length

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 72 · function

```
int cv::gapi::fluid::View::length() const
```

AST · строки 72–72

```
72 Возвращает m_cache->m_desc.size.width
```

<a id="sym-713146"></a>

## cv::gapi::fluid::View::y

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 73 · prototype

```
int cv::gapi::fluid::View::y() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713147"></a>

## cv::gapi::fluid::View::meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 75 · function

```
const GMatDesc & cv::gapi::fluid::View::meta() const
```

Границы Ctags · строки 75–75

```
75 Возвращает m_cache->m_desc
```

<a id="sym-713148"></a>

## cv::gapi::fluid::View::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 78 · prototype

```
Priv & cv::gapi::fluid::View::priv()
```

Реализация для этой записи пока не установлена.

<a id="sym-713149"></a>

## cv::gapi::fluid::View::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 79 · prototype

```
const Priv & cv::gapi::fluid::View::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713150"></a>

## cv::gapi::fluid::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 81 · prototype

```
cv::gapi::fluid::View::View()
```

Вхождение вызова · строки 81–81

```
81 В теле другой функции вызывается View(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713151"></a>

## cv::gapi::fluid::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 82 · prototype

```
cv::gapi::fluid::View::View(std::unique_ptr<Priv> && p)
```

Вхождение вызова · строки 82–82

```
82 В теле другой функции вызывается View(std::unique_ptr<Priv>&& p). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713152"></a>

## cv::gapi::fluid::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 83 · prototype

```
cv::gapi::fluid::View::View(View && v)
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается View(View&& v). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713153"></a>

## cv::gapi::fluid::View::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 84 · prototype

```
View & cv::gapi::fluid::View::operator =(View && v)
```

Реализация для этой записи пока не установлена.

<a id="sym-713154"></a>

## cv::gapi::fluid::View::~View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 85 · prototype

```
cv::gapi::fluid::View::~View()
```

Реализация для этой записи пока не установлена.

<a id="sym-713155"></a>

## cv::gapi::fluid::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 103 · prototype

```
cv::gapi::fluid::Buffer::Buffer()
```

Комментарий исходника

```
Default constructor (executable creation stage,
all following initialization performed in Priv::init())
```

<a id="sym-713156"></a>

## cv::gapi::fluid::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 105 · prototype

```
cv::gapi::fluid::Buffer::Buffer(const cv::GMatDesc & desc)
```

Комментарий исходника

```
Scratch constructor (user kernels)
```

<a id="sym-713157"></a>

## cv::gapi::fluid::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 108 · prototype

```
cv::gapi::fluid::Buffer::Buffer(const cv::GMatDesc & desc,int max_line_consumption,int border_size,int skew,int wlpi,BorderOpt border)
```

Комментарий исходника

```
Constructor for intermediate buffers (for tests)
```

<a id="sym-713158"></a>

## cv::gapi::fluid::Buffer::Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 114 · prototype

```
cv::gapi::fluid::Buffer::Buffer(const cv::Mat & data,bool is_input)
```

Комментарий исходника

```
Constructor for in/out buffers (for tests)
```

<a id="sym-713159"></a>

## cv::gapi::fluid::Buffer::~Buffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 115 · prototype

```
cv::gapi::fluid::Buffer::~Buffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-713160"></a>

## cv::gapi::fluid::Buffer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 116 · prototype

```
Buffer & cv::gapi::fluid::Buffer::operator =(Buffer &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-713161"></a>

## cv::gapi::fluid::Buffer::OutLineB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 118 · function

```
uint8_t * cv::gapi::fluid::Buffer::OutLineB(int index=0)
```

Возвращает результат индексирования m_cache->m_linePtrs значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_cache->m_linePtrs.

AST · строки 118–121

```
120 Возвращает m_cache->m_linePtrs[index]
```

<a id="sym-713162"></a>

## cv::gapi::fluid::Buffer::OutLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 123 · function

```
T * cv::gapi::fluid::Buffer::OutLine(int index=0)
```

AST · строки 123–127

```
125 Объявляет — uint8_t* ptr = this->OutLineB(index);
126 Возвращает reinterpret_cast<T*>(ptr)
```

<a id="sym-713163"></a>

## cv::gapi::fluid::Buffer::y

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 129 · prototype

```
int cv::gapi::fluid::Buffer::y() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713164"></a>

## cv::gapi::fluid::Buffer::linesReady

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 131 · prototype

```
int cv::gapi::fluid::Buffer::linesReady() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713165"></a>

## cv::gapi::fluid::Buffer::debug

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 132 · prototype

```
void cv::gapi::fluid::Buffer::debug(std::ostream & os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-713166"></a>

## cv::gapi::fluid::Buffer::length

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 133 · function

```
int cv::gapi::fluid::Buffer::length() const
```

AST · строки 133–133

```
133 Возвращает m_cache->m_desc.size.width
```

<a id="sym-713167"></a>

## cv::gapi::fluid::Buffer::lpi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 134 · prototype

```
int cv::gapi::fluid::Buffer::lpi() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713168"></a>

## cv::gapi::fluid::Buffer::meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 136 · function

```
const GMatDesc & cv::gapi::fluid::Buffer::meta() const
```

Границы Ctags · строки 136–136

```
136 Возвращает m_cache->m_desc
```

<a id="sym-713169"></a>

## cv::gapi::fluid::Buffer::mkView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 138 · prototype

```
View cv::gapi::fluid::Buffer::mkView(int borderSize,bool ownStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-713170"></a>

## cv::gapi::fluid::Buffer::addView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 139 · prototype

```
void cv::gapi::fluid::Buffer::addView(const View * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-713171"></a>

## cv::gapi::fluid::Buffer::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 142 · prototype

```
Priv & cv::gapi::fluid::Buffer::priv()
```

Реализация для этой записи пока не установлена.

<a id="sym-713172"></a>

## cv::gapi::fluid::Buffer::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidbuffer.hpp, строка 143 · prototype

```
const Priv & cv::gapi::fluid::Buffer::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713173"></a>

## cv::gapi::fluid::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 42 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::fluid::backend()
```

Комментарий исходника

```
@brief Get a reference to Fluid backend.

@sa gapi_std_backends
```

<a id="sym-713174"></a>

## cv::GFluidKernel::GFluidKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 77 · function

```
cv::GFluidKernel::GFluidKernel()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-713175"></a>

## cv::GFluidKernel::GFluidKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 78 · function

```
cv::GFluidKernel::GFluidKernel(Kind k,int l,bool scratch,const F & f,const IS & is,const RS & rs,const B & b,const GW & win)
```

AST · строки 78–86

```
79 Инициализирует — : m_kind(k) , m_lpi(l) , m_scratch(scratch) , m_f(f) , m_is(is) , m_rs(rs) , m_b(b) , m_gw(win)
86 Пустое тело функции.
```

<a id="sym-713176"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 155 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 155–155

```
155 Возвращает "gapi.fluid.outputRois"
```

<a id="sym-713177"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 160 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 160–160

```
160 Возвращает "gapi.fluid.parallelFor"
```

<a id="sym-713178"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 165 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 165–165

```
165 Возвращает "gapi.fluid.parallelOutputRois"
```

<a id="sym-713179"></a>

## cv::detail::fluid_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 175 · function

```
const cv::gapi::fluid::View & cv::detail::fluid_get_in::get(const cv::GArgs & in_args,int idx)
```

Границы Ctags · строки 175–178

```
177 Возвращает *in_args[idx].unsafe_get<cv::gapi::fluid::View*>()
```

<a id="sym-713180"></a>

## cv::detail::fluid_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 184 · function

```
const cv::Scalar cv::detail::fluid_get_in::get(const cv::GArgs & in_args,int idx)
```

AST · строки 184–187

```
186 Возвращает in_args[idx].unsafe_get<cv::Scalar>()
```

<a id="sym-713181"></a>

## cv::detail::fluid_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 192 · function

```
const std::vector<U> & cv::detail::fluid_get_in::get(const cv::GArgs & in_args,int idx)
```

Границы Ctags · строки 192–195

```
194 Возвращает in_args.at(idx).unsafe_get<cv::detail::VectorRef>().rref<U>()
```

<a id="sym-713182"></a>

## cv::detail::fluid_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 200 · function

```
const U & cv::detail::fluid_get_in::get(const cv::GArgs & in_args,int idx)
```

Границы Ctags · строки 200–203

```
202 Возвращает in_args.at(idx).unsafe_get<cv::detail::OpaqueRef>().rref<U>()
```

<a id="sym-713183"></a>

## cv::detail::fluid_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 208 · function

```
const T & cv::detail::fluid_get_in::get(const cv::GArgs & in_args,int idx)
```

Границы Ctags · строки 208–211

```
210 Возвращает in_args[idx].unsafe_get<T>()
```

<a id="sym-713184"></a>

## cv::detail::scratch_helper::help_init_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 222 · function

```
void cv::detail::scratch_helper::help_init_impl(const cv::GMetaArgs & metas,const cv::GArgs & in_args,gapi::fluid::Buffer & scratch_buf,detail::Seq<IIs...>)
```

AST · строки 222–228

```
227 Вызывает Impl::initScratch(get_in_meta<Ins>(metas, in_args, IIs)..., scratch_buf)
```

<a id="sym-713185"></a>

## cv::detail::scratch_helper::help_init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 230 · function

```
void cv::detail::scratch_helper::help_init(const cv::GMetaArgs & metas,const cv::GArgs & in_args,gapi::fluid::Buffer & b)
```

AST с фрагментами · строки 230–235

```
234 Фрагмент с неоднозначным синтаксисом — help_init_impl(metas, in_args, b, typename detail::MkSeq<sizeof...(Ins)>::type())
234 Операция — ;
```

<a id="sym-713186"></a>

## cv::detail::scratch_helper::help_reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 238 · function

```
void cv::detail::scratch_helper::help_reset(gapi::fluid::Buffer & b)
```

Передаёт управление Impl::resetScratch с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Impl::resetScratch(b)
```

<a id="sym-713187"></a>

## cv::detail::scratch_helper::help_init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 247 · function

```
void cv::detail::scratch_helper::help_init(const cv::GMetaArgs &,const cv::GArgs &,gapi::fluid::Buffer &)
```

Передаёт управление GAPI_Assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 247–252

```
251 Вызывает GAPI_Assert(false)
```

<a id="sym-713188"></a>

## cv::detail::scratch_helper::help_reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 253 · function

```
void cv::detail::scratch_helper::help_reset(gapi::fluid::Buffer &)
```

Передаёт управление GAPI_Assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает GAPI_Assert(false)
```

<a id="sym-713189"></a>

## cv::detail::get_border_helper::get_border_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 271 · function

```
gapi::fluid::BorderOpt cv::detail::get_border_helper::get_border_impl(const GMetaArgs & metas,const cv::GArgs & in_args,cv::detail::Seq<IIs...>)
```

AST · строки 271–276

```
275 Возвращает util::make_optional(Impl::getBorder(cv::detail::get_in_meta<Ins>(metas, in_args, IIs)...))
```

<a id="sym-713190"></a>

## cv::detail::get_border_helper::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 278 · function

```
gapi::fluid::BorderOpt cv::detail::get_border_helper::help(const GMetaArgs & metas,const cv::GArgs & in_args)
```

AST с фрагментами · строки 278–282

```
281 Возвращает get_border_impl(metas, in_args, typename detail::MkSeq<sizeof...(Ins)>::type())
```

<a id="sym-713191"></a>

## cv::detail::get_border_helper::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 288 · function

```
gapi::fluid::BorderOpt cv::detail::get_border_helper::help(const cv::GMetaArgs &,const cv::GArgs &)
```

AST · строки 288–292

```
291 Возвращает {}
```

<a id="sym-713192"></a>

## cv::detail::get_window_helper::get_window_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 302 · function

```
int cv::detail::get_window_helper::get_window_impl(const GMetaArgs & metas,const cv::GArgs & in_args,cv::detail::Seq<IIs...>)
```

AST · строки 302–307

```
306 Возвращает Impl::getWindow(cv::detail::get_in_meta<Ins>(metas, in_args, IIs)...)
```

<a id="sym-713193"></a>

## cv::detail::get_window_helper::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 309 · function

```
int cv::detail::get_window_helper::help(const GMetaArgs & metas,const cv::GArgs & in_args)
```

AST с фрагментами · строки 309–312

```
311 Возвращает get_window_impl(metas, in_args, typename detail::MkSeq<sizeof...(Ins)>::type())
```

<a id="sym-713194"></a>

## cv::detail::get_window_helper::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 318 · function

```
int cv::detail::get_window_helper::help(const cv::GMetaArgs &,const cv::GArgs &)
```

AST · строки 318–322

```
321 Возвращает Impl::Window
```

<a id="sym-713195"></a>

## cv::detail::has_Window::Check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 330 · prototype

```
std::is_same<decltype(U::Window) ,T>::type cv::detail::has_Window::Check(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-713196"></a>

## cv::detail::has_Window::Check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 333 · prototype

```
std::false_type cv::detail::has_Window::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-713197"></a>

## cv::detail::FluidCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 367 · function

```
void cv::detail::FluidCallHelper::call_impl(const cv::GArgs & in_args,const std::vector<gapi::fluid::Buffer * > & out_bufs,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 367–373

```
372 Вызывает Impl::run(fluid_get_in<Ins>::get(in_args, IIs)..., *out_bufs[OIs]...)
```

<a id="sym-713198"></a>

## cv::detail::FluidCallHelper::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 375 · function

```
void cv::detail::FluidCallHelper::call(const cv::GArgs & in_args,const std::vector<gapi::fluid::Buffer * > & out_bufs)
```

AST с фрагментами · строки 375–382

```
378 Объявляет — constexpr int numOuts = (sizeof...(Outs)) + (UseScratch ? 1 : 0);
379 Фрагмент с неоднозначным синтаксисом — call_impl(in_args, out_bufs, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<numOuts>::type())
381 Операция — ;
```

<a id="sym-713199"></a>

## cv::detail::FluidCallHelper::init_scratch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 385 · function

```
void cv::detail::FluidCallHelper::init_scratch(const GMetaArgs & metas,const cv::GArgs & in_args,gapi::fluid::Buffer & b)
```

AST · строки 385–390

```
389 Вызывает scratch_helper<UseScratch, Impl, Ins...>::help_init(metas, in_args, b)
```

<a id="sym-713200"></a>

## cv::detail::FluidCallHelper::reset_scratch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 393 · function

```
void cv::detail::FluidCallHelper::reset_scratch(gapi::fluid::Buffer & scratch_buf)
```

AST · строки 393–396

```
395 Вызывает scratch_helper<UseScratch, Impl, Ins...>::help_reset(scratch_buf)
```

<a id="sym-713201"></a>

## cv::detail::FluidCallHelper::getBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 398 · function

```
gapi::fluid::BorderOpt cv::detail::FluidCallHelper::getBorder(const GMetaArgs & metas,const cv::GArgs & in_args)
```

AST · строки 398–405

```
400 Объявляет — constexpr bool hasWindow = has_Window<Impl, const int>::value;
404 Возвращает get_border_helper<callCustomGetBorder<hasWindow, Impl>::value, Impl, Ins...>::help(metas, in_args)
```

<a id="sym-713202"></a>

## cv::detail::FluidCallHelper::getWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 407 · function

```
int cv::detail::FluidCallHelper::getWindow(const GMetaArgs & metas,const cv::GArgs & in_args)
```

AST · строки 407–411

```
409 Объявляет — constexpr bool callCustomGetWindow = !(has_Window<Impl, const int>::value);
410 Возвращает get_window_helper<callCustomGetWindow, Impl, Ins...>::help(metas, in_args)
```

<a id="sym-713203"></a>

## cv::GFluidKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 426 · function

```
GFluidKernel cv::GFluidKernelImpl::kernel()
```

Возвращает результат GFluidKernel с аргументами Impl::Kind, Impl::LPI, UseScratch, &P::call, &P::init_scratch, &P::reset_scratch, &P::getBorder, &P::getWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–433

```
430 Возвращает GFluidKernel(Impl::Kind, Impl::LPI, UseScratch, &P::call, &P::init_scratch, &P::reset_scratch, &P::getBorder, &P::getWindow)
```

<a id="sym-713204"></a>

## cv::GFluidKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/gfluidkernel.hpp, строка 435 · function

```
cv::gapi::GBackend cv::GFluidKernelImpl::backend()
```

Возвращает результат cv::gapi::fluid::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает cv::gapi::fluid::backend()
```

<a id="sym-713205"></a>

## cv::gapi::imgproc::fluid::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/fluid/imgproc.hpp, строка 16 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::imgproc::fluid::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713206"></a>

## cv::GArg::GArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 49 · function

```
cv::GArg::GArg()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-713207"></a>

## cv::GArg::GArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 52 · function

```
cv::GArg::GArg(const T & t)
```

AST · строки 52–57

```
53 Инициализирует — : kind(detail::GTypeTraits<T>::kind) , opaque_kind(detail::GOpaqueTraits<T>::kind) , value(detail::wrap_gapi_helper<T>::wrap(t))
56 Пустое тело функции.
```

<a id="sym-713208"></a>

## cv::GArg::GArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 60 · function

```
cv::GArg::GArg(T && t)
```

AST · строки 60–65

```
61 Инициализирует — : kind(detail::GTypeTraits<typename std::decay<T>::type>::kind) , opaque_kind(detail::GOpaqueTraits<typename std::decay<T>::type>::kind) , value(detail::wrap_gapi_helper<T>::wrap(t))
64 Пустое тело функции.
```

<a id="sym-713209"></a>

## cv::GArg::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 67 · function

```
T & cv::GArg::get()
```

Границы Ctags · строки 67–70

```
69 Возвращает util::any_cast<typename std::remove_reference<T>::type>(value)
```

<a id="sym-713210"></a>

## cv::GArg::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 72 · function

```
const T & cv::GArg::get() const
```

Границы Ctags · строки 72–75

```
74 Возвращает util::any_cast<typename std::remove_reference<T>::type>(value)
```

<a id="sym-713211"></a>

## cv::GArg::unsafe_get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 77 · function

```
T & cv::GArg::unsafe_get()
```

Границы Ctags · строки 77–80

```
79 Возвращает util::unsafe_any_cast<typename std::remove_reference<T>::type>(value)
```

<a id="sym-713212"></a>

## cv::GArg::unsafe_get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 82 · function

```
const T & cv::GArg::unsafe_get() const
```

Границы Ctags · строки 82–85

```
84 Возвращает util::unsafe_any_cast<typename std::remove_reference<T>::type>(value)
```

<a id="sym-713213"></a>

## cv::GRunArg::GRunArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 129 · prototype

```
cv::GRunArg::GRunArg()
```

Комментарий исходника

```
Mimic the old GRunArg semantics here, old of the times when
GRunArg was an alias to variant<>
```

<a id="sym-713214"></a>

## cv::GRunArg::GRunArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 130 · prototype

```
cv::GRunArg::GRunArg(const cv::GRunArg & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-713215"></a>

## cv::GRunArg::GRunArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 131 · prototype

```
cv::GRunArg::GRunArg(cv::GRunArg && arg)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается GRunArg(cv::GRunArg &&arg). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713216"></a>

## cv::GRunArg::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 133 · prototype

```
GRunArg & cv::GRunArg::operator =(const GRunArg & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-713217"></a>

## cv::GRunArg::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 134 · prototype

```
GRunArg & cv::GRunArg::operator =(GRunArg && arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-713218"></a>

## cv::GRunArg::GRunArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 137 · function

```
cv::GRunArg::GRunArg(const T & t,const Meta & m=Meta{},typename std::enable_if<detail::in_variant<T,GRunArgBase>::value,int>::type=0)
```

AST · строки 137–143

```
140 Инициализирует — : GRunArgBase(t) , meta(m)
142 Пустое тело функции.
```

<a id="sym-713219"></a>

## cv::GRunArg::GRunArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 145 · function

```
cv::GRunArg::GRunArg(T && t,const Meta & m=Meta{},typename std::enable_if<detail::in_variant<T,GRunArgBase>::value,int>::type=0)
```

AST · строки 145–151

```
148 Инициализирует — : GRunArgBase(std::move(t)) , meta(m)
150 Пустое тело функции.
```

<a id="sym-713220"></a>

## cv::GRunArg::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 152 · function

```
std::enable_if<detail::in_variant<T,GRunArgBase>::value,cv::GRunArg>::type & cv::GRunArg::operator =(const T & t)
```

AST · строки 152–157

```
155 Вызывает GRunArgBase::operator=(t)
156 Возвращает *this
```

<a id="sym-713221"></a>

## cv::GRunArg::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 158 · function

```
std::enable_if<detail::in_variant<T,GRunArgBase>::value,cv::GRunArg>::type & cv::GRunArg::operator =(T && t)
```

AST · строки 158–163

```
161 Вызывает GRunArgBase::operator=(std::move(t))
162 Возвращает *this
```

<a id="sym-713222"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 177 · function

```
GRunArgs & cv::operator +=(GRunArgs & lhs,const GRunArgs & rhs)
```

Границы Ctags · строки 177–182

```
179 Вызывает lhs.reserve(lhs.size() + rhs.size())
180 Вызывает lhs.insert(lhs.end(), rhs.begin(), rhs.end())
181 Возвращает lhs
```

<a id="sym-713223"></a>

## cv::gapi::wip::Data::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 199 · function

```
Data & cv::gapi::wip::Data::operator =(const T & t)
```

Границы Ctags · строки 199–199

```
199 Вызывает GRunArg::operator=(t)
199 Возвращает *this
```

<a id="sym-713224"></a>

## cv::gapi::wip::Data::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 201 · function

```
Data & cv::gapi::wip::Data::operator =(T && t)
```

Границы Ctags · строки 201–201

```
201 Вызывает GRunArg::operator=(std::move(t))
201 Возвращает *this
```

<a id="sym-713225"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 229 · function

```
GRunArgsP & cv::operator +=(GRunArgsP & lhs,const GRunArgsP & rhs)
```

Границы Ctags · строки 229–234

```
231 Вызывает lhs.reserve(lhs.size() + rhs.size())
232 Вызывает lhs.insert(lhs.end(), rhs.begin(), rhs.end())
233 Возвращает lhs
```

<a id="sym-713226"></a>

## cv::gapi::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 256 · prototype

```
GAPI_EXPORTS cv::GRunArgsP cv::gapi::bind(cv::GRunArgs & out_args)
```

Комментарий исходника

```
@brief Wraps deserialized output GRunArgs to GRunArgsP which can be used by GCompiled.

Since it's impossible to get modifiable output arguments from deserialization
it needs to be wrapped by this function.

Example of usage:
@snippet samples/cpp/tutorial_code/gapi/doc_snippets/api_ref_snippets.cpp bind after deserialization

@param out_args deserialized GRunArgs.
@return the same GRunArgs wrapped in GRunArgsP.
@see deserialize
```

<a id="sym-713227"></a>

## cv::gapi::bind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 269 · prototype

```
GAPI_EXPORTS cv::GRunArg cv::gapi::bind(cv::GRunArgP & out)
```

Комментарий исходника

```
@brief Wraps output GRunArgsP available during graph execution to GRunArgs which can be serialized.

GRunArgsP is pointer-to-value, so to be serialized they need to be binded to real values
which this function does.

Example of usage:
@snippet samples/cpp/tutorial_code/gapi/doc_snippets/api_ref_snippets.cpp bind before serialization

@param out output GRunArgsP available during graph execution.
@return the same GRunArgsP wrapped in serializable GRunArgs.
@see serialize
```

<a id="sym-713228"></a>

## cv::gin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 273 · function

```
GRunArgs cv::gin(const Ts &...args)
```

AST · строки 273–276

```
275 Возвращает GRunArgs{ GRunArg(detail::wrap_host_helper<Ts>::wrap_in(args))... }
```

<a id="sym-713229"></a>

## cv::gout

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 278 · function

```
GRunArgsP cv::gout(Ts &...args)
```

AST · строки 278–281

```
280 Возвращает GRunArgsP{ GRunArgP(detail::wrap_host_helper<Ts>::wrap_out(args))... }
```

<a id="sym-713230"></a>

## cv::detail::ExtractArgsCallback::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 290 · function

```
cv::GRunArgs cv::detail::ExtractArgsCallback::operator ()(const cv::GTypesInfo & info) const
```

Возвращает результат c с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает c(info)
```

<a id="sym-713231"></a>

## cv::detail::ExtractMetaCallback::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 297 · function

```
cv::GMetaArgs cv::detail::ExtractMetaCallback::operator ()(const cv::GTypesInfo & info) const
```

Возвращает результат c с аргументами info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает c(info)
```

<a id="sym-713232"></a>

## cv::detail::constructGraphOutputs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garg.hpp, строка 302 · prototype

```
void cv::detail::constructGraphOutputs(const cv::GTypesInfo & out_info,cv::GRunArgs & args,cv::GRunArgsP & outs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713233"></a>

## cv::GArrayDesc::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 42 · function

```
bool cv::GArrayDesc::operator ==(const GArrayDesc &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-713234"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 44 · function

```
GArrayDesc cv::descr_of(const std::vector<U> &)
```

AST · строки 44–44

```
44 Возвращает {}
```

<a id="sym-713235"></a>

## cv::empty_array_desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 45 · function

```
GAPI_EXPORTS_W GArrayDesc cv::empty_array_desc()
```

AST · строки 45–45

```
45 Возвращает {}
```

<a id="sym-713236"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 48 · prototype

```
std::ostream & cv::operator <<(std::ostream & os,const cv::GArrayDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-713237"></a>

## cv::detail::TypeHintBase::~TypeHintBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 61 · prototype

```
cv::detail::TypeHintBase::~TypeHintBase()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713238"></a>

## cv::detail::GArrayU::GArrayU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 73 · prototype

```
cv::detail::GArrayU::GArrayU(const GNode & n,std::size_t out)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается GArrayU(const GNode &n, std::size_t out). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713239"></a>

## cv::detail::GArrayU::holds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 76 · prototype

```
bool cv::detail::GArrayU::holds() const
```

[Разбор связанной реализации](symbols-0714.md#sym-713248)

<a id="sym-713240"></a>

## cv::detail::GArrayU::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 78 · prototype

```
GOrigin & cv::detail::GArrayU::priv()
```

Реализация для этой записи пока не установлена.

<a id="sym-713241"></a>

## cv::detail::GArrayU::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 79 · prototype

```
const GOrigin & cv::detail::GArrayU::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713242"></a>

## cv::detail::GArrayU::GArrayU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 82 · prototype

```
cv::detail::GArrayU::GArrayU()
```

Вхождение вызова · строки 82–82

```
82 В теле другой функции вызывается GArrayU(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713243"></a>

## cv::detail::GArrayU::GArrayU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 83 · prototype

```
cv::detail::GArrayU::GArrayU(const detail::VectorRef & vref)
```

Реализация для этой записи пока не установлена.

<a id="sym-713244"></a>

## cv::detail::GArrayU::setConstructFcn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 86 · prototype

```
void cv::detail::GArrayU::setConstructFcn(ConstructVec && cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-713245"></a>

## cv::detail::GArrayU::specifyType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 89 · prototype

```
void cv::detail::GArrayU::specifyType()
```

[Разбор связанной реализации](symbols-0714.md#sym-713249)

<a id="sym-713246"></a>

## cv::detail::GArrayU::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 92 · prototype

```
void cv::detail::GArrayU::storeKind()
```

[Разбор связанной реализации](symbols-0714.md#sym-713250)

<a id="sym-713247"></a>

## cv::detail::GArrayU::setKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 94 · prototype

```
void cv::detail::GArrayU::setKind(cv::detail::OpaqueKind)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-0714.md#sym-713250)

<a id="sym-713248"></a>

## cv::detail::GArrayU::holds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 101 · function

```
bool cv::detail::GArrayU::holds() const
```

AST · строки 101–105

```
102 Вызывает GAPI_Assert(m_hint != nullptr)
103 Операция — using U = typename std::decay<T>::type;
104 Возвращает dynamic_cast<TypeHint<U>*>(m_hint.get()) != nullptr
```

<a id="sym-713249"></a>

## cv::detail::GArrayU::specifyType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 108 · function

```
void cv::detail::GArrayU::specifyType()
```

Передаёт управление m_hint.reset с аргументами new TypeHint<typename std::decay<T>::type>. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает m_hint.reset(new TypeHint<typename std::decay<T>::type>)
```

<a id="sym-713250"></a>

## cv::detail::GArrayU::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 113 · function

```
void cv::detail::GArrayU::storeKind()
```

Передаёт управление setKind с аргументами cv::detail::GOpaqueTraits<T>::kind. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает setKind(cv::detail::GOpaqueTraits<T>::kind)
```

<a id="sym-713251"></a>

## cv::detail::BasicVectorRef::~BasicVectorRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 127 · function

```
cv::detail::BasicVectorRef::~BasicVectorRef()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-713252"></a>

## cv::detail::BasicVectorRef::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 129 · prototype

```
void cv::detail::BasicVectorRef::mov(BasicVectorRef & ref)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713253"></a>

## cv::detail::BasicVectorRef::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 130 · prototype

```
const void * cv::detail::BasicVectorRef::ptr() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713254"></a>

## cv::detail::BasicVectorRef::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 131 · prototype

```
std::size_t cv::detail::BasicVectorRef::size() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713255"></a>

## cv::detail::VectorRefT::isEmpty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 142 · function

```
bool cv::detail::VectorRefT::isEmpty() const
```

AST · строки 142–142

```
142 Возвращает util::holds_alternative<empty_t>(m_ref)
```

<a id="sym-713256"></a>

## cv::detail::VectorRefT::isROExt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 143 · function

```
bool cv::detail::VectorRefT::isROExt() const
```

AST · строки 143–143

```
143 Возвращает util::holds_alternative<ro_ext_t>(m_ref)
```

<a id="sym-713257"></a>

## cv::detail::VectorRefT::isRWExt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 144 · function

```
bool cv::detail::VectorRefT::isRWExt() const
```

AST · строки 144–144

```
144 Возвращает util::holds_alternative<rw_ext_t>(m_ref)
```

<a id="sym-713258"></a>

## cv::detail::VectorRefT::isRWOwn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 145 · function

```
bool cv::detail::VectorRefT::isRWOwn() const
```

AST · строки 145–145

```
145 Возвращает util::holds_alternative<rw_own_t>(m_ref)
```

<a id="sym-713259"></a>

## cv::detail::VectorRefT::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 147 · function

```
void cv::detail::VectorRefT::init(const std::vector<T> * vec=nullptr)
```

AST · строки 147–151

```
149 Записывает в m_elemSize значение sizeof(T)
150 Если (vec)
150   Записывает в m_desc значение cv::descr_of(*vec)
```

<a id="sym-713260"></a>

## cv::detail::VectorRefT::VectorRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 154 · function

```
cv::detail::VectorRefT::VectorRefT()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает init()
```

<a id="sym-713261"></a>

## cv::detail::VectorRefT::~VectorRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 155 · function

```
cv::detail::VectorRefT::~VectorRefT()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-713262"></a>

## cv::detail::VectorRefT::VectorRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 157 · function

```
cv::detail::VectorRefT::VectorRefT(const std::vector<T> & vec)
```

AST · строки 157–157

```
157 Инициализирует — : m_ref(&vec)
157 Вызывает init(&vec)
```

<a id="sym-713263"></a>

## cv::detail::VectorRefT::VectorRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 158 · function

```
cv::detail::VectorRefT::VectorRefT(std::vector<T> & vec)
```

AST · строки 158–158

```
158 Инициализирует — : m_ref(&vec)
158 Вызывает init(&vec)
```

<a id="sym-713264"></a>

## cv::detail::VectorRefT::VectorRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 159 · function

```
cv::detail::VectorRefT::VectorRefT(std::vector<T> && vec)
```

AST · строки 159–159

```
159 Инициализирует — : m_ref(std::move(vec))
159 Вызывает init(&vec)
```

<a id="sym-713265"></a>

## cv::detail::VectorRefT::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 167 · function

```
void cv::detail::VectorRefT::reset()
```

AST · строки 167–181

```
169 Если (isEmpty())
171   Объявляет — std::vector<T> empty_vector;
172   Записывает в m_desc значение cv::descr_of(empty_vector)
173   Записывает в m_ref значение std::move(empty_vector)
174   Вызывает GAPI_Assert(isRWOwn())
176 Иначе
176   Если (isRWOwn())
178     Вызывает util::get<rw_own_t>(m_ref).clear()
180   Иначе
180     Вызывает GAPI_Assert(false)
```

<a id="sym-713266"></a>

## cv::detail::VectorRefT::wref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 186 · function

```
std::vector<T> & cv::detail::VectorRefT::wref()
```

Границы Ctags · строки 186–192

```
188 Вызывает GAPI_Assert(isRWExt() || isRWOwn())
189 Если (isRWExt())
189   Возвращает *util::get<rw_ext_t>(m_ref)
190 Если (isRWOwn())
190   Возвращает util::get<rw_own_t>(m_ref)
191 Вызывает util::throw_error(std::logic_error("Impossible happened"))
```

<a id="sym-713267"></a>

## cv::detail::VectorRefT::rref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 197 · function

```
const std::vector<T> & cv::detail::VectorRefT::rref() const
```

Границы Ctags · строки 197–217

```
213 Если (isROExt())
213   Возвращает *util::get<ro_ext_t>(m_ref)
214 Если (isRWExt())
214   Возвращает *util::get<rw_ext_t>(m_ref)
215 Если (isRWOwn())
215   Возвращает util::get<rw_own_t>(m_ref)
216 Вызывает util::throw_error(std::logic_error("Impossible happened"))
```

<a id="sym-713268"></a>

## cv::detail::VectorRefT::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 219 · function

```
void cv::detail::VectorRefT::mov(BasicVectorRef & v)
```

AST · строки 219–223

```
220 Объявляет — VectorRefT<T> *tv = dynamic_cast<VectorRefT<T>*>(&v);
221 Вызывает GAPI_Assert(tv != nullptr)
222 Записывает в wref() значение std::move(tv->wref())
```

<a id="sym-713269"></a>

## cv::detail::VectorRefT::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 225 · function

```
const void * cv::detail::VectorRefT::ptr() const
```

AST · строки 225–225

```
225 Возвращает &rref()
```

<a id="sym-713270"></a>

## cv::detail::VectorRefT::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 226 · function

```
std::size_t cv::detail::VectorRefT::size() const
```

AST · строки 226–226

```
226 Возвращает rref().size()
```

<a id="sym-713271"></a>

## cv::detail::VectorRef::check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 241 · function

```
void cv::detail::VectorRef::check() const
```

AST · строки 241–245

```
243 Вызывает GAPI_DbgAssert(dynamic_cast<VectorRefT<T>*>(m_ref.get()) != nullptr)
244 Вызывает GAPI_Assert(sizeof(T) == m_ref->m_elemSize)
```

<a id="sym-713272"></a>

## cv::detail::VectorRef::VectorRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 248 · prototype

```
cv::detail::VectorRef::VectorRef()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713273"></a>

## cv::detail::VectorRef::VectorRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 249 · function

```
cv::detail::VectorRef::VectorRef(const std::vector<T> & vec)
```

AST · строки 249–252

```
250 Инициализирует — : m_ref(new VectorRefT<T>(vec)) , m_kind(GOpaqueTraits<T>::kind)
252 Пустое тело функции.
```

<a id="sym-713274"></a>

## cv::detail::VectorRef::VectorRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 253 · function

```
cv::detail::VectorRef::VectorRef(std::vector<T> & vec)
```

AST · строки 253–256

```
254 Инициализирует — : m_ref(new VectorRefT<T>(vec)) , m_kind(GOpaqueTraits<T>::kind)
256 Пустое тело функции.
```

<a id="sym-713275"></a>

## cv::detail::VectorRef::VectorRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 257 · function

```
cv::detail::VectorRef::VectorRef(std::vector<T> && vec)
```

AST · строки 257–260

```
258 Инициализирует — : m_ref(new VectorRefT<T>(std::move(vec))) , m_kind(GOpaqueTraits<T>::kind)
260 Пустое тело функции.
```

<a id="sym-713276"></a>

## cv::detail::VectorRef::getKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 262 · function

```
cv::detail::OpaqueKind cv::detail::VectorRef::getKind() const
```

AST · строки 262–265

```
264 Возвращает m_kind
```

<a id="sym-713277"></a>

## cv::detail::VectorRef::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 267 · function

```
void cv::detail::VectorRef::reset()
```

AST · строки 267–273

```
269 Если (!m_ref)
269   Вызывает m_ref.reset(new VectorRefT<T>())
270 Вызывает check<T>()
271 Вызывает storeKind<T>()
272 Вызывает static_cast<VectorRefT<T>&>(*m_ref).reset()
```

<a id="sym-713278"></a>

## cv::detail::VectorRef::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 276 · function

```
void cv::detail::VectorRef::storeKind()
```

AST · строки 276–279

```
278 Записывает в m_kind значение cv::detail::GOpaqueTraits<T>::kind
```

<a id="sym-713279"></a>

## cv::detail::VectorRef::wref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 281 · function

```
std::vector<T> & cv::detail::VectorRef::wref()
```

Границы Ctags · строки 281–285

```
283 Вызывает check<T>()
284 Возвращает static_cast<VectorRefT<T>&>(*m_ref).wref()
```

<a id="sym-713280"></a>

## cv::detail::VectorRef::rref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 287 · function

```
const std::vector<T> & cv::detail::VectorRef::rref() const
```

Границы Ctags · строки 287–291

```
289 Вызывает check<T>()
290 Возвращает static_cast<VectorRefT<T>&>(*m_ref).rref()
```

<a id="sym-713281"></a>

## cv::detail::VectorRef::holds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 294 · function

```
bool cv::detail::VectorRef::holds() const
```

AST · строки 294–299

```
296 Если (!m_ref)
296   Возвращает false
297 Операция — using U = typename std::decay<T>::type;
298 Возвращает dynamic_cast<VectorRefT<U>*>(m_ref.get()) != nullptr
```

<a id="sym-713282"></a>

## cv::detail::VectorRef::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 301 · function

```
void cv::detail::VectorRef::mov(VectorRef & v)
```

Передаёт управление m_ref->mov с аргументами *v.m_ref. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает m_ref->mov(*v.m_ref)
```

<a id="sym-713283"></a>

## cv::detail::VectorRef::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 306 · function

```
cv::GArrayDesc cv::detail::VectorRef::descr_of() const
```

AST · строки 306–309

```
308 Возвращает m_ref->m_desc
```

<a id="sym-713284"></a>

## cv::detail::VectorRef::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 311 · function

```
std::size_t cv::detail::VectorRef::size() const
```

Возвращает результат m_ref->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает m_ref->size()
```

<a id="sym-713285"></a>

## cv::detail::VectorRef::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 317 · function

```
const void * cv::detail::VectorRef::ptr() const
```

Возвращает результат m_ref->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает m_ref->ptr()
```

<a id="sym-713286"></a>

## cv::GArray::GArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 390 · function

```
cv::GArray::GArray(const std::vector<HT> & v)
```

AST · строки 390–391

```
391 Инициализирует — : m_ref(detail::GArrayU(detail::VectorRef(v)))
391 Вызывает putDetails()
```

<a id="sym-713287"></a>

## cv::GArray::GArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 400 · function

```
cv::GArray::GArray(std::vector<HT> && v)
```

AST · строки 400–401

```
401 Инициализирует — : m_ref(detail::GArrayU(detail::VectorRef(std::move(v))))
401 Вызывает putDetails()
```

<a id="sym-713288"></a>

## cv::GArray::GArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 411 · function

```
cv::GArray::GArray()
```

Передаёт управление putDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–411

```
411 Вызывает putDetails()
```

<a id="sym-713289"></a>

## cv::GArray::GArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 414 · function

```
cv::GArray::GArray(detail::GArrayU && ref)
```

AST · строки 414–415

```
415 Инициализирует — : m_ref(ref)
415 Вызывает putDetails()
```

<a id="sym-713290"></a>

## cv::GArray::strip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 418 · function

```
detail::GArrayU cv::GArray::strip() const
```

AST · строки 418–420

```
419 Возвращает m_ref
```

<a id="sym-713291"></a>

## cv::GArray::VCtor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 422 · function

```
void cv::GArray::VCtor(detail::VectorRef & vref)
```

AST · строки 422–424

```
423 Вызывает vref.reset<HT>()
```

<a id="sym-713292"></a>

## cv::GArray::putDetails

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/garray.hpp, строка 427 · function

```
void cv::GArray::putDetails()
```

AST · строки 427–431

```
428 Вызывает m_ref.setConstructFcn(&VCtor)
429 Вызывает m_ref.specifyType<HT>()
430 Вызывает m_ref.storeKind<HT>()
```

<a id="sym-713293"></a>

## cv::gapi::wip::GAsyncContext::cancel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gasync_context.hpp, строка 45 · prototype

```
bool cv::gapi::wip::GAsyncContext::cancel()
```

Комментарий исходника

```
@brief Start cancellation process for an associated request.

User still has to wait for each individual request (either via callback or according std::future object) to make sure it actually canceled.

@return true if it was a first request to cancel the context
```

<a id="sym-713294"></a>

## cv::gapi::wip::GAsyncContext::isCanceled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gasync_context.hpp, строка 52 · prototype

```
bool cv::gapi::wip::GAsyncContext::isCanceled() const
```

Комментарий исходника

```
@brief Returns true if cancellation was requested for this context.

@return true if cancellation was requested for this context
```

<a id="sym-713295"></a>

## cv::gapi::wip::GAsyncCanceled::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gasync_context.hpp, строка 57 · prototype

```
const char * cv::gapi::wip::GAsyncCanceled::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713296"></a>

## cv::GCall::GCall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 31 · prototype

```
cv::GCall::GCall(const GKernel & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-713297"></a>

## cv::GCall::~GCall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 32 · prototype

```
cv::GCall::~GCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-713298"></a>

## cv::GCall::pass

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 35 · function

```
GCall & cv::GCall::pass(Ts &&...args)
```

Границы Ctags · строки 35–39

```
37 Вызывает setArgs({cv::GArg(std::move(args))...})
38 Возвращает *this
```

<a id="sym-713299"></a>

## cv::GCall::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 42 · prototype

```
GMat cv::GCall::yield(int output=0)
```

Комментарий исходника

```
A generic yield method - obtain a link to operator's particular GMat output
```

<a id="sym-713300"></a>

## cv::GCall::yieldP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 43 · prototype

```
GMatP cv::GCall::yieldP(int output=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-713301"></a>

## cv::GCall::yieldScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 44 · prototype

```
GScalar cv::GCall::yieldScalar(int output=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-713302"></a>

## cv::GCall::yieldFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 45 · prototype

```
GFrame cv::GCall::yieldFrame(int output=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-713303"></a>

## cv::GCall::yieldArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 47 · function

```
GArray<T> cv::GCall::yieldArray(int output=0)
```

AST · строки 47–50

```
49 Возвращает GArray<T>(yieldArray(output))
```

<a id="sym-713304"></a>

## cv::GCall::yieldOpaque

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 52 · function

```
GOpaque<T> cv::GCall::yieldOpaque(int output=0)
```

AST · строки 52–55

```
54 Возвращает GOpaque<T>(yieldOpaque(output))
```

<a id="sym-713305"></a>

## cv::GCall::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 58 · prototype

```
Priv & cv::GCall::priv()
```

Комментарий исходника

```
Internal use only
```

<a id="sym-713306"></a>

## cv::GCall::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 59 · prototype

```
const Priv & cv::GCall::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713307"></a>

## cv::GCall::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 63 · prototype

```
GKernel & cv::GCall::kernel()
```

Комментарий исходника

```
GKernel and params can be modified, it's needed for infer<Generic>,
because information about output shapes doesn't exist in compile time
```

<a id="sym-713308"></a>

## cv::GCall::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 64 · prototype

```
cv::util::any & cv::GCall::params()
```

Реализация для этой записи пока не установлена.

<a id="sym-713309"></a>

## cv::GCall::setArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 66 · prototype

```
void cv::GCall::setArgs(std::vector<GArg> && args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-0714.md#sym-713298)

<a id="sym-713310"></a>

## cv::GCall::yieldArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 72 · prototype

```
detail::GArrayU cv::GCall::yieldArray(int output=0)
```

Комментарий исходника

```
Public versions return a typed array or opaque, those are implementation details
```

<a id="sym-713311"></a>

## cv::GCall::yieldOpaque

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcall.hpp, строка 73 · prototype

```
detail::GOpaqueU cv::GCall::yieldOpaque(int output=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-713312"></a>

## cv::GCompileArg::GCompileArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 160 · prototype

```
cv::GCompileArg::GCompileArg()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713313"></a>

## cv::GCompileArg::GCompileArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 166 · function

```
cv::GCompileArg::GCompileArg(T && t)
```

AST · строки 166–173

```
167 Инициализирует — : tag(detail::CompileArgTag<typename std::decay<T>::type>::tag()) , serializeF(cv::gapi::s11n::detail::has_S11N_spec<T>::value ? &cv::gapi::s11n::detail::wrap_serialize<T>::serialize : nullptr) , arg(t)
172 Пустое тело функции.
```

<a id="sym-713314"></a>

## cv::GCompileArg::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 175 · function

```
T & cv::GCompileArg::get()
```

Границы Ctags · строки 175–178

```
177 Возвращает util::any_cast<T>(arg)
```

<a id="sym-713315"></a>

## cv::GCompileArg::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 180 · function

```
const T & cv::GCompileArg::get() const
```

Границы Ctags · строки 180–183

```
182 Возвращает util::any_cast<T>(arg)
```

<a id="sym-713316"></a>

## cv::GCompileArg::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 185 · function

```
void cv::GCompileArg::serialize(cv::gapi::s11n::IOStream & os) const
```

AST · строки 185–191

```
187 Если (serializeF)
189   Вызывает serializeF(os, *this)
```

<a id="sym-713317"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 200 · function

```
cv::GCompileArgs & cv::operator +=(cv::GCompileArgs & lhs,const cv::GCompileArgs & rhs)
```

Границы Ctags · строки 200–206

```
203 Вызывает lhs.reserve(lhs.size() + rhs.size())
204 Вызывает lhs.insert(lhs.end(), rhs.begin(), rhs.end())
205 Возвращает lhs
```

<a id="sym-713318"></a>

## cv::compile_args

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 212 · function

```
GCompileArgs cv::compile_args(Ts &&...args)
```

AST · строки 212–215

```
214 Возвращает GCompileArgs{ GCompileArg(args)... }
```

<a id="sym-713319"></a>

## cv::gapi::getCompileArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 224 · function

```
cv::util::optional<T> cv::gapi::getCompileArg(const cv::GCompileArgs & args)
```

AST · строки 224–234

```
226 Перебор — for (auto &compile_arg : args)
228   Если (compile_arg.tag == cv::detail::CompileArgTag<T>::tag())
230     Возвращает cv::util::optional<T>(compile_arg.get<T>())
233 Возвращает cv::util::optional<T>()
```

<a id="sym-713320"></a>

## cv::gapi::s11n::detail::wrap_serialize::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 240 · function

```
void cv::gapi::s11n::detail::wrap_serialize::serialize(IOStream & os,const GCompileArg & arg)
```

AST · строки 240–244

```
242 Операция — using DT = typename std::decay<T>::type;
243 Вызывает S11N<DT>::serialize(os, arg.get<DT>())
```

<a id="sym-713321"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 268 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 268–268

```
268 Возвращает "gapi.graph_dump_path"
```

<a id="sym-713322"></a>

## std::hash::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcommon.hpp, строка 279 · function

```
size_t std::hash::operator () (cv::GShape sh) const
```

AST · строки 279–282

```
281 Возвращает std::hash<int>()(static_cast<int>(sh))
```

<a id="sym-713323"></a>

## cv::GCompiled::GCompiled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 75 · prototype

```
cv::GCompiled::GCompiled()
```

Комментарий исходника

```
@brief Constructs an empty object
```

<a id="sym-713324"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 96 · prototype

```
void cv::GCompiled::operator () (GRunArgs && ins,GRunArgsP && outs)
```

Комментарий исходника

```
@brief Run the compiled computation, a generic version.

@param ins vector of inputs to process.
@param outs vector of outputs to produce.

Input/output vectors must have the same number of elements as
defined in the cv::GComputation protocol (at the moment of its
construction). Shapes of elements also must conform to protocol
(e.g. cv::Mat needs to be passed where cv::GMat has been
declared as input, and so on). Run-time exception is generated
otherwise.

Objects in output vector may remain empty (like cv::Mat) --
G-API will automatically initialize output objects to proper formats.

@note Don't construct GRunArgs/GRunArgsP objects manually, use
cv::gin()/cv::gout() wrappers instead.
```

<a id="sym-713325"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 107 · prototype

```
void cv::GCompiled::operator () (cv::Mat in,cv::Mat & out)
```

Комментарий исходника

```
@brief Execute an unary computation

@overload
@param in input cv::Mat for unary computation
@param out output cv::Mat for unary computation
process.
```

<a id="sym-713326"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 117 · prototype

```
void cv::GCompiled::operator () (cv::Mat in,cv::Scalar & out)
```

Комментарий исходника

```
@brief Execute an unary computation

@overload
@param in input cv::Mat for unary computation
@param out output cv::Scalar for unary computation
process.
```

<a id="sym-713327"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 128 · prototype

```
void cv::GCompiled::operator () (cv::Mat in1,cv::Mat in2,cv::Mat & out)
```

Комментарий исходника

```
@brief Execute a binary computation

@overload
@param in1 first input cv::Mat for binary computation
@param in2 second input cv::Mat for binary computation
@param out output cv::Mat for binary computation
process.
```

<a id="sym-713328"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 139 · prototype

```
void cv::GCompiled::operator () (cv::Mat in1,cv::Mat in2,cv::Scalar & out)
```

Комментарий исходника

```
@brief Execute an binary computation

@overload
@param in1 first input cv::Mat for binary computation
@param in2 second input cv::Mat for binary computation
@param out output cv::Scalar for binary computation
process.
```

<a id="sym-713329"></a>

## cv::GCompiled::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 154 · prototype

```
void cv::GCompiled::operator () (const std::vector<cv::Mat> & ins,const std::vector<cv::Mat> & outs)
```

Комментарий исходника

```
@brief Execute a computation with arbitrary number of
inputs/outputs.

@overload
@param ins vector of input cv::Mat objects to process by the
computation.
@param outs vector of output cv::Mat objects to produce by the
computation.

Numbers of elements in ins/outs vectors must match numbers of
inputs/outputs which were used to define the source GComputation.
```

<a id="sym-713330"></a>

## cv::GCompiled::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 158 · prototype

```
Priv & cv::GCompiled::priv()
```

Комментарий исходника

```
@private
```

<a id="sym-713331"></a>

## cv::GCompiled::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 165 · prototype

```
cv::GCompiled::operator bool() const
```

Комментарий исходника

```
@brief Check if compiled object is valid (non-empty)

@return true if the object is runnable (valid), false otherwise
```

<a id="sym-713332"></a>

## cv::GCompiled::metas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 176 · prototype

```
const GMetaArgs & cv::GCompiled::metas() const
```

Комментарий исходника

```
@brief Vector of metadata this graph was compiled for.

@return Unless _reshape_ is not supported, return value is the
same vector which was passed to cv::GComputation::compile() to
produce this compiled object. Otherwise, it is the latest
metadata vector passed to reshape() (if that call was
successful).
```

<a id="sym-713333"></a>

## cv::GCompiled::outMetas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 189 · prototype

```
const GMetaArgs & cv::GCompiled::outMetas() const
```

Комментарий исходника

```
@brief Vector of metadata descriptions of graph outputs

@return vector with formats/resolutions of graph's output
objects, auto-inferred from input metadata vector by
operations which form this computation.

@note GCompiled objects produced from the same
cv::GComputiation graph with different input metas may return
different values in this vector.
```

<a id="sym-713334"></a>

## cv::GCompiled::canReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 196 · prototype

```
bool cv::GCompiled::canReshape() const
```

Комментарий исходника

```
@brief Check if the underlying backends support reshape or not.

@return true if supported, false otherwise.
```

<a id="sym-713335"></a>

## cv::GCompiled::reshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 209 · prototype

```
void cv::GCompiled::reshape(const GMetaArgs & inMetas,const GCompileArgs & args)
```

Комментарий исходника

```
FIXME: Why it requires compile args?
```

<a id="sym-713336"></a>

## cv::GCompiled::prepareForNewStream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled.hpp, строка 222 · prototype

```
void cv::GCompiled::prepareForNewStream()
```

Комментарий исходника

```
@brief Prepare inner kernels states for a new video-stream.

GCompiled objects may be used to process video streams frame by frame.
In this case, a GCompiled is called on every image frame individually.
Starting OpenCV 4.4, some kernels in the graph may have their internal
states (see GAPI_OCV_KERNEL_ST for the OpenCV backend).
In this case, if user starts processing another video stream with
this GCompiled, this method needs to be called to let kernels re-initialize
their internal states to a new video stream.
```

<a id="sym-713337"></a>

## cv::gapi::wip::async

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled_async.hpp, строка 39 · prototype

```
GAPI_EXPORTS void cv::gapi::wip::async(GCompiled & gcmpld,std::function<void (std::exception_ptr)> && callback,GRunArgs && ins,GRunArgsP && outs)
```

Комментарий исходника

```
These functions asynchronously (i.e. probably on a separate thread of execution) call GCompiled::operator() member function of their first argument with copies of rest of arguments (except callback) passed in.
The difference between the function is the way to get the completion notification (via callback or a waiting on std::future object)
If exception is occurred during execution of apply it is transferred to the callback (via function parameter) or passed to future (and will be thrown on call to std::future::get)

N.B. :
Input arguments are copied on call to async function (actually on call to cv::gin) and thus do not have to outlive the actual completion of asynchronous activity.
While output arguments are "captured" by reference(pointer) and therefore _must_ outlive the asynchronous activity
(i.e. live at least until callback is called or future is unblocked)

@param gcmpld       Compiled computation (graph) to start asynchronously
@param callback     Callback to be called when execution of gcmpld is done
@param ins          Input parameters for gcmpld
@param outs         Output parameters for gcmpld
```

<a id="sym-713338"></a>

## cv::gapi::wip::async

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled_async.hpp, строка 49 · prototype

```
GAPI_EXPORTS void cv::gapi::wip::async(GCompiled & gcmpld,std::function<void (std::exception_ptr)> && callback,GRunArgs && ins,GRunArgsP && outs,GAsyncContext & ctx)
```

Комментарий исходника

```
@overload
@param gcmpld       Compiled computation (graph) to run asynchronously
@param callback     Callback to be called when execution of gcmpld is done
@param ins          Input parameters for gcmpld
@param outs         Output parameters for gcmpld
@param ctx          Context this request belongs to
@see   async GAsyncContext
```

<a id="sym-713339"></a>

## cv::gapi::wip::async

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled_async.hpp, строка 58 · prototype

```
GAPI_EXPORTS std::future<void> cv::gapi::wip::async(GCompiled & gcmpld,GRunArgs && ins,GRunArgsP && outs)
```

Комментарий исходника

```
@overload
@param gcmpld       Compiled computation (graph) to run asynchronously
@param ins          Input parameters for gcmpld
@param outs         Output parameters for gcmpld
@return             std::future<void> object to wait for completion of async operation
@see async
```

<a id="sym-713340"></a>

## cv::gapi::wip::async

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompiled_async.hpp, строка 68 · prototype

```
GAPI_EXPORTS std::future<void> cv::gapi::wip::async(GCompiled & gcmpld,GRunArgs && ins,GRunArgsP && outs,GAsyncContext & ctx)
```

Комментарий исходника

```
@param gcmpld       Compiled computation (graph) to run asynchronously
@param ins          Input parameters for gcmpld
@param outs         Output parameters for gcmpld
@param ctx          Context this request belongs to
@return             std::future<void> object to wait for completion of async operation
@see   async GAsyncContext
```

<a id="sym-713341"></a>

## cv::gapi::compound::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 23 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::compound::backend()
```

Комментарий исходника

```
FIXME User does not need to know about this function
Needs that user may define compound kernels(as cpu kernels)
```

<a id="sym-713342"></a>

## cv::detail::GCompoundContext::GCompoundContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 32 · prototype

```
cv::detail::GCompoundContext::GCompoundContext(const GArgs & in_args)
```

Реализация для этой записи пока не установлена.

<a id="sym-713343"></a>

## cv::detail::GCompoundContext::inArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 34 · function

```
const T & cv::detail::GCompoundContext::inArg(int input)
```

Границы Ctags · строки 34–34

```
34 Возвращает m_args.at(input).get<T>()
```

<a id="sym-713344"></a>

## cv::detail::GCompoundKernel::GCompoundKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 46 · prototype

```
cv::detail::GCompoundKernel::GCompoundKernel(const F & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-713345"></a>

## cv::detail::GCompoundKernel::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 47 · prototype

```
void cv::detail::GCompoundKernel::apply(GCompoundContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-713346"></a>

## cv::detail::get_compound_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 55 · function

```
T cv::detail::get_compound_in::get(GCompoundContext & ctx,int idx)
```

AST · строки 55–55

```
55 Возвращает ctx.inArg<T>(idx)
```

<a id="sym-713347"></a>

## cv::detail::get_compound_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 60 · function

```
cv::GArray<U> cv::detail::get_compound_in::get(GCompoundContext & ctx,int idx)
```

AST · строки 60–65

```
62 Объявляет — auto array = cv::GArray<U>();
63 Записывает в ctx.m_args[idx] значение GArg(array)
64 Возвращает array
```

<a id="sym-713348"></a>

## cv::detail::get_compound_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 70 · function

```
cv::GOpaque<U> cv::detail::get_compound_in::get(GCompoundContext & ctx,int idx)
```

AST · строки 70–75

```
72 Объявляет — auto opaq = cv::GOpaque<U>();
73 Записывает в ctx.m_args[idx] значение GArg(opaq)
74 Возвращает opaq
```

<a id="sym-713349"></a>

## cv::detail::get_compound_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 80 · function

```
cv::GMatP cv::detail::get_compound_in::get(GCompoundContext & ctx,int idx)
```

AST · строки 80–85

```
82 Объявляет — auto mat = cv::GMatP();
83 Записывает в ctx.m_args[idx] значение GArg(mat)
84 Возвращает mat
```

<a id="sym-713350"></a>

## cv::detail::GCompoundCallHelper::expand_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 95 · function

```
void cv::detail::GCompoundCallHelper::expand_impl(GCompoundContext & ctx,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 95–100

```
97 Объявляет — auto result = Impl::expand(get_compound_in<Ins>::get(ctx, IIs)...);
98 Объявляет — auto tuple_return = tuple_wrap_helper<decltype(result)>::get(std::move(result));
99 Записывает в ctx.m_results значение { cv::GArg(std::get<OIs>(tuple_return))... }
```

<a id="sym-713351"></a>

## cv::detail::GCompoundCallHelper::expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 102 · function

```
void cv::detail::GCompoundCallHelper::expand(GCompoundContext & ctx)
```

AST с фрагментами · строки 102–107

```
104 Фрагмент с неоднозначным синтаксисом — expand_impl(ctx, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
106 Операция — ;
```

<a id="sym-713352"></a>

## cv::detail::GCompoundKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 119 · function

```
cv::gapi::GBackend cv::detail::GCompoundKernelImpl::backend()
```

Возвращает результат cv::gapi::compound::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает cv::gapi::compound::backend()
```

<a id="sym-713353"></a>

## cv::detail::GCompoundKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcompoundkernel.hpp, строка 120 · function

```
GCompoundKernel cv::detail::GCompoundKernelImpl::kernel()
```

Возвращает результат GCompoundKernel с аргументами &P::expand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает GCompoundKernel(&P::expand)
```

<a id="sym-713354"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 143 · prototype

```
cv::GComputation::GComputation(const Generator & gen)
```

Комментарий исходника

```
@brief Define a computation using a generator function.

Graph can be defined in-place directly at the moment of its
construction with a lambda:

@snippet samples/cpp/tutorial_code/gapi/doc_snippets/api_ref_snippets.cpp graph_gen

This may be useful since all temporary objects (cv::GMats) and
namespaces can be localized to scope of lambda, without
contaminating the parent scope with probably unnecessary objects
and information.

@param gen generator function which returns a cv::GComputation,
see Generator.
```

<a id="sym-713355"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 162 · prototype

```
GAPI_WRAP cv::GComputation::GComputation(GProtoInputArgs && ins,GProtoOutputArgs && outs)
```

Комментарий исходника

```
@brief Generic GComputation constructor.

Constructs a new graph with a given protocol, specified as a
flow of operations connecting input/output objects. Throws if
the passed boundaries are invalid, e.g. if there's no
functional dependency (path) between given outputs and inputs.

@param ins Input data vector.
@param outs Output data vector.

@note Don't construct GProtoInputArgs/GProtoOutputArgs objects
directly, use cv::GIn()/cv::GOut() wrapper functions instead.

@sa @ref gapi_data_objects
```

<a id="sym-713356"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 173 · prototype

```
GAPI_WRAP cv::GComputation::GComputation(GMat in,GMat out)
```

Комментарий исходника

```
@brief Defines an unary (one input -- one output) computation

@overload
@param in input GMat of the defined unary computation
@param out output GMat of the defined unary computation
```

<a id="sym-713357"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 182 · prototype

```
GAPI_WRAP cv::GComputation::GComputation(GMat in,GScalar out)
```

Комментарий исходника

```
@brief Defines an unary (one input -- one output) computation

@overload
@param in input GMat of the defined unary computation
@param out output GScalar of the defined unary computation
```

<a id="sym-713358"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 192 · prototype

```
GAPI_WRAP cv::GComputation::GComputation(GMat in1,GMat in2,GMat out)
```

Комментарий исходника

```
@brief Defines a binary (two inputs -- one output) computation

@overload
@param in1 first input GMat of the defined binary computation
@param in2 second input GMat of the defined binary computation
@param out output GMat of the defined binary computation
```

<a id="sym-713359"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 202 · prototype

```
cv::GComputation::GComputation(GMat in1,GMat in2,GScalar out)
```

Комментарий исходника

```
@brief Defines a binary (two inputs -- one output) computation

@overload
@param in1 first input GMat of the defined binary computation
@param in2 second input GMat of the defined binary computation
@param out output GScalar of the defined binary computation
```

<a id="sym-713360"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 218 · prototype

```
cv::GComputation::GComputation(const std::vector<GMat> & ins,const std::vector<GMat> & outs)
```

Комментарий исходника

```
@brief Defines a computation with arbitrary input/output number.

@overload
@param ins vector of inputs GMats for this computation
@param outs vector of outputs GMats for this computation

Use this overload for cases when number of computation
inputs/outputs is not known in compile-time -- e.g. when graph
is programmatically generated to build an image pyramid with
the given number of levels, etc.
```

<a id="sym-713361"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 258 · prototype

```
void cv::GComputation::apply(GRunArgs && ins,GRunArgsP && outs,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Compile graph on-the-fly and immediately execute it on
the inputs data vectors.

Number of input/output data objects must match GComputation's
protocol, also types of host data objects (cv::Mat, cv::Scalar)
must match the shapes of data objects from protocol (cv::GMat,
cv::GScalar). If there's a mismatch, a run-time exception will
be generated.

Internally, a cv::GCompiled object is created for the given
input format configuration, which then is executed on the input
data immediately. cv::GComputation caches compiled objects
produced within apply() -- if this method would be called next
time with the same input parameters (image formats, image
resolution, etc), the underlying compiled graph will be reused
without recompilation. If new metadata doesn't match the cached
one, the underlying compiled graph is regenerated.

@note compile() always triggers a compilation process and
produces a new GCompiled object regardless if a similar one has
been cached via apply() or not.

@param ins vector of input data to process. Don't create
GRunArgs object manually, use cv::gin() wrapper instead.
@param outs vector of output data to fill results in. cv::Mat
objects may be empty in this vector, G-API will automatically
initialize it with the required format & dimensions. Don't
create GRunArgsP object manually, use cv::gout() wrapper instead.
@param args a list of compilation arguments to pass to the
underlying compilation process. Don't create GCompileArgs
object manually, use cv::compile_args() wrapper instead.

@sa @ref gapi_data_objects, @ref gapi_compile_args
```

<a id="sym-713362"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 261 · prototype

```
GAPI_WRAP GRunArgs cv::GComputation::apply(const cv::detail::ExtractArgsCallback & callback,GCompileArgs && args={})
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-713363"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 265 · prototype

```
void cv::GComputation::apply(const std::vector<cv::Mat> & ins,const std::vector<cv::Mat> & outs,GCompileArgs && args={})
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-713364"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 280 · prototype

```
void cv::GComputation::apply(cv::Mat in,cv::Mat & out,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Execute an unary computation (with compilation on the fly)

@overload
@param in input cv::Mat for unary computation
@param out output cv::Mat for unary computation
@param args compilation arguments for underlying compilation
process.
```

<a id="sym-713365"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 291 · prototype

```
void cv::GComputation::apply(cv::Mat in,cv::Scalar & out,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Execute an unary computation (with compilation on the fly)

@overload
@param in input cv::Mat for unary computation
@param out output cv::Scalar for unary computation
@param args compilation arguments for underlying compilation
process.
```

<a id="sym-713366"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 303 · prototype

```
void cv::GComputation::apply(cv::Mat in1,cv::Mat in2,cv::Mat & out,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Execute a binary computation (with compilation on the fly)

@overload
@param in1 first input cv::Mat for binary computation
@param in2 second input cv::Mat for binary computation
@param out output cv::Mat for binary computation
@param args compilation arguments for underlying compilation
process.
```

<a id="sym-713367"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 315 · prototype

```
void cv::GComputation::apply(cv::Mat in1,cv::Mat in2,cv::Scalar & out,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Execute an binary computation (with compilation on the fly)

@overload
@param in1 first input cv::Mat for binary computation
@param in2 second input cv::Mat for binary computation
@param out output cv::Scalar for binary computation
@param args compilation arguments for underlying compilation
process.
```

<a id="sym-713368"></a>

## cv::GComputation::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 332 · prototype

```
void cv::GComputation::apply(const std::vector<cv::Mat> & ins,std::vector<cv::Mat> & outs,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Execute a computation with arbitrary number of
inputs/outputs (with compilation on-the-fly).

@overload
@param ins vector of input cv::Mat objects to process by the
computation.
@param outs vector of output cv::Mat objects to produce by the
computation.
@param args compilation arguments for underlying compilation
process.

Numbers of elements in ins/outs vectors must match numbers of
inputs/outputs which were used to define this GComputation.
```

<a id="sym-713369"></a>

## cv::GComputation::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 359 · prototype

```
GCompiled cv::GComputation::compile(GMetaArgs && in_metas,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Compile the computation for specific input format(s).

This method triggers compilation process and produces a new
GCompiled object which then can process data of the given
format. Passing data with different format to the compiled
computation will generate a run-time exception.

@param in_metas vector of input metadata configuration. Grab
metadata from real data objects (like cv::Mat or cv::Scalar)
using cv::descr_of(), or create it on your own.
@param args compilation arguments for this compilation
process. Compilation arguments directly affect what kind of
executable object would be produced, e.g. which kernels (and
thus, devices) would be used to execute computation.

@return GCompiled, an executable computation compiled
specifically for the given input parameters.

@sa @ref gapi_compile_args
```

<a id="sym-713370"></a>

## cv::GComputation::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 373 · function

```
std::enable_if<detail::are_meta_descrs<Ts...>::value,GCompiled>::type cv::GComputation::compile(const Ts &...metas)
```

AST · строки 373–377

```
376 Возвращает compile(GMetaArgs{GMetaArg(metas)...}, GCompileArgs())
```

<a id="sym-713371"></a>

## cv::GComputation::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 402 · function

```
cv::GComputation::compile(const Ts &...meta_and_compile_args)
```

AST с фрагментами · строки 402–410

```
408 Возвращает compile(std::make_tuple(meta_and_compile_args...), typename detail::MkSeq<sizeof...(Ts)-1>::type())
```

<a id="sym-713372"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 440 · prototype

```
GAPI_WRAP GStreamingCompiled cv::GComputation::compileStreaming(GMetaArgs && in_metas,GCompileArgs && args={})
```

Комментарий исходника

```
@brief Compile the computation for streaming mode.

This method triggers compilation process and produces a new
GStreamingCompiled object which then can process video stream
data of the given format. Passing a stream in a different
format to the compiled computation will generate a run-time
exception.

@param in_metas vector of input metadata configuration. Grab
metadata from real data objects (like cv::Mat or cv::Scalar)
using cv::descr_of(), or create it on your own.

@param args compilation arguments for this compilation
process. Compilation arguments directly affect what kind of
executable object would be produced, e.g. which kernels (and
thus, devices) would be used to execute computation.

@return GStreamingCompiled, a streaming-oriented executable
computation compiled specifically for the given input
parameters.

@sa @ref gapi_compile_args
```

<a id="sym-713373"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 461 · prototype

```
GAPI_WRAP GStreamingCompiled cv::GComputation::compileStreaming(GCompileArgs && args={})
```

Комментарий исходника

```
@brief Compile the computation for streaming mode.

This method triggers compilation process and produces a new
GStreamingCompiled object which then can process video stream
data in any format. Underlying mechanisms will be adjusted to
every new input video stream automatically, but please note that
_not all_ existing backends support this (see reshape()).

@param args compilation arguments for this compilation
process. Compilation arguments directly affect what kind of
executable object would be produced, e.g. which kernels (and
thus, devices) would be used to execute computation.

@return GStreamingCompiled, a streaming-oriented executable
computation compiled for any input image format.

@sa @ref gapi_compile_args
```

<a id="sym-713374"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 464 · prototype

```
GAPI_WRAP GStreamingCompiled cv::GComputation::compileStreaming(const cv::detail::ExtractMetaCallback & callback,GCompileArgs && args={})
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-713375"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 479 · function

```
std::enable_if<detail::are_meta_descrs<Ts...>::value,GStreamingCompiled>::type cv::GComputation::compileStreaming(const Ts &...metas)
```

AST · строки 479–483

```
482 Возвращает compileStreaming(GMetaArgs{GMetaArg(metas)...}, GCompileArgs())
```

<a id="sym-713376"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 499 · function

```
cv::GComputation::compileStreaming(const Ts &...meta_and_compile_args)
```

AST с фрагментами · строки 499–507

```
505 Возвращает compileStreaming(std::make_tuple(meta_and_compile_args...), typename detail::MkSeq<sizeof...(Ts)-1>::type())
```

<a id="sym-713377"></a>

## cv::GComputation::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 511 · prototype

```
Priv & cv::GComputation::priv()
```

Комментарий исходника

```
Internal use only
@private
```

<a id="sym-713378"></a>

## cv::GComputation::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 513 · prototype

```
const Priv & cv::GComputation::priv() const
```

Комментарий исходника

```
@private
```

<a id="sym-713379"></a>

## cv::GComputation::GComputation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 515 · prototype

```
cv::GComputation::GComputation(cv::gapi::s11n::IIStream &)
```

Комментарий исходника

```
@private
```

<a id="sym-713380"></a>

## cv::GComputation::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 517 · prototype

```
void cv::GComputation::serialize(cv::gapi::s11n::IOStream &) const
```

Комментарий исходника

```
@private
```

<a id="sym-713381"></a>

## cv::GComputation::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 524 · function

```
GCompiled cv::GComputation::compile(const std::tuple<Ts...> & meta_and_compile_args,detail::Seq<IIs...>)
```

AST · строки 524–529

```
526 Объявляет — GMetaArgs meta_args = {GMetaArg(std::get<IIs>(meta_and_compile_args))...};
527 Объявляет — GCompileArgs comp_args = std::get<sizeof...(Ts)-1>(meta_and_compile_args);
528 Возвращает compile(std::move(meta_args), std::move(comp_args))
```

<a id="sym-713382"></a>

## cv::GComputation::compileStreaming

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 531 · function

```
GStreamingCompiled cv::GComputation::compileStreaming(const std::tuple<Ts...> & meta_and_compile_args,detail::Seq<IIs...>)
```

AST · строки 531–536

```
533 Объявляет — GMetaArgs meta_args = {GMetaArg(std::get<IIs>(meta_and_compile_args))...};
534 Объявляет — GCompileArgs comp_args = std::get<sizeof...(Ts)-1>(meta_and_compile_args);
535 Возвращает compileStreaming(std::move(meta_args), std::move(comp_args))
```

<a id="sym-713383"></a>

## cv::GComputation::recompile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 537 · prototype

```
void cv::GComputation::recompile(GMetaArgs && in_metas,GCompileArgs && args)
```

Реализация для этой записи пока не установлена.

<a id="sym-713384"></a>

## cv::gapi::island

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation.hpp, строка 574 · prototype

```
void GAPI_EXPORTS cv::gapi::island(const std::string & name,GProtoInputArgs && ins,GProtoOutputArgs && outs)
```

Комментарий исходника

```
@brief Define an tagged island (subgraph) within a computation.

Declare an Island tagged with `name` and defined from `ins` to `outs`
(exclusively, as ins/outs are data objects, and regioning is done on
operations level).
Throws if any operation between `ins` and `outs` are already assigned
to another island.

Islands allow to partition graph into subgraphs, fine-tuning
the way it is scheduled by the underlying executor.

@param name name of the Island to create
@param ins vector of input data objects where the subgraph
begins
@param outs vector of output data objects where the subgraph
ends.

The way how an island is defined is similar to how
cv::GComputation is defined on input/output data objects.
Same rules apply here as well -- if there's no functional
dependency between inputs and outputs or there's not enough
input data objects were specified to properly calculate all
outputs, an exception is thrown.

Use cv::GIn() / cv::GOut() to specify input/output vectors.
```

<a id="sym-713385"></a>

## cv::gapi::wip::async_apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation_async.hpp, строка 34 · prototype

```
GAPI_EXPORTS void cv::gapi::wip::async_apply(GComputation & gcomp,std::function<void (std::exception_ptr)> && callback,GRunArgs && ins,GRunArgsP && outs,GCompileArgs && args={})
```

Комментарий исходника

```
In contrast to async() functions, these do call GComputation::apply() member function of the GComputation passed in.

@param gcomp        Computation (graph) to run asynchronously
@param callback     Callback to be called when execution of gcomp is done
@param ins          Input parameters for gcomp
@param outs         Output parameters for gcomp
@param args         Compile arguments to pass to GComputation::apply()
@see                async
```

<a id="sym-713386"></a>

## cv::gapi::wip::async_apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation_async.hpp, строка 44 · prototype

```
GAPI_EXPORTS void cv::gapi::wip::async_apply(GComputation & gcomp,std::function<void (std::exception_ptr)> && callback,GRunArgs && ins,GRunArgsP && outs,GCompileArgs && args,GAsyncContext & ctx)
```

Комментарий исходника

```
@overload
@param gcomp        Computation (graph) to run asynchronously
@param callback     Callback to be called when execution of gcomp is done
@param ins          Input parameters for gcomp
@param outs         Output parameters for gcomp
@param args         Compile arguments to pass to GComputation::apply()
@param ctx          Context this request belongs to
@see                async_apply async GAsyncContext
```

<a id="sym-713387"></a>

## cv::gapi::wip::async_apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation_async.hpp, строка 53 · prototype

```
GAPI_EXPORTS std::future<void> cv::gapi::wip::async_apply(GComputation & gcomp,GRunArgs && ins,GRunArgsP && outs,GCompileArgs && args={})
```

Комментарий исходника

```
@overload
@param gcomp        Computation (graph) to run asynchronously
@param ins          Input parameters for gcomp
@param outs         Output parameters for gcomp
@param args         Compile arguments to pass to GComputation::apply()
@return             std::future<void> object to wait for completion of async operation
@see                async_apply async
```

<a id="sym-713388"></a>

## cv::gapi::wip::async_apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gcomputation_async.hpp, строка 63 · prototype

```
GAPI_EXPORTS std::future<void> cv::gapi::wip::async_apply(GComputation & gcomp,GRunArgs && ins,GRunArgsP && outs,GCompileArgs && args,GAsyncContext & ctx)
```

Комментарий исходника

```
@overload
@param gcomp        Computation (graph) to run asynchronously
@param ins          Input parameters for gcomp
@param outs         Output parameters for gcomp
@param args         Compile arguments to pass to GComputation::apply()
@param ctx          Context this request belongs to
@return             std::future<void> object to wait for completion of async operation
@see                async_apply async GAsyncContext
```

<a id="sym-713389"></a>

## cv::GFrame::GFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 71 · prototype

```
GAPI_WRAP cv::GFrame::GFrame()
```

Комментарий исходника

```
@brief Constructs an empty GFrame

Normally, empty G-API data objects denote a starting point of
the graph. When an empty GFrame is assigned to a result of some
operation, it obtains a functional link to this operation (and
is not empty anymore).
```

<a id="sym-713390"></a>

## cv::GFrame::GFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 74 · prototype

```
cv::GFrame::GFrame(const GNode & n,std::size_t out)
```

Комментарий исходника

```
@private
```

<a id="sym-713391"></a>

## cv::GFrame::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 76 · prototype

```
GOrigin & cv::GFrame::priv()
```

Комментарий исходника

```
@private
```

<a id="sym-713392"></a>

## cv::GFrame::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 78 · prototype

```
const GOrigin & cv::GFrame::priv() const
```

Комментарий исходника

```
@private
```

<a id="sym-713393"></a>

## cv::GFrameDesc::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 100 · prototype

```
bool cv::GFrameDesc::operator ==(const GFrameDesc &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-713394"></a>

## cv::empty_gframe_desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 102 · function

```
GFrameDesc cv::empty_gframe_desc()
```

AST · строки 102–102

```
102 Возвращает GFrameDesc{}
```

<a id="sym-713395"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 106 · prototype

```
GAPI_EXPORTS GFrameDesc cv::descr_of(const MediaFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-713396"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gframe.hpp, строка 108 · prototype

```
GAPI_EXPORTS std::ostream & cv::operator <<(std::ostream & os,const cv::GFrameDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-713397"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 76 · function

```
cv::GMat cv::detail::Yield::yield(cv::GCall & call,int i)
```

Возвращает результат call.yield с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает call.yield(i)
```

<a id="sym-713398"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 80 · function

```
cv::GMatP cv::detail::Yield::yield(cv::GCall & call,int i)
```

Возвращает результат call.yieldP с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает call.yieldP(i)
```

<a id="sym-713399"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 84 · function

```
cv::GScalar cv::detail::Yield::yield(cv::GCall & call,int i)
```

Возвращает результат call.yieldScalar с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает call.yieldScalar(i)
```

<a id="sym-713400"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 88 · function

```
cv::GArray<U> cv::detail::Yield::yield(cv::GCall & call,int i)
```

AST · строки 88–88

```
88 Возвращает call.yieldArray<U>(i)
```

<a id="sym-713401"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 92 · function

```
cv::GOpaque<U> cv::detail::Yield::yield(cv::GCall & call,int i)
```

AST · строки 92–92

```
92 Возвращает call.yieldOpaque<U>(i)
```

<a id="sym-713402"></a>

## cv::detail::Yield::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 96 · function

```
cv::GFrame cv::detail::Yield::yield(cv::GCall & call,int i)
```

Возвращает результат call.yieldFrame с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает call.yieldFrame(i)
```

<a id="sym-713403"></a>

## cv::detail::get_in_meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 122 · function

```
std::enable_if<!is_nongapi_type<T>::value,typename MetaType<T>::type>::type cv::detail::get_in_meta(const GMetaArgs & in_meta,const GArgs &,int idx)
```

AST · строки 122–125

```
124 Возвращает util::get<typename MetaType<T>::type>(in_meta.at(idx))
```

<a id="sym-713404"></a>

## cv::detail::get_in_meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 129 · function

```
std::enable_if<is_nongapi_type<T>::value,T>::type cv::detail::get_in_meta(const GMetaArgs &,const GArgs & in_args,int idx)
```

AST · строки 129–132

```
131 Возвращает in_args.at(idx).template get<T>()
```

<a id="sym-713405"></a>

## cv::detail::MetaHelper::getOutMeta_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 145 · function

```
GMetaArgs cv::detail::MetaHelper::getOutMeta_impl(const GMetaArgs & in_meta,const GArgs & in_args,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 145–154

```
151 Операция — using R = std::tuple<typename MetaType<Outs>::type...>;
152 Объявляет — const R r = K::outMeta( get_in_meta<Ins>(in_meta, in_args, IIs)... );
153 Возвращает GMetaArgs{ GMetaArg(std::get<OIs>(r))... }
```

<a id="sym-713406"></a>

## cv::detail::MetaHelper::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 157 · function

```
GMetaArgs cv::detail::MetaHelper::getOutMeta(const GMetaArgs & in_meta,const GArgs & in_args)
```

AST с фрагментами · строки 157–164

```
160 Возвращает getOutMeta_impl(in_meta, in_args, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
```

<a id="sym-713407"></a>

## cv::detail::MetaHelper::getOutMeta_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 173 · function

```
GMetaArgs cv::detail::MetaHelper::getOutMeta_impl(const GMetaArgs & in_meta,const GArgs & in_args,detail::Seq<IIs...>)
```

AST · строки 173–181

```
178 Операция — using R = typename MetaType<Out>::type;
179 Объявляет — const R r = K::outMeta( get_in_meta<Ins>(in_meta, in_args, IIs)... );
180 Возвращает GMetaArgs{ GMetaArg(r) }
```

<a id="sym-713408"></a>

## cv::detail::MetaHelper::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 184 · function

```
GMetaArgs cv::detail::MetaHelper::getOutMeta(const GMetaArgs & in_meta,const GArgs & in_args)
```

AST с фрагментами · строки 184–190

```
187 Возвращает getOutMeta_impl(in_meta, in_args, typename detail::MkSeq<sizeof...(Ins)>::type())
```

<a id="sym-713409"></a>

## cv::detail::NoTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 196 · function

```
const char * cv::detail::NoTag::tag()
```

AST · строки 196–196

```
196 Возвращает ""
```

<a id="sym-713410"></a>

## cv::GKernelTypeM::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 213 · function

```
std::tuple<R...> cv::GKernelTypeM::yield(cv::GCall & call,detail::Seq<IIs...>)
```

AST · строки 213–216

```
215 Возвращает std::make_tuple(detail::Yield<R>::yield(call, IIs)...)
```

<a id="sym-713411"></a>

## cv::GKernelTypeM::on

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 223 · function

```
std::tuple<R...> cv::GKernelTypeM::on(Args...args)
```

AST с фрагментами · строки 223–233

```
225 Объявляет — cv::GCall call(GKernel{ K::id() , K::tag() , &K::getOutMeta , {detail::GTypeTraits<R>::shape...} , {detail::GTypeTraits<Args>::op_kind...} , {detail::GObtainCtor<R>::get()...}});
231 Вызывает call.pass(args...)
232 Возвращает yield(call, typename detail::MkSeq<sizeof...(R)>::type())
```

<a id="sym-713412"></a>

## cv::GKernelType::on

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 247 · function

```
R cv::GKernelType::on(Args...args)
```

AST · строки 247–257

```
249 Объявляет — cv::GCall call(GKernel{ K::id() , K::tag() , &K::getOutMeta , {detail::GTypeTraits<R>::shape} , {detail::GTypeTraits<Args>::op_kind...} , {detail::GObtainCtor<R>::get()}});
255 Вызывает call.pass(args...)
256 Возвращает detail::Yield<R>::yield(call, 0)
```

<a id="sym-713413"></a>

## cv::gapi::GBackend::GBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 382 · prototype

```
cv::gapi::GBackend::GBackend()
```

Комментарий исходника

```
TODO: make it template (call `new` within??)
```

<a id="sym-713414"></a>

## cv::gapi::GBackend::GBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 383 · prototype

```
cv::gapi::GBackend::GBackend(std::shared_ptr<Priv> && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-713415"></a>

## cv::gapi::GBackend::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 385 · prototype

```
Priv & cv::gapi::GBackend::priv()
```

Реализация для этой записи пока не установлена.

<a id="sym-713416"></a>

## cv::gapi::GBackend::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 386 · prototype

```
const Priv & cv::gapi::GBackend::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713417"></a>

## cv::gapi::GBackend::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 387 · prototype

```
std::size_t cv::gapi::GBackend::hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713418"></a>

## cv::gapi::GBackend::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 389 · prototype

```
bool cv::gapi::GBackend::operator ==(const GBackend & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-713419"></a>

## cv::gapi::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 395 · function

```
bool cv::gapi::operator !=(const GBackend & lhs,const GBackend & rhs)
```

AST · строки 395–398

```
397 Возвращает !(lhs == rhs)
```

<a id="sym-713420"></a>

## std::hash::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 406 · function

```
std::size_t std::hash::operator () (const cv::gapi::GBackend & b) const
```

Возвращает результат b.hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает b.hash()
```

<a id="sym-713421"></a>

## cv::gapi::GFunctor::impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 420 · prototype

```
cv::GKernelImpl cv::gapi::GFunctor::impl() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713422"></a>

## cv::gapi::GFunctor::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 421 · prototype

```
cv::gapi::GBackend cv::gapi::GFunctor::backend() const
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713423"></a>

## cv::gapi::GFunctor::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 422 · function

```
const char * cv::gapi::GFunctor::id() const
```

AST · строки 422–422

```
422 Возвращает m_id
```

<a id="sym-713424"></a>

## cv::gapi::GFunctor::~GFunctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 424 · prototype

```
cv::gapi::GFunctor::~GFunctor()
```

Явное объявление · строки 424–424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713425"></a>

## cv::gapi::GFunctor::GFunctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 426 · function

```
cv::gapi::GFunctor::GFunctor(const char * id)
```

AST · строки 426–426

```
426 Инициализирует — : m_id(id)
426 Пустое тело функции.
```

<a id="sym-713426"></a>

## cv::gapi::GKernelPackage::removeAPI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 477 · prototype

```
void cv::gapi::GKernelPackage::removeAPI(const std::string & id)
```

Комментарий исходника

```
@private
Remove ALL implementations of the given API (identified by ID)
```

<a id="sym-713427"></a>

## cv::gapi::GKernelPackage::includeHelper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 483 · function

```
std::enable_if<(std::is_base_of<cv::detail::KernelTag,KImpl>::value),void>::type cv::gapi::GKernelPackage::includeHelper()
```

AST · строки 483–491

```
485 Объявляет — auto backend = KImpl::backend();
486 Объявляет — auto kernel_id = KImpl::API::id();
487 Объявляет — auto kernel_impl = GKernelImpl{KImpl::kernel(), &KImpl::API::getOutMeta};
488 Вызывает removeAPI(kernel_id)
490 Записывает в m_id_kernels[kernel_id] значение std::make_pair(backend, kernel_impl)
```

<a id="sym-713428"></a>

## cv::gapi::GKernelPackage::includeHelper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 497 · function

```
std::enable_if<(std::is_base_of<cv::detail::TransformTag,TImpl>::value),void>::type cv::gapi::GKernelPackage::includeHelper()
```

AST · строки 497–500

```
499 Вызывает m_transformations.emplace_back(TImpl::transformation())
```

<a id="sym-713429"></a>

## cv::gapi::GKernelPackage::include

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 503 · function

```
void cv::gapi::GKernelPackage::include(const GFunctor & functor)
```

AST · строки 503–506

```
505 Записывает в m_id_kernels[functor.id()] значение std::make_pair(functor.backend(), functor.impl())
```

<a id="sym-713430"></a>

## cv::gapi::GKernelPackage::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 513 · prototype

```
std::size_t cv::gapi::GKernelPackage::size() const
```

Комментарий исходника

```
@brief Returns total number of kernels
in the package (across all backends included)

@return a number of kernels in the package
```

<a id="sym-713431"></a>

## cv::gapi::GKernelPackage::get_transformations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 520 · prototype

```
const std::vector<GTransform> & cv::gapi::GKernelPackage::get_transformations() const
```

Комментарий исходника

```
@brief Returns vector of transformations included in the package

@return vector of transformations included in the package
```

<a id="sym-713432"></a>

## cv::gapi::GKernelPackage::get_kernel_ids

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 527 · prototype

```
std::vector<std::string> cv::gapi::GKernelPackage::get_kernel_ids() const
```

Комментарий исходника

```
@brief Returns vector of kernel ids included in the package

@return vector of kernel ids included in the package
```

<a id="sym-713433"></a>

## cv::gapi::GKernelPackage::includes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 540 · function

```
bool cv::gapi::GKernelPackage::includes() const
```

AST · строки 540–548

```
542 Операция — static_assert(std::is_base_of<cv::detail::KernelTag, KImpl>::value, "includes() can be applied to kernels only");
545 Объявляет — auto kernel_it = m_id_kernels.find(KImpl::API::id());
546 Возвращает kernel_it != m_id_kernels.end() && kernel_it->second.first == KImpl::backend()
```

<a id="sym-713434"></a>

## cv::gapi::GKernelPackage::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 558 · prototype

```
void cv::gapi::GKernelPackage::remove(const GBackend & backend)
```

Комментарий исходника

```
@brief Remove all kernels associated with the given backend
from the package.

Does nothing if there's no kernels of this backend in the package.

@param backend backend which kernels to remove
```

<a id="sym-713435"></a>

## cv::gapi::GKernelPackage::remove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 567 · function

```
void cv::gapi::GKernelPackage::remove()
```

AST · строки 567–570

```
569 Вызывает removeAPI(KAPI::id())
```

<a id="sym-713436"></a>

## cv::gapi::GKernelPackage::includesAPI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 579 · function

```
bool cv::gapi::GKernelPackage::includesAPI() const
```

AST · строки 579–582

```
581 Возвращает includesAPI(KAPI::id())
```

<a id="sym-713437"></a>

## cv::gapi::GKernelPackage::includesAPI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 585 · prototype

```
bool cv::gapi::GKernelPackage::includesAPI(const std::string & id) const
```

Комментарий исходника

```
@private
```

<a id="sym-713438"></a>

## cv::gapi::GKernelPackage::lookup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 598 · function

```
GBackend cv::gapi::GKernelPackage::lookup() const
```

AST · строки 598–601

```
600 Возвращает lookup(KAPI::id()).first
```

<a id="sym-713439"></a>

## cv::gapi::GKernelPackage::lookup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 605 · prototype

```
std::pair<cv::gapi::GBackend,cv::GKernelImpl> cv::gapi::GKernelPackage::lookup(const std::string & id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-713440"></a>

## cv::gapi::GKernelPackage::include

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 613 · function

```
void cv::gapi::GKernelPackage::include()
```

AST · строки 613–616

```
615 Вызывает includeHelper<KImpl>()
```

<a id="sym-713441"></a>

## cv::gapi::GKernelPackage::include

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 624 · function

```
void cv::gapi::GKernelPackage::include(const cv::gapi::GBackend & backend,const std::string & kernel_id)
```

AST · строки 624–628

```
626 Вызывает removeAPI(kernel_id)
627 Записывает в m_id_kernels[kernel_id] значение std::make_pair(backend, GKernelImpl{{}, {}})
```

<a id="sym-713442"></a>

## cv::gapi::GKernelPackage::backends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 635 · prototype

```
std::vector<GBackend> cv::gapi::GKernelPackage::backends() const
```

Комментарий исходника

```
@brief Lists all backends which are included into package

@return vector of backends
```

<a id="sym-713443"></a>

## cv::gapi::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 668 · function

```
GKernelPackage cv::gapi::kernels()
```

AST · строки 668–685

```
672 Операция — static_assert(cv::detail::all_unique<typename KK::API...>::value, "Kernels API must be unique");
674 Объявляет — GKernelPackage pkg;
682 Объявляет — int unused[] = { 0, (pkg.include<KK>(), 0)... };
683 Вызывает cv::util::suppress_unused_warning(unused)
684 Возвращает pkg
```

<a id="sym-713444"></a>

## cv::gapi::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 688 · function

```
GKernelPackage cv::gapi::kernels(FF &...functors)
```

AST · строки 688–694

```
690 Объявляет — GKernelPackage pkg;
691 Объявляет — int unused[] = { 0, (pkg.include(functors), 0)... };
692 Вызывает cv::util::suppress_unused_warning(unused)
693 Возвращает pkg
```

<a id="sym-713445"></a>

## cv::gapi::combine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 699 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::combine(const GKernelPackage & lhs,const GKernelPackage & rhs)
```

Комментарий исходника

```
FYI - this function is already commented above
```

<a id="sym-713446"></a>

## cv::gapi::combine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 713 · function

```
GKernelPackage cv::gapi::combine(const GKernelPackage & a,const GKernelPackage & b,Ps &&...rest)
```

AST · строки 713–716

```
715 Возвращает combine(a, combine(b, rest...))
```

<a id="sym-713447"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 738 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 738–738

```
738 Возвращает "gapi.kernel_package"
```

<a id="sym-713448"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gkernel.hpp, строка 743 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 743–743

```
743 Возвращает "gapi.use_only"
```

<a id="sym-713449"></a>

## cv::GMat::GMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 77 · prototype

```
GAPI_WRAP cv::GMat::GMat()
```

Комментарий исходника

```
@brief Constructs an empty GMat

Normally, empty G-API data objects denote a starting point of
the graph. When an empty GMat is assigned to a result of some
operation, it obtains a functional link to this operation (and
is not empty anymore).
```

<a id="sym-713450"></a>

## cv::GMat::GMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 80 · prototype

```
cv::GMat::GMat(const GNode & n,std::size_t out)
```

Комментарий исходника

```
@private
```

<a id="sym-713451"></a>

## cv::GMat::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 82 · prototype

```
GOrigin & cv::GMat::priv()
```

Комментарий исходника

```
@private
```

<a id="sym-713452"></a>

## cv::GMat::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 84 · prototype

```
const GOrigin & cv::GMat::priv() const
```

Комментарий исходника

```
@private
```

<a id="sym-713453"></a>

## cv::GMatDesc::GMatDesc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 113 · function

```
GAPI_WRAP cv::GMatDesc::GMatDesc(int d,int c,cv::Size s,bool p=false)
```

Границы Ctags · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-713454"></a>

## cv::GMatDesc::GMatDesc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 116 · function

```
GAPI_WRAP cv::GMatDesc::GMatDesc(int d,const std::vector<int> & dd)
```

Границы Ctags · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-713455"></a>

## cv::GMatDesc::GMatDesc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 119 · function

```
GAPI_WRAP cv::GMatDesc::GMatDesc(int d,std::vector<int> && dd)
```

Границы Ctags · строки 119–120

```
120 Пустое тело функции.
```

<a id="sym-713456"></a>

## cv::GMatDesc::GMatDesc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 122 · function

```
GAPI_WRAP cv::GMatDesc::GMatDesc()
```

Границы Ctags · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-713457"></a>

## cv::GMatDesc::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 124 · function

```
bool cv::GMatDesc::operator ==(const GMatDesc & rhs) const
```

AST · строки 124–131

```
126 Возвращает depth == rhs.depth && chan == rhs.chan && size == rhs.size && planar == rhs.planar && dims == rhs.dims
```

<a id="sym-713458"></a>

## cv::GMatDesc::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 133 · function

```
bool cv::GMatDesc::operator !=(const GMatDesc & rhs) const
```

AST · строки 133–136

```
135 Возвращает !(*this == rhs)
```

<a id="sym-713459"></a>

## cv::GMatDesc::isND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 138 · function

```
bool cv::GMatDesc::isND() const
```

AST · строки 138–138

```
138 Возвращает !dims.empty()
```

<a id="sym-713460"></a>

## cv::GMatDesc::canDescribe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 144 · prototype

```
bool cv::GMatDesc::canDescribe(const cv::Mat & mat) const
```

Комментарий исходника

```
Checks if the passed mat can be described by this descriptor
(it handles the case when
1-channel mat can be reinterpreted as is (1-channel mat)
and as a 3-channel planar mat with height divided by 3)
```

<a id="sym-713461"></a>

## cv::GMatDesc::canDescribe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 146 · prototype

```
bool cv::GMatDesc::canDescribe(const cv::RMat & mat) const
```

Реализация для этой записи пока не установлена.

<a id="sym-713462"></a>

## cv::GMatDesc::withSizeDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 151 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::withSizeDelta(cv::Size delta) const
```

AST · строки 151–156

```
153 Объявляет — GMatDesc desc(*this);
154 Обновляет desc.size операцией += с delta
155 Возвращает desc
```

<a id="sym-713463"></a>

## cv::GMatDesc::withSizeDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 161 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::withSizeDelta(int dx,int dy) const
```

Возвращает результат withSizeDelta с аргументами cv::Size{dx,dy}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает withSizeDelta(cv::Size{dx,dy})
```

<a id="sym-713464"></a>

## cv::GMatDesc::withSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 166 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::withSize(cv::Size sz) const
```

AST · строки 166–171

```
168 Объявляет — GMatDesc desc(*this);
169 Записывает в desc.size значение sz
170 Возвращает desc
```

<a id="sym-713465"></a>

## cv::GMatDesc::withDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 175 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::withDepth(int ddepth) const
```

AST · строки 175–181

```
177 Вызывает GAPI_Assert(CV_MAT_CN(ddepth) == 1 || ddepth == -1)
178 Объявляет — GMatDesc desc(*this);
179 Если (ddepth != -1)
179   Записывает в desc.depth значение ddepth
180 Возвращает desc
```

<a id="sym-713466"></a>

## cv::GMatDesc::withType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 186 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::withType(int ddepth,int dchan) const
```

AST · строки 186–192

```
188 Вызывает GAPI_Assert(CV_MAT_CN(ddepth) == 1 || ddepth == -1)
189 Объявляет — GMatDesc desc = withDepth(ddepth);
190 Записывает в desc.chan значение dchan
191 Возвращает desc
```

<a id="sym-713467"></a>

## cv::GMatDesc::asPlanar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 197 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::asPlanar() const
```

AST · строки 197–203

```
199 Вызывает GAPI_Assert(planar == false)
200 Объявляет — GMatDesc desc(*this);
201 Записывает в desc.planar значение true
202 Возвращает desc
```

<a id="sym-713468"></a>

## cv::GMatDesc::asPlanar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 208 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::asPlanar(int planes) const
```

AST · строки 208–218

```
210 Вызывает GAPI_Assert(planar == false)
211 Вызывает GAPI_Assert(chan == 1)
212 Вызывает GAPI_Assert(planes > 1)
213 Вызывает GAPI_Assert(size.height % planes == 0)
214 Объявляет — GMatDesc desc(*this);
215 Обновляет desc.size.height операцией /= с planes
216 Записывает в desc.chan значение planes
217 Возвращает desc.asPlanar()
```

<a id="sym-713469"></a>

## cv::GMatDesc::asInterleaved

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 223 · function

```
GAPI_WRAP GMatDesc cv::GMatDesc::asInterleaved() const
```

AST · строки 223–229

```
225 Вызывает GAPI_Assert(planar == true)
226 Объявляет — GMatDesc desc(*this);
227 Записывает в desc.planar значение false
228 Возвращает desc
```

<a id="sym-713470"></a>

## cv::empty_gmat_desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 232 · function

```
GMatDesc cv::empty_gmat_desc()
```

AST · строки 232–232

```
232 Возвращает GMatDesc{-1,-1,{-1,-1}}
```

<a id="sym-713471"></a>

## cv::gapi::detail::checkVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 241 · prototype

```
int cv::gapi::detail::checkVector(const GMatDesc & in,const size_t n)
```

Комментарий исходника

```
Checks GMatDesc fields if the passed matrix is a set of n-dimentional points.
@param in GMatDesc to check.
@param n expected dimensionality.
@return the amount of points. In case input matrix can't be described as vector of points
of expected dimensionality, returns -1.
```

<a id="sym-713472"></a>

## cv::gapi::detail::checkVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 252 · prototype

```
std::vector<int> cv::gapi::detail::checkVector(const GMatDesc & in)
```

Комментарий исходника

```
@overload

Checks GMatDesc fields if the passed matrix can be described as a set of points of any
dimensionality.

@return array of two elements in form of std::vector<int>: the amount of points
and their calculated dimensionality. In case input matrix can't be described as vector of points,
returns {-1, -1}.
```

<a id="sym-713473"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 256 · prototype

```
GAPI_EXPORTS GMatDesc cv::descr_of(const cv::UMat & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-713474"></a>

## cv::gapi::own::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 262 · prototype

```
GAPI_EXPORTS GMatDesc cv::gapi::own::descr_of(const Mat & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-713475"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 265 · prototype

```
GAPI_EXPORTS GMatDesc cv::descr_of(const RMat & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-713476"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 268 · prototype

```
GAPI_EXPORTS GMatDesc cv::descr_of(const cv::Mat & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-713477"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmat.hpp, строка 275 · prototype

```
GAPI_EXPORTS std::ostream & cv::operator <<(std::ostream & os,const cv::GMatDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-713478"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmetaarg.hpp, строка 44 · prototype

```
GAPI_EXPORTS std::ostream & cv::operator <<(std::ostream & os,const GMetaArg &)
```

Реализация для этой записи пока не установлена.

<a id="sym-713479"></a>

## cv::descrs_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmetaarg.hpp, строка 72 · prototype

```
GAPI_EXPORTS cv::GMetaArgs cv::descrs_of(const std::vector<cv::Mat> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-713480"></a>

## cv::descrs_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmetaarg.hpp, строка 73 · prototype

```
GAPI_EXPORTS cv::GMetaArgs cv::descrs_of(const std::vector<cv::UMat> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-713481"></a>

## cv::gapi::own::descrs_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gmetaarg.hpp, строка 75 · prototype

```
GAPI_EXPORTS cv::GMetaArgs cv::gapi::own::descrs_of(const std::vector<Mat> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-713482"></a>

## cv::GOpaqueDesc::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 43 · function

```
bool cv::GOpaqueDesc::operator ==(const GOpaqueDesc &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-713483"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 45 · function

```
GOpaqueDesc cv::descr_of(const U &)
```

AST · строки 45–45

```
45 Возвращает {}
```

<a id="sym-713484"></a>

## cv::empty_gopaque_desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 46 · function

```
GAPI_EXPORTS_W GOpaqueDesc cv::empty_gopaque_desc()
```

AST · строки 46–46

```
46 Возвращает {}
```

<a id="sym-713485"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 49 · prototype

```
std::ostream & cv::operator <<(std::ostream & os,const cv::GOpaqueDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-713486"></a>

## cv::detail::GOpaqueU::GOpaqueU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 70 · prototype

```
cv::detail::GOpaqueU::GOpaqueU(const GNode & n,std::size_t out)
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается GOpaqueU(const GNode &n, std::size_t out). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713487"></a>

## cv::detail::GOpaqueU::holds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 73 · prototype

```
bool cv::detail::GOpaqueU::holds() const
```

[Разбор связанной реализации](symbols-0714.md#sym-713495)

<a id="sym-713488"></a>

## cv::detail::GOpaqueU::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 75 · prototype

```
GOrigin & cv::detail::GOpaqueU::priv()
```

Реализация для этой записи пока не установлена.

<a id="sym-713489"></a>

## cv::detail::GOpaqueU::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 76 · prototype

```
const GOrigin & cv::detail::GOpaqueU::priv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713490"></a>

## cv::detail::GOpaqueU::GOpaqueU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 79 · prototype

```
cv::detail::GOpaqueU::GOpaqueU()
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается GOpaqueU(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713491"></a>

## cv::detail::GOpaqueU::setConstructFcn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 82 · prototype

```
void cv::detail::GOpaqueU::setConstructFcn(ConstructOpaque && cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-713492"></a>

## cv::detail::GOpaqueU::specifyType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 85 · prototype

```
void cv::detail::GOpaqueU::specifyType()
```

[Разбор связанной реализации](symbols-0714.md#sym-713496)

<a id="sym-713493"></a>

## cv::detail::GOpaqueU::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 88 · prototype

```
void cv::detail::GOpaqueU::storeKind()
```

[Разбор связанной реализации](symbols-0714.md#sym-713497)

<a id="sym-713494"></a>

## cv::detail::GOpaqueU::setKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 90 · prototype

```
void cv::detail::GOpaqueU::setKind(cv::detail::OpaqueKind)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-0714.md#sym-713497)

<a id="sym-713495"></a>

## cv::detail::GOpaqueU::holds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 97 · function

```
bool cv::detail::GOpaqueU::holds() const
```

AST · строки 97–101

```
98 Вызывает GAPI_Assert(m_hint != nullptr)
99 Операция — using U = util::decay_t<T>;
100 Возвращает dynamic_cast<TypeHint<U>*>(m_hint.get()) != nullptr
```

<a id="sym-713496"></a>

## cv::detail::GOpaqueU::specifyType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 104 · function

```
void cv::detail::GOpaqueU::specifyType()
```

Передаёт управление m_hint.reset с аргументами new TypeHint<util::decay_t<T>>. Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает m_hint.reset(new TypeHint<util::decay_t<T>>)
```

<a id="sym-713497"></a>

## cv::detail::GOpaqueU::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 109 · function

```
void cv::detail::GOpaqueU::storeKind()
```

Передаёт управление setKind с аргументами cv::detail::GOpaqueTraits<T>::kind. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает setKind(cv::detail::GOpaqueTraits<T>::kind)
```

<a id="sym-713498"></a>

## cv::detail::BasicOpaqueRef::~BasicOpaqueRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 122 · function

```
cv::detail::BasicOpaqueRef::~BasicOpaqueRef()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-713499"></a>

## cv::detail::BasicOpaqueRef::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 124 · prototype

```
void cv::detail::BasicOpaqueRef::mov(BasicOpaqueRef & ref)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713500"></a>

## cv::detail::BasicOpaqueRef::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 125 · prototype

```
const void * cv::detail::BasicOpaqueRef::ptr() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713501"></a>

## cv::detail::BasicOpaqueRef::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 126 · prototype

```
void cv::detail::BasicOpaqueRef::set(const cv::util::any & a)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713502"></a>

## cv::detail::OpaqueRefT::isEmpty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 137 · function

```
bool cv::detail::OpaqueRefT::isEmpty() const
```

AST · строки 137–137

```
137 Возвращает util::holds_alternative<empty_t>(m_ref)
```

<a id="sym-713503"></a>

## cv::detail::OpaqueRefT::isROExt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 138 · function

```
bool cv::detail::OpaqueRefT::isROExt() const
```

AST · строки 138–138

```
138 Возвращает util::holds_alternative<ro_ext_t>(m_ref)
```

<a id="sym-713504"></a>

## cv::detail::OpaqueRefT::isRWExt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 139 · function

```
bool cv::detail::OpaqueRefT::isRWExt() const
```

AST · строки 139–139

```
139 Возвращает util::holds_alternative<rw_ext_t>(m_ref)
```

<a id="sym-713505"></a>

## cv::detail::OpaqueRefT::isRWOwn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 140 · function

```
bool cv::detail::OpaqueRefT::isRWOwn() const
```

AST · строки 140–140

```
140 Возвращает util::holds_alternative<rw_own_t>(m_ref)
```

<a id="sym-713506"></a>

## cv::detail::OpaqueRefT::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 142 · function

```
void cv::detail::OpaqueRefT::init(const T * obj=nullptr)
```

AST · строки 142–145

```
144 Если (obj)
144   Записывает в m_desc значение cv::descr_of(*obj)
```

<a id="sym-713507"></a>

## cv::detail::OpaqueRefT::OpaqueRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 148 · function

```
cv::detail::OpaqueRefT::OpaqueRefT()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает init()
```

<a id="sym-713508"></a>

## cv::detail::OpaqueRefT::~OpaqueRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 149 · function

```
cv::detail::OpaqueRefT::~OpaqueRefT()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-713509"></a>

## cv::detail::OpaqueRefT::OpaqueRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 151 · function

```
cv::detail::OpaqueRefT::OpaqueRefT(const T & obj)
```

AST · строки 151–151

```
151 Инициализирует — : m_ref(&obj)
151 Вызывает init(&obj)
```

<a id="sym-713510"></a>

## cv::detail::OpaqueRefT::OpaqueRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 152 · function

```
cv::detail::OpaqueRefT::OpaqueRefT(T & obj)
```

AST · строки 152–152

```
152 Инициализирует — : m_ref(&obj)
152 Вызывает init(&obj)
```

<a id="sym-713511"></a>

## cv::detail::OpaqueRefT::OpaqueRefT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 153 · function

```
cv::detail::OpaqueRefT::OpaqueRefT(T && obj)
```

AST · строки 153–153

```
153 Инициализирует — : m_ref(std::move(obj))
153 Вызывает init(&obj)
```

<a id="sym-713512"></a>

## cv::detail::OpaqueRefT::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 161 · function

```
void cv::detail::OpaqueRefT::reset()
```

AST · строки 161–175

```
163 Если (isEmpty())
165   Объявляет — T empty_obj{};
166   Записывает в m_desc значение cv::descr_of(empty_obj)
167   Записывает в m_ref значение std::move(empty_obj)
168   Вызывает GAPI_Assert(isRWOwn())
170 Иначе
170   Если (isRWOwn())
172     Записывает в util::get<rw_own_t>(m_ref) значение {}
174   Иначе
174     Вызывает GAPI_Assert(false)
```

<a id="sym-713513"></a>

## cv::detail::OpaqueRefT::wref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 180 · function

```
T & cv::detail::OpaqueRefT::wref()
```

Границы Ctags · строки 180–186

```
182 Вызывает GAPI_Assert(isRWExt() || isRWOwn())
183 Если (isRWExt())
183   Возвращает *util::get<rw_ext_t>(m_ref)
184 Если (isRWOwn())
184   Возвращает util::get<rw_own_t>(m_ref)
185 Вызывает util::throw_error(std::logic_error("Impossible happened"))
```

<a id="sym-713514"></a>

## cv::detail::OpaqueRefT::rref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 191 · function

```
const T & cv::detail::OpaqueRefT::rref() const
```

Границы Ctags · строки 191–211

```
207 Если (isROExt())
207   Возвращает *util::get<ro_ext_t>(m_ref)
208 Если (isRWExt())
208   Возвращает *util::get<rw_ext_t>(m_ref)
209 Если (isRWOwn())
209   Возвращает util::get<rw_own_t>(m_ref)
210 Вызывает util::throw_error(std::logic_error("Impossible happened"))
```

<a id="sym-713515"></a>

## cv::detail::OpaqueRefT::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 213 · function

```
void cv::detail::OpaqueRefT::mov(BasicOpaqueRef & v)
```

AST · строки 213–217

```
214 Объявляет — OpaqueRefT<T> *tv = dynamic_cast<OpaqueRefT<T>*>(&v);
215 Вызывает GAPI_Assert(tv != nullptr)
216 Записывает в wref() значение std::move(tv->wref())
```

<a id="sym-713516"></a>

## cv::detail::OpaqueRefT::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 219 · function

```
const void * cv::detail::OpaqueRefT::ptr() const
```

AST · строки 219–219

```
219 Возвращает &rref()
```

<a id="sym-713517"></a>

## cv::detail::OpaqueRefT::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 221 · function

```
void cv::detail::OpaqueRefT::set(const cv::util::any & a)
```

AST · строки 221–223

```
222 Записывает в wref() значение util::any_cast<T>(a)
```

<a id="sym-713518"></a>

## cv::detail::OpaqueRef::check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 237 · function

```
void cv::detail::OpaqueRef::check() const
```

AST · строки 237–240

```
239 Вызывает GAPI_DbgAssert(dynamic_cast<OpaqueRefT<T>*>(m_ref.get()) != nullptr)
```

<a id="sym-713519"></a>

## cv::detail::OpaqueRef::OpaqueRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 243 · prototype

```
cv::detail::OpaqueRef::OpaqueRef()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713520"></a>

## cv::detail::OpaqueRef::OpaqueRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 250 · function

```
cv::detail::OpaqueRef::OpaqueRef(T && obj)
```

AST · строки 250–252

```
250 Инициализирует — : m_ref(new OpaqueRefT<util::decay_t<T>>(std::forward<T>(obj))), m_kind(GOpaqueTraits<util::decay_t<T>>::kind)
252 Пустое тело функции.
```

<a id="sym-713521"></a>

## cv::detail::OpaqueRef::getKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 254 · function

```
cv::detail::OpaqueKind cv::detail::OpaqueRef::getKind() const
```

AST · строки 254–257

```
256 Возвращает m_kind
```

<a id="sym-713522"></a>

## cv::detail::OpaqueRef::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 259 · function

```
void cv::detail::OpaqueRef::reset()
```

AST · строки 259–265

```
261 Если (!m_ref)
261   Вызывает m_ref.reset(new OpaqueRefT<T>())
262 Вызывает check<T>()
263 Вызывает storeKind<T>()
264 Вызывает static_cast<OpaqueRefT<T>&>(*m_ref).reset()
```

<a id="sym-713523"></a>

## cv::detail::OpaqueRef::storeKind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 268 · function

```
void cv::detail::OpaqueRef::storeKind()
```

AST · строки 268–271

```
270 Записывает в m_kind значение cv::detail::GOpaqueTraits<T>::kind
```

<a id="sym-713524"></a>

## cv::detail::OpaqueRef::wref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 273 · function

```
T & cv::detail::OpaqueRef::wref()
```

Границы Ctags · строки 273–277

```
275 Вызывает check<T>()
276 Возвращает static_cast<OpaqueRefT<T>&>(*m_ref).wref()
```

<a id="sym-713525"></a>

## cv::detail::OpaqueRef::rref

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 279 · function

```
const T & cv::detail::OpaqueRef::rref() const
```

Границы Ctags · строки 279–283

```
281 Вызывает check<T>()
282 Возвращает static_cast<OpaqueRefT<T>&>(*m_ref).rref()
```

<a id="sym-713526"></a>

## cv::detail::OpaqueRef::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 285 · function

```
void cv::detail::OpaqueRef::mov(OpaqueRef & v)
```

Передаёт управление m_ref->mov с аргументами *v.m_ref. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает m_ref->mov(*v.m_ref)
```

<a id="sym-713527"></a>

## cv::detail::OpaqueRef::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 290 · function

```
cv::GOpaqueDesc cv::detail::OpaqueRef::descr_of() const
```

AST · строки 290–293

```
292 Возвращает m_ref->m_desc
```

<a id="sym-713528"></a>

## cv::detail::OpaqueRef::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 296 · function

```
const void * cv::detail::OpaqueRef::ptr() const
```

Возвращает результат m_ref->ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает m_ref->ptr()
```

<a id="sym-713529"></a>

## cv::detail::OpaqueRef::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 299 · function

```
OpaqueRef & cv::detail::OpaqueRef::operator =(const cv::util::any & a)
```

Границы Ctags · строки 299–303

```
301 Вызывает m_ref->set(a)
302 Возвращает *this
```

<a id="sym-713530"></a>

## cv::GOpaque::GOpaque

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 341 · function

```
cv::GOpaque::GOpaque()
```

Передаёт управление putDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 341–341

```
341 Вызывает putDetails()
```

<a id="sym-713531"></a>

## cv::GOpaque::GOpaque

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 344 · function

```
cv::GOpaque::GOpaque(detail::GOpaqueU && ref)
```

AST · строки 344–345

```
345 Инициализирует — : m_ref(ref)
345 Вызывает putDetails()
```

<a id="sym-713532"></a>

## cv::GOpaque::strip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 348 · function

```
detail::GOpaqueU cv::GOpaque::strip() const
```

AST · строки 348–350

```
349 Возвращает m_ref
```

<a id="sym-713533"></a>

## cv::GOpaque::Ctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 352 · function

```
void cv::GOpaque::Ctor(detail::OpaqueRef & ref)
```

AST · строки 352–354

```
353 Вызывает ref.reset<HT>()
```

<a id="sym-713534"></a>

## cv::GOpaque::putDetails

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gopaque.hpp, строка 356 · function

```
void cv::GOpaque::putDetails()
```

AST · строки 356–360

```
357 Вызывает m_ref.setConstructFcn(&Ctor)
358 Вызывает m_ref.specifyType<HT>()
359 Вызывает m_ref.storeKind<HT>()
```

<a id="sym-713535"></a>

## cv::detail::packArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 49 · function

```
GProtoArgs cv::detail::packArgs(Ts...args)
```

AST · строки 49–52

```
51 Возвращает GProtoArgs{ GProtoArg(wrap_gapi_helper<Ts>::wrap(args))... }
```

<a id="sym-713536"></a>

## cv::GIOProtoArgs::GIOProtoArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 61 · prototype

```
cv::GIOProtoArgs::GIOProtoArgs()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713537"></a>

## cv::GIOProtoArgs::GIOProtoArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 62 · function

```
cv::GIOProtoArgs::GIOProtoArgs(const GProtoArgs & args)
```

AST · строки 62–62

```
62 Инициализирует — : m_args(args)
62 Пустое тело функции.
```

<a id="sym-713538"></a>

## cv::GIOProtoArgs::GIOProtoArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 63 · function

```
cv::GIOProtoArgs::GIOProtoArgs(GProtoArgs && args)
```

AST · строки 63–63

```
63 Инициализирует — : m_args(std::move(args))
63 Пустое тело функции.
```

<a id="sym-713539"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 82 · function

```
cv::GIOProtoArgs<Tg> & cv::operator +=(cv::GIOProtoArgs<Tg> & lhs,const cv::GIOProtoArgs<Tg> & rhs)
```

Границы Ctags · строки 82–87

```
84 Вызывает lhs.m_args.reserve(lhs.m_args.size() + rhs.m_args.size())
85 Вызывает lhs.m_args.insert(lhs.m_args.end(), rhs.m_args.begin(), rhs.m_args.end())
86 Возвращает lhs
```

<a id="sym-713540"></a>

## cv::GIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 96 · function

```
GProtoInputArgs cv::GIn(Ts &&...ts)
```

AST · строки 96–99

```
98 Возвращает GProtoInputArgs(detail::packArgs(std::forward<Ts>(ts)...))
```

<a id="sym-713541"></a>

## cv::GOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 101 · function

```
GProtoOutputArgs cv::GOut(Ts &&...ts)
```

AST · строки 101–104

```
103 Возвращает GProtoOutputArgs(detail::packArgs(std::forward<Ts>(ts)...))
```

<a id="sym-713542"></a>

## cv::detail::getGOut_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 111 · function

```
GProtoOutputArgs cv::detail::getGOut_impl(const std::tuple<Ts...> & ts,detail::Seq<Indexes...>)
```

AST · строки 111–114

```
113 Возвращает GProtoOutputArgs{ detail::packArgs(std::get<Indexes>(ts)...)}
```

<a id="sym-713543"></a>

## cv::GOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 117 · function

```
GProtoOutputArgs cv::GOut(const std::tuple<Ts...> & ts)
```

AST с фрагментами · строки 117–121

```
120 Возвращает detail::getGOut_impl(ts, typename detail::MkSeq<sizeof...(Ts)>::type())
```

<a id="sym-713544"></a>

## cv::GOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 124 · function

```
GProtoOutputArgs cv::GOut(std::tuple<Ts...> && ts)
```

AST с фрагментами · строки 124–128

```
127 Возвращает detail::getGOut_impl(ts, typename detail::MkSeq<sizeof...(Ts)>::type())
```

<a id="sym-713545"></a>

## cv::value_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 133 · prototype

```
GRunArg cv::value_of(const GOrigin & origin)
```

Комментарий исходника

```
Extract run-time arguments from node origin
Can be used to extract constant values associated with G-objects
(like GScalar) at graph construction time
```

<a id="sym-713546"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 137 · prototype

```
GMetaArg GAPI_EXPORTS cv::descr_of(const GRunArg & arg)
```

Комментарий исходника

```
Transform run-time computation arguments into a collection of metadata
extracted from that arguments
```

<a id="sym-713547"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 138 · prototype

```
GMetaArgs GAPI_EXPORTS cv::descr_of(const GRunArgs & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-713548"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 142 · prototype

```
GMetaArg GAPI_EXPORTS cv::descr_of(const GRunArgP & argp)
```

Комментарий исходника

```
Transform run-time operation result argument into metadata extracted from that argument
Used to compare the metadata, which generated at compile time with the metadata result operation in run time
```

<a id="sym-713549"></a>

## cv::can_describe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 145 · prototype

```
bool GAPI_EXPORTS cv::can_describe(const GMetaArg & meta,const GRunArg & arg)
```

Комментарий исходника

```
Checks if run-time computation argument can be described by metadata
```

<a id="sym-713550"></a>

## cv::can_describe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 146 · prototype

```
bool GAPI_EXPORTS cv::can_describe(const GMetaArgs & metas,const GRunArgs & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-713551"></a>

## cv::can_describe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 151 · prototype

```
bool GAPI_EXPORTS cv::can_describe(const GMetaArg & meta,const GRunArgP & argp)
```

Комментарий исходника

```
Checks if run-time computation result argument can be described by metadata.
Used to check if the metadata generated at compile time
coincides with output arguments passed to computation in cpu and ocl backends
```

<a id="sym-713552"></a>

## cv::validate_input_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 154 · prototype

```
void GAPI_EXPORTS cv::validate_input_arg(const GRunArg & arg)
```

Комментарий исходника

```
Validates input arguments
```

<a id="sym-713553"></a>

## cv::validate_input_args

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gproto.hpp, строка 155 · prototype

```
void GAPI_EXPORTS cv::validate_input_args(const GRunArgs & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-713554"></a>

## cv::GScalar::GScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 52 · prototype

```
GAPI_WRAP cv::GScalar::GScalar()
```

Комментарий исходника

```
@brief Constructs an empty GScalar

Normally, empty G-API data objects denote a starting point of
the graph. When an empty GScalar is assigned to a result of some
operation, it obtains a functional link to this operation (and
is not empty anymore).
```

<a id="sym-713555"></a>

## cv::GScalar::GScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 70 · prototype

```
cv::GScalar::GScalar(const cv::Scalar & s)
```

Комментарий исходника

```
@brief Constructs a value-initialized GScalar

In contrast with GMat (which can be either an explicit graph input
or a result of some operation), GScalars may have their values
be associated at graph construction time. It is useful when
some operation has a GScalar input which doesn't change during
the program execution, and is set only once. In this case,
there is no need to declare such GScalar as a graph input.

@note The value of GScalar may be overwritten by assigning some
other GScalar to the object using `operator=` -- on the
assigment, the old GScalar value is discarded.

@param s a cv::Scalar value to associate with this GScalar object.
```

<a id="sym-713556"></a>

## cv::GScalar::GScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 78 · prototype

```
cv::GScalar::GScalar(cv::Scalar && s)
```

Комментарий исходника

```
@overload
@brief Constructs a value-initialized GScalar

@param s a cv::Scalar value to associate with this GScalar object.
```

<a id="sym-713557"></a>

## cv::GScalar::GScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 98 · prototype

```
cv::GScalar::GScalar(double v0)
```

Комментарий исходника

```
@overload
@brief Constructs a value-initialized GScalar

@param v0 A `double` value to associate with this GScalar. Note
 that only the first component of a four-component cv::Scalar is
 set to this value, with others remain zeros.

This constructor overload is not marked `explicit` and can be
used in G-API expression code like this:

@snippet samples/cpp/tutorial_code/gapi/doc_snippets/api_ref_snippets.cpp gscalar_implicit

Here operator+(GMat,GScalar) is used to wrap cv::gapi::addC()
and a value-initialized GScalar is created on the fly.

@overload
```

<a id="sym-713558"></a>

## cv::GScalar::GScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 101 · prototype

```
cv::GScalar::GScalar(const GNode & n,std::size_t out)
```

Комментарий исходника

```
@private
```

<a id="sym-713559"></a>

## cv::GScalar::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 103 · prototype

```
GOrigin & cv::GScalar::priv()
```

Комментарий исходника

```
@private
```

<a id="sym-713560"></a>

## cv::GScalar::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 105 · prototype

```
const GOrigin & cv::GScalar::priv() const
```

Комментарий исходника

```
@private
```

<a id="sym-713561"></a>

## cv::GScalarDesc::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 121 · function

```
bool cv::GScalarDesc::operator ==(const GScalarDesc &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-713562"></a>

## cv::GScalarDesc::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 126 · function

```
bool cv::GScalarDesc::operator !=(const GScalarDesc & rhs) const
```

AST · строки 126–129

```
128 Возвращает !(*this == rhs)
```

<a id="sym-713563"></a>

## cv::empty_scalar_desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 132 · function

```
GAPI_EXPORTS_W GScalarDesc cv::empty_scalar_desc()
```

Возвращает результат GScalarDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GScalarDesc()
```

<a id="sym-713564"></a>

## cv::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 134 · prototype

```
GAPI_EXPORTS GScalarDesc cv::descr_of(const cv::Scalar & scalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-713565"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gscalar.hpp, строка 136 · prototype

```
std::ostream & cv::operator <<(std::ostream & os,const cv::GScalarDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-713566"></a>

## cv::detail::OptRef::OptHolder::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 35 · prototype

```
void cv::detail::OptRef::OptHolder::mov(RefHolder & h)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713567"></a>

## cv::detail::OptRef::OptHolder::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 36 · prototype

```
void cv::detail::OptRef::OptHolder::reset()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713568"></a>

## cv::detail::OptRef::OptHolder::~OptHolder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 37 · prototype

```
cv::detail::OptRef::OptHolder::~OptHolder()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713569"></a>

## cv::detail::OptRef::Holder::Holder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 43 · function

```
cv::detail::OptRef::Holder::Holder(cv::optional<T> & opt)
```

AST · строки 43–44

```
43 Инициализирует — : m_opt_ref(std::ref(opt))
43 Пустое тело функции.
```

<a id="sym-713570"></a>

## cv::detail::OptRef::Holder::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 45 · function

```
void cv::detail::OptRef::Holder::mov(RefHolder & h)
```

AST · строки 45–48

```
46 Операция — using U = typename wref_spec<T>::type;
47 Записывает в m_opt_ref.get() значение cv::util::make_optional(std::move(h.template wref<U>()))
```

<a id="sym-713571"></a>

## cv::detail::OptRef::Holder::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 49 · function

```
void cv::detail::OptRef::Holder::reset()
```

AST · строки 49–51

```
50 Вызывает m_opt_ref.get().reset()
```

<a id="sym-713572"></a>

## cv::detail::OptRef::OptRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 54 · function

```
cv::detail::OptRef::OptRef(cv::optional<T> & t)
```

AST · строки 54–54

```
54 Инициализирует — : m_opt{new Holder<T>(t)}
54 Пустое тело функции.
```

<a id="sym-713573"></a>

## cv::detail::OptRef::mov

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 55 · function

```
void cv::detail::OptRef::mov(RefHolder & h)
```

Передаёт управление m_opt->mov с аргументами h. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает m_opt->mov(h)
```

<a id="sym-713574"></a>

## cv::detail::OptRef::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 56 · function

```
void cv::detail::OptRef::reset()
```

Передаёт управление m_opt->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает m_opt->reset()
```

<a id="sym-713575"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 87 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<T> & arg)
```

AST · строки 87–90

```
89 Возвращает GOptRunArgP{OptionalOpaqueRef(arg)}
```

<a id="sym-713576"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 92 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<std::vector<T>> & arg)
```

AST · строки 92–94

```
93 Возвращает GOptRunArgP{OptionalVectorRef(arg)}
```

<a id="sym-713577"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 96 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<cv::Mat> & m)
```

AST · строки 96–98

```
97 Возвращает GOptRunArgP{&m}
```

<a id="sym-713578"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 100 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<cv::RMat> & m)
```

AST · строки 100–102

```
101 Возвращает GOptRunArgP{&m}
```

<a id="sym-713579"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 104 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<cv::MediaFrame> & f)
```

AST · строки 104–106

```
105 Возвращает GOptRunArgP{&f}
```

<a id="sym-713580"></a>

## cv::detail::wrap_opt_arg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 108 · function

```
GOptRunArgP cv::detail::wrap_opt_arg(optional<cv::Scalar> & s)
```

AST · строки 108–110

```
109 Возвращает GOptRunArgP{&s}
```

<a id="sym-713581"></a>

## cv::gout

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 118 · function

```
GOptRunArgsP cv::gout(optional<T> & arg,optional<Ts> &...args)
```

AST · строки 118–121

```
120 Возвращает GOptRunArgsP{ detail::wrap_opt_arg(arg), detail::wrap_opt_arg(args)... }
```

<a id="sym-713582"></a>

## cv::GStreamingCompiled::GStreamingCompiled

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 159 · prototype

```
GAPI_WRAP cv::GStreamingCompiled::GStreamingCompiled()
```

Реализация для этой записи пока не установлена.

<a id="sym-713583"></a>

## cv::GStreamingCompiled::setSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 202 · prototype

```
void cv::GStreamingCompiled::setSource(GRunArgs && ins)
```

Комментарий исходника

```
@brief Specify the input data to GStreamingCompiled for
processing, a generic version.

Use gin() to create an input parameter vector.

Input vectors must have the same number of elements as defined
in the cv::GComputation protocol (at the moment of its
construction). Shapes of elements also must conform to protocol
(e.g. cv::Mat needs to be passed where cv::GMat has been
declared as input, and so on). Run-time exception is generated
on type mismatch.

In contrast with regular GCompiled, user can also pass an
object of type GVideoCapture for a GMat parameter of the parent
GComputation.  The compiled pipeline will start fetching data
from that GVideoCapture and feeding it into the
pipeline. Pipeline stops when a GVideoCapture marks end of the
stream (or when stop() is called).

Passing a regular Mat for a GMat parameter makes it "infinite"
source -- pipeline may run forever feeding with this Mat until
stopped explicitly.

Currently only a single GVideoCapture is supported as input. If
the parent GComputation is declared with multiple input GMat's,
one of those can be specified as GVideoCapture but all others
must be regular Mat objects.

Throws if pipeline is already running. Use stop() and then
setSource() to run the graph on a new video stream.

@note This method is not thread-safe (with respect to the user
side) at the moment. Protect the access if
start()/stop()/setSource() may be called on the same object in
multiple threads in your application.

@param ins vector of inputs to process.
@sa gin
```

<a id="sym-713584"></a>

## cv::GStreamingCompiled::setSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 205 · prototype

```
GAPI_WRAP void cv::GStreamingCompiled::setSource(const cv::detail::ExtractArgsCallback & callback)
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-713585"></a>

## cv::GStreamingCompiled::setSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 218 · prototype

```
void cv::GStreamingCompiled::setSource(const gapi::wip::IStreamSource::Ptr & s)
```

Комментарий исходника

```
@brief Specify an input video stream for a single-input
computation pipeline.

Throws if pipeline is already running. Use stop() and then
setSource() to run the graph on a new video stream.

@overload
@param s a shared pointer to IStreamSource representing the
input video stream.
```

<a id="sym-713586"></a>

## cv::GStreamingCompiled::setSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 232 · function

```
void cv::GStreamingCompiled::setSource(Args &&...args)
```

AST · строки 232–234

```
233 Вызывает setSource(cv::gapi::wip::make_src<T>(std::forward<Args>(args)...))
```

<a id="sym-713587"></a>

## cv::GStreamingCompiled::start

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 251 · prototype

```
GAPI_WRAP void cv::GStreamingCompiled::start()
```

Комментарий исходника

```
@brief Start the pipeline execution.

Use pull()/try_pull() to obtain data. Throws an exception if
a video source was not specified.

setSource() must be called first, even if the pipeline has been
working already and then stopped (explicitly via stop() or due
stream completion)

@note This method is not thread-safe (with respect to the user
side) at the moment. Protect the access if
start()/stop()/setSource() may be called on the same object in
multiple threads in your application.
```

<a id="sym-713588"></a>

## cv::GStreamingCompiled::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 273 · prototype

```
bool cv::GStreamingCompiled::pull(cv::GRunArgsP && outs)
```

Комментарий исходника

```
@brief Get the next processed frame from the pipeline.

Use gout() to create an output parameter vector.

Output vectors must have the same number of elements as defined
in the cv::GComputation protocol (at the moment of its
construction). Shapes of elements also must conform to protocol
(e.g. cv::Mat needs to be passed where cv::GMat has been
declared as output, and so on). Run-time exception is generated
on type mismatch.

This method writes new data into objects passed via output
vector.  If there is no data ready yet, this method blocks. Use
try_pull() if you need a non-blocking version.

@param outs vector of output parameters to obtain.
@return true if next result has been obtained,
   false marks end of the stream.
```

<a id="sym-713589"></a>

## cv::GStreamingCompiled::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 277 · prototype

```
GAPI_WRAP std::tuple<bool,cv::util::variant<cv::GRunArgs,cv::GOptRunArgs>> cv::GStreamingCompiled::pull()
```

Комментарий исходника

```
NB: Used from python
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-713590"></a>

## cv::GStreamingCompiled::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 315 · prototype

```
bool cv::GStreamingCompiled::pull(cv::GOptRunArgsP && outs)
```

Комментарий исходника

```
@brief Get some next available data from the pipeline.

This method takes a vector of cv::optional object. An object is
assigned to some value if this value is available (ready) at
the time of the call, and resets the object to empty() if it is
not.

This is a blocking method which guarantees that some data has
been written to the output vector on return.

Using this method only makes sense if the graph has
desynchronized parts (see cv::gapi::desync). If there is no
desynchronized parts in the graph, the behavior of this
method is identical to the regular pull() (all data objects are
produced synchronously in the output vector).

Use gout() to create an output parameter vector.

Output vectors must have the same number of elements as defined
in the cv::GComputation protocol (at the moment of its
construction). Shapes of elements also must conform to protocol
(e.g. cv::optional<cv::Mat> needs to be passed where cv::GMat
has been declared as output, and so on). Run-time exception is
generated on type mismatch.

This method writes new data into objects passed via output
vector.  If there is no data ready yet, this method blocks. Use
try_pull() if you need a non-blocking version.

@param outs vector of output parameters to obtain.
@return true if next result has been obtained,
   false marks end of the stream.

@sa cv::gapi::desync
```

<a id="sym-713591"></a>

## cv::GStreamingCompiled::try_pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 329 · prototype

```
bool cv::GStreamingCompiled::try_pull(cv::GRunArgsP && outs)
```

Комментарий исходника

```
@brief Try to get the next processed frame from the pipeline.

Use gout() to create an output parameter vector.

This method writes new data into objects passed via output
vector.  If there is no data ready yet, the output vector
remains unchanged and false is returned.

@return true if data has been obtained, and false if it was
   not. Note: false here doesn't mark the end of the stream.
```

<a id="sym-713592"></a>

## cv::GStreamingCompiled::stop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 339 · prototype

```
GAPI_WRAP void cv::GStreamingCompiled::stop()
```

Комментарий исходника

```
@brief Stop (abort) processing the pipeline.

Note - it is not pause but a complete stop. Calling start()
will cause G-API to start processing the stream from the early beginning.

Throws if the pipeline is not running.
```

<a id="sym-713593"></a>

## cv::GStreamingCompiled::running

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 351 · prototype

```
GAPI_WRAP bool cv::GStreamingCompiled::running() const
```

Комментарий исходника

```
@brief Test if the pipeline is running.

@note This method is not thread-safe (with respect to the user
side) at the moment. Protect the access if
start()/stop()/setSource() may be called on the same object in
multiple threads in your application.

@return true if the current stream is not over yet.
```

<a id="sym-713594"></a>

## cv::GStreamingCompiled::priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 354 · prototype

```
Priv & cv::GStreamingCompiled::priv()
```

Комментарий исходника

```
@private
```

<a id="sym-713595"></a>

## cv::GStreamingCompiled::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 361 · prototype

```
cv::GStreamingCompiled::operator bool() const
```

Комментарий исходника

```
@brief Check if compiled object is valid (non-empty)

@return true if the object is runnable (valid), false otherwise
```

<a id="sym-713596"></a>

## cv::GStreamingCompiled::metas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 372 · prototype

```
const GMetaArgs & cv::GStreamingCompiled::metas() const
```

Комментарий исходника

```
@brief Vector of metadata this graph was compiled for.

@return Unless _reshape_ is not supported, return value is the
same vector which was passed to cv::GComputation::compile() to
produce this compiled object. Otherwise, it is the latest
metadata vector passed to reshape() (if that call was
successful).
```

<a id="sym-713597"></a>

## cv::GStreamingCompiled::outMetas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 385 · prototype

```
const GMetaArgs & cv::GStreamingCompiled::outMetas() const
```

Комментарий исходника

```
@brief Vector of metadata descriptions of graph outputs

@return vector with formats/resolutions of graph's output
objects, auto-inferred from input metadata vector by
operations which form this computation.

@note GCompiled objects produced from the same
cv::GComputiation graph with different input metas may return
different values in this vector.
```

<a id="sym-713598"></a>

## cv::gapi::streaming::queue_capacity::queue_capacity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 412 · function

```
GAPI_WRAP cv::gapi::streaming::queue_capacity::queue_capacity(size_t cap=1)
```

AST · строки 412–412

```
412 Инициализирует — : capacity(cap)
412 Пустое тело функции.
```

<a id="sym-713599"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gstreaming.hpp, строка 424 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 424–424

```
424 Возвращает "gapi.queue_capacity"
```

<a id="sym-713600"></a>

## cv::GTransform::GTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtransform.hpp, строка 34 · function

```
cv::GTransform::GTransform(const std::string & d,const F & p,const F & s)
```

AST · строки 34–34

```
34 Инициализирует — : description(d), pattern(p), substitute(s)
34 Пустое тело функции.
```

<a id="sym-713601"></a>

## cv::detail::TransHelper::invoke

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtransform.hpp, строка 47 · function

```
GComputation cv::detail::TransHelper::invoke(Callable f,Seq<IIs...>,Seq<OIs...>)
```

AST · строки 47–53

```
49 Объявляет — const std::tuple<Ins...> ins;
50 Объявляет — const auto r = tuple_wrap_helper<Out>::get(f(std::get<IIs>(ins)...));
51 Возвращает GComputation(cv::GIn(std::get<IIs>(ins)...), cv::GOut(std::get<OIs>(r)...))
```

<a id="sym-713602"></a>

## cv::detail::TransHelper::get_pattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtransform.hpp, строка 55 · function

```
GComputation cv::detail::TransHelper::get_pattern()
```

AST с фрагментами · строки 55–59

```
57 Возвращает invoke(K::pattern, typename MkSeq<sizeof...(Ins)>::type(), typename MkSeq<std::tuple_size<typename tuple_wrap_helper<Out>::type>::value>::type())
```

<a id="sym-713603"></a>

## cv::detail::TransHelper::get_substitute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtransform.hpp, строка 60 · function

```
GComputation cv::detail::TransHelper::get_substitute()
```

AST с фрагментами · строки 60–64

```
62 Возвращает invoke(K::substitute, typename MkSeq<sizeof...(Ins)>::type(), typename MkSeq<std::tuple_size<typename tuple_wrap_helper<Out>::type>::value>::type())
```

<a id="sym-713604"></a>

## cv::GTransformImpl::transformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtransform.hpp, строка 80 · function

```
GTransform cv::GTransformImpl::transformation()
```

AST · строки 80–83

```
82 Возвращает GTransform(K::descr(), &K::get_pattern, &K::get_substitute)
```

<a id="sym-713605"></a>

## cv::detail::GTypeTraits::wrap_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 101 · function

```
cv::detail::GArrayU cv::detail::GTypeTraits::wrap_value(const cv::GArray<T> & t)
```

Возвращает результат t.strip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает t.strip()
```

<a id="sym-713606"></a>

## cv::detail::GTypeTraits::wrap_in

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 102 · function

```
cv::detail::VectorRef cv::detail::GTypeTraits::wrap_in(const std::vector<T> & t)
```

Возвращает результат detail::VectorRef с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает detail::VectorRef(t)
```

<a id="sym-713607"></a>

## cv::detail::GTypeTraits::wrap_out

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 103 · function

```
cv::detail::VectorRef cv::detail::GTypeTraits::wrap_out(std::vector<T> & t)
```

Возвращает результат detail::VectorRef с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает detail::VectorRef(t)
```

<a id="sym-713608"></a>

## cv::detail::GTypeTraits::wrap_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 112 · function

```
cv::detail::GOpaqueU cv::detail::GTypeTraits::wrap_value(const cv::GOpaque<T> & t)
```

Возвращает результат t.strip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает t.strip()
```

<a id="sym-713609"></a>

## cv::detail::GTypeTraits::wrap_in

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 113 · function

```
cv::detail::OpaqueRef cv::detail::GTypeTraits::wrap_in(const T & t)
```

Возвращает результат detail::OpaqueRef с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает detail::OpaqueRef(t)
```

<a id="sym-713610"></a>

## cv::detail::GTypeTraits::wrap_out

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 114 · function

```
cv::detail::OpaqueRef cv::detail::GTypeTraits::wrap_out(T & t)
```

Возвращает результат detail::OpaqueRef с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает detail::OpaqueRef(t)
```

<a id="sym-713611"></a>

## cv::detail::has_custom_wrap::test

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 122 · prototype

```
std::true_type cv::detail::has_custom_wrap::test(check<C,decltype(& GTypeTraits<C>::wrap_value) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-713612"></a>

## cv::detail::has_custom_wrap::test

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 123 · prototype

```
std::false_type cv::detail::has_custom_wrap::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-713613"></a>

## cv::detail::WrapValue::wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 181 · function

```
std::remove_reference<T>::type cv::detail::WrapValue::wrap(const T & t)
```

AST · строки 181–185

```
184 Возвращает static_cast<typename std::remove_reference<T>::type>(t)
```

<a id="sym-713614"></a>

## cv::detail::WrapValue::wrap_in

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 187 · function

```
U cv::detail::WrapValue::wrap_in(const U & u)
```

AST · строки 187–187

```
187 Возвращает u
```

<a id="sym-713615"></a>

## cv::detail::WrapValue::wrap_out

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 188 · function

```
U * cv::detail::WrapValue::wrap_out(U & u)
```

Применяет унарный оператор & к u и возвращает результат.

AST · строки 188–188

```
188 Возвращает &u
```

<a id="sym-713616"></a>

## cv::detail::WrapValue::wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 192 · function

```
decltype(GTypeTraits<T>::wrap_value (t)) cv::detail::WrapValue::wrap(const T & t)
```

AST · строки 192–195

```
194 Возвращает GTypeTraits<T>::wrap_value(t)
```

<a id="sym-713617"></a>

## cv::detail::WrapValue::wrap_in

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 196 · function

```
GTypeTraits<T>::strip_type cv::detail::WrapValue::wrap_in(const U & u)
```

AST · строки 196–202

```
198 Операция — static_assert(!(cv::detail::has_gshape<GTypeTraits<U>>::value || cv::detail::contains<typename std::decay<U>::type, GAPI_OWN_TYPES_LIST>::value), "gin/gout must not be used with G* classes or cv::gapi::own::*");
201 Возвращает GTypeTraits<T>::wrap_in(u)
```

<a id="sym-713618"></a>

## cv::detail::WrapValue::wrap_out

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 203 · function

```
GTypeTraits<T>::strip_type cv::detail::WrapValue::wrap_out(U & u)
```

AST · строки 203–209

```
205 Операция — static_assert(!(cv::detail::has_gshape<GTypeTraits<U>>::value || cv::detail::contains<typename std::decay<U>::type, GAPI_OWN_TYPES_LIST>::value), "gin/gout must not be used with G* classses or cv::gapi::own::*");
208 Возвращает GTypeTraits<T>::wrap_out(u)
```

<a id="sym-713619"></a>

## cv::detail::GObtainCtor::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 229 · function

```
HostCtor cv::detail::GObtainCtor::get()
```

AST · строки 229–229

```
229 Возвращает HostCtor{}
```

<a id="sym-713620"></a>

## cv::detail::GObtainCtor::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 232 · function

```
HostCtor cv::detail::GObtainCtor::get()
```

AST · строки 232–232

```
232 Возвращает HostCtor{ConstructVec{&GArray<T>::VCtor}}
```

<a id="sym-713621"></a>

## cv::detail::GObtainCtor::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtype_traits.hpp, строка 235 · function

```
HostCtor cv::detail::GObtainCtor::get()
```

AST · строки 235–235

```
235 Возвращает HostCtor{ConstructOpaque{&GOpaque<T>::Ctor}}
```

<a id="sym-713622"></a>

## cv::detail::make_default

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 42 · function

```
decltype(T{}) cv::detail::make_default()
```

AST · строки 42–42

```
42 Возвращает {}
```

<a id="sym-713623"></a>

## cv::GComputationT::GCompiledT::GCompiledT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 100 · function

```
cv::GComputationT::GCompiledT::GCompiledT(const cv::GCompiled & comp)
```

AST · строки 100–100

```
100 Инициализирует — : m_comp(comp)
100 Пустое тело функции.
```

<a id="sym-713624"></a>

## cv::GComputationT::GCompiledT::GCompiledT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 103 · function

```
cv::GComputationT::GCompiledT::GCompiledT()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-713625"></a>

## cv::GComputationT::GCompiledT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 105 · function

```
void cv::GComputationT::GCompiledT::operator ()(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> & outArg)
```

AST · строки 105–109

```
108 Вызывает m_comp(cv::gin(inArgs...), cv::gout(outArg))
```

<a id="sym-713626"></a>

## cv::GComputationT::GCompiledT::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 111 · function

```
cv::GComputationT::GCompiledT::operator bool() const
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<bool>(m_comp)
```

<a id="sym-713627"></a>

## cv::GComputationT::capture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 120 · function

```
Captured cv::GComputationT::capture(const Gen & g,Args...args)
```

AST · строки 120–123

```
122 Возвращает Captured(g(args...), cv::GIn(args...))
```

<a id="sym-713628"></a>

## cv::GComputationT::GComputationT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 129 · function

```
cv::GComputationT::GComputationT(const Gen & generator)
```

AST · строки 129–134

```
130 Инициализирует — : m_capture(capture(generator, detail::make_default<Args>()...)) , m_comp(cv::GProtoInputArgs(std::move(m_capture.second)), cv::GOut(m_capture.first))
133 Пустое тело функции.
```

<a id="sym-713629"></a>

## cv::GComputationT::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 136 · function

```
void cv::GComputationT::apply(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> & outArg,GCompileArgs && args)
```

AST · строки 136–141

```
140 Вызывает m_comp.apply(cv::gin(inArgs...), cv::gout(outArg), std::move(args))
```

<a id="sym-713630"></a>

## cv::GComputationT::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 143 · function

```
void cv::GComputationT::apply(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> & outArg)
```

AST · строки 143–147

```
146 Вызывает apply(inArgs..., outArg, GCompileArgs())
```

<a id="sym-713631"></a>

## cv::GComputationT::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 150 · function

```
GCompiledT cv::GComputationT::compile(detail::ProtoToMetaT<Args>...inDescs)
```

AST · строки 150–154

```
152 Объявляет — GMetaArgs inMetas = { GMetaArg(inDescs)... };
153 Возвращает GCompiledT(m_comp.compile(std::move(inMetas), GCompileArgs()))
```

<a id="sym-713632"></a>

## cv::GComputationT::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 156 · function

```
GCompiledT cv::GComputationT::compile(detail::ProtoToMetaT<Args>...inDescs,GCompileArgs && args)
```

AST · строки 156–160

```
158 Объявляет — GMetaArgs inMetas = { GMetaArg(inDescs)... };
159 Возвращает GCompiledT(m_comp.compile(std::move(inMetas), std::move(args)))
```

<a id="sym-713633"></a>

## cv::GComputationT::GCompiledT::GCompiledT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 175 · function

```
cv::GComputationT::GCompiledT::GCompiledT(const cv::GCompiled & comp)
```

AST · строки 175–175

```
175 Инициализирует — : m_comp(comp)
175 Пустое тело функции.
```

<a id="sym-713634"></a>

## cv::GComputationT::GCompiledT::GCompiledT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 178 · function

```
cv::GComputationT::GCompiledT::GCompiledT()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-713635"></a>

## cv::GComputationT::GCompiledT::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 180 · function

```
void cv::GComputationT::GCompiledT::operator ()(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> &...outArgs)
```

AST · строки 180–184

```
183 Вызывает m_comp(cv::gin(inArgs...), cv::gout(outArgs...))
```

<a id="sym-713636"></a>

## cv::GComputationT::GCompiledT::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 186 · function

```
cv::GComputationT::GCompiledT::operator bool() const
```

Границы Ctags · строки 186–189

```
188 Возвращает static_cast<bool>(m_comp)
```

<a id="sym-713637"></a>

## cv::GComputationT::capture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 196 · function

```
Captured cv::GComputationT::capture(GProtoArgs && args,const std::tuple<R...> & rr,detail::Seq<IIs...>)
```

AST · строки 196–199

```
198 Возвращает Captured(cv::GOut(std::get<IIs>(rr)...).m_args, args)
```

<a id="sym-713638"></a>

## cv::GComputationT::capture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 201 · function

```
Captured cv::GComputationT::capture(const Gen & g,Args...args)
```

AST с фрагментами · строки 201–204

```
203 Возвращает capture(cv::GIn(args...).m_args, g(args...), typename detail::MkSeq<sizeof...(R)>::type())
```

<a id="sym-713639"></a>

## cv::GComputationT::GComputationT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 210 · function

```
cv::GComputationT::GComputationT(const Gen & generator)
```

AST · строки 210–215

```
211 Инициализирует — : m_capture(capture(generator, detail::make_default<Args>()...)) , m_comp(cv::GProtoInputArgs(std::move(m_capture.second)), cv::GProtoOutputArgs(std::move(m_capture.first)))
214 Пустое тело функции.
```

<a id="sym-713640"></a>

## cv::GComputationT::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 217 · function

```
void cv::GComputationT::apply(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> &...outArgs,GCompileArgs && args)
```

AST · строки 217–222

```
221 Вызывает m_comp.apply(cv::gin(inArgs...), cv::gout(outArgs...), std::move(args))
```

<a id="sym-713641"></a>

## cv::GComputationT::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 224 · function

```
void cv::GComputationT::apply(detail::ProtoToParamT<Args>...inArgs,detail::ProtoToParamT<R> &...outArgs)
```

AST · строки 224–228

```
227 Вызывает apply(inArgs..., outArgs..., GCompileArgs())
```

<a id="sym-713642"></a>

## cv::GComputationT::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 231 · function

```
GCompiledT cv::GComputationT::compile(detail::ProtoToMetaT<Args>...inDescs)
```

AST · строки 231–235

```
233 Объявляет — GMetaArgs inMetas = { GMetaArg(inDescs)... };
234 Возвращает GCompiledT(m_comp.compile(std::move(inMetas), GCompileArgs()))
```

<a id="sym-713643"></a>

## cv::GComputationT::compile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/gtyped.hpp, строка 237 · function

```
GCompiledT cv::GComputationT::compile(detail::ProtoToMetaT<Args>...inDescs,GCompileArgs && args)
```

AST · строки 237–241

```
239 Объявляет — GMetaArgs inMetas = { GMetaArg(inDescs)... };
240 Возвращает GCompiledT(m_comp.compile(std::move(inMetas), std::move(args)))
```

<a id="sym-713644"></a>

## __anon198e7b0d0111::validateFindingContoursMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 30 · function

```
void __anon198e7b0d0111::validateFindingContoursMeta(const int depth,const int chan,const int mode)
```

AST · строки 30–45

```
32 Вызывает GAPI_Assert(chan == 1)
33 Выбор ветви — switch (mode)
35   Ветка cv::RETR_CCOMP
36     Вызывает GAPI_Assert(depth == CV_8U || depth == CV_32S)
37     Выходит из ближайшего цикла или switch — break;
38   Ветка cv::RETR_FLOODFILL
39     Вызывает GAPI_Assert(depth == CV_32S)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Вызывает GAPI_Assert(depth == CV_8U)
43     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-713645"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 60 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,Mat,Point,Scalar,int,Scalar)
```

Возвращает результат in.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает in.withDepth(ddepth)
```

<a id="sym-713646"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 66 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,Mat,Mat,Point,Scalar,int,Scalar)
```

Возвращает результат in.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает in.withDepth(ddepth)
```

<a id="sym-713647"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 72 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,Size,Point,bool,int,Scalar)
```

Возвращает результат in.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает in.withDepth(ddepth)
```

<a id="sym-713648"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 78 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,Size,Point,int,Scalar)
```

AST · строки 78–80

```
79 Возвращает in
```

<a id="sym-713649"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 84 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,Size,double,double,int,Scalar)
```

AST · строки 84–86

```
85 Возвращает in
```

<a id="sym-713650"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 90 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int)
```

AST · строки 90–92

```
91 Возвращает in
```

<a id="sym-713651"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 96 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,Mat,Point,int,int,Scalar)
```

AST · строки 96–98

```
97 Возвращает in
```

<a id="sym-713652"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 102 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,Mat,Point,int,int,Scalar)
```

AST · строки 102–104

```
103 Возвращает in
```

<a id="sym-713653"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 109 · function

```
GMatDesc cv::gapi::imgproc::outMeta(const GMatDesc & in,MorphTypes,Mat,Point,int,BorderTypes,Scalar)
```

AST · строки 109–112

```
111 Возвращает in
```

<a id="sym-713654"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 116 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,int,int,int,double,double,int,Scalar)
```

Возвращает результат in.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает in.withDepth(ddepth)
```

<a id="sym-713655"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 122 · function

```
std::tuple<GMatDesc,GMatDesc> cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,int,int,double,double,int,Scalar)
```

AST · строки 122–124

```
123 Возвращает std::make_tuple(in.withDepth(ddepth), in.withDepth(ddepth))
```

<a id="sym-713656"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 129 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int ddepth,int,double,double,int)
```

Возвращает результат in.withDepth с аргументами ddepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает in.withDepth(ddepth)
```

<a id="sym-713657"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 136 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,int,double,double,int)
```

AST · строки 136–138

```
137 Возвращает in
```

<a id="sym-713658"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 142 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-713659"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 148 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,double,double,int,bool)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-713660"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 156 · function

```
GArrayDesc cv::gapi::imgproc::outMeta(GMatDesc,int,double,double,const Mat &,int,bool,double)
```

Возвращает результат empty_array_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает empty_array_desc()
```

<a id="sym-713661"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 166 · function

```
GArrayDesc cv::gapi::imgproc::outMeta(GMatDesc in,RetrMode mode,ContMethod,GOpaqueDesc)
```

AST · строки 166–170

```
168 Вызывает validateFindingContoursMeta(in.depth, in.chan, mode)
169 Возвращает empty_array_desc()
```

<a id="sym-713662"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 177 · function

```
GArrayDesc cv::gapi::imgproc::outMeta(GMatDesc in,RetrMode mode,ContMethod)
```

AST · строки 177–181

```
179 Вызывает validateFindingContoursMeta(in.depth, in.chan, mode)
180 Возвращает empty_array_desc()
```

<a id="sym-713663"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 188 · function

```
std::tuple<GArrayDesc,GArrayDesc> cv::gapi::imgproc::outMeta(GMatDesc in,RetrMode mode,ContMethod,GOpaqueDesc)
```

AST · строки 188–192

```
190 Вызывает validateFindingContoursMeta(in.depth, in.chan, mode)
191 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc())
```

<a id="sym-713664"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 200 · function

```
std::tuple<GArrayDesc,GArrayDesc> cv::gapi::imgproc::outMeta(GMatDesc in,RetrMode mode,ContMethod)
```

AST · строки 200–204

```
202 Вызывает validateFindingContoursMeta(in.depth, in.chan, mode)
203 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc())
```

<a id="sym-713665"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 209 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 209–222

```
210 Если (in.depth == CV_8U)
212   Вызывает GAPI_Assert(in.chan == 1)
214 Иначе
216   Вызывает GAPI_Assert (in.depth == CV_32S || in.depth == CV_32F)
217   Объявляет — int amount = detail::checkVector(in, 2u);
218   Вызывает GAPI_Assert(amount != -1 && "Input Mat can't be described as vector of 2-dimentional points")
221 Возвращает empty_gopaque_desc()
```

<a id="sym-713666"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 227 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает empty_gopaque_desc()
```

<a id="sym-713667"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 234 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–236

```
235 Возвращает empty_gopaque_desc()
```

<a id="sym-713668"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 241 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GMatDesc in,DistanceTypes,double,double,double)
```

AST · строки 241–246

```
242 Объявляет — int amount = detail::checkVector(in, 2u);
243 Вызывает GAPI_Assert(amount != -1 && "Input Mat can't be described as vector of 2-dimentional points")
245 Возвращает empty_gopaque_desc()
```

<a id="sym-713669"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 252 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает empty_gopaque_desc()
```

<a id="sym-713670"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 260 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает empty_gopaque_desc()
```

<a id="sym-713671"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 268 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает empty_gopaque_desc()
```

<a id="sym-713672"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 275 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GMatDesc in,int,double,double,double)
```

AST · строки 275–280

```
276 Объявляет — int amount = detail::checkVector(in, 3u);
277 Вызывает GAPI_Assert(amount != -1 && "Input Mat can't be described as vector of 3-dimentional points")
279 Возвращает empty_gopaque_desc()
```

<a id="sym-713673"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 286 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает empty_gopaque_desc()
```

<a id="sym-713674"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 294 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–296

```
295 Возвращает empty_gopaque_desc()
```

<a id="sym-713675"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 302 · function

```
GOpaqueDesc cv::gapi::imgproc::outMeta(GArrayDesc,DistanceTypes,double,double,double)
```

Возвращает результат empty_gopaque_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает empty_gopaque_desc()
```

<a id="sym-713676"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 308 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 308–310

```
309 Возвращает in
```

<a id="sym-713677"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 314 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 314–316

```
315 Возвращает in
```

<a id="sym-713678"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 320 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 320–322

```
321 Возвращает in
```

<a id="sym-713679"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 326 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 326–331

```
327 Вызывает GAPI_Assert(in.depth == CV_8U)
328 Вызывает GAPI_Assert(in.chan == 3)
329 Вызывает GAPI_Assert(in.size.height % 2 == 0)
330 Возвращает in.withType(in.depth, 1).withSize(Size(in.size.width, in.size.height * 3 / 2))
```

<a id="sym-713680"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 335 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 335–340

```
336 Вызывает GAPI_Assert(in.depth == CV_8U)
337 Вызывает GAPI_Assert(in.chan == 3)
338 Вызывает GAPI_Assert(in.size.height % 2 == 0)
339 Возвращает in.withType(in.depth, 1).withSize(Size(in.size.width, in.size.height * 3 / 2))
```

<a id="sym-713681"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 344 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 344–349

```
345 Вызывает GAPI_Assert(in.depth == CV_8U)
346 Вызывает GAPI_Assert(in.chan == 1)
347 Вызывает GAPI_Assert(in.size.height % 3 == 0)
348 Возвращает in.withType(in.depth, 3).withSize(Size(in.size.width, in.size.height * 2 / 3))
```

<a id="sym-713682"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 353 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 353–358

```
354 Вызывает GAPI_Assert(in.depth == CV_8U)
355 Вызывает GAPI_Assert(in.chan == 1)
356 Вызывает GAPI_Assert(in.size.height % 3 == 0)
357 Возвращает in.withType(in.depth, 3).withSize(Size(in.size.width, in.size.height * 2 / 3))
```

<a id="sym-713683"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 362 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in_y,GMatDesc in_uv)
```

AST · строки 362–371

```
363 Вызывает GAPI_Assert(in_y.chan == 1)
364 Вызывает GAPI_Assert(in_uv.chan == 2)
365 Вызывает GAPI_Assert(in_y.depth == CV_8U)
366 Вызывает GAPI_Assert(in_uv.depth == CV_8U)
368 Вызывает GAPI_Assert(in_y.size.width == 2 * in_uv.size.width)
369 Вызывает GAPI_Assert(in_y.size.height == 2 * in_uv.size.height)
370 Возвращает in_y.withType(CV_8U, 3)
```

<a id="sym-713684"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 375 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in_y,GMatDesc in_uv)
```

AST · строки 375–384

```
376 Вызывает GAPI_Assert(in_y.chan == 1)
377 Вызывает GAPI_Assert(in_uv.chan == 2)
378 Вызывает GAPI_Assert(in_y.depth == CV_8U)
379 Вызывает GAPI_Assert(in_uv.depth == CV_8U)
381 Вызывает GAPI_Assert(in_y.size.width == 2 * in_uv.size.width)
382 Вызывает GAPI_Assert(in_y.size.height == 2 * in_uv.size.height)
383 Возвращает in_y.withType(CV_8U, 3)
```

<a id="sym-713685"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 388 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 388–390

```
389 Возвращает in
```

<a id="sym-713686"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 394 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 394–396

```
395 Возвращает in
```

<a id="sym-713687"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 400 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 400–402

```
401 Возвращает in
```

<a id="sym-713688"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 406 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 406–408

```
407 Возвращает in
```

<a id="sym-713689"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 412 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

AST · строки 412–414

```
413 Возвращает in
```

<a id="sym-713690"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 418 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-713691"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 424 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in,float,float,float)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–426

```
425 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-713692"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 430 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc in)
```

Возвращает результат in.withType с аргументами CV_8U, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–432

```
431 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-713693"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 436 · function

```
cv::GMatDesc cv::gapi::imgproc::outMeta(cv::GMatDesc in)
```

Возвращает результат in.withType с аргументами CV_8U, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–438

```
437 Возвращает in.withType(CV_8U, 3)
```

<a id="sym-713694"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 442 · function

```
cv::GMatDesc cv::gapi::imgproc::outMeta(cv::GMatDesc in)
```

AST · строки 442–444

```
443 Возвращает in
```

<a id="sym-713695"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 448 · function

```
cv::GMatDesc cv::gapi::imgproc::outMeta(cv::GMatDesc in)
```

AST · строки 448–452

```
449 Вызывает GAPI_Assert(in.depth == CV_8U)
450 Вызывает GAPI_Assert(in.chan == 3)
451 Возвращает in.withType(in.depth, 2)
```

<a id="sym-713696"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 456 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc inY,GMatDesc inUV)
```

AST · строки 456–466

```
457 Вызывает GAPI_Assert(inY.depth == CV_8U)
458 Вызывает GAPI_Assert(inUV.depth == CV_8U)
459 Вызывает GAPI_Assert(inY.chan == 1)
460 Вызывает GAPI_Assert(inY.planar == false)
461 Вызывает GAPI_Assert(inUV.chan == 2)
462 Вызывает GAPI_Assert(inUV.planar == false)
463 Вызывает GAPI_Assert(inY.size.width == 2 * inUV.size.width)
464 Вызывает GAPI_Assert(inY.size.height == 2 * inUV.size.height)
465 Возвращает inY.withType(CV_8U, 3).asPlanar()
```

<a id="sym-713697"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 470 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc inY,GMatDesc inUV)
```

AST · строки 470–481

```
471 Вызывает GAPI_Assert(inY.depth == CV_8U)
472 Вызывает GAPI_Assert(inUV.depth == CV_8U)
473 Вызывает GAPI_Assert(inY.chan == 1)
474 Вызывает GAPI_Assert(inY.planar == false)
475 Вызывает GAPI_Assert(inUV.chan == 2)
476 Вызывает GAPI_Assert(inUV.planar == false)
478 Вызывает GAPI_Assert(inY.size.width == 2 * inUV.size.width)
479 Вызывает GAPI_Assert(inY.size.height == 2 * inUV.size.height)
480 Возвращает inY.withType(CV_8U, 1)
```

<a id="sym-713698"></a>

## cv::gapi::imgproc::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 485 · function

```
GMatDesc cv::gapi::imgproc::outMeta(GMatDesc inY,GMatDesc inUV)
```

AST · строки 485–495

```
486 Вызывает GAPI_Assert(inY.depth == CV_8U)
487 Вызывает GAPI_Assert(inUV.depth == CV_8U)
488 Вызывает GAPI_Assert(inY.chan == 1)
489 Вызывает GAPI_Assert(inY.planar == false)
490 Вызывает GAPI_Assert(inUV.chan == 2)
491 Вызывает GAPI_Assert(inUV.planar == false)
492 Вызывает GAPI_Assert(inY.size.width == 2 * inUV.size.width)
493 Вызывает GAPI_Assert(inY.size.height == 2 * inUV.size.height)
494 Возвращает inY.withType(CV_8U, 3).asPlanar()
```

<a id="sym-713699"></a>

## cv::gapi::sepFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 532 · prototype

```
GAPI_EXPORTS GMat cv::gapi::sepFilter(const GMat & src,int ddepth,const Mat & kernelX,const Mat & kernelY,const Point & anchor,const Scalar & delta,int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Applies a separable linear filter to a matrix(image).

The function applies a separable linear filter to the matrix. That is, first, every row of src is
filtered with the 1D kernel kernelX. Then, every column of the result is filtered with the 1D
kernel kernelY. The final result is returned.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- In case of floating-point computation, rounding to nearest even is procedeed
if hardware supports it (if not - to nearest value).
- Function textual ID is "org.opencv.imgproc.filters.sepfilter"
@param src Source image.
@param ddepth desired depth of the destination image (the following combinations of src.depth() and ddepth are supported:

src.depth() = CV_8U, ddepth = -1/CV_16S/CV_32F/CV_64F
src.depth() = CV_16U/CV_16S, ddepth = -1/CV_32F/CV_64F
src.depth() = CV_32F, ddepth = -1/CV_32F/CV_64F
src.depth() = CV_64F, ddepth = -1/CV_64F

when ddepth=-1, the output image will have the same depth as the source)
@param kernelX Coefficients for filtering each row.
@param kernelY Coefficients for filtering each column.
@param anchor Anchor position within the kernel. The default value \f$(-1,-1)\f$ means that the anchor
is at the kernel center.
@param delta Value added to the filtered results before storing them.
@param borderType Pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa  boxFilter, gaussianBlur, medianBlur
```

<a id="sym-713700"></a>

## cv::gapi::filter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 569 · prototype

```
GAPI_EXPORTS GMat cv::gapi::filter2D(const GMat & src,int ddepth,const Mat & kernel,const Point & anchor=Point (-1,-1),const Scalar & delta=Scalar (0),int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Convolves an image with the kernel.

The function applies an arbitrary linear filter to an image. When
the aperture is partially outside the image, the function interpolates outlier pixel values
according to the specified border mode.

The function does actually compute correlation, not the convolution:

\f[\texttt{dst} (x,y) =  \sum _{ \substack{0\leq x' < \texttt{kernel.cols}\\{0\leq y' < \texttt{kernel.rows}}}}  \texttt{kernel} (x',y')* \texttt{src} (x+x'- \texttt{anchor.x} ,y+y'- \texttt{anchor.y} )\f]

That is, the kernel is not mirrored around the anchor point. If you need a real convolution, flip
the kernel using flip and set the new anchor to `(kernel.cols - anchor.x - 1, kernel.rows -
anchor.y - 1)`.

Supported matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
Output image must have the same size and number of channels an input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.filter2D"

@param src input image.
@param ddepth desired depth of the destination image
@param kernel convolution kernel (or rather a correlation kernel), a single-channel floating point
matrix; if you want to apply different kernels to different channels, split the image into
separate color planes using split and process them individually.
@param anchor anchor of the kernel that indicates the relative position of a filtered point within
the kernel; the anchor should lie within the kernel; default value (-1,-1) means that the anchor
is at the kernel center.
@param delta optional value added to the filtered pixels before storing them in dst.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa  sepFilter
```

<a id="sym-713701"></a>

## cv::gapi::boxFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 603 · prototype

```
GAPI_EXPORTS GMat cv::gapi::boxFilter(const GMat & src,int dtype,const Size & ksize,const Point & anchor=Point (-1,-1),bool normalize=true,int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Blurs an image using the box filter.

The function smooths an image using the kernel:

\f[\texttt{K} =  \alpha \begin{bmatrix} 1 & 1 & 1 &  \cdots & 1 & 1  \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \hdotsfor{6} \\ 1 & 1 & 1 &  \cdots & 1 & 1 \end{bmatrix}\f]

where

\f[\alpha = \begin{cases} \frac{1}{\texttt{ksize.width*ksize.height}} & \texttt{when } \texttt{normalize=true}  \\1 & \texttt{otherwise} \end{cases}\f]

Unnormalized box filter is useful for computing various integral characteristics over each pixel
neighborhood, such as covariance matrices of image derivatives (used in dense optical flow
algorithms, and so on). If you need to compute pixel sums over variable-size windows, use cv::integral.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.boxfilter"

@param src Source image.
@param dtype the output image depth (-1 to set the input image data type).
@param ksize blurring kernel size.
@param anchor Anchor position within the kernel. The default value \f$(-1,-1)\f$ means that the anchor
is at the kernel center.
@param normalize flag, specifying whether the kernel is normalized by its area or not.
@param borderType Pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa  sepFilter, gaussianBlur, medianBlur, integral
```

<a id="sym-713702"></a>

## cv::gapi::blur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 630 · prototype

```
GAPI_EXPORTS GMat cv::gapi::blur(const GMat & src,const Size & ksize,const Point & anchor=Point (-1,-1),int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Blurs an image using the normalized box filter.

The function smooths an image using the kernel:

\f[\texttt{K} =  \frac{1}{\texttt{ksize.width*ksize.height}} \begin{bmatrix} 1 & 1 & 1 &  \cdots & 1 & 1  \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \hdotsfor{6} \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \end{bmatrix}\f]

The call `blur(src, ksize, anchor, borderType)` is equivalent to `boxFilter(src, src.type(), ksize, anchor,
true, borderType)`.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.blur"

@param src Source image.
@param ksize blurring kernel size.
@param anchor anchor point; default value Point(-1,-1) means that the anchor is at the kernel
center.
@param borderType border mode used to extrapolate pixels outside of the image, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa  boxFilter, bilateralFilter, GaussianBlur, medianBlur
```

<a id="sym-713703"></a>

## cv::gapi::gaussianBlur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 663 · prototype

```
GAPI_EXPORTS GMat cv::gapi::gaussianBlur(const GMat & src,const Size & ksize,double sigmaX,double sigmaY=0,int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Blurs an image using a Gaussian filter.

The function filter2Ds the source image with the specified Gaussian kernel.
Output image must have the same type and number of channels an input image.

Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.gaussianBlur"

@param src input image;
@param ksize Gaussian kernel size. ksize.width and ksize.height can differ but they both must be
positive and odd. Or, they can be zero's and then they are computed from sigma.
@param sigmaX Gaussian kernel standard deviation in X direction.
@param sigmaY Gaussian kernel standard deviation in Y direction; if sigmaY is zero, it is set to be
equal to sigmaX, if both sigmas are zeros, they are computed from ksize.width and ksize.height,
respectively (see cv::getGaussianKernel for details); to fully control the result regardless of
possible future modifications of all this semantics, it is recommended to specify all of ksize,
sigmaX, and sigmaY.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa  sepFilter, boxFilter, medianBlur
```

<a id="sym-713704"></a>

## cv::gapi::medianBlur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 680 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::medianBlur(const GMat & src,int ksize)
```

Комментарий исходника

```
@brief Blurs an image using the median filter.

The function smoothes an image using the median filter with the \f$\texttt{ksize} \times
\texttt{ksize}\f$ aperture. Each channel of a multi-channel image is processed independently.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
The median filter uses cv::BORDER_REPLICATE internally to cope with border pixels, see cv::BorderTypes
- Function textual ID is "org.opencv.imgproc.filters.medianBlur"

@param src input matrix (image)
@param ksize aperture linear size; it must be odd and greater than 1, for example: 3, 5, 7 ...
@sa  boxFilter, gaussianBlur
```

<a id="sym-713705"></a>

## cv::gapi::erode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 706 · prototype

```
GAPI_EXPORTS GMat cv::gapi::erode(const GMat & src,const Mat & kernel,const Point & anchor=Point (-1,-1),int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Erodes an image by using a specific structuring element.

The function erodes the source image using the specified structuring element that determines the
shape of a pixel neighborhood over which the minimum is taken:

\f[\texttt{dst} (x,y) =  \min _{(x',y'):  \, \texttt{element} (x',y') \ne0 } \texttt{src} (x+x',y+y')\f]

Erosion can be applied several (iterations) times. In case of multi-channel images, each channel is processed independently.
Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, and @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.erode"

@param src input image
@param kernel structuring element used for erosion; if `element=Mat()`, a `3 x 3` rectangular
structuring element is used. Kernel can be created using getStructuringElement.
@param anchor position of the anchor within the element; default value (-1, -1) means that the
anchor is at the element center.
@param iterations number of times erosion is applied.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of a constant border
@sa  dilate, morphologyEx
```

<a id="sym-713706"></a>

## cv::gapi::erode3x3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 726 · prototype

```
GAPI_EXPORTS GMat cv::gapi::erode3x3(const GMat & src,int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Erodes an image by using 3 by 3 rectangular structuring element.

The function erodes the source image using the rectangular structuring element with rectangle center as an anchor.
Erosion can be applied several (iterations) times. In case of multi-channel images, each channel is processed independently.
Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, and @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.erode"

@param src input image
@param iterations number of times erosion is applied.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of a constant border
@sa  erode, dilate3x3
```

<a id="sym-713707"></a>

## cv::gapi::dilate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 753 · prototype

```
GAPI_EXPORTS GMat cv::gapi::dilate(const GMat & src,const Mat & kernel,const Point & anchor=Point (-1,-1),int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Dilates an image by using a specific structuring element.

The function dilates the source image using the specified structuring element that determines the
shape of a pixel neighborhood over which the maximum is taken:
\f[\texttt{dst} (x,y) =  \max _{(x',y'):  \, \texttt{element} (x',y') \ne0 } \texttt{src} (x+x',y+y')\f]

Dilation can be applied several (iterations) times. In case of multi-channel images, each channel is processed independently.
Supported input matrix data types are @ref CV_8UC1, @ref CV_8UC3, @ref CV_16UC1, @ref CV_16SC1, and @ref CV_32FC1.
Output image must have the same type, size, and number of channels as the input image.
@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.dilate"

@param src input image.
@param kernel structuring element used for dilation; if elemenat=Mat(), a 3 x 3 rectangular
structuring element is used. Kernel can be created using getStructuringElement
@param anchor position of the anchor within the element; default value (-1, -1) means that the
anchor is at the element center.
@param iterations number of times dilation is applied.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of a constant border
@sa  erode, morphologyEx, getStructuringElement
```

<a id="sym-713708"></a>

## cv::gapi::dilate3x3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 777 · prototype

```
GAPI_EXPORTS GMat cv::gapi::dilate3x3(const GMat & src,int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Реализация для этой записи пока не установлена.

<a id="sym-713709"></a>

## cv::gapi::morphologyEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 807 · prototype

```
GAPI_EXPORTS GMat cv::gapi::morphologyEx(const GMat & src,const MorphTypes op,const Mat & kernel,const Point & anchor=Point (-1,-1),const int iterations=1,const BorderTypes borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Performs advanced morphological transformations.

The function can perform advanced morphological transformations using an erosion and dilation as
basic operations.

Any of the operations can be done in-place. In case of multi-channel images, each channel is
processed independently.

@note
- Function textual ID is "org.opencv.imgproc.filters.morphologyEx"
- The number of iterations is the number of times erosion or dilatation operation will be
applied. For instance, an opening operation (#MORPH_OPEN) with two iterations is equivalent to
apply successively: erode -> erode -> dilate -> dilate
(and not erode -> dilate -> erode -> dilate).

@param src Input image.
@param op Type of a morphological operation, see #MorphTypes
@param kernel Structuring element. It can be created using #getStructuringElement.
@param anchor Anchor position within the element. Both negative values mean that the anchor is at
the kernel center.
@param iterations Number of times erosion and dilation are applied.
@param borderType Pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@param borderValue Border value in case of a constant border. The default value has a special
meaning.
@sa  dilate, erode, getStructuringElement
```

<a id="sym-713710"></a>

## cv::gapi::Sobel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 859 · prototype

```
GAPI_EXPORTS GMat cv::gapi::Sobel(const GMat & src,int ddepth,int dx,int dy,int ksize=3,double scale=1,double delta=0,int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Calculates the first, second, third, or mixed image derivatives using an extended Sobel operator.

In all cases except one, the \f$\texttt{ksize} \times \texttt{ksize}\f$ separable kernel is used to
calculate the derivative. When \f$\texttt{ksize = 1}\f$, the \f$3 \times 1\f$ or \f$1 \times 3\f$
kernel is used (that is, no Gaussian smoothing is done). `ksize = 1` can only be used for the first
or the second x- or y- derivatives.

There is also the special value `ksize = FILTER_SCHARR (-1)` that corresponds to the \f$3\times3\f$ Scharr
filter that may give more accurate results than the \f$3\times3\f$ Sobel. The Scharr aperture is

\f[\vecthreethree{-3}{0}{3}{-10}{0}{10}{-3}{0}{3}\f]

for the x-derivative, or transposed for the y-derivative.

The function calculates an image derivative by convolving the image with the appropriate kernel:

\f[\texttt{dst} =  \frac{\partial^{xorder+yorder} \texttt{src}}{\partial x^{xorder} \partial y^{yorder}}\f]

The Sobel operators combine Gaussian smoothing and differentiation, so the result is more or less
resistant to the noise. Most often, the function is called with ( xorder = 1, yorder = 0, ksize = 3)
or ( xorder = 0, yorder = 1, ksize = 3) to calculate the first x- or y- image derivative. The first
case corresponds to a kernel of:

\f[\vecthreethree{-1}{0}{1}{-2}{0}{2}{-1}{0}{1}\f]

The second case corresponds to a kernel of:

\f[\vecthreethree{-1}{-2}{-1}{0}{0}{0}{1}{2}{1}\f]

@note
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.sobel"

@param src input image.
@param ddepth output image depth, see @ref filter_depths "combinations"; in the case of
8-bit input images it will result in truncated derivatives.
@param dx order of the derivative x.
@param dy order of the derivative y.
@param ksize size of the extended Sobel kernel; it must be odd.
@param scale optional scale factor for the computed derivative values; by default, no scaling is
applied (see cv::getDerivKernels for details).
@param delta optional delta value that is added to the results prior to storing them in dst.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa filter2D, gaussianBlur, cartToPolar
```

<a id="sym-713711"></a>

## cv::gapi::SobelXY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 910 · prototype

```
GAPI_EXPORTS std::tuple<GMat,GMat> cv::gapi::SobelXY(const GMat & src,int ddepth,int order,int ksize=3,double scale=1,double delta=0,int borderType=BORDER_DEFAULT,const Scalar & borderValue=Scalar (0))
```

Комментарий исходника

```
@brief Calculates the first, second, third, or mixed image derivatives using an extended Sobel operator.

In all cases except one, the \f$\texttt{ksize} \times \texttt{ksize}\f$ separable kernel is used to
calculate the derivative. When \f$\texttt{ksize = 1}\f$, the \f$3 \times 1\f$ or \f$1 \times 3\f$
kernel is used (that is, no Gaussian smoothing is done). `ksize = 1` can only be used for the first
or the second x- or y- derivatives.

There is also the special value `ksize = FILTER_SCHARR (-1)` that corresponds to the \f$3\times3\f$ Scharr
filter that may give more accurate results than the \f$3\times3\f$ Sobel. The Scharr aperture is

\f[\vecthreethree{-3}{0}{3}{-10}{0}{10}{-3}{0}{3}\f]

for the x-derivative, or transposed for the y-derivative.

The function calculates an image derivative by convolving the image with the appropriate kernel:

\f[\texttt{dst} =  \frac{\partial^{xorder+yorder} \texttt{src}}{\partial x^{xorder} \partial y^{yorder}}\f]

The Sobel operators combine Gaussian smoothing and differentiation, so the result is more or less
resistant to the noise. Most often, the function is called with ( xorder = 1, yorder = 0, ksize = 3)
or ( xorder = 0, yorder = 1, ksize = 3) to calculate the first x- or y- image derivative. The first
case corresponds to a kernel of:

\f[\vecthreethree{-1}{0}{1}{-2}{0}{2}{-1}{0}{1}\f]

The second case corresponds to a kernel of:

\f[\vecthreethree{-1}{-2}{-1}{0}{0}{0}{1}{2}{1}\f]

@note
- First returned matrix correspons to dx derivative while the second one to dy.
- Rounding to nearest even is procedeed if hardware supports it, if not - to nearest.
- Function textual ID is "org.opencv.imgproc.filters.sobelxy"

@param src input image.
@param ddepth output image depth, see @ref filter_depths "combinations"; in the case of
8-bit input images it will result in truncated derivatives.
@param order order of the derivatives.
@param ksize size of the extended Sobel kernel; it must be odd.
@param scale optional scale factor for the computed derivative values; by default, no scaling is
applied (see cv::getDerivKernels for details).
@param delta optional delta value that is added to the results prior to storing them in dst.
@param borderType pixel extrapolation method, see cv::BorderTypes
@param borderValue border value in case of constant border type
@sa filter2D, gaussianBlur, cartToPolar
```

<a id="sym-713712"></a>

## cv::gapi::Laplacian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 940 · prototype

```
GAPI_EXPORTS GMat cv::gapi::Laplacian(const GMat & src,int ddepth,int ksize=1,double scale=1,double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the Laplacian of an image.

The function calculates the Laplacian of the source image by adding up the second x and y
derivatives calculated using the Sobel operator:

\f[\texttt{dst} =  \Delta \texttt{src} =  \frac{\partial^2 \texttt{src}}{\partial x^2} +  \frac{\partial^2 \texttt{src}}{\partial y^2}\f]

This is done when `ksize > 1`. When `ksize == 1`, the Laplacian is computed by filtering the image
with the following \f$3 \times 3\f$ aperture:

\f[\vecthreethree {0}{1}{0}{1}{-4}{1}{0}{1}{0}\f]

@note Function textual ID is "org.opencv.imgproc.filters.laplacian"

@param src Source image.
@param ddepth Desired depth of the destination image.
@param ksize Aperture size used to compute the second-derivative filters. See #getDerivKernels for
details. The size must be positive and odd.
@param scale Optional scale factor for the computed Laplacian values. By default, no scaling is
applied. See #getDerivKernels for details.
@param delta Optional delta value that is added to the results prior to storing them in dst .
@param borderType Pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@return Destination image of the same size and the same number of channels as src.
@sa  Sobel, Scharr
```

<a id="sym-713713"></a>

## cv::gapi::bilateralFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 974 · prototype

```
GAPI_EXPORTS GMat cv::gapi::bilateralFilter(const GMat & src,int d,double sigmaColor,double sigmaSpace,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Applies the bilateral filter to an image.

The function applies bilateral filtering to the input image, as described in
http://www.dai.ed.ac.uk/CVonline/LOCAL_COPIES/MANDUCHI1/Bilateral_Filtering.html
bilateralFilter can reduce unwanted noise very well while keeping edges fairly sharp. However, it is
very slow compared to most filters.

_Sigma values_: For simplicity, you can set the 2 sigma values to be the same. If they are small (\<
10), the filter will not have much effect, whereas if they are large (\> 150), they will have a very
strong effect, making the image look "cartoonish".

_Filter size_: Large filters (d \> 5) are very slow, so it is recommended to use d=5 for real-time
applications, and perhaps d=9 for offline applications that need heavy noise filtering.

This filter does not work inplace.

@note Function textual ID is "org.opencv.imgproc.filters.bilateralfilter"

@param src Source 8-bit or floating-point, 1-channel or 3-channel image.
@param d Diameter of each pixel neighborhood that is used during filtering. If it is non-positive,
it is computed from sigmaSpace.
@param sigmaColor Filter sigma in the color space. A larger value of the parameter means that
farther colors within the pixel neighborhood (see sigmaSpace) will be mixed together, resulting
in larger areas of semi-equal color.
@param sigmaSpace Filter sigma in the coordinate space. A larger value of the parameter means that
farther pixels will influence each other as long as their colors are close enough (see sigmaColor
). When d\>0, it specifies the neighborhood size regardless of sigmaSpace. Otherwise, d is
proportional to sigmaSpace.
@param borderType border mode used to extrapolate pixels outside of the image, see #BorderTypes
@return Destination image of the same size and type as src.
```

<a id="sym-713714"></a>

## cv::gapi::Canny

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 999 · prototype

```
GAPI_EXPORTS GMat cv::gapi::Canny(const GMat & image,double threshold1,double threshold2,int apertureSize=3,bool L2gradient=false)
```

Комментарий исходника

```
@brief Finds edges in an image using the Canny algorithm.

The function finds edges in the input image and marks them in the output map edges using the
Canny algorithm. The smallest value between threshold1 and threshold2 is used for edge linking. The
largest value is used to find initial segments of strong edges. See
<http://en.wikipedia.org/wiki/Canny_edge_detector>

@note Function textual ID is "org.opencv.imgproc.feature.canny"

@param image 8-bit input image.
@param threshold1 first threshold for the hysteresis procedure.
@param threshold2 second threshold for the hysteresis procedure.
@param apertureSize aperture size for the Sobel operator.
@param L2gradient a flag, indicating whether a more accurate \f$L_2\f$ norm
\f$=\sqrt{(dI/dx)^2 + (dI/dy)^2}\f$ should be used to calculate the image gradient magnitude (
L2gradient=true ), or whether the default \f$L_1\f$ norm \f$=|dI/dx|+|dI/dy|\f$ is enough (
L2gradient=false ).
```

<a id="sym-713715"></a>

## cv::gapi::goodFeaturesToTrack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1046 · prototype

```
GAPI_EXPORTS_W GArray<Point2f> cv::gapi::goodFeaturesToTrack(const GMat & image,int maxCorners,double qualityLevel,double minDistance,const Mat & mask=Mat (),int blockSize=3,bool useHarrisDetector=false,double k=0.04)
```

Комментарий исходника

```
@brief Determines strong corners on an image.

The function finds the most prominent corners in the image or in the specified image region, as
described in @cite Shi94

-   Function calculates the corner quality measure at every source image pixel using the
#cornerMinEigenVal or #cornerHarris .
-   Function performs a non-maximum suppression (the local maximums in *3 x 3* neighborhood are
retained).
-   The corners with the minimal eigenvalue less than
\f$\texttt{qualityLevel} \cdot \max_{x,y} qualityMeasureMap(x,y)\f$ are rejected.
-   The remaining corners are sorted by the quality measure in the descending order.
-   Function throws away each corner for which there is a stronger corner at a distance less than
maxDistance.

The function can be used to initialize a point-based tracker of an object.

@note
- If the function is called with different values A and B of the parameter qualityLevel , and
A \> B, the vector of returned corners with qualityLevel=A will be the prefix of the output vector
with qualityLevel=B .
- Function textual ID is "org.opencv.imgproc.feature.goodFeaturesToTrack"

@param image Input 8-bit or floating-point 32-bit, single-channel image.
@param maxCorners Maximum number of corners to return. If there are more corners than are found,
the strongest of them is returned. `maxCorners <= 0` implies that no limit on the maximum is set
and all detected corners are returned.
@param qualityLevel Parameter characterizing the minimal accepted quality of image corners. The
parameter value is multiplied by the best corner quality measure, which is the minimal eigenvalue
(see #cornerMinEigenVal ) or the Harris function response (see #cornerHarris ). The corners with the
quality measure less than the product are rejected. For example, if the best corner has the
quality measure = 1500, and the qualityLevel=0.01 , then all the corners with the quality measure
less than 15 are rejected.
@param minDistance Minimum possible Euclidean distance between the returned corners.
@param mask Optional region of interest. If the image is not empty (it needs to have the type
CV_8UC1 and the same size as image ), it specifies the region in which the corners are detected.
@param blockSize Size of an average block for computing a derivative covariation matrix over each
pixel neighborhood. See cornerEigenValsAndVecs .
@param useHarrisDetector Parameter indicating whether to use a Harris detector (see #cornerHarris)
or #cornerMinEigenVal.
@param k Free parameter of the Harris detector.

@return vector of detected corners.
```

<a id="sym-713716"></a>

## cv::gapi::equalizeHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1074 · prototype

```
GAPI_EXPORTS GMat cv::gapi::equalizeHist(const GMat & src)
```

Комментарий исходника

```
@brief Equalizes the histogram of a grayscale image.

//! @} gapi_feature

The function equalizes the histogram of the input image using the following algorithm:

- Calculate the histogram \f$H\f$ for src .
- Normalize the histogram so that the sum of histogram bins is 255.
- Compute the integral of the histogram:
\f[H'_i =  \sum _{0  \le j < i} H(j)\f]
- Transform the image using \f$H'\f$ as a look-up table: \f$\texttt{dst}(x,y) = H'(\texttt{src}(x,y))\f$

The algorithm normalizes the brightness and increases the contrast of the image.
@note
- The returned image is of the same size and type as input.
- Function textual ID is "org.opencv.imgproc.equalizeHist"

@param src Source 8-bit single channel image.
```

<a id="sym-713717"></a>

## cv::gapi::findContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1100 · prototype

```
GAPI_EXPORTS GArray<GArray<Point>> cv::gapi::findContours(const GMat & src,const RetrievalModes mode,const ContourApproximationModes method,const GOpaque<Point> & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-713718"></a>

## cv::gapi::findContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1108 · prototype

```
GAPI_EXPORTS GArray<GArray<Point>> cv::gapi::findContours(const GMat & src,const RetrievalModes mode,const ContourApproximationModes method)
```

Реализация для этой записи пока не установлена.

<a id="sym-713719"></a>

## cv::gapi::findContoursH

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1140 · prototype

```
GAPI_EXPORTS std::tuple<GArray<GArray<Point>>,GArray<Vec4i>> cv::gapi::findContoursH(const GMat & src,const RetrievalModes mode,const ContourApproximationModes method,const GOpaque<Point> & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-713720"></a>

## cv::gapi::findContoursH

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1148 · prototype

```
GAPI_EXPORTS std::tuple<GArray<GArray<Point>>,GArray<Vec4i>> cv::gapi::findContoursH(const GMat & src,const RetrievalModes mode,const ContourApproximationModes method)
```

Реализация для этой записи пока не установлена.

<a id="sym-713721"></a>

## cv::gapi::boundingRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1165 · prototype

```
GAPI_EXPORTS_W GOpaque<Rect> cv::gapi::boundingRect(const GMat & src)
```

Комментарий исходника

```
@brief Calculates the up-right bounding rectangle of a point set or non-zero pixels
of gray-scale image.

The function calculates and returns the minimal up-right bounding rectangle for the specified
point set or non-zero pixels of gray-scale image.

@note
- Function textual ID is "org.opencv.imgproc.shape.boundingRectMat"
- In case of a 2D points' set given, Mat should be 2-dimensional, have a single row or column
if there are 2 channels, or have 2 columns if there is a single channel. Mat should have either
@ref CV_32S or @ref CV_32F depth

@param src Input gray-scale image @ref CV_8UC1; or input set of @ref CV_32S or @ref CV_32F
2D points stored in Mat.
```

<a id="sym-713722"></a>

## cv::gapi::boundingRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1175 · prototype

```
GAPI_EXPORTS_W GOpaque<Rect> cv::gapi::boundingRect(const GArray<Point2i> & src)
```

Комментарий исходника

```
@overload

Calculates the up-right bounding rectangle of a point set.

@note Function textual ID is "org.opencv.imgproc.shape.boundingRectVector32S"

@param src Input 2D point set, stored in std::vector<cv::Point2i>.
```

<a id="sym-713723"></a>

## cv::gapi::boundingRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1185 · prototype

```
GAPI_EXPORTS GOpaque<Rect> cv::gapi::boundingRect(const GArray<Point2f> & src)
```

Комментарий исходника

```
@overload

Calculates the up-right bounding rectangle of a point set.

@note Function textual ID is "org.opencv.imgproc.shape.boundingRectVector32F"

@param src Input 2D point set, stored in std::vector<cv::Point2f>.
```

<a id="sym-713724"></a>

## cv::gapi::fitLine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1228 · prototype

```
GAPI_EXPORTS GOpaque<Vec4f> cv::gapi::fitLine2D(const GMat & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@brief Fits a line to a 2D point set.

The function fits a line to a 2D point set by minimizing \f$\sum_i \rho(r_i)\f$ where
\f$r_i\f$ is a distance between the \f$i^{th}\f$ point, the line and \f$\rho(r)\f$ is a distance
function, one of the following:
-  DIST_L2
\f[\rho (r) = r^2/2  \quad \text{(the simplest and the fastest least-squares method)}\f]
- DIST_L1
\f[\rho (r) = r\f]
- DIST_L12
\f[\rho (r) = 2  \cdot ( \sqrt{1 + \frac{r^2}{2}} - 1)\f]
- DIST_FAIR
\f[\rho \left (r \right ) = C^2  \cdot \left (  \frac{r}{C} -  \log{\left(1 + \frac{r}{C}\right)} \right )  \quad \text{where} \quad C=1.3998\f]
- DIST_WELSCH
\f[\rho \left (r \right ) =  \frac{C^2}{2} \cdot \left ( 1 -  \exp{\left(-\left(\frac{r}{C}\right)^2\right)} \right )  \quad \text{where} \quad C=2.9846\f]
- DIST_HUBER
\f[\rho (r) =  \fork{r^2/2}{if \(r < C\)}{C \cdot (r-C/2)}{otherwise} \quad \text{where} \quad C=1.345\f]

The algorithm is based on the M-estimator ( <http://en.wikipedia.org/wiki/M-estimator> ) technique
that iteratively fits the line using the weighted least-squares algorithm. After each iteration the
weights \f$w_i\f$ are adjusted to be inversely proportional to \f$\rho(r_i)\f$ .

@note
- Function textual ID is "org.opencv.imgproc.shape.fitLine2DMat"
- In case of an N-dimentional points' set given, Mat should be 2-dimensional, have a single row
or column if there are N channels, or have N columns if there is a single channel.

@param src Input set of 2D points stored in one of possible containers: Mat,
std::vector<cv::Point2i>, std::vector<cv::Point2f>, std::vector<cv::Point2d>.
@param distType Distance used by the M-estimator, see #DistanceTypes. @ref DIST_USER
and @ref DIST_C are not suppored.
@param param Numerical parameter ( C ) for some types of distances. If it is 0, an optimal value
is chosen.
@param reps Sufficient accuracy for the radius (distance between the coordinate origin and the
line). 1.0 would be a good default value for reps. If it is 0, a default value is chosen.
@param aeps Sufficient accuracy for the angle. 0.01 would be a good default value for aeps.
If it is 0, a default value is chosen.

@return Output line parameters: a vector of 4 elements (like Vec4f) - (vx, vy, x0, y0),
where (vx, vy) is a normalized vector collinear to the line and (x0, y0) is a point on the line.
```

<a id="sym-713725"></a>

## cv::gapi::fitLine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1237 · prototype

```
GAPI_EXPORTS GOpaque<Vec4f> cv::gapi::fitLine2D(const GArray<Point2i> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine2DVector32S"
```

<a id="sym-713726"></a>

## cv::gapi::fitLine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1246 · prototype

```
GAPI_EXPORTS GOpaque<Vec4f> cv::gapi::fitLine2D(const GArray<Point2f> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine2DVector32F"
```

<a id="sym-713727"></a>

## cv::gapi::fitLine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1255 · prototype

```
GAPI_EXPORTS GOpaque<Vec4f> cv::gapi::fitLine2D(const GArray<Point2d> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine2DVector64F"
```

<a id="sym-713728"></a>

## cv::gapi::fitLine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1301 · prototype

```
GAPI_EXPORTS GOpaque<Vec6f> cv::gapi::fitLine3D(const GMat & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@brief Fits a line to a 3D point set.

The function fits a line to a 3D point set by minimizing \f$\sum_i \rho(r_i)\f$ where
\f$r_i\f$ is a distance between the \f$i^{th}\f$ point, the line and \f$\rho(r)\f$ is a distance
function, one of the following:
-  DIST_L2
\f[\rho (r) = r^2/2  \quad \text{(the simplest and the fastest least-squares method)}\f]
- DIST_L1
\f[\rho (r) = r\f]
- DIST_L12
\f[\rho (r) = 2  \cdot ( \sqrt{1 + \frac{r^2}{2}} - 1)\f]
- DIST_FAIR
\f[\rho \left (r \right ) = C^2  \cdot \left (  \frac{r}{C} -  \log{\left(1 + \frac{r}{C}\right)} \right )  \quad \text{where} \quad C=1.3998\f]
- DIST_WELSCH
\f[\rho \left (r \right ) =  \frac{C^2}{2} \cdot \left ( 1 -  \exp{\left(-\left(\frac{r}{C}\right)^2\right)} \right )  \quad \text{where} \quad C=2.9846\f]
- DIST_HUBER
\f[\rho (r) =  \fork{r^2/2}{if \(r < C\)}{C \cdot (r-C/2)}{otherwise} \quad \text{where} \quad C=1.345\f]

The algorithm is based on the M-estimator ( <http://en.wikipedia.org/wiki/M-estimator> ) technique
that iteratively fits the line using the weighted least-squares algorithm. After each iteration the
weights \f$w_i\f$ are adjusted to be inversely proportional to \f$\rho(r_i)\f$ .

@note
- Function textual ID is "org.opencv.imgproc.shape.fitLine3DMat"
- In case of an N-dimentional points' set given, Mat should be 2-dimensional, have a single row
or column if there are N channels, or have N columns if there is a single channel.

@param src Input set of 3D points stored in one of possible containers: Mat,
std::vector<cv::Point3i>, std::vector<cv::Point3f>, std::vector<cv::Point3d>.
@param distType Distance used by the M-estimator, see #DistanceTypes. @ref DIST_USER
and @ref DIST_C are not suppored.
@param param Numerical parameter ( C ) for some types of distances. If it is 0, an optimal value
is chosen.
@param reps Sufficient accuracy for the radius (distance between the coordinate origin and the
line). 1.0 would be a good default value for reps. If it is 0, a default value is chosen.
@param aeps Sufficient accuracy for the angle. 0.01 would be a good default value for aeps.
If it is 0, a default value is chosen.

@return Output line parameters: a vector of 6 elements (like Vec6f) - (vx, vy, vz, x0, y0, z0),
where (vx, vy, vz) is a normalized vector collinear to the line and (x0, y0, z0) is a point on
the line.
```

<a id="sym-713729"></a>

## cv::gapi::fitLine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1310 · prototype

```
GAPI_EXPORTS GOpaque<Vec6f> cv::gapi::fitLine3D(const GArray<Point3i> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine3DVector32S"
```

<a id="sym-713730"></a>

## cv::gapi::fitLine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1319 · prototype

```
GAPI_EXPORTS GOpaque<Vec6f> cv::gapi::fitLine3D(const GArray<Point3f> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine3DVector32F"
```

<a id="sym-713731"></a>

## cv::gapi::fitLine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1328 · prototype

```
GAPI_EXPORTS GOpaque<Vec6f> cv::gapi::fitLine3D(const GArray<Point3d> & src,const DistanceTypes distType,const double param=0.,const double reps=0.,const double aeps=0.)
```

Комментарий исходника

```
@overload

@note Function textual ID is "org.opencv.imgproc.shape.fitLine3DVector64F"
```

<a id="sym-713732"></a>

## cv::gapi::BGR2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1348 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::BGR2RGB(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from BGR color space to RGB color space.

The function converts an input image from BGR color space to RGB.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image is 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.bgr2rgb"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa RGB2BGR
```

<a id="sym-713733"></a>

## cv::gapi::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1361 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::RGB2Gray(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to gray-scaled.

The conventional ranges for R, G, and B channel values are 0 to 255.
Resulting gray color value computed as
\f[\texttt{dst} (I)= \texttt{0.299} * \texttt{src}(I).R + \texttt{0.587} * \texttt{src}(I).G  + \texttt{0.114} * \texttt{src}(I).B \f]

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2gray"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC1.
@sa RGB2YUV
```

<a id="sym-713734"></a>

## cv::gapi::RGB2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1375 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2Gray(const GMat & src,float rY,float gY,float bY)
```

Комментарий исходника

```
@overload
Resulting gray color value computed as
\f[\texttt{dst} (I)= \texttt{rY} * \texttt{src}(I).R + \texttt{gY} * \texttt{src}(I).G  + \texttt{bY} * \texttt{src}(I).B \f]

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2graycustom"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC1.
@param rY float multiplier for R channel.
@param gY float multiplier for G channel.
@param bY float multiplier for B channel.
@sa RGB2YUV
```

<a id="sym-713735"></a>

## cv::gapi::BGR2Gray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1388 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BGR2Gray(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from BGR color space to gray-scaled.

The conventional ranges for B, G, and R channel values are 0 to 255.
Resulting gray color value computed as
\f[\texttt{dst} (I)= \texttt{0.114} * \texttt{src}(I).B + \texttt{0.587} * \texttt{src}(I).G  + \texttt{0.299} * \texttt{src}(I).R \f]

@note Function textual ID is "org.opencv.imgproc.colorconvert.bgr2gray"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC1.
@sa BGR2LUV
```

<a id="sym-713736"></a>

## cv::gapi::RGB2YUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1405 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2YUV(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to YUV color space.

The function converts an input image from RGB color space to YUV.
The conventional ranges for R, G, and B channel values are 0 to 255.

In case of linear transformations, the range does not matter. But in case of a non-linear
transformation, an input RGB image should be normalized to the proper value range to get the correct
results, like here, at RGB \f$\rightarrow\f$ Y\*u\*v\* transformation.
Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2yuv"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa YUV2RGB, RGB2Lab
```

<a id="sym-713737"></a>

## cv::gapi::BGR2I420

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1421 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BGR2I420(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from BGR color space to I420 color space.

The function converts an input image from BGR color space to I420.
The conventional ranges for R, G, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 1-channel image. @ref CV_8UC1.
Width of I420 output image must be the same as width of input image.
Height of I420 output image must be equal 3/2 from height of input image.

@note Function textual ID is "org.opencv.imgproc.colorconvert.bgr2i420"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa I4202BGR
```

<a id="sym-713738"></a>

## cv::gapi::RGB2I420

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1437 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2I420(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to I420 color space.

The function converts an input image from RGB color space to I420.
The conventional ranges for R, G, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 1-channel image. @ref CV_8UC1.
Width of I420 output image must be the same as width of input image.
Height of I420 output image must be equal 3/2 from height of input image.

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2i420"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa I4202RGB
```

<a id="sym-713739"></a>

## cv::gapi::I4202BGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1453 · prototype

```
GAPI_EXPORTS GMat cv::gapi::I4202BGR(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from I420 color space to BGR color space.

The function converts an input image from I420 color space to BGR.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image. @ref CV_8UC3.
Width of BGR output image must be the same as width of input image.
Height of BGR output image must be equal 2/3 from height of input image.

@note Function textual ID is "org.opencv.imgproc.colorconvert.i4202bgr"

@param src input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@sa BGR2I420
```

<a id="sym-713740"></a>

## cv::gapi::I4202RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1469 · prototype

```
GAPI_EXPORTS GMat cv::gapi::I4202RGB(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from I420 color space to BGR color space.

The function converts an input image from I420 color space to BGR.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image. @ref CV_8UC3.
Width of RGB output image must be the same as width of input image.
Height of RGB output image must be equal 2/3 from height of input image.

@note Function textual ID is "org.opencv.imgproc.colorconvert.i4202rgb"

@param src input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@sa RGB2I420
```

<a id="sym-713741"></a>

## cv::gapi::BGR2LUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1483 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BGR2LUV(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from BGR color space to LUV color space.

The function converts an input image from BGR color space to LUV.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.bgr2luv"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa RGB2Lab, RGB2LUV
```

<a id="sym-713742"></a>

## cv::gapi::LUV2BGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1497 · prototype

```
GAPI_EXPORTS GMat cv::gapi::LUV2BGR(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from LUV color space to BGR color space.

The function converts an input image from LUV color space to BGR.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.luv2bgr"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa BGR2LUV
```

<a id="sym-713743"></a>

## cv::gapi::YUV2BGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1511 · prototype

```
GAPI_EXPORTS GMat cv::gapi::YUV2BGR(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from YUV color space to BGR color space.

The function converts an input image from YUV color space to BGR.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.yuv2bgr"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa BGR2YUV
```

<a id="sym-713744"></a>

## cv::gapi::BGR2YUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1525 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BGR2YUV(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from BGR color space to YUV color space.

The function converts an input image from BGR color space to YUV.
The conventional ranges for B, G, and R channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.bgr2yuv"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@sa YUV2BGR
```

<a id="sym-713745"></a>

## cv::gapi::RGB2Lab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1539 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2Lab(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to Lab color space.

The function converts an input image from BGR color space to Lab.
The conventional ranges for R, G, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC1.

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2lab"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC1.
@sa RGB2YUV, RGB2LUV
```

<a id="sym-713746"></a>

## cv::gapi::YUV2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1553 · prototype

```
GAPI_EXPORTS GMat cv::gapi::YUV2RGB(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from YUV color space to RGB.
The function converts an input image from YUV color space to RGB.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.yuv2rgb"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.

@sa RGB2Lab, RGB2YUV
```

<a id="sym-713747"></a>

## cv::gapi::NV12toRGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1568 · prototype

```
GAPI_EXPORTS GMat cv::gapi::NV12toRGB(const GMat & src_y,const GMat & src_uv)
```

Комментарий исходника

```
@brief Converts an image from NV12 (YUV420p) color space to RGB.
The function converts an input image from NV12 color space to RGB.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.nv12torgb"

@param src_y input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param src_uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2.

@sa YUV2RGB, NV12toBGR
```

<a id="sym-713748"></a>

## cv::gapi::NV12toGray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1583 · prototype

```
GAPI_EXPORTS GMat cv::gapi::NV12toGray(const GMat & src_y,const GMat & src_uv)
```

Комментарий исходника

```
@brief Converts an image from NV12 (YUV420p) color space to gray-scaled.
The function converts an input image from NV12 color space to gray-scaled.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned 1-channel image @ref CV_8UC1.

@note Function textual ID is "org.opencv.imgproc.colorconvert.nv12togray"

@param src_y input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param src_uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2.

@sa YUV2RGB, NV12toBGR
```

<a id="sym-713749"></a>

## cv::gapi::NV12toBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1598 · prototype

```
GAPI_EXPORTS GMat cv::gapi::NV12toBGR(const GMat & src_y,const GMat & src_uv)
```

Комментарий исходника

```
@brief Converts an image from NV12 (YUV420p) color space to BGR.
The function converts an input image from NV12 color space to RGB.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.nv12tobgr"

@param src_y input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param src_uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2.

@sa YUV2BGR, NV12toRGB
```

<a id="sym-713750"></a>

## cv::gapi::BayerGR2RGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1612 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BayerGR2RGB(const GMat & src_gr)
```

Комментарий исходника

```
@brief Converts an image from BayerGR color space to RGB.
The function converts an input image from BayerGR color space to RGB.
The conventional ranges for G, R, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.bayergr2rgb"

@param src_gr input image: 8-bit unsigned 1-channel image @ref CV_8UC1.

@sa YUV2BGR, NV12toRGB
```

<a id="sym-713751"></a>

## cv::gapi::RGB2HSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1626 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2HSV(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to HSV.
The function converts an input image from RGB color space to HSV.
The conventional ranges for R, G, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 3-channel image @ref CV_8UC3.

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2hsv"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.

@sa YUV2BGR, NV12toRGB
```

<a id="sym-713752"></a>

## cv::gapi::RGB2YUV422

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1640 · prototype

```
GAPI_EXPORTS GMat cv::gapi::RGB2YUV422(const GMat & src)
```

Комментарий исходника

```
@brief Converts an image from RGB color space to YUV422.
The function converts an input image from RGB color space to YUV422.
The conventional ranges for R, G, and B channel values are 0 to 255.

Output image must be 8-bit unsigned 2-channel image @ref CV_8UC2.

@note Function textual ID is "org.opencv.imgproc.colorconvert.rgb2yuv422"

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3.

@sa YUV2BGR, NV12toRGB
```

<a id="sym-713753"></a>

## cv::gapi::NV12toRGBp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1658 · prototype

```
GAPI_EXPORTS GMatP cv::gapi::NV12toRGBp(const GMat & src_y,const GMat & src_uv)
```

Комментарий исходника

```
@brief Converts an image from NV12 (YUV420p) color space to RGB.
The function converts an input image from NV12 color space to RGB.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned planar 3-channel image @ref CV_8UC1.
Planar image memory layout is three planes laying in the memory contiguously,
so the image height should be plane_height*plane_number,
image type is @ref CV_8UC1.

@note Function textual ID is "org.opencv.imgproc.colorconvert.nv12torgbp"

@param src_y input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param src_uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2.

@sa YUV2RGB, NV12toBGRp, NV12toRGB
```

<a id="sym-713754"></a>

## cv::gapi::NV12toBGRp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/imgproc.hpp, строка 1676 · prototype

```
GAPI_EXPORTS GMatP cv::gapi::NV12toBGRp(const GMat & src_y,const GMat & src_uv)
```

Комментарий исходника

```
@brief Converts an image from NV12 (YUV420p) color space to BGR.
The function converts an input image from NV12 color space to BGR.
The conventional ranges for Y, U, and V channel values are 0 to 255.

Output image must be 8-bit unsigned planar 3-channel image @ref CV_8UC1.
Planar image memory layout is three planes laying in the memory contiguously,
so the image height should be plane_height*plane_number,
image type is @ref CV_8UC1.

@note Function textual ID is "org.opencv.imgproc.colorconvert.nv12torgbp"

@param src_y input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param src_uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2.

@sa YUV2RGB, NV12toRGBp, NV12toBGR
```

<a id="sym-713755"></a>

## cv::detail::GInferOutputsTyped::GInferOutputsTyped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 92 · prototype

```
cv::detail::GInferOutputsTyped::GInferOutputsTyped()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713756"></a>

## cv::detail::GInferOutputsTyped::GInferOutputsTyped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 93 · function

```
cv::detail::GInferOutputsTyped::GInferOutputsTyped(std::shared_ptr<cv::GCall> call)
```

AST · строки 93–96

```
94 Инициализирует — : m_priv(std::make_shared<Priv>(std::move(call)))
95 Пустое тело функции.
```

<a id="sym-713757"></a>

## cv::detail::GInferOutputsTyped::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 98 · function

```
OutT cv::detail::GInferOutputsTyped::at(const std::string & name)
```

AST · строки 98–112

```
100 Объявляет — auto it = m_priv->blobs.find(name);
101 Если (it == m_priv->blobs.end())
103   Объявляет — auto shape = cv::detail::GTypeTraits<OutT>::shape;
104   Вызывает m_priv->call->kernel().outShapes.push_back(shape)
105   Вызывает m_priv->call->kernel().outCtors.emplace_back(cv::detail::GObtainCtor<OutT>::get())
106   Объявляет — auto out_idx = static_cast<int>(m_priv->blobs.size());
107   Записывает в it значение m_priv->blobs.emplace(name, cv::detail::Yield<OutT>::yield(*(m_priv->call), out_idx)).first
109   Вызывает m_priv->info->out_names.push_back(name)
111 Возвращает it->second
```

<a id="sym-713758"></a>

## cv::detail::GInferOutputsTyped::Priv::Priv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 116 · function

```
cv::detail::GInferOutputsTyped::Priv::Priv(std::shared_ptr<cv::GCall> c)
```

AST · строки 116–119

```
117 Инициализирует — : call(std::move(c)), info(cv::util::any_cast<InOutInfo>(&call->params()))
118 Пустое тело функции.
```

<a id="sym-713759"></a>

## cv::detail::GInferInputsTyped::GInferInputsTyped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 133 · function

```
cv::detail::GInferInputsTyped::GInferInputsTyped()
```

AST · строки 133–136

```
134 Инициализирует — : m_priv(std::make_shared<Priv>())
135 Пустое тело функции.
```

<a id="sym-713760"></a>

## cv::detail::GInferInputsTyped::setInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 139 · function

```
GInferInputsTyped<Ts...> & cv::detail::GInferInputsTyped::setInput(const std::string & name,U in)
```

Границы Ctags · строки 139–145

```
141 Вызывает m_priv->blobs.emplace(std::piecewise_construct, std::forward_as_tuple(name), std::forward_as_tuple(in))
144 Возвращает *this
```

<a id="sym-713761"></a>

## cv::detail::GInferInputsTyped::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 148 · function

```
StorageT & cv::detail::GInferInputsTyped::operator [](const std::string & name)
```

Возвращает результат индексирования m_priv->blobs значением name. Проверка допустимости индекса внутри оператора [] зависит от типа m_priv->blobs.

Границы Ctags · строки 148–150

```
149 Возвращает m_priv->blobs[name]
```

<a id="sym-713762"></a>

## cv::detail::GInferInputsTyped::getBlobs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 153 · function

```
const Map & cv::detail::GInferInputsTyped::getBlobs() const
```

Границы Ctags · строки 153–155

```
154 Возвращает m_priv->blobs
```

<a id="sym-713763"></a>

## cv::detail::makeCall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 167 · function

```
std::shared_ptr<cv::GCall> cv::detail::makeCall(const std::string & tag,std::vector<cv::GArg> && args,std::vector<std::string> && names,cv::GKinds && kinds)
```

AST · строки 167–184

```
171 Объявляет — auto call = std::make_shared<cv::GCall>(GKernel{ InferT::id(), tag, InferT::getOutMeta, {}, // outShape will be filled later std::move(kinds), {}, // outCtors will be filled later });
180 Вызывает call->setArgs(std::move(args))
181 Записывает в call->params() значение cv::detail::InOutInfo{std::move(names), {}}
183 Возвращает call
```

<a id="sym-713764"></a>

## cv::GInferBase::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 268 · function

```
const char * cv::GInferBase::id()
```

AST · строки 268–270

```
269 Возвращает "org.opencv.dnn.infer"
```

<a id="sym-713765"></a>

## cv::GInferBase::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 271 · function

```
GMetaArgs cv::GInferBase::getOutMeta(const GMetaArgs &,const GArgs &)
```

AST · строки 271–273

```
272 Возвращает GMetaArgs{}
```

<a id="sym-713766"></a>

## cv::GInferROIBase::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 279 · function

```
const char * cv::GInferROIBase::id()
```

AST · строки 279–281

```
280 Возвращает "org.opencv.dnn.infer-roi"
```

<a id="sym-713767"></a>

## cv::GInferROIBase::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 282 · function

```
GMetaArgs cv::GInferROIBase::getOutMeta(const GMetaArgs &,const GArgs &)
```

AST · строки 282–284

```
283 Возвращает GMetaArgs{}
```

<a id="sym-713768"></a>

## cv::GInferListBase::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 290 · function

```
const char * cv::GInferListBase::id()
```

AST · строки 290–292

```
291 Возвращает "org.opencv.dnn.infer-roi-list-1"
```

<a id="sym-713769"></a>

## cv::GInferListBase::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 293 · function

```
GMetaArgs cv::GInferListBase::getOutMeta(const GMetaArgs &,const GArgs &)
```

AST · строки 293–295

```
294 Возвращает GMetaArgs{}
```

<a id="sym-713770"></a>

## cv::GInferList2Base::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 301 · function

```
const char * cv::GInferList2Base::id()
```

AST · строки 301–303

```
302 Возвращает "org.opencv.dnn.infer-roi-list-2"
```

<a id="sym-713771"></a>

## cv::GInferList2Base::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 304 · function

```
GMetaArgs cv::GInferList2Base::getOutMeta(const GMetaArgs &,const GArgs &)
```

AST · строки 304–306

```
305 Возвращает GMetaArgs{}
```

<a id="sym-713772"></a>

## cv::GInfer::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 319 · function

```
const char * cv::GInfer::tag()
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает Net::tag()
```

<a id="sym-713773"></a>

## cv::GInferROI::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 331 · function

```
const char * cv::GInferROI::tag()
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает Net::tag()
```

<a id="sym-713774"></a>

## cv::GInferList::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 344 · function

```
const char * cv::GInferList::tag()
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает Net::tag()
```

<a id="sym-713775"></a>

## cv::GInferList2::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 359 · function

```
const char * cv::GInferList2::tag()
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает Net::tag()
```

<a id="sym-713776"></a>

## cv::detail::unpackBlobs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 383 · function

```
void cv::detail::unpackBlobs(const cv::GInferInputs::Map & blobs,std::vector<cv::GArg> & args,std::vector<std::string> & names,cv::GKinds & kinds)
```

AST · строки 383–403

```
388 Перебор — for (auto&& p : blobs)
389   Вызывает names.emplace_back(p.first)
390   Выбор ветви — switch (p.second.index())
391     Ветка cv::GInferInputs::StorageT::index_of<cv::GMat>()
392       Вызывает args.emplace_back(cv::util::get<cv::GMat>(p.second))
393       Вызывает kinds.emplace_back(cv::detail::OpaqueKind::CV_MAT)
394       Выходит из ближайшего цикла или switch — break;
395     Ветка cv::GInferInputs::StorageT::index_of<cv::GFrame>()
396       Вызывает args.emplace_back(cv::util::get<cv::GFrame>(p.second))
397       Вызывает kinds.emplace_back(cv::detail::OpaqueKind::CV_UNKNOWN)
398       Выходит из ближайшего цикла или switch — break;
399     Ветка default
400       Вызывает GAPI_Assert(false)
```

<a id="sym-713777"></a>

## cv::detail::inferGenericROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 424 · function

```
InferROITraits<InferType>::outType cv::detail::inferGenericROI(const std::string & tag,const typename InferROITraits<InferType>::inType & in,const cv::GInferInputs & inputs)
```

AST · строки 424–443

```
428 Объявляет — std::vector<cv::GArg> args;
429 Объявляет — std::vector<std::string> names;
430 Объявляет — cv::GKinds kinds;
432 Вызывает args.emplace_back(in)
433 Вызывает kinds.emplace_back(cv::detail::OpaqueKind::CV_RECT)
435 Вызывает unpackBlobs(inputs.getBlobs(), args, names, kinds)
437 Объявляет — auto call = cv::detail::makeCall<InferType>(tag, std::move(args), std::move(names), std::move(kinds));
442 Возвращает {std::move(call)}
```

<a id="sym-713778"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 471 · function

```
Net::Result cv::gapi::infer(cv::GOpaque<cv::Rect> roi,T in)
```

AST · строки 471–473

```
472 Возвращает GInferROI<Net, T>::on(roi, in)
```

<a id="sym-713779"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 489 · function

```
Net::ResultL cv::gapi::infer(cv::GArray<cv::Rect> roi,Args &&...args)
```

AST · строки 489–491

```
490 Возвращает GInferList<Net, Args...>::on(roi, std::forward<Args>(args)...)
```

<a id="sym-713780"></a>

## cv::gapi::infer2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 512 · function

```
Net::ResultL cv::gapi::infer2(T image,cv::GArray<Args>...args)
```

AST · строки 512–516

```
515 Возвращает GInferList2<Net, T, Args...>::on(image, args...)
```

<a id="sym-713781"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 530 · function

```
Net::Result cv::gapi::infer(Args &&...args)
```

AST · строки 530–532

```
531 Возвращает GInfer<Net, Args...>::on(std::forward<Args>(args)...)
```

<a id="sym-713782"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 551 · function

```
cv::GInferOutputs cv::gapi::infer(const std::string & tag,const cv::GInferInputs & inputs)
```

AST · строки 551–565

```
553 Объявляет — std::vector<cv::GArg> args;
554 Объявляет — std::vector<std::string> names;
555 Объявляет — cv::GKinds kinds;
557 Вызывает cv::detail::unpackBlobs(inputs.getBlobs(), args, names, kinds)
559 Объявляет — auto call = cv::detail::makeCall<GInferBase>(tag, std::move(args), std::move(names), std::move(kinds));
564 Возвращает cv::GInferOutputs{std::move(call)}
```

<a id="sym-713783"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 578 · function

```
cv::GInferOutputs cv::gapi::infer(const std::string & tag,const cv::GOpaque<cv::Rect> & roi,const cv::GInferInputs & inputs)
```

AST · строки 578–581

```
580 Возвращает cv::detail::inferGenericROI<GInferROIBase>(tag, roi, inputs)
```

<a id="sym-713784"></a>

## cv::gapi::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 593 · function

```
cv::GInferListOutputs cv::gapi::infer(const std::string & tag,const cv::GArray<cv::Rect> & rois,const cv::GInferInputs & inputs)
```

AST · строки 593–596

```
595 Возвращает cv::detail::inferGenericROI<GInferListBase>(tag, rois, inputs)
```

<a id="sym-713785"></a>

## cv::gapi::infer2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 608 · function

```
std::enable_if<cv::detail::accepted_infer_types<Input>::value,cv::GInferListOutputs>::type cv::gapi::infer2(const std::string & tag,const Input & in,const cv::GInferListInputs & inputs)
```

AST · строки 608–642

```
612 Объявляет — std::vector<cv::GArg> args;
613 Объявляет — std::vector<std::string> names;
614 Объявляет — cv::GKinds kinds;
616 Вызывает args.emplace_back(in)
617 Объявляет — auto k = cv::detail::GOpaqueTraits<Input>::kind;
618 Вызывает kinds.emplace_back(k)
620 Перебор — for (auto&& p : inputs.getBlobs())
621   Вызывает names.emplace_back(p.first)
622   Выбор ветви — switch (p.second.index())
623     Ветка cv::GInferListInputs::StorageT::index_of<cv::GArray<cv::GMat>>()
624       Вызывает args.emplace_back(cv::util::get<cv::GArray<cv::GMat>>(p.second))
625       Вызывает kinds.emplace_back(cv::detail::OpaqueKind::CV_MAT)
626       Выходит из ближайшего цикла или switch — break;
627     Ветка cv::GInferListInputs::StorageT::index_of<cv::GArray<cv::Rect>>()
628       Вызывает args.emplace_back(cv::util::get<cv::GArray<cv::Rect>>(p.second))
629       Вызывает kinds.emplace_back(cv::detail::OpaqueKind::CV_RECT)
630       Выходит из ближайшего цикла или switch — break;
631     Ветка default
632       Вызывает GAPI_Assert(false)
636 Объявляет — auto call = cv::detail::makeCall<GInferList2Base>(tag, std::move(args), std::move(names), std::move(kinds));
641 Возвращает cv::GInferListOutputs{std::move(call)}
```

<a id="sym-713786"></a>

## cv::gapi::GNetPackage::GNetPackage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 674 · prototype

```
GAPI_WRAP cv::gapi::GNetPackage::GNetPackage()
```

Явное объявление · строки 674–674

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713787"></a>

## cv::gapi::GNetPackage::GNetPackage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 675 · prototype

```
GAPI_WRAP cv::gapi::GNetPackage::GNetPackage(std::vector<GNetParam> nets)
```

Реализация для этой записи пока не установлена.

<a id="sym-713788"></a>

## cv::gapi::GNetPackage::GNetPackage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 676 · prototype

```
cv::gapi::GNetPackage::GNetPackage(std::initializer_list<GNetParam> ii)
```

Реализация для этой записи пока не установлена.

<a id="sym-713789"></a>

## cv::gapi::GNetPackage::backends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 677 · prototype

```
std::vector<GBackend> cv::gapi::GNetPackage::backends() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713790"></a>

## cv::detail::strip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 685 · function

```
gapi::GNetParam cv::detail::strip(T && t)
```

AST · строки 685–690

```
686 Возвращает gapi::GNetParam { t.tag() , t.backend() , t.params() }
```

<a id="sym-713791"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 693 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 693–693

```
693 Возвращает "gapi.net_package"
```

<a id="sym-713792"></a>

## cv::gapi::networks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 700 · function

```
cv::gapi::GNetPackage cv::gapi::networks(Args &&...args)
```

AST · строки 700–702

```
701 Возвращает cv::gapi::GNetPackage({ cv::detail::strip(args)... })
```

<a id="sym-713793"></a>

## cv::gapi::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer.hpp, строка 704 · function

```
cv::gapi::GNetPackage & cv::gapi::operator +=(cv::gapi::GNetPackage & lhs,const cv::gapi::GNetPackage & rhs)
```

Границы Ctags · строки 704–709

```
706 Вызывает lhs.networks.reserve(lhs.networks.size() + rhs.networks.size())
707 Вызывает lhs.networks.insert(lhs.networks.end(), rhs.networks.begin(), rhs.networks.end())
708 Возвращает lhs
```

<a id="sym-713794"></a>

## cv::gapi::ie::PyParams::PyParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 26 · prototype

```
GAPI_WRAP cv::gapi::ie::PyParams::PyParams()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713795"></a>

## cv::gapi::ie::PyParams::PyParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 29 · prototype

```
GAPI_WRAP cv::gapi::ie::PyParams::PyParams(const std::string & tag,const std::string & model,const std::string & weights,const std::string & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-713796"></a>

## cv::gapi::ie::PyParams::PyParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 35 · prototype

```
GAPI_WRAP cv::gapi::ie::PyParams::PyParams(const std::string & tag,const std::string & model,const std::string & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-713797"></a>

## cv::gapi::ie::PyParams::constInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 40 · prototype

```
GAPI_WRAP PyParams & cv::gapi::ie::PyParams::constInput(const std::string & layer_name,const cv::Mat & data,TraitAs hint=TraitAs::TENSOR)
```

Реализация для этой записи пока не установлена.

<a id="sym-713798"></a>

## cv::gapi::ie::PyParams::cfgNumRequests

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 45 · prototype

```
GAPI_WRAP PyParams & cv::gapi::ie::PyParams::cfgNumRequests(size_t nireq)
```

Реализация для этой записи пока не установлена.

<a id="sym-713799"></a>

## cv::gapi::ie::PyParams::cfgBatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 48 · prototype

```
GAPI_WRAP PyParams & cv::gapi::ie::PyParams::cfgBatchSize(const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-713800"></a>

## cv::gapi::ie::PyParams::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 50 · prototype

```
GBackend cv::gapi::ie::PyParams::backend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713801"></a>

## cv::gapi::ie::PyParams::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 51 · prototype

```
std::string cv::gapi::ie::PyParams::tag() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713802"></a>

## cv::gapi::ie::PyParams::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 52 · prototype

```
cv::util::any cv::gapi::ie::PyParams::params() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713803"></a>

## cv::gapi::ie::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 58 · prototype

```
GAPI_EXPORTS_W PyParams cv::gapi::ie::params(const std::string & tag,const std::string & model,const std::string & weights,const std::string & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-713804"></a>

## cv::gapi::ie::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/bindings_ie.hpp, строка 63 · prototype

```
GAPI_EXPORTS_W PyParams cv::gapi::ie::params(const std::string & tag,const std::string & model,const std::string & device)
```

Реализация для этой записи пока не установлена.

<a id="sym-713805"></a>

## cv::gapi::ie::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 34 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::ie::backend()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 340](symbols-0714.md#sym-713823) · [строка 465](symbols-0714.md#sym-713839)

<a id="sym-713806"></a>

## cv::gapi::ie::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 116 · function

```
cv::gapi::ie::Params::Params(const std::string & model,const std::string & weights,const std::string & device)
```

AST · строки 116–130

```
119 Инициализирует — : desc{ model, weights, device, {}, {}, {} , std::tuple_size<typename Net::InArgs>::value // num_in , std::tuple_size<typename Net::OutArgs>::value // num_out , detail::ParamDesc::Kind::Load , false , {} , {} , {} , 1u , {} , {}}
129 Пустое тело функции.
```

<a id="sym-713807"></a>

## cv::gapi::ie::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 139 · function

```
cv::gapi::ie::Params::Params(const std::string & model,const std::string & device)
```

AST · строки 139–152

```
141 Инициализирует — : desc{ model, {}, device, {}, {}, {} , std::tuple_size<typename Net::InArgs>::value // num_in , std::tuple_size<typename Net::OutArgs>::value // num_out , detail::ParamDesc::Kind::Import , false , {} , {} , {} , 1u , {} , {}}
151 Пустое тело функции.
```

<a id="sym-713808"></a>

## cv::gapi::ie::Params::cfgInputLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 164 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputLayers(const typename PortCfg<Net>::In & layer_names)
```

Границы Ctags · строки 164–170

```
165 Вызывает desc.input_names.clear()
166 Вызывает desc.input_names.reserve(layer_names.size())
167 Вызывает std::copy(layer_names.begin(), layer_names.end(), std::back_inserter(desc.input_names))
169 Возвращает *this
```

<a id="sym-713809"></a>

## cv::gapi::ie::Params::cfgOutputLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 182 · function

```
Params<Net> & cv::gapi::ie::Params::cfgOutputLayers(const typename PortCfg<Net>::Out & layer_names)
```

Границы Ctags · строки 182–188

```
183 Вызывает desc.output_names.clear()
184 Вызывает desc.output_names.reserve(layer_names.size())
185 Вызывает std::copy(layer_names.begin(), layer_names.end(), std::back_inserter(desc.output_names))
187 Возвращает *this
```

<a id="sym-713810"></a>

## cv::gapi::ie::Params::constInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 201 · function

```
Params<Net> & cv::gapi::ie::Params::constInput(const std::string & layer_name,const cv::Mat & data,TraitAs hint=TraitAs::TENSOR)
```

Границы Ctags · строки 201–206

```
204 Записывает в desc.const_inputs[layer_name] значение {data, hint}
205 Возвращает *this
```

<a id="sym-713811"></a>

## cv::gapi::ie::Params::pluginConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 217 · function

```
Params & cv::gapi::ie::Params::pluginConfig(const IEConfig & cfg)
```

Границы Ctags · строки 217–220

```
218 Записывает в desc.config значение cfg
219 Возвращает *this
```

<a id="sym-713812"></a>

## cv::gapi::ie::Params::pluginConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 228 · function

```
Params & cv::gapi::ie::Params::pluginConfig(IEConfig && cfg)
```

Границы Ctags · строки 228–231

```
229 Записывает в desc.config значение std::move(cfg)
230 Возвращает *this
```

<a id="sym-713813"></a>

## cv::gapi::ie::Params::cfgContextParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 241 · function

```
Params & cv::gapi::ie::Params::cfgContextParams(const cv::util::any & ctx_cfg)
```

Границы Ctags · строки 241–244

```
242 Записывает в desc.context_config значение ctx_cfg
243 Возвращает *this
```

<a id="sym-713814"></a>

## cv::gapi::ie::Params::cfgContextParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 252 · function

```
Params & cv::gapi::ie::Params::cfgContextParams(cv::util::any && ctx_cfg)
```

Границы Ctags · строки 252–255

```
253 Записывает в desc.context_config значение std::move(ctx_cfg)
254 Возвращает *this
```

<a id="sym-713815"></a>

## cv::gapi::ie::Params::cfgNumRequests

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 262 · function

```
Params & cv::gapi::ie::Params::cfgNumRequests(size_t nireq)
```

Границы Ctags · строки 262–266

```
263 Вызывает GAPI_Assert(nireq > 0 && "Number of infer requests must be greater than zero!")
264 Записывает в desc.nireq значение nireq
265 Возвращает *this
```

<a id="sym-713816"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 277 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(const std::map<std::string,std::vector<std::size_t>> & reshape_table)
```

Границы Ctags · строки 277–280

```
278 Записывает в desc.reshape_table значение reshape_table
279 Возвращает *this
```

<a id="sym-713817"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 283 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(std::map<std::string,std::vector<std::size_t>> && reshape_table)
```

Границы Ctags · строки 283–286

```
284 Записывает в desc.reshape_table значение std::move(reshape_table)
285 Возвращает *this
```

<a id="sym-713818"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 294 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(const std::string & layer_name,const std::vector<size_t> & layer_dims)
```

Границы Ctags · строки 294–297

```
295 Вызывает desc.reshape_table.emplace(layer_name, layer_dims)
296 Возвращает *this
```

<a id="sym-713819"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 300 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(std::string && layer_name,std::vector<size_t> && layer_dims)
```

Границы Ctags · строки 300–303

```
301 Вызывает desc.reshape_table.emplace(layer_name, layer_dims)
302 Возвращает *this
```

<a id="sym-713820"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 310 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(const std::unordered_set<std::string> & layer_names)
```

Границы Ctags · строки 310–313

```
311 Записывает в desc.layer_names_to_reshape значение layer_names
312 Возвращает *this
```

<a id="sym-713821"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 321 · function

```
Params<Net> & cv::gapi::ie::Params::cfgInputReshape(std::unordered_set<std::string> && layer_names)
```

Границы Ctags · строки 321–324

```
322 Записывает в desc.layer_names_to_reshape значение std::move(layer_names)
323 Возвращает *this
```

<a id="sym-713822"></a>

## cv::gapi::ie::Params::cfgBatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 334 · function

```
Params<Net> & cv::gapi::ie::Params::cfgBatchSize(const size_t size)
```

Границы Ctags · строки 334–337

```
335 Записывает в desc.batch_size значение cv::util::make_optional(size)
336 Возвращает *this
```

<a id="sym-713823"></a>

## cv::gapi::ie::Params::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 340 · function

```
GBackend cv::gapi::ie::Params::backend() const
```

Возвращает результат cv::gapi::ie::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает cv::gapi::ie::backend()
```

<a id="sym-713824"></a>

## cv::gapi::ie::Params::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 341 · function

```
std::string cv::gapi::ie::Params::tag() const
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает Net::tag()
```

<a id="sym-713825"></a>

## cv::gapi::ie::Params::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 342 · function

```
cv::util::any cv::gapi::ie::Params::params() const
```

AST · строки 342–342

```
342 Возвращает { desc }
```

<a id="sym-713826"></a>

## cv::gapi::ie::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 367 · function

```
cv::gapi::ie::Params::Params(const std::string & tag,const std::string & model,const std::string & weights,const std::string & device)
```

AST · строки 367–375

```
371 Инициализирует — : desc{ model, weights, device, {}, {}, {}, 0u, 0u, detail::ParamDesc::Kind::Load, true, {}, {}, {}, 1u, {}, {}}, m_tag(tag)
374 Пустое тело функции.
```

<a id="sym-713827"></a>

## cv::gapi::ie::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 386 · function

```
cv::gapi::ie::Params::Params(const std::string & tag,const std::string & model,const std::string & device)
```

AST · строки 386–393

```
389 Инициализирует — : desc{ model, {}, device, {}, {}, {}, 0u, 0u, detail::ParamDesc::Kind::Import, true, {}, {}, {}, 1u, {}, {}}, m_tag(tag)
392 Пустое тело функции.
```

<a id="sym-713828"></a>

## cv::gapi::ie::Params::pluginConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 396 · function

```
Params & cv::gapi::ie::Params::pluginConfig(const IEConfig & cfg)
```

Границы Ctags · строки 396–399

```
397 Записывает в desc.config значение cfg
398 Возвращает *this
```

<a id="sym-713829"></a>

## cv::gapi::ie::Params::pluginConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 402 · function

```
Params & cv::gapi::ie::Params::pluginConfig(IEConfig && cfg)
```

Границы Ctags · строки 402–405

```
403 Записывает в desc.config значение std::move(cfg)
404 Возвращает *this
```

<a id="sym-713830"></a>

## cv::gapi::ie::Params::constInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 408 · function

```
Params & cv::gapi::ie::Params::constInput(const std::string & layer_name,const cv::Mat & data,TraitAs hint=TraitAs::TENSOR)
```

Границы Ctags · строки 408–413

```
411 Записывает в desc.const_inputs[layer_name] значение {data, hint}
412 Возвращает *this
```

<a id="sym-713831"></a>

## cv::gapi::ie::Params::cfgNumRequests

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 416 · function

```
Params & cv::gapi::ie::Params::cfgNumRequests(size_t nireq)
```

Границы Ctags · строки 416–420

```
417 Вызывает GAPI_Assert(nireq > 0 && "Number of infer requests must be greater than zero!")
418 Записывает в desc.nireq значение nireq
419 Возвращает *this
```

<a id="sym-713832"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 423 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(const std::map<std::string,std::vector<std::size_t>> & reshape_table)
```

Границы Ctags · строки 423–426

```
424 Записывает в desc.reshape_table значение reshape_table
425 Возвращает *this
```

<a id="sym-713833"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 429 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(std::map<std::string,std::vector<std::size_t>> && reshape_table)
```

Границы Ctags · строки 429–432

```
430 Записывает в desc.reshape_table значение std::move(reshape_table)
431 Возвращает *this
```

<a id="sym-713834"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 435 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(std::string && layer_name,std::vector<size_t> && layer_dims)
```

Границы Ctags · строки 435–438

```
436 Вызывает desc.reshape_table.emplace(layer_name, layer_dims)
437 Возвращает *this
```

<a id="sym-713835"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 441 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(const std::string & layer_name,const std::vector<size_t> & layer_dims)
```

Границы Ctags · строки 441–444

```
442 Вызывает desc.reshape_table.emplace(layer_name, layer_dims)
443 Возвращает *this
```

<a id="sym-713836"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 447 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(std::unordered_set<std::string> && layer_names)
```

Границы Ctags · строки 447–450

```
448 Записывает в desc.layer_names_to_reshape значение std::move(layer_names)
449 Возвращает *this
```

<a id="sym-713837"></a>

## cv::gapi::ie::Params::cfgInputReshape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 453 · function

```
Params & cv::gapi::ie::Params::cfgInputReshape(const std::unordered_set<std::string> & layer_names)
```

Границы Ctags · строки 453–456

```
454 Записывает в desc.layer_names_to_reshape значение layer_names
455 Возвращает *this
```

<a id="sym-713838"></a>

## cv::gapi::ie::Params::cfgBatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 459 · function

```
Params & cv::gapi::ie::Params::cfgBatchSize(const size_t size)
```

Границы Ctags · строки 459–462

```
460 Записывает в desc.batch_size значение cv::util::make_optional(size)
461 Возвращает *this
```

<a id="sym-713839"></a>

## cv::gapi::ie::Params::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 465 · function

```
GBackend cv::gapi::ie::Params::backend() const
```

Возвращает результат cv::gapi::ie::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает cv::gapi::ie::backend()
```

<a id="sym-713840"></a>

## cv::gapi::ie::Params::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 466 · function

```
std::string cv::gapi::ie::Params::tag() const
```

AST · строки 466–466

```
466 Возвращает m_tag
```

<a id="sym-713841"></a>

## cv::gapi::ie::Params::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/ie.hpp, строка 467 · function

```
cv::util::any cv::gapi::ie::Params::params() const
```

AST · строки 467–467

```
467 Возвращает { desc }
```

<a id="sym-713842"></a>

## cv::gapi::onnx::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 29 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::onnx::backend()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 271](symbols-0714.md#sym-713853)

<a id="sym-713843"></a>

## cv::gapi::onnx::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 102 · function

```
cv::gapi::onnx::Params::Params(const std::string & model)
```

AST · строки 102–106

```
103 Записывает в desc.model_path значение model
104 Записывает в desc.num_in значение std::tuple_size<typename Net::InArgs>::value
105 Записывает в desc.num_out значение std::tuple_size<typename Net::OutArgs>::value
```

<a id="sym-713844"></a>

## cv::gapi::onnx::Params::cfgInputLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 120 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgInputLayers(const typename PortCfg<Net>::In & layer_names)
```

Границы Ctags · строки 120–123

```
121 Вызывает desc.input_names.assign(layer_names.begin(), layer_names.end())
122 Возвращает *this
```

<a id="sym-713845"></a>

## cv::gapi::onnx::Params::cfgOutputLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 138 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgOutputLayers(const typename PortCfg<Net>::Out & layer_names)
```

Границы Ctags · строки 138–141

```
139 Вызывает desc.output_names.assign(layer_names.begin(), layer_names.end())
140 Возвращает *this
```

<a id="sym-713846"></a>

## cv::gapi::onnx::Params::constInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 154 · function

```
Params<Net> & cv::gapi::onnx::Params::constInput(const std::string & layer_name,const cv::Mat & data,TraitAs hint=TraitAs::TENSOR)
```

Границы Ctags · строки 154–159

```
157 Записывает в desc.const_inputs[layer_name] значение {data, hint}
158 Возвращает *this
```

<a id="sym-713847"></a>

## cv::gapi::onnx::Params::cfgMeanStd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 172 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgMeanStd(const typename PortCfg<Net>::NormCoefs & m,const typename PortCfg<Net>::NormCoefs & s)
```

Границы Ctags · строки 172–177

```
174 Вызывает desc.mean.assign(m.begin(), m.end())
175 Вызывает desc.stdev.assign(s.begin(), s.end())
176 Возвращает *this
```

<a id="sym-713848"></a>

## cv::gapi::onnx::Params::cfgPostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 193 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgPostProc(const std::vector<cv::GMatDesc> & out_metas,const PostProc & remap_function)
```

Границы Ctags · строки 193–198

```
195 Записывает в desc.out_metas значение out_metas
196 Записывает в desc.custom_post_proc значение remap_function
197 Возвращает *this
```

<a id="sym-713849"></a>

## cv::gapi::onnx::Params::cfgPostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 209 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgPostProc(std::vector<cv::GMatDesc> && out_metas,PostProc && remap_function)
```

Границы Ctags · строки 209–214

```
211 Записывает в desc.out_metas значение std::move(out_metas)
212 Записывает в desc.custom_post_proc значение std::move(remap_function)
213 Возвращает *this
```

<a id="sym-713850"></a>

## cv::gapi::onnx::Params::cfgPostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 228 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgPostProc(const std::vector<cv::GMatDesc> & out_metas,const PostProc & remap_function,const std::vector<std::string> & names_to_remap)
```

Границы Ctags · строки 228–235

```
231 Записывает в desc.out_metas значение out_metas
232 Записывает в desc.custom_post_proc значение remap_function
233 Записывает в desc.names_to_remap значение names_to_remap
234 Возвращает *this
```

<a id="sym-713851"></a>

## cv::gapi::onnx::Params::cfgPostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 247 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgPostProc(std::vector<cv::GMatDesc> && out_metas,PostProc && remap_function,std::vector<std::string> && names_to_remap)
```

Границы Ctags · строки 247–254

```
250 Записывает в desc.out_metas значение std::move(out_metas)
251 Записывает в desc.custom_post_proc значение std::move(remap_function)
252 Записывает в desc.names_to_remap значение std::move(names_to_remap)
253 Возвращает *this
```

<a id="sym-713852"></a>

## cv::gapi::onnx::Params::cfgNormalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 265 · function

```
Params<Net> & cv::gapi::onnx::Params::cfgNormalize(const typename PortCfg<Net>::Normalize & normalizations)
```

Границы Ctags · строки 265–268

```
266 Вызывает desc.normalize.assign(normalizations.begin(), normalizations.end())
267 Возвращает *this
```

<a id="sym-713853"></a>

## cv::gapi::onnx::Params::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 271 · function

```
GBackend cv::gapi::onnx::Params::backend() const
```

Возвращает результат cv::gapi::onnx::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает cv::gapi::onnx::backend()
```

<a id="sym-713854"></a>

## cv::gapi::onnx::Params::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 272 · function

```
std::string cv::gapi::onnx::Params::tag() const
```

Возвращает результат Net::tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает Net::tag()
```

<a id="sym-713855"></a>

## cv::gapi::onnx::Params::params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/onnx.hpp, строка 273 · function

```
cv::util::any cv::gapi::onnx::Params::params() const
```

AST · строки 273–273

```
273 Возвращает { desc }
```

<a id="sym-713856"></a>

## cv::gapi::nn::parsers::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 24 · function

```
std::tuple<GArrayDesc,GArrayDesc> cv::gapi::nn::parsers::outMeta(const GMatDesc &,const GOpaqueDesc &,float,int)
```

AST · строки 24–26

```
25 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc())
```

<a id="sym-713857"></a>

## cv::gapi::nn::parsers::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 31 · function

```
GArrayDesc cv::gapi::nn::parsers::outMeta(const GMatDesc &,const GOpaqueDesc &,float,bool,bool)
```

Возвращает результат empty_array_desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает empty_array_desc()
```

<a id="sym-713858"></a>

## cv::gapi::nn::parsers::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 38 · function

```
std::tuple<GArrayDesc,GArrayDesc> cv::gapi::nn::parsers::outMeta(const GMatDesc &,const GOpaqueDesc &,float,float,const std::vector<float> &)
```

AST · строки 38–41

```
40 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc())
```

<a id="sym-713859"></a>

## cv::gapi::nn::parsers::defaultAnchors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 42 · function

```
const std::vector<float> & cv::gapi::nn::parsers::defaultAnchors()
```

Границы Ctags · строки 42–47

```
43 Объявляет — static std::vector<float> anchors { 0.57273f, 0.677385f, 1.87446f, 2.06253f, 3.33843f, 5.47434f, 7.88282f, 3.52778f, 9.77052f, 9.16828f };
46 Возвращает anchors
```

<a id="sym-713860"></a>

## cv::gapi::parseSSD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 67 · prototype

```
GAPI_EXPORTS_W std::tuple<GArray<Rect>,GArray<int>> cv::gapi::parseSSD(const GMat & in,const GOpaque<Size> & inSz,const float confidenceThreshold=0.5f,const int filterLabel=-1)
```

Комментарий исходника

```
@brief Parses output of SSD network.

Extracts detection information (box, confidence, label) from SSD output and
filters it by given confidence and label.

@note Function textual ID is "org.opencv.nn.parsers.parseSSD_BL"

@param in Input CV_32F tensor with {1,1,N,7} dimensions.
@param inSz Size to project detected boxes to (size of the input image).
@param confidenceThreshold If confidence of the
detection is smaller than confidence threshold, detection is rejected.
@param filterLabel If provided (!= -1), only detections with
given label will get to the output.
@return a tuple with a vector of detected boxes and a vector of appropriate labels.
```

<a id="sym-713861"></a>

## cv::gapi::parseSSD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 89 · prototype

```
GAPI_EXPORTS_W GArray<Rect> cv::gapi::parseSSD(const GMat & in,const GOpaque<Size> & inSz,const float confidenceThreshold,const bool alignmentToSquare,const bool filterOutOfBounds)
```

Комментарий исходника

```
@brief Parses output of SSD network.

Extracts detection information (box, confidence) from SSD output and
filters it by given confidence and by going out of bounds.

@note Function textual ID is "org.opencv.nn.parsers.parseSSD"

@param in Input CV_32F tensor with {1,1,N,7} dimensions.
@param inSz Size to project detected boxes to (size of the input image).
@param confidenceThreshold If confidence of the
detection is smaller than confidence threshold, detection is rejected.
@param alignmentToSquare If provided true, bounding boxes are extended to squares.
The center of the rectangle remains unchanged, the side of the square is
the larger side of the rectangle.
@param filterOutOfBounds If provided true, out-of-frame boxes are filtered.
@return a vector of detected bounding boxes.
```

<a id="sym-713862"></a>

## cv::gapi::parseYolo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/infer/parsers.hpp, строка 116 · prototype

```
GAPI_EXPORTS_W std::tuple<GArray<Rect>,GArray<int>> cv::gapi::parseYolo(const GMat & in,const GOpaque<Size> & inSz,const float confidenceThreshold=0.5f,const float nmsThreshold=0.5f,const std::vector<float> & anchors=nn::parsers::GParseYolo::defaultAnchors ())
```

Комментарий исходника

```
@brief Parses output of Yolo network.

Extracts detection information (box, confidence, label) from Yolo output,
filters it by given confidence and performs non-maximum supression for overlapping boxes.

@note Function textual ID is "org.opencv.nn.parsers.parseYolo"

@param in Input CV_32F tensor with {1,13,13,N} dimensions, N should satisfy:
\f[\texttt{N} = (\texttt{num_classes} + \texttt{5}) * \texttt{5},\f]
where num_classes - a number of classes Yolo network was trained with.
@param inSz Size to project detected boxes to (size of the input image).
@param confidenceThreshold If confidence of the
detection is smaller than confidence threshold, detection is rejected.
@param nmsThreshold Non-maximum supression threshold which controls minimum
relative box intersection area required for rejecting the box with a smaller confidence.
If 1.f, nms is not performed and no boxes are rejected.
@param anchors Anchors Yolo network was trained with.
@note The default anchor values are specified for YOLO v2 Tiny as described in Intel Open Model Zoo
<a href="https://github.com/openvinotoolkit/open_model_zoo/blob/master/models/public/yolo-v2-tiny-tf/yolo-v2-tiny-tf.md">documentation</a>.
@return a tuple with a vector of detected boxes and a vector of appropriate labels.
```

<a id="sym-713863"></a>

## cv::MediaFrame::MediaFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 70 · prototype

```
cv::MediaFrame::MediaFrame()
```

Комментарий исходника

```
@brief Constructs an empty MediaFrame

The constructed object has no any data associated with it.
```

<a id="sym-713864"></a>

## cv::MediaFrame::MediaFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 78 · prototype

```
cv::MediaFrame::MediaFrame(AdapterPtr && p)
```

Комментарий исходника

```
@brief Constructs a MediaFrame with the given
Adapter. MediaFrame takes ownership over the passed adapter.

@param p an unique pointer to instance of IAdapter derived class.
```

<a id="sym-713865"></a>

## cv::MediaFrame::Create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 88 · prototype

```
cv::MediaFrame cv::MediaFrame::Create(Args &&...args)
```

Комментарий исходника

```
@overload
@brief Constructs a MediaFrame with the given parameters for
the Adapter. The adapter of type `T` is costructed on the fly.

@param args list of arguments to construct an adapter of type
`T`.
```

<a id="sym-713866"></a>

## cv::MediaFrame::access

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 103 · prototype

```
View cv::MediaFrame::access(Access mode) const
```

Комментарий исходника

```
@brief Obtain access to the underlying data with the given
mode.

Depending on the associated Adapter and the data wrapped, this
method may be cheap (e.g., the underlying memory is local) or
costly (if the underlying memory is external or device
memory).

@param mode an access mode flag
@return a MediaFrame::View object. The views should be handled
carefully, refer to the MediaFrame::View documentation for details.
```

<a id="sym-713867"></a>

## cv::MediaFrame::desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 110 · prototype

```
cv::GFrameDesc cv::MediaFrame::desc() const
```

Комментарий исходника

```
@brief Returns a media frame descriptor -- the information
about the media format, dimensions, etc.
@return a cv::GFrameDesc
```

<a id="sym-713868"></a>

## cv::MediaFrame::blobParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 115 · prototype

```
cv::util::any cv::MediaFrame::blobParams() const
```

Комментарий исходника

```
FIXME: design a better solution
Should be used only if the actual adapter provides implementation
@private -- exclude from the OpenCV documentation for now.
```

<a id="sym-713869"></a>

## cv::MediaFrame::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 130 · function

```
T * cv::MediaFrame::get() const
```

AST · строки 130–136

```
131 Операция — static_assert(std::is_base_of<IAdapter, T>::value, "T is not derived from cv::MediaFrame::IAdapter!");
133 Объявляет — auto* adapter = getAdapter();
134 Вызывает GAPI_Assert(adapter != nullptr)
135 Возвращает dynamic_cast<T*>(adapter)
```

<a id="sym-713870"></a>

## cv::MediaFrame::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 146 · prototype

```
void cv::MediaFrame::serialize(cv::gapi::s11n::IOStream & os) const
```

Комментарий исходника

```
@brief Serialize MediaFrame's data to a byte array.

@note The actual logic is implemented by frame's adapter class.
Does nothing by default.

@param os Bytestream to store serialized MediaFrame data in.
```

<a id="sym-713871"></a>

## cv::MediaFrame::getAdapter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 151 · prototype

```
IAdapter * cv::MediaFrame::getAdapter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-713872"></a>

## cv::cv::MediaFrame::Create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 155 · function

```
cv::MediaFrame cv::cv::MediaFrame::Create(Args &&...args)
```

Границы Ctags · строки 155–158

```
156 Объявляет — std::unique_ptr<T> ptr(new T(std::forward<Args>(args)...));
157 Возвращает cv::MediaFrame(std::move(ptr))
```

<a id="sym-713873"></a>

## cv::MediaFrame::View::__anon74049fdc0102

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 205 · function

```
cv::MediaFrame::View::__anon74049fdc0102()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Пустое тело функции.
```

<a id="sym-713874"></a>

## cv::MediaFrame::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 205 · prototype

```
cv::MediaFrame::View::View(Ptrs && ptrs,Strides && strs,Callback && cb=[](){})
```

Комментарий исходника

```
@private
```

<a id="sym-713875"></a>

## cv::MediaFrame::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 208 · prototype

```
cv::MediaFrame::View::View(const View &)
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-713876"></a>

## cv::MediaFrame::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 211 · prototype

```
cv::MediaFrame::View::View(View &&)
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713877"></a>

## cv::MediaFrame::View::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 214 · prototype

```
View & cv::MediaFrame::View::operator =(const View &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-713878"></a>

## cv::MediaFrame::View::~View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 216 · prototype

```
cv::MediaFrame::View::~View()
```

Реализация для этой записи пока не установлена.

<a id="sym-713879"></a>

## cv::MediaFrame::IAdapter::~IAdapter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 238 · prototype

```
cv::MediaFrame::IAdapter::~IAdapter()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713880"></a>

## cv::MediaFrame::IAdapter::meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 239 · prototype

```
cv::GFrameDesc cv::MediaFrame::IAdapter::meta() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713881"></a>

## cv::MediaFrame::IAdapter::access

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 240 · prototype

```
MediaFrame::View cv::MediaFrame::IAdapter::access(MediaFrame::Access)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-713882"></a>

## cv::MediaFrame::IAdapter::blobParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 243 · prototype

```
cv::util::any cv::MediaFrame::IAdapter::blobParams() const
```

Комментарий исходника

```
FIXME: design a better solution
The default implementation does nothing
```

<a id="sym-713883"></a>

## cv::MediaFrame::IAdapter::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 244 · function

```
void cv::MediaFrame::IAdapter::serialize(cv::gapi::s11n::IOStream &)
```

Передаёт управление GAPI_Assert с аргументами false && "Generic serialize method of MediaFrame::IAdapter does nothing by default. " "Please, implement it in derived class to properly serialize the object.". Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
245 Вызывает GAPI_Assert(false && "Generic serialize method of MediaFrame::IAdapter does nothing by default. " "Please, implement it in derived class to properly serialize the object.")
```

<a id="sym-713884"></a>

## cv::MediaFrame::IAdapter::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/media.hpp, строка 248 · function

```
void cv::MediaFrame::IAdapter::deserialize(cv::gapi::s11n::IIStream &)
```

Передаёт управление GAPI_Assert с аргументами false && "Generic deserialize method of MediaFrame::IAdapter does nothing by default. " "Please, implement it in derived class to properly deserialize the object.". Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
249 Вызывает GAPI_Assert(false && "Generic deserialize method of MediaFrame::IAdapter does nothing by default. " "Please, implement it in derived class to properly deserialize the object.")
```

<a id="sym-713885"></a>

## cv::gapi::core::ocl::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/core.hpp, строка 19 · prototype

```
GAPI_EXPORTS_W cv::gapi::GKernelPackage cv::gapi::core::ocl::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713886"></a>

## cv::gapi::ocl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 49 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::ocl::backend()
```

Комментарий исходника

```
@brief Get a reference to OCL backend.

At the moment, the OCL backend is built atop of OpenCV
"Transparent API" (T-API), see cv::UMat for details.

@sa gapi_std_backends
```

<a id="sym-713887"></a>

## cv::GOCLContext::inArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 62 · function

```
const T & cv::GOCLContext::inArg(int input)
```

Границы Ctags · строки 62–62

```
62 Возвращает m_args.at(input).get<T>()
```

<a id="sym-713888"></a>

## cv::GOCLContext::inMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 65 · prototype

```
const cv::UMat & cv::GOCLContext::inMat(int input)
```

Комментарий исходника

```
Syntax sugar
```

<a id="sym-713889"></a>

## cv::GOCLContext::outMatR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 66 · prototype

```
cv::UMat & cv::GOCLContext::outMatR(int output)
```

Реализация для этой записи пока не установлена.

<a id="sym-713890"></a>

## cv::GOCLContext::inVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 68 · prototype

```
const cv::Scalar & cv::GOCLContext::inVal(int input)
```

Реализация для этой записи пока не установлена.

<a id="sym-713891"></a>

## cv::GOCLContext::outValR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 69 · prototype

```
cv::Scalar & cv::GOCLContext::outValR(int output)
```

Реализация для этой записи пока не установлена.

<a id="sym-713892"></a>

## cv::GOCLContext::outVecR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 70 · function

```
std::vector<T> & cv::GOCLContext::outVecR(int output)
```

Границы Ctags · строки 70–73

```
72 Возвращает outVecRef(output).wref<T>()
```

<a id="sym-713893"></a>

## cv::GOCLContext::outOpaqueR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 74 · function

```
T & cv::GOCLContext::outOpaqueR(int output)
```

Границы Ctags · строки 74–77

```
76 Возвращает outOpaqueRef(output).wref<T>()
```

<a id="sym-713894"></a>

## cv::GOCLContext::outVecRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 80 · prototype

```
detail::VectorRef & cv::GOCLContext::outVecRef(int output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-0714.md#sym-713892)

<a id="sym-713895"></a>

## cv::GOCLContext::outOpaqueRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 81 · prototype

```
detail::OpaqueRef & cv::GOCLContext::outOpaqueRef(int output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-0714.md#sym-713893)

<a id="sym-713896"></a>

## cv::GOCLKernel::GOCLKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 96 · prototype

```
cv::GOCLKernel::GOCLKernel()
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается GOCLKernel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-713897"></a>

## cv::GOCLKernel::GOCLKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 97 · prototype

```
cv::GOCLKernel::GOCLKernel(const F & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-713898"></a>

## cv::GOCLKernel::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 99 · prototype

```
void cv::GOCLKernel::apply(GOCLContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-713899"></a>

## cv::detail::ocl_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 112 · function

```
cv::UMat cv::detail::ocl_get_in::get(GOCLContext & ctx,int idx)
```

Возвращает результат ctx.inMat с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает ctx.inMat(idx)
```

<a id="sym-713900"></a>

## cv::detail::ocl_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 116 · function

```
cv::Scalar cv::detail::ocl_get_in::get(GOCLContext & ctx,int idx)
```

Возвращает результат ctx.inVal с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает ctx.inVal(idx)
```

<a id="sym-713901"></a>

## cv::detail::ocl_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 120 · function

```
const std::vector<U> & cv::detail::ocl_get_in::get(GOCLContext & ctx,int idx)
```

Границы Ctags · строки 120–120

```
120 Возвращает ctx.inArg<VectorRef>(idx).rref<U>()
```

<a id="sym-713902"></a>

## cv::detail::ocl_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 124 · function

```
const U & cv::detail::ocl_get_in::get(GOCLContext & ctx,int idx)
```

Границы Ctags · строки 124–124

```
124 Возвращает ctx.inArg<OpaqueRef>(idx).rref<U>()
```

<a id="sym-713903"></a>

## cv::detail::ocl_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 128 · function

```
T cv::detail::ocl_get_in::get(GOCLContext & ctx,int idx)
```

AST · строки 128–128

```
128 Возвращает ctx.inArg<T>(idx)
```

<a id="sym-713904"></a>

## cv::detail::tracked_cv_umat::tracked_cv_umat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 134 · function

```
cv::detail::tracked_cv_umat::tracked_cv_umat(cv::UMat & m)
```

AST · строки 134–134

```
134 Инициализирует — : r(m), original_data{ nullptr }
134 Пустое тело функции.
```

<a id="sym-713905"></a>

## cv::detail::tracked_cv_umat::operator cv::UMat&

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 139 · function

```
cv::detail::tracked_cv_umat::operator cv::UMat&()
```

Границы Ctags · строки 139–139

```
139 Возвращает r
```

<a id="sym-713906"></a>

## cv::detail::tracked_cv_umat::validate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 140 · function

```
void cv::detail::tracked_cv_umat::validate() const
```

AST · строки 140–149

```
140 Пустое тело функции.
```

<a id="sym-713907"></a>

## cv::detail::postprocess_ocl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 153 · function

```
void cv::detail::postprocess_ocl(Outputs &...outs)
```

AST · строки 153–164

```
155 Объявляет — struct { void operator()(tracked_cv_umat* bm) { bm->validate(); } void operator()(...) { } } validate;
162 Объявляет — int dummy[] = { 0, (validate(&outs), 0)... };
163 Вызывает cv::util::suppress_unused_warning(dummy)
```

<a id="sym-713908"></a>

## cv::detail::postprocess_ocl::__anonf92f2c0f0108::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 157 · function

```
void cv::detail::postprocess_ocl::__anonf92f2c0f0108::operator ()(tracked_cv_umat * bm)
```

Передаёт управление bm->validate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает bm->validate()
```

<a id="sym-713909"></a>

## cv::detail::postprocess_ocl::__anonf92f2c0f0108::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 158 · function

```
void cv::detail::postprocess_ocl::__anonf92f2c0f0108::operator ()(...)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-713910"></a>

## cv::detail::ocl_get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 169 · function

```
tracked_cv_umat cv::detail::ocl_get_out::get(GOCLContext & ctx,int idx)
```

AST · строки 169–173

```
171 Объявляет — auto& r = ctx.outMatR(idx);
172 Возвращает { r }
```

<a id="sym-713911"></a>

## cv::detail::ocl_get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 177 · function

```
cv::Scalar & cv::detail::ocl_get_out::get(GOCLContext & ctx,int idx)
```

Возвращает результат ctx.outValR с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–180

```
179 Возвращает ctx.outValR(idx)
```

<a id="sym-713912"></a>

## cv::detail::ocl_get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 184 · function

```
std::vector<U> & cv::detail::ocl_get_out::get(GOCLContext & ctx,int idx)
```

Границы Ctags · строки 184–184

```
184 Возвращает ctx.outVecR<U>(idx)
```

<a id="sym-713913"></a>

## cv::detail::ocl_get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 188 · function

```
U & cv::detail::ocl_get_out::get(GOCLContext & ctx,int idx)
```

Границы Ctags · строки 188–188

```
188 Возвращает ctx.outOpaqueR<U>(idx)
```

<a id="sym-713914"></a>

## cv::detail::OCLCallHelper::call_and_postprocess::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 202 · function

```
void cv::detail::OCLCallHelper::call_and_postprocess::call(Inputs &&...ins,Outputs &&...outs)
```

AST · строки 202–209

```
206 Вызывает Impl::run(std::forward<Inputs>(ins)..., outs...)
208 Вызывает postprocess_ocl(outs...)
```

<a id="sym-713915"></a>

## cv::detail::OCLCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 213 · function

```
void cv::detail::OCLCallHelper::call_impl(GOCLContext & ctx,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 213–220

```
219 Вызывает call_and_postprocess<decltype(ocl_get_in<Ins>::get(ctx, IIs))...>::call(ocl_get_in<Ins>::get(ctx, IIs)..., ocl_get_out<Outs>::get(ctx, OIs)...)
```

<a id="sym-713916"></a>

## cv::detail::OCLCallHelper::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 222 · function

```
void cv::detail::OCLCallHelper::call(GOCLContext & ctx)
```

AST с фрагментами · строки 222–227

```
224 Фрагмент с неоднозначным синтаксисом — call_impl(ctx, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
226 Операция — ;
```

<a id="sym-713917"></a>

## cv::GOCLKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 241 · function

```
cv::gapi::GBackend cv::GOCLKernelImpl::backend()
```

Возвращает результат cv::gapi::ocl::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает cv::gapi::ocl::backend()
```

<a id="sym-713918"></a>

## cv::GOCLKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/goclkernel.hpp, строка 242 · function

```
cv::GOCLKernel cv::GOCLKernelImpl::kernel()
```

Возвращает результат GOCLKernel с аргументами &P::call. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает GOCLKernel(&P::call)
```

<a id="sym-713919"></a>

## cv::gapi::imgproc::ocl::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/ocl/imgproc.hpp, строка 19 · prototype

```
GAPI_EXPORTS GKernelPackage cv::gapi::imgproc::ocl::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-713920"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 16 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator +(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713921"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 18 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator +(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713922"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 19 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator +(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713923"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 21 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator -(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713924"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 23 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator -(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713925"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 24 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator -(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713926"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 26 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator *(const cv::GMat & lhs,float rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713927"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 27 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator *(float lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713928"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 28 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator *(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713929"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 29 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator *(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713930"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 31 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator /(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713931"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 32 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator /(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713932"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 33 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator /(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713933"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 35 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator &(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713934"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 36 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator |(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713935"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 37 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ^(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713936"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 38 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ~(const cv::GMat & lhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713937"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 40 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator &(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713938"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 41 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator |(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713939"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 42 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ^(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713940"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 44 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator &(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713941"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 45 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator |(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713942"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 46 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ^(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713943"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 48 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713944"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 49 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >=(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713945"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 50 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713946"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 51 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <=(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713947"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 52 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ==(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713948"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 53 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator !=(const cv::GMat & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713949"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 55 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713950"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 56 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >=(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713951"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 57 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713952"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 58 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <=(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713953"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 59 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ==(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713954"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 60 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator !=(const cv::GMat & lhs,const cv::GScalar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713955"></a>

## cv::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 62 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713956"></a>

## cv::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 63 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator >=(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713957"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 64 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713958"></a>

## cv::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 65 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator <=(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713959"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 66 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator ==(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713960"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/operators.hpp, строка 67 · prototype

```
GAPI_EXPORTS cv::GMat cv::operator !=(const cv::GScalar & lhs,const cv::GMat & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-713961"></a>

## detail::assert_abort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/assert.hpp, строка 35 · function

```
void detail::assert_abort(const char * str,int line,const char * file,const char * func)
```

AST · строки 35–40

```
37 Объявляет — std::stringstream ss;
38 Операция — ss << file << ":" << line << ": Assertion " << str << " in function " << func << " failed\n"
39 Вызывает cv::util::throw_error(std::logic_error(ss.str()))
```

<a id="sym-713962"></a>

## cv::to_own

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/convert.hpp, строка 19 · function

```
std::vector<T> cv::to_own(const cv::MatSize & sz)
```

AST · строки 19–26

```
20 Объявляет — std::vector<T> result(sz.dims());
21 Цикл — for (int i = 0; i < sz.dims(); i++)
23   Записывает в result[i] значение static_cast<T>(sz[i])
25 Возвращает result
```

<a id="sym-713963"></a>

## cv::to_own

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/convert.hpp, строка 28 · prototype

```
cv::gapi::own::Mat cv::to_own(Mat &&)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-713964"></a>

## cv::to_own

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/convert.hpp, строка 30 · function

```
cv::gapi::own::Mat cv::to_own(Mat const & m)
```

AST · строки 30–34

```
31 Возвращает (m.dims == 2) ? cv::gapi::own::Mat{m.rows, m.cols, m.type(), m.data, m.step} : cv::gapi::own::Mat{to_own<int>(m.size), m.type(), m.data}
```

<a id="sym-713965"></a>

## cv::gapi::own::to_ocv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/convert.hpp, строка 41 · function

```
cv::Mat cv::gapi::own::to_ocv(Mat const & m)
```

AST · строки 41–45

```
42 Возвращает m.dims.empty() ? cv::Mat{m.rows, m.cols, m.type(), m.data, m.step} : cv::Mat{m.dims, m.type(), m.data}
```

<a id="sym-713966"></a>

## cv::gapi::own::to_ocv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/convert.hpp, строка 47 · prototype

```
cv::Mat cv::gapi::own::to_ocv(Mat &&)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-713967"></a>

## cvFloor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/cvdefs.hpp, строка 158 · function

```
int cvFloor(double value)
```

AST · строки 158–162

```
160 Объявляет — int i = (int)value;
161 Возвращает i - (i > value)
```

<a id="sym-713968"></a>

## cv::gapi::own::detail::assign_row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 26 · function

```
void cv::gapi::own::detail::assign_row(void * ptr,int cols,Scalar const & s)
```

AST · строки 26–36

```
28 Объявляет — auto p = static_cast<T*>(ptr);
29 Цикл — for (int c = 0; c < cols; c++)
31   Цикл — for (int ch = 0; ch < channels; ch++)
33     Записывает в p[c * channels + ch] значение saturate<T>(s[ch], roundd)
```

<a id="sym-713969"></a>

## cv::gapi::own::detail::default_step

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 38 · function

```
size_t cv::gapi::own::detail::default_step(int type,int cols)
```

AST · строки 38–41

```
40 Возвращает CV_ELEM_SIZE(type) * cols
```

<a id="sym-713970"></a>

## cv::gapi::own::detail::MatHeader::MatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 48 · prototype

```
cv::gapi::own::detail::MatHeader::MatHeader()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713971"></a>

## cv::gapi::own::detail::MatHeader::MatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 50 · function

```
cv::gapi::own::detail::MatHeader::MatHeader(int _rows,int _cols,int type,void * _data,size_t _step)
```

AST · строки 50–52

```
51 Инициализирует — : flags((type & TYPE_MASK)), rows(_rows), cols(_cols), data((uchar*)_data), step(_step == AUTO_STEP ? detail::default_step(type, _cols) : _step)
52 Пустое тело функции.
```

<a id="sym-713972"></a>

## cv::gapi::own::detail::MatHeader::MatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 54 · function

```
cv::gapi::own::detail::MatHeader::MatHeader(const std::vector<int> & _dims,int type,void * _data)
```

AST · строки 54–56

```
55 Инициализирует — : flags((type & TYPE_MASK)), data((uchar*)_data), step(0), dims(_dims)
56 Пустое тело функции.
```

<a id="sym-713973"></a>

## cv::gapi::own::detail::MatHeader::MatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 58 · prototype

```
cv::gapi::own::detail::MatHeader::MatHeader(const MatHeader &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713974"></a>

## cv::gapi::own::detail::MatHeader::MatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 59 · function

```
cv::gapi::own::detail::MatHeader::MatHeader(MatHeader && src)
```

AST · строки 59–63

```
59 Инициализирует — : MatHeader(src)
61 Объявляет — MatHeader empty;
62 Записывает в src значение empty
```

<a id="sym-713975"></a>

## cv::gapi::own::detail::MatHeader::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 64 · prototype

```
MatHeader & cv::gapi::own::detail::MatHeader::operator =(const MatHeader &)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-713976"></a>

## cv::gapi::own::detail::MatHeader::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 65 · function

```
MatHeader & cv::gapi::own::detail::MatHeader::operator =(MatHeader && src)
```

Границы Ctags · строки 65–71

```
67 Записывает в *this значение src
68 Объявляет — MatHeader empty;
69 Записывает в src значение empty
70 Возвращает *this
```

<a id="sym-713977"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 91 · prototype

```
cv::gapi::own::Mat::Mat()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713978"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 107 · function

```
cv::gapi::own::Mat::Mat(int _rows,int _cols,int _type,void * _data,size_t _step=AUTO_STEP)
```

AST · строки 107–109

```
108 Инициализирует — : MatHeader (_rows, _cols, _type, _data, _step)
109 Пустое тело функции.
```

<a id="sym-713979"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 111 · function

```
cv::gapi::own::Mat::Mat(const std::vector<int> & _dims,int _type,void * _data)
```

AST · строки 111–113

```
112 Инициализирует — : MatHeader (_dims, _type, _data)
113 Пустое тело функции.
```

<a id="sym-713980"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 115 · function

```
cv::gapi::own::Mat::Mat(std::vector<int> && _dims,int _type,void * _data)
```

AST · строки 115–117

```
116 Инициализирует — : MatHeader (std::move(_dims), _type, _data)
117 Пустое тело функции.
```

<a id="sym-713981"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 119 · function

```
cv::gapi::own::Mat::Mat(Mat const & src,const Rect & roi)
```

AST · строки 119–125

```
120 Инициализирует — : Mat(src)
122 Записывает в rows значение roi.height
123 Записывает в cols значение roi.width
124 Записывает в data значение ptr(roi.y, roi.x)
```

<a id="sym-713982"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 127 · prototype

```
cv::gapi::own::Mat::Mat(Mat const &)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713983"></a>

## cv::gapi::own::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 128 · prototype

```
cv::gapi::own::Mat::Mat(Mat &&)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-713984"></a>

## cv::gapi::own::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 130 · prototype

```
Mat & cv::gapi::own::Mat::operator =(Mat const &)
```

Явное объявление · строки 130–130

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-713985"></a>

## cv::gapi::own::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 131 · prototype

```
Mat & cv::gapi::own::Mat::operator =(Mat &&)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-713986"></a>

## cv::gapi::own::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 136 · function

```
Mat & cv::gapi::own::Mat::operator =(const Scalar & s)
```

Границы Ctags с фрагментами · строки 136–179

```
138 Объявляет — constexpr unsigned max_channels = 4;
139 Операция — using func_p_t = void (*)(void*, int, Scalar const&);
140 Объявляет — using detail::assign_row;
141 Операция — #define TABLE_ENTRY(type) {assign_row<type, 1>, assign_row<type, 2>, assign_row<type, 3>, assign_row<type, 4>}
142 Объявляет — static constexpr func_p_t func_tbl[][max_channels] = { TABLE_ENTRY(uchar), TABLE_ENTRY(schar), TABLE_ENTRY(ushort), TABLE_ENTRY(short), TABLE_ENTRY(int), TABLE_ENTRY(float), TABLE_ENTRY(double) };
151 Операция — #undef TABLE_ENTRY
153 Операция — static_assert(CV_8U == 0 && CV_8S == 1 && CV_16U == 2 && CV_16S == 3 && CV_32S == 4 && CV_32F == 5 && CV_64F == 6, "OCV type ids used as indexes to array, thus exact numbers are important!" );
158 Объявляет — const auto depth = static_cast<unsigned int>(this->depth());
159 Вызывает GAPI_Assert(depth < sizeof(func_tbl)/sizeof(func_tbl[0]))
161 Если (dims.empty())
163   Объявляет — const auto channels = static_cast<unsigned int>(this->channels());
164   Вызывает GAPI_Assert(channels <= max_channels)
166   Объявляет — auto* f = func_tbl[depth][channels - 1];
167   Цикл — for (int r = 0; r < rows; ++r)
169     Вызывает (*f)(static_cast<void *>(ptr(r)), cols, s )
172 Иначе
174   Объявляет — auto* f = func_tbl[depth][0];
176   Вызывает (*f)(static_cast<void *>(data), static_cast<int>(total()), s)
178 Возвращает *this
```

<a id="sym-713987"></a>

## cv::gapi::own::Mat::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 186 · function

```
size_t cv::gapi::own::Mat::elemSize() const
```

AST · строки 186–189

```
188 Возвращает CV_ELEM_SIZE(type())
```

<a id="sym-713988"></a>

## cv::gapi::own::Mat::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 195 · function

```
int cv::gapi::own::Mat::type() const
```

Возвращает результат CV_MAT_TYPE с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает CV_MAT_TYPE(flags)
```

<a id="sym-713989"></a>

## cv::gapi::own::Mat::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 210 · function

```
int cv::gapi::own::Mat::depth() const
```

Возвращает результат CV_MAT_DEPTH с аргументами flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает CV_MAT_DEPTH(flags)
```

<a id="sym-713990"></a>

## cv::gapi::own::Mat::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 217 · function

```
int cv::gapi::own::Mat::channels() const
```

AST · строки 217–217

```
217 Возвращает dims.empty() ? CV_MAT_CN(flags) : -1
```

<a id="sym-713991"></a>

## cv::gapi::own::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 224 · function

```
void cv::gapi::own::Mat::create(int _rows,int _cols,int _type)
```

Передаёт управление create с аргументами Size{_cols, _rows}, _type. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает create(Size{_cols, _rows}, _type)
```

<a id="sym-713992"></a>

## cv::gapi::own::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 232 · function

```
void cv::gapi::own::Mat::create(Size _size,int _type)
```

AST · строки 232–243

```
234 Вызывает GAPI_Assert(_size.height >= 0 && _size.width >= 0)
235 Если (_size != Size{cols, rows} )
237   Объявляет — Mat tmp{_size.height, _size.width, _type, nullptr};
238   Вызывает tmp.memory.reset(new uchar[ tmp.step * tmp.rows], [](uchar * p){delete[] p;})
239   Записывает в tmp.data значение tmp.memory.get()
241   Записывает в *this значение std::move(tmp)
```

<a id="sym-713993"></a>

## cv::gapi::own::Mat::create::__anonf47ca7c10302

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 238 · function

```
cv::gapi::own::Mat::create::__anonf47ca7c10302(uchar * p)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Операция — delete[] p
```

<a id="sym-713994"></a>

## cv::gapi::own::Mat::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 245 · function

```
void cv::gapi::own::Mat::create(const std::vector<int> & _dims,int _type)
```

AST · строки 245–255

```
249 Объявляет — Mat tmp{_dims, _type, nullptr};
251 Объявляет — const auto sz = std::accumulate(_dims.begin(), _dims.end(), 1, std::multiplies<int>());
252 Вызывает tmp.memory.reset(new uchar[CV_ELEM_SIZE(_type)*sz], [](uchar * p){delete[] p;})
253 Записывает в tmp.data значение tmp.memory.get()
254 Записывает в *this значение std::move(tmp)
```

<a id="sym-713995"></a>

## cv::gapi::own::Mat::create::__anonf47ca7c10402

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 252 · function

```
cv::gapi::own::Mat::create::__anonf47ca7c10402(uchar * p)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — []
252 Операция — delete[] p
```

<a id="sym-713996"></a>

## cv::gapi::own::Mat::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 262 · function

```
Mat cv::gapi::own::Mat::clone() const
```

AST · строки 262–267

```
264 Объявляет — Mat m;
265 Вызывает copyTo(m)
266 Возвращает m
```

<a id="sym-713997"></a>

## cv::gapi::own::Mat::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 279 · function

```
void cv::gapi::own::Mat::copyTo(Mat & dst) const
```

AST · строки 279–294

```
281 Если (dims.empty())
283   Вызывает dst.create(rows, cols, type())
284   Цикл — for (int r = 0; r < rows; ++r)
286     Вызывает std::copy_n(ptr(r), detail::default_step(type(),cols), dst.ptr(r))
289 Иначе
291   Вызывает dst.create(dims, depth())
292   Вызывает std::copy_n(data, total()*elemSize(), data)
```

<a id="sym-713998"></a>

## cv::gapi::own::Mat::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 301 · function

```
bool cv::gapi::own::Mat::empty() const
```

AST · строки 301–304

```
303 Возвращает data == 0 || total() == 0
```

<a id="sym-713999"></a>

## cv::gapi::own::Mat::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 311 · function

```
size_t cv::gapi::own::Mat::total() const
```

AST · строки 311–316

```
313 Возвращает dims.empty() ? (static_cast<std::size_t>(rows) * cols) : std::accumulate(dims.begin(), dims.end(), static_cast<std::size_t>(1), std::multiplies<size_t>())
```

<a id="sym-714000"></a>

## cv::gapi::own::Mat::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 321 · function

```
Mat cv::gapi::own::Mat::operator ()(const Rect & roi) const
```

AST · строки 321–324

```
323 Возвращает Mat{*this, roi}
```

