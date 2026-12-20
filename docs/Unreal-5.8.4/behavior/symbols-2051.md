# Записи 2050001–2051000

[По модулям](README.md) · [Предыдущий том](symbols-2050.md) · [Следующий том](symbols-2052.md)

<a id="sym-2050001"></a>

## __lasx_xvmulwh_w_h

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1292 · function

```
__m256i __lasx_xvmulwh_w_h(__m256i in_h,__m256i in_l)
```

AST · строки 1292–1299

```
1293 Объявляет — __m256i tmp0, tmp1, out;
1295 Записывает в tmp0 значение __lasx_xvilvh_h(in_h, in_h)
1296 Записывает в tmp1 значение __lasx_xvilvh_h(in_l, in_l)
1297 Записывает в out значение __lasx_xvmulwev_w_h(tmp0, tmp1)
1298 Возвращает out
```

<a id="sym-2050002"></a>

## __lasx_xvsaddw_hu_hu_bu

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1318 · function

```
__m256i __lasx_xvsaddw_hu_hu_bu(__m256i in_h,__m256i in_l)
```

AST · строки 1318–1325

```
1319 Объявляет — __m256i tmp1, out;
1320 Объявляет — __m256i zero = {0};
1322 Записывает в tmp1 значение __lasx_xvilvl_b(zero, in_l)
1323 Записывает в out значение __lasx_xvsadd_hu(in_h, tmp1)
1324 Возвращает out
```

<a id="sym-2050003"></a>

## __lasx_xvclip_h

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1343 · function

```
__m256i __lasx_xvclip_h(__m256i in,__m256i min,__m256i max)
```

AST · строки 1343–1349

```
1344 Объявляет — __m256i out;
1346 Записывает в out значение __lasx_xvmax_h(min, in)
1347 Записывает в out значение __lasx_xvmin_h(max, out)
1348 Возвращает out
```

<a id="sym-2050004"></a>

## __lasx_xvclip255_h

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1361 · function

```
__m256i __lasx_xvclip255_h(__m256i in)
```

AST · строки 1361–1367

```
1362 Объявляет — __m256i out;
1364 Записывает в out значение __lasx_xvmaxi_h(in, 0)
1365 Записывает в out значение __lasx_xvsat_hu(out, 7)
1366 Возвращает out
```

<a id="sym-2050005"></a>

## __lasx_xvclip255_w

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1381 · function

```
__m256i __lasx_xvclip255_w(__m256i in)
```

AST · строки 1381–1387

```
1382 Объявляет — __m256i out;
1384 Записывает в out значение __lasx_xvmaxi_w(in, 0)
1385 Записывает в out значение __lasx_xvsat_wu(out, 7)
1386 Возвращает out
```

<a id="sym-2050006"></a>

## __lasx_xvsplati_l_h

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1405 · function

```
__m256i __lasx_xvsplati_l_h(__m256i in,int idx)
```

AST · строки 1405–1411

```
1406 Объявляет — __m256i out;
1408 Записывает в out значение __lasx_xvpermi_q(in, in, 0x02)
1409 Записывает в out значение __lasx_xvreplve_h(out, idx)
1410 Возвращает out
```

<a id="sym-2050007"></a>

## __lasx_xvsplati_h_h

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/loongson_intrinsics.h, строка 1429 · function

```
__m256i __lasx_xvsplati_h_h(__m256i in,int idx)
```

AST · строки 1429–1435

```
1430 Объявляет — __m256i out;
1432 Записывает в out значение __lasx_xvpermi_q(in, in, 0x13)
1433 Записывает в out значение __lasx_xvreplve_h(out, idx)
1434 Возвращает out
```

<a id="sym-2050008"></a>

## libyuv::ValidateJpeg

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 29 · prototype

```
LIBYUV_BOOL libyuv::ValidateJpeg(const uint8_t * sample,size_t sample_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050009"></a>

## libyuv::MJpegDecoder::MJpegDecoder

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 79 · prototype

```
libyuv::MJpegDecoder::MJpegDecoder()
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается MJpegDecoder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2050010"></a>

## libyuv::MJpegDecoder::~MJpegDecoder

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 80 · prototype

```
libyuv::MJpegDecoder::~MJpegDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050011"></a>

## libyuv::MJpegDecoder::LoadFrame

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 88 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::LoadFrame(const uint8_t * src,size_t src_len)
```

Комментарий исходника

```
Loads a new frame, reads its headers, and determines the uncompressed
image format.
Returns LIBYUV_TRUE if image looks valid and format is supported.
If return value is LIBYUV_TRUE, then the values for all the following
getters are populated.
src_len is the size of the compressed mjpeg frame in bytes.
```

<a id="sym-2050012"></a>

## libyuv::MJpegDecoder::GetWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 91 · prototype

```
int libyuv::MJpegDecoder::GetWidth()
```

Комментарий исходника

```
Returns width of the last loaded frame in pixels.
```

<a id="sym-2050013"></a>

## libyuv::MJpegDecoder::GetHeight

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 94 · prototype

```
int libyuv::MJpegDecoder::GetHeight()
```

Комментарий исходника

```
Returns height of the last loaded frame in pixels.
```

<a id="sym-2050014"></a>

## libyuv::MJpegDecoder::GetColorSpace

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 98 · prototype

```
int libyuv::MJpegDecoder::GetColorSpace()
```

Комментарий исходника

```
Returns format of the last loaded frame. The return value is one of the
kColorSpace* constants.
```

<a id="sym-2050015"></a>

## libyuv::MJpegDecoder::GetNumComponents

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 101 · prototype

```
int libyuv::MJpegDecoder::GetNumComponents()
```

Комментарий исходника

```
Number of color components in the color space.
```

<a id="sym-2050016"></a>

## libyuv::MJpegDecoder::GetHorizSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 104 · prototype

```
int libyuv::MJpegDecoder::GetHorizSampFactor(int component)
```

Комментарий исходника

```
Sample factors of the n-th component.
```

<a id="sym-2050017"></a>

## libyuv::MJpegDecoder::GetVertSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 106 · prototype

```
int libyuv::MJpegDecoder::GetVertSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050018"></a>

## libyuv::MJpegDecoder::GetHorizSubSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 108 · prototype

```
int libyuv::MJpegDecoder::GetHorizSubSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050019"></a>

## libyuv::MJpegDecoder::GetVertSubSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 110 · prototype

```
int libyuv::MJpegDecoder::GetVertSubSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050020"></a>

## libyuv::MJpegDecoder::GetImageScanlinesPerImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 113 · prototype

```
int libyuv::MJpegDecoder::GetImageScanlinesPerImcuRow()
```

Комментарий исходника

```
Public for testability.
```

<a id="sym-2050021"></a>

## libyuv::MJpegDecoder::GetComponentScanlinesPerImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 116 · prototype

```
int libyuv::MJpegDecoder::GetComponentScanlinesPerImcuRow(int component)
```

Комментарий исходника

```
Public for testability.
```

<a id="sym-2050022"></a>

## libyuv::MJpegDecoder::GetComponentWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 119 · prototype

```
int libyuv::MJpegDecoder::GetComponentWidth(int component)
```

Комментарий исходника

```
Width of a component in bytes.
```

<a id="sym-2050023"></a>

## libyuv::MJpegDecoder::GetComponentHeight

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 122 · prototype

```
int libyuv::MJpegDecoder::GetComponentHeight(int component)
```

Комментарий исходника

```
Height of a component.
```

<a id="sym-2050024"></a>

## libyuv::MJpegDecoder::GetComponentStride

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 125 · prototype

```
int libyuv::MJpegDecoder::GetComponentStride(int component)
```

Комментарий исходника

```
Width of a component in bytes with padding for DCTSIZE. Public for testing.
```

<a id="sym-2050025"></a>

## libyuv::MJpegDecoder::GetComponentSize

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 128 · prototype

```
int libyuv::MJpegDecoder::GetComponentSize(int component)
```

Комментарий исходника

```
Size of a component in bytes.
```

<a id="sym-2050026"></a>

## libyuv::MJpegDecoder::UnloadFrame

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 132 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::UnloadFrame()
```

Комментарий исходника

```
Call this after LoadFrame() if you decide you don't want to decode it
after all.
```

<a id="sym-2050027"></a>

## libyuv::MJpegDecoder::DecodeToBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 141 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeToBuffers(uint8_t ** planes,int dst_width,int dst_height)
```

Комментарий исходника

```
Decodes the entire image into a one-buffer-per-color-component format.
dst_width must match exactly. dst_height must be <= to image height; if
less, the image is cropped. "planes" must have size equal to at least
GetNumComponents() and they must point to non-overlapping buffers of size
at least GetComponentSize(i). The pointers in planes are incremented
to point to after the end of the written data.
TODO(fbarchard): Add dst_x, dst_y to allow specific rect to be decoded.
```

<a id="sym-2050028"></a>

## libyuv::MJpegDecoder::DecodeToCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 147 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeToCallback(CallbackFunction fn,void * opaque,int dst_width,int dst_height)
```

Комментарий исходника

```
Decodes the entire image and passes the data via repeated calls to a
callback function. Each call will get the data for a whole number of
image scanlines.
TODO(fbarchard): Add dst_x, dst_y to allow specific rect to be decoded.
```

<a id="sym-2050029"></a>

## libyuv::MJpegDecoder::JpegSubsamplingTypeHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 153 · prototype

```
JpegSubsamplingType libyuv::MJpegDecoder::JpegSubsamplingTypeHelper(int * subsample_x,int * subsample_y,int number_of_components)
```

Комментарий исходника

```
The helper function which recognizes the jpeg sub-sampling type.
```

<a id="sym-2050030"></a>

## libyuv::MJpegDecoder::AllocOutputBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 159 · prototype

```
void libyuv::MJpegDecoder::AllocOutputBuffers(int num_outbufs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050031"></a>

## libyuv::MJpegDecoder::DestroyOutputBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 160 · prototype

```
void libyuv::MJpegDecoder::DestroyOutputBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050032"></a>

## libyuv::MJpegDecoder::StartDecode

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 162 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::StartDecode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050033"></a>

## libyuv::MJpegDecoder::FinishDecode

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 163 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::FinishDecode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050034"></a>

## libyuv::MJpegDecoder::SetScanlinePointers

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 165 · prototype

```
void libyuv::MJpegDecoder::SetScanlinePointers(uint8_t ** data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050035"></a>

## libyuv::MJpegDecoder::DecodeImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 166 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeImcuRow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050036"></a>

## libyuv::MJpegDecoder::GetComponentScanlinePadding

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 168 · prototype

```
int libyuv::MJpegDecoder::GetComponentScanlinePadding(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050037"></a>

## libyuv::CopyPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 45 · prototype

```
LIBYUV_API void libyuv::CopyPlane(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050038"></a>

## libyuv::CopyPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 53 · prototype

```
LIBYUV_API void libyuv::CopyPlane_16(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050039"></a>

## libyuv::Convert16To8Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 61 · prototype

```
LIBYUV_API void libyuv::Convert16To8Plane(const uint16_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050040"></a>

## libyuv::Convert8To16Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 70 · prototype

```
LIBYUV_API void libyuv::Convert8To16Plane(const uint8_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050041"></a>

## libyuv::SetPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 80 · prototype

```
LIBYUV_API void libyuv::SetPlane(uint8_t * dst_y,int dst_stride_y,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050042"></a>

## libyuv::DetilePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 88 · prototype

```
LIBYUV_API void libyuv::DetilePlane(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height,int tile_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050043"></a>

## libyuv::DetileSplitUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 98 · prototype

```
LIBYUV_API void libyuv::DetileSplitUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,int tile_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050044"></a>

## libyuv::DetileToYUY2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 109 · prototype

```
void libyuv::DetileToYUY2(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_yuy2,int dst_stride_yuy2,int width,int height,int tile_height)
```

Комментарий исходника

```
Convert a Y and UV plane of tiles into interlaced YUY2.
```

<a id="sym-2050045"></a>

## libyuv::SplitUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 121 · prototype

```
LIBYUV_API void libyuv::SplitUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050046"></a>

## libyuv::MergeUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 132 · prototype

```
LIBYUV_API void libyuv::MergeUVPlane(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050047"></a>

## libyuv::SplitUVPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 143 · prototype

```
LIBYUV_API void libyuv::SplitUVPlane_16(const uint16_t * src_uv,int src_stride_uv,uint16_t * dst_u,int dst_stride_u,uint16_t * dst_v,int dst_stride_v,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050048"></a>

## libyuv::MergeUVPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 155 · prototype

```
LIBYUV_API void libyuv::MergeUVPlane_16(const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint16_t * dst_uv,int dst_stride_uv,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050049"></a>

## libyuv::ConvertToMSBPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 167 · prototype

```
LIBYUV_API void libyuv::ConvertToMSBPlane_16(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050050"></a>

## libyuv::ConvertToLSBPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 177 · prototype

```
LIBYUV_API void libyuv::ConvertToLSBPlane_16(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050051"></a>

## libyuv::HalfMergeUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 189 · prototype

```
LIBYUV_API void libyuv::HalfMergeUVPlane(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050052"></a>

## libyuv::SwapUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 200 · prototype

```
LIBYUV_API void libyuv::SwapUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050053"></a>

## libyuv::SplitRGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 209 · prototype

```
LIBYUV_API void libyuv::SplitRGBPlane(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_r,int dst_stride_r,uint8_t * dst_g,int dst_stride_g,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050054"></a>

## libyuv::MergeRGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 222 · prototype

```
LIBYUV_API void libyuv::MergeRGBPlane(const uint8_t * src_r,int src_stride_r,const uint8_t * src_g,int src_stride_g,const uint8_t * src_b,int src_stride_b,uint8_t * dst_rgb,int dst_stride_rgb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050055"></a>

## libyuv::SplitARGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 236 · prototype

```
LIBYUV_API void libyuv::SplitARGBPlane(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_r,int dst_stride_r,uint8_t * dst_g,int dst_stride_g,uint8_t * dst_b,int dst_stride_b,uint8_t * dst_a,int dst_stride_a,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050056"></a>

## libyuv::MergeARGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 252 · prototype

```
LIBYUV_API void libyuv::MergeARGBPlane(const uint8_t * src_r,int src_stride_r,const uint8_t * src_g,int src_stride_g,const uint8_t * src_b,int src_stride_b,const uint8_t * src_a,int src_stride_a,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050057"></a>

## libyuv::MergeXR30Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 269 · prototype

```
LIBYUV_API void libyuv::MergeXR30Plane(const uint16_t * src_r,int src_stride_r,const uint16_t * src_g,int src_stride_g,const uint16_t * src_b,int src_stride_b,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050058"></a>

## libyuv::MergeAR64Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 286 · prototype

```
LIBYUV_API void libyuv::MergeAR64Plane(const uint16_t * src_r,int src_stride_r,const uint16_t * src_g,int src_stride_g,const uint16_t * src_b,int src_stride_b,const uint16_t * src_a,int src_stride_a,uint16_t * dst_ar64,int dst_stride_ar64,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050059"></a>

## libyuv::MergeARGB16To8Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 305 · prototype

```
LIBYUV_API void libyuv::MergeARGB16To8Plane(const uint16_t * src_r,int src_stride_r,const uint16_t * src_g,int src_stride_g,const uint16_t * src_b,int src_stride_b,const uint16_t * src_a,int src_stride_a,uint8_t * dst_argb,int dst_stride_argb,int width,int height,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050060"></a>

## libyuv::I400ToI400

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 321 · prototype

```
LIBYUV_API int libyuv::I400ToI400(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050061"></a>

## libyuv::I422Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 333 · prototype

```
LIBYUV_API int libyuv::I422Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050062"></a>

## libyuv::I444Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 351 · prototype

```
LIBYUV_API int libyuv::I444Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050063"></a>

## libyuv::I210Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 369 · prototype

```
LIBYUV_API int libyuv::I210Copy(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint16_t * dst_y,int dst_stride_y,uint16_t * dst_u,int dst_stride_u,uint16_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050064"></a>

## libyuv::NV12Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 385 · prototype

```
int libyuv::NV12Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Комментарий исходника

```
Copy NV12. Supports inverting.
```

<a id="sym-2050065"></a>

## libyuv::NV21Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 397 · prototype

```
int libyuv::NV21Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Комментарий исходника

```
Copy NV21. Supports inverting.
```

<a id="sym-2050066"></a>

## libyuv::YUY2ToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 410 · prototype

```
LIBYUV_API int libyuv::YUY2ToI422(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050067"></a>

## libyuv::UYVYToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 423 · prototype

```
LIBYUV_API int libyuv::UYVYToI422(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050068"></a>

## libyuv::YUY2ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 435 · prototype

```
LIBYUV_API int libyuv::YUY2ToNV12(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050069"></a>

## libyuv::UYVYToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 445 · prototype

```
LIBYUV_API int libyuv::UYVYToNV12(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050070"></a>

## libyuv::NV21ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 456 · prototype

```
LIBYUV_API int libyuv::NV21ToNV12(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050071"></a>

## libyuv::YUY2ToY

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 468 · prototype

```
LIBYUV_API int libyuv::YUY2ToY(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050072"></a>

## libyuv::UYVYToY

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 476 · prototype

```
LIBYUV_API int libyuv::UYVYToY(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050073"></a>

## libyuv::I420ToI400

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 485 · prototype

```
LIBYUV_API int libyuv::I420ToI400(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050074"></a>

## libyuv::I420Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 502 · prototype

```
LIBYUV_API int libyuv::I420Mirror(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050075"></a>

## libyuv::I400Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 523 · prototype

```
LIBYUV_API int libyuv::I400Mirror(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050076"></a>

## libyuv::NV12Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 535 · prototype

```
LIBYUV_API int libyuv::NV12Mirror(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050077"></a>

## libyuv::ARGBMirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 551 · prototype

```
LIBYUV_API int libyuv::ARGBMirror(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050078"></a>

## libyuv::RGB24Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 563 · prototype

```
LIBYUV_API int libyuv::RGB24Mirror(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050079"></a>

## libyuv::MirrorPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 572 · prototype

```
LIBYUV_API void libyuv::MirrorPlane(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050080"></a>

## libyuv::MirrorUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 581 · prototype

```
LIBYUV_API void libyuv::MirrorUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050081"></a>

## libyuv::RAWToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 592 · prototype

```
LIBYUV_API int libyuv::RAWToRGB24(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050082"></a>

## libyuv::I420Rect

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 601 · prototype

```
LIBYUV_API int libyuv::I420Rect(uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int x,int y,int width,int height,int value_y,int value_u,int value_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050083"></a>

## libyuv::ARGBRect

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 617 · prototype

```
LIBYUV_API int libyuv::ARGBRect(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050084"></a>

## libyuv::ARGBGrayTo

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 627 · prototype

```
LIBYUV_API int libyuv::ARGBGrayTo(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050085"></a>

## libyuv::ARGBGray

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 636 · prototype

```
LIBYUV_API int libyuv::ARGBGray(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050086"></a>

## libyuv::ARGBSepia

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 645 · prototype

```
LIBYUV_API int libyuv::ARGBSepia(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050087"></a>

## libyuv::ARGBColorMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 659 · prototype

```
LIBYUV_API int libyuv::ARGBColorMatrix(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const int8_t * matrix_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050088"></a>

## libyuv::RGBColorMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 674 · prototype

```
LIBYUV_API int libyuv::RGBColorMatrix(uint8_t * dst_argb,int dst_stride_argb,const int8_t * matrix_rgb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050089"></a>

## libyuv::ARGBColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 685 · prototype

```
LIBYUV_API int libyuv::ARGBColorTable(uint8_t * dst_argb,int dst_stride_argb,const uint8_t * table_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050090"></a>

## libyuv::RGBColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 696 · prototype

```
LIBYUV_API int libyuv::RGBColorTable(uint8_t * dst_argb,int dst_stride_argb,const uint8_t * table_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050091"></a>

## libyuv::ARGBLumaColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 708 · prototype

```
LIBYUV_API int libyuv::ARGBLumaColorTable(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const uint8_t * luma,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050092"></a>

## libyuv::ARGBPolynomial

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 725 · prototype

```
LIBYUV_API int libyuv::ARGBPolynomial(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const float * poly,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050093"></a>

## libyuv::HalfFloatPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 736 · prototype

```
LIBYUV_API int libyuv::HalfFloatPlane(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,float scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050094"></a>

## libyuv::ByteToFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 746 · prototype

```
LIBYUV_API int libyuv::ByteToFloat(const uint8_t * src_y,float * dst_y,float scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050095"></a>

## libyuv::ARGBQuantize

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 753 · prototype

```
LIBYUV_API int libyuv::ARGBQuantize(uint8_t * dst_argb,int dst_stride_argb,int scale,int interval_size,int interval_offset,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050096"></a>

## libyuv::ARGBCopy

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 765 · prototype

```
LIBYUV_API int libyuv::ARGBCopy(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050097"></a>

## libyuv::ARGBCopyAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 774 · prototype

```
LIBYUV_API int libyuv::ARGBCopyAlpha(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050098"></a>

## libyuv::ARGBExtractAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 783 · prototype

```
LIBYUV_API int libyuv::ARGBExtractAlpha(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_a,int dst_stride_a,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050099"></a>

## libyuv::ARGBCopyYToAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 792 · prototype

```
LIBYUV_API int libyuv::ARGBCopyYToAlpha(const uint8_t * src_y,int src_stride_y,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050100"></a>

## libyuv::GetARGBBlend

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 806 · prototype

```
LIBYUV_API ARGBBlendRow libyuv::GetARGBBlend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2050101"></a>

## libyuv::ARGBBlend

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 812 · prototype

```
LIBYUV_API int libyuv::ARGBBlend(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050102"></a>

## libyuv::BlendPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 824 · prototype

```
LIBYUV_API int libyuv::BlendPlane(const uint8_t * src_y0,int src_stride_y0,const uint8_t * src_y1,int src_stride_y1,const uint8_t * alpha,int alpha_stride,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050103"></a>

## libyuv::I420Blend

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 839 · prototype

```
LIBYUV_API int libyuv::I420Blend(const uint8_t * src_y0,int src_stride_y0,const uint8_t * src_u0,int src_stride_u0,const uint8_t * src_v0,int src_stride_v0,const uint8_t * src_y1,int src_stride_y1,const uint8_t * src_u1,int src_stride_u1,const uint8_t * src_v1,int src_stride_v1,const uint8_t * alpha,int alpha_stride,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050104"></a>

## libyuv::ARGBMultiply

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 864 · prototype

```
LIBYUV_API int libyuv::ARGBMultiply(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050105"></a>

## libyuv::ARGBAdd

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 875 · prototype

```
LIBYUV_API int libyuv::ARGBAdd(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050106"></a>

## libyuv::ARGBSubtract

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 886 · prototype

```
LIBYUV_API int libyuv::ARGBSubtract(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050107"></a>

## libyuv::I422ToYUY2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 897 · prototype

```
LIBYUV_API int libyuv::I422ToYUY2(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_yuy2,int dst_stride_yuy2,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050108"></a>

## libyuv::I422ToUYVY

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 910 · prototype

```
LIBYUV_API int libyuv::I422ToUYVY(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uyvy,int dst_stride_uyvy,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050109"></a>

## libyuv::ARGBAttenuate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 923 · prototype

```
LIBYUV_API int libyuv::ARGBAttenuate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050110"></a>

## libyuv::ARGBUnattenuate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 932 · prototype

```
LIBYUV_API int libyuv::ARGBUnattenuate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050111"></a>

## libyuv::ARGBComputeCumulativeSum

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 943 · prototype

```
LIBYUV_API int libyuv::ARGBComputeCumulativeSum(const uint8_t * src_argb,int src_stride_argb,int32_t * dst_cumsum,int dst_stride32_cumsum,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050112"></a>

## libyuv::ARGBBlur

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 957 · prototype

```
LIBYUV_API int libyuv::ARGBBlur(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int32_t * dst_cumsum,int dst_stride32_cumsum,int width,int height,int radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050113"></a>

## libyuv::GaussPlane_F32

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 973 · prototype

```
LIBYUV_API int libyuv::GaussPlane_F32(const float * src,int src_stride,float * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050114"></a>

## libyuv::ARGBShade

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 982 · prototype

```
LIBYUV_API int libyuv::ARGBShade(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050115"></a>

## libyuv::InterpolatePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 995 · prototype

```
LIBYUV_API int libyuv::InterpolatePlane(const uint8_t * src0,int src_stride0,const uint8_t * src1,int src_stride1,uint8_t * dst,int dst_stride,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050116"></a>

## libyuv::InterpolatePlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1010 · prototype

```
LIBYUV_API int libyuv::InterpolatePlane_16(const uint16_t * src0,int src_stride0,const uint16_t * src1,int src_stride1,uint16_t * dst,int dst_stride,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050117"></a>

## libyuv::ARGBInterpolate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1023 · prototype

```
LIBYUV_API int libyuv::ARGBInterpolate(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050118"></a>

## libyuv::I420Interpolate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1037 · prototype

```
LIBYUV_API int libyuv::I420Interpolate(const uint8_t * src0_y,int src0_stride_y,const uint8_t * src0_u,int src0_stride_u,const uint8_t * src0_v,int src0_stride_v,const uint8_t * src1_y,int src1_stride_y,const uint8_t * src1_u,int src1_stride_u,const uint8_t * src1_v,int src1_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050119"></a>

## libyuv::ARGBAffineRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1062 · prototype

```
LIBYUV_API void libyuv::ARGBAffineRow_C(const uint8_t * src_argb,int src_argb_stride,uint8_t * dst_argb,const float * uv_dudv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050120"></a>

## libyuv::ARGBAffineRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1069 · prototype

```
LIBYUV_API void libyuv::ARGBAffineRow_SSE2(const uint8_t * src_argb,int src_argb_stride,uint8_t * dst_argb,const float * uv_dudv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050121"></a>

## libyuv::ARGBShuffle

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1078 · prototype

```
LIBYUV_API int libyuv::ARGBShuffle(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_argb,int dst_stride_argb,const uint8_t * shuffler,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050122"></a>

## libyuv::AR64Shuffle

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1089 · prototype

```
LIBYUV_API int libyuv::AR64Shuffle(const uint16_t * src_ar64,int src_stride_ar64,uint16_t * dst_ar64,int dst_stride_ar64,const uint8_t * shuffler,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050123"></a>

## libyuv::ARGBSobelToPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1099 · prototype

```
LIBYUV_API int libyuv::ARGBSobelToPlane(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050124"></a>

## libyuv::ARGBSobel

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1108 · prototype

```
LIBYUV_API int libyuv::ARGBSobel(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050125"></a>

## libyuv::ARGBSobelXY

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/planar_functions.h, строка 1117 · prototype

```
LIBYUV_API int libyuv::ARGBSobelXY(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050126"></a>

## libyuv::I420Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 36 · prototype

```
LIBYUV_API int libyuv::I420Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050127"></a>

## libyuv::I422Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 54 · prototype

```
LIBYUV_API int libyuv::I422Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050128"></a>

## libyuv::I444Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 72 · prototype

```
LIBYUV_API int libyuv::I444Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050129"></a>

## libyuv::NV12ToI420Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 90 · prototype

```
LIBYUV_API int libyuv::NV12ToI420Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050130"></a>

## libyuv::Android420ToI420Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 107 · prototype

```
LIBYUV_API int libyuv::Android420ToI420Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,int src_pixel_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050131"></a>

## libyuv::RotatePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 126 · prototype

```
LIBYUV_API int libyuv::RotatePlane(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050132"></a>

## libyuv::RotatePlane90

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 136 · prototype

```
LIBYUV_API void libyuv::RotatePlane90(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050133"></a>

## libyuv::RotatePlane180

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 144 · prototype

```
LIBYUV_API void libyuv::RotatePlane180(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050134"></a>

## libyuv::RotatePlane270

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 152 · prototype

```
LIBYUV_API void libyuv::RotatePlane270(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050135"></a>

## libyuv::SplitRotateUV

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 165 · prototype

```
LIBYUV_API int libyuv::SplitRotateUV(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050136"></a>

## libyuv::SplitRotateUV90

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 176 · prototype

```
LIBYUV_API void libyuv::SplitRotateUV90(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050137"></a>

## libyuv::SplitRotateUV180

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 186 · prototype

```
LIBYUV_API void libyuv::SplitRotateUV180(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050138"></a>

## libyuv::SplitRotateUV270

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 196 · prototype

```
LIBYUV_API void libyuv::SplitRotateUV270(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050139"></a>

## libyuv::TransposePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 210 · prototype

```
LIBYUV_API void libyuv::TransposePlane(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050140"></a>

## libyuv::SplitTransposeUV

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate.h, строка 218 · prototype

```
LIBYUV_API void libyuv::SplitTransposeUV(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050141"></a>

## libyuv::ARGBRotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_argb.h, строка 24 · prototype

```
LIBYUV_API int libyuv::ARGBRotate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int src_width,int src_height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050142"></a>

## libyuv::TransposeWxH_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 69 · prototype

```
void libyuv::TransposeWxH_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050143"></a>

## libyuv::TransposeWx8_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 76 · prototype

```
void libyuv::TransposeWx8_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050144"></a>

## libyuv::TransposeWx16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 81 · prototype

```
void libyuv::TransposeWx16_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050145"></a>

## libyuv::TransposeWx8_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 86 · prototype

```
void libyuv::TransposeWx8_NEON(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050146"></a>

## libyuv::TransposeWx8_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 91 · prototype

```
void libyuv::TransposeWx8_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050147"></a>

## libyuv::TransposeWx8_Fast_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 96 · prototype

```
void libyuv::TransposeWx8_Fast_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050148"></a>

## libyuv::TransposeWx16_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 101 · prototype

```
void libyuv::TransposeWx16_MSA(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050149"></a>

## libyuv::TransposeWx16_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 106 · prototype

```
void libyuv::TransposeWx16_LSX(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050150"></a>

## libyuv::TransposeWx8_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 112 · prototype

```
void libyuv::TransposeWx8_Any_NEON(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050151"></a>

## libyuv::TransposeWx8_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 117 · prototype

```
void libyuv::TransposeWx8_Any_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050152"></a>

## libyuv::TransposeWx8_Fast_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 122 · prototype

```
void libyuv::TransposeWx8_Fast_Any_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050153"></a>

## libyuv::TransposeWx16_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 127 · prototype

```
void libyuv::TransposeWx16_Any_MSA(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050154"></a>

## libyuv::TransposeWx16_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 132 · prototype

```
void libyuv::TransposeWx16_Any_LSX(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050155"></a>

## libyuv::TransposeUVWxH_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 138 · prototype

```
void libyuv::TransposeUVWxH_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050156"></a>

## libyuv::TransposeUVWx8_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 147 · prototype

```
void libyuv::TransposeUVWx8_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050157"></a>

## libyuv::TransposeUVWx16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 154 · prototype

```
void libyuv::TransposeUVWx16_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050158"></a>

## libyuv::TransposeUVWx8_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 161 · prototype

```
void libyuv::TransposeUVWx8_SSE2(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050159"></a>

## libyuv::TransposeUVWx8_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 168 · prototype

```
void libyuv::TransposeUVWx8_NEON(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050160"></a>

## libyuv::TransposeUVWx16_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 175 · prototype

```
void libyuv::TransposeUVWx16_MSA(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050161"></a>

## libyuv::TransposeUVWx16_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 182 · prototype

```
void libyuv::TransposeUVWx16_LSX(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050162"></a>

## libyuv::TransposeUVWx8_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 190 · prototype

```
void libyuv::TransposeUVWx8_Any_SSE2(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050163"></a>

## libyuv::TransposeUVWx8_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 197 · prototype

```
void libyuv::TransposeUVWx8_Any_NEON(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050164"></a>

## libyuv::TransposeUVWx16_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 204 · prototype

```
void libyuv::TransposeUVWx16_Any_MSA(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050165"></a>

## libyuv::TransposeUVWx16_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/rotate_row.h, строка 211 · prototype

```
void libyuv::TransposeUVWx16_Any_LSX(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050166"></a>

## libyuv::I444ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 900 · prototype

```
void libyuv::I444ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050167"></a>

## libyuv::I444ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 906 · prototype

```
void libyuv::I444ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050168"></a>

## libyuv::I422ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 912 · prototype

```
void libyuv::I422ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050169"></a>

## libyuv::I444AlphaToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 918 · prototype

```
void libyuv::I444AlphaToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050170"></a>

## libyuv::I422AlphaToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 925 · prototype

```
void libyuv::I422AlphaToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050171"></a>

## libyuv::I422ToRGBARow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 932 · prototype

```
void libyuv::I422ToRGBARow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgba,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050172"></a>

## libyuv::I422ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 938 · prototype

```
void libyuv::I422ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050173"></a>

## libyuv::I422ToRGB565Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 944 · prototype

```
void libyuv::I422ToRGB565Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050174"></a>

## libyuv::I422ToARGB1555Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 950 · prototype

```
void libyuv::I422ToARGB1555Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050175"></a>

## libyuv::I422ToARGB4444Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 956 · prototype

```
void libyuv::I422ToARGB4444Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050176"></a>

## libyuv::NV12ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 962 · prototype

```
void libyuv::NV12ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050177"></a>

## libyuv::NV12ToRGB565Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 967 · prototype

```
void libyuv::NV12ToRGB565Row_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050178"></a>

## libyuv::NV21ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 972 · prototype

```
void libyuv::NV21ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050179"></a>

## libyuv::NV12ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 977 · prototype

```
void libyuv::NV12ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050180"></a>

## libyuv::NV21ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 982 · prototype

```
void libyuv::NV21ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050181"></a>

## libyuv::NV21ToYUV24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 987 · prototype

```
void libyuv::NV21ToYUV24Row_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_yuv24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050182"></a>

## libyuv::YUY2ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 991 · prototype

```
void libyuv::YUY2ToARGBRow_NEON(const uint8_t * src_yuy2,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050183"></a>

## libyuv::UYVYToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 995 · prototype

```
void libyuv::UYVYToARGBRow_NEON(const uint8_t * src_uyvy,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050184"></a>

## libyuv::I444ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 999 · prototype

```
void libyuv::I444ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050185"></a>

## libyuv::I444ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1005 · prototype

```
void libyuv::I444ToARGBRow_LSX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050186"></a>

## libyuv::I422ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1012 · prototype

```
void libyuv::I422ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050187"></a>

## libyuv::I422ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1018 · prototype

```
void libyuv::I422ToARGBRow_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050188"></a>

## libyuv::I422ToRGBARow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1024 · prototype

```
void libyuv::I422ToRGBARow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050189"></a>

## libyuv::I422ToRGBARow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1030 · prototype

```
void libyuv::I422ToRGBARow_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050190"></a>

## libyuv::I422AlphaToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1036 · prototype

```
void libyuv::I422AlphaToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050191"></a>

## libyuv::I422AlphaToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1043 · prototype

```
void libyuv::I422AlphaToARGBRow_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050192"></a>

## libyuv::I422ToRGB24Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1050 · prototype

```
void libyuv::I422ToRGB24Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050193"></a>

## libyuv::I422ToRGB24Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1056 · prototype

```
void libyuv::I422ToRGB24Row_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050194"></a>

## libyuv::I422ToRGB565Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1062 · prototype

```
void libyuv::I422ToRGB565Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050195"></a>

## libyuv::I422ToRGB565Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1068 · prototype

```
void libyuv::I422ToRGB565Row_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050196"></a>

## libyuv::I422ToARGB4444Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1074 · prototype

```
void libyuv::I422ToARGB4444Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050197"></a>

## libyuv::I422ToARGB4444Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1080 · prototype

```
void libyuv::I422ToARGB4444Row_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050198"></a>

## libyuv::I422ToARGB1555Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1086 · prototype

```
void libyuv::I422ToARGB1555Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050199"></a>

## libyuv::I422ToARGB1555Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1092 · prototype

```
void libyuv::I422ToARGB1555Row_LASX(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050200"></a>

## libyuv::NV12ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1098 · prototype

```
void libyuv::NV12ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050201"></a>

## libyuv::NV12ToRGB565Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1103 · prototype

```
void libyuv::NV12ToRGB565Row_MSA(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050202"></a>

## libyuv::NV21ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1108 · prototype

```
void libyuv::NV21ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050203"></a>

## libyuv::YUY2ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1113 · prototype

```
void libyuv::YUY2ToARGBRow_MSA(const uint8_t * src_yuy2,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050204"></a>

## libyuv::UYVYToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1117 · prototype

```
void libyuv::UYVYToARGBRow_MSA(const uint8_t * src_uyvy,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050205"></a>

## libyuv::NV12ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1122 · prototype

```
void libyuv::NV12ToARGBRow_LSX(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050206"></a>

## libyuv::NV12ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1127 · prototype

```
void libyuv::NV12ToARGBRow_LASX(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050207"></a>

## libyuv::NV12ToRGB565Row_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1132 · prototype

```
void libyuv::NV12ToRGB565Row_LSX(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050208"></a>

## libyuv::NV12ToRGB565Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1137 · prototype

```
void libyuv::NV12ToRGB565Row_LASX(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050209"></a>

## libyuv::NV21ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1142 · prototype

```
void libyuv::NV21ToARGBRow_LSX(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050210"></a>

## libyuv::NV21ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1147 · prototype

```
void libyuv::NV21ToARGBRow_LASX(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050211"></a>

## libyuv::YUY2ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1152 · prototype

```
void libyuv::YUY2ToARGBRow_LSX(const uint8_t * src_yuy2,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050212"></a>

## libyuv::UYVYToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1156 · prototype

```
void libyuv::UYVYToARGBRow_LSX(const uint8_t * src_uyvy,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050213"></a>

## libyuv::ARGBToYRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1161 · prototype

```
void libyuv::ARGBToYRow_AVX2(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050214"></a>

## libyuv::ARGBToYRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1162 · prototype

```
void libyuv::ARGBToYRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050215"></a>

## libyuv::ABGRToYRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1163 · prototype

```
void libyuv::ABGRToYRow_AVX2(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050216"></a>

## libyuv::ABGRToYRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1164 · prototype

```
void libyuv::ABGRToYRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050217"></a>

## libyuv::ARGBToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1165 · prototype

```
void libyuv::ARGBToYRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050218"></a>

## libyuv::ARGBToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1166 · prototype

```
void libyuv::ARGBToYJRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050219"></a>

## libyuv::ARGBToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1167 · prototype

```
void libyuv::ARGBToYJRow_AVX2(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050220"></a>

## libyuv::ARGBToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1168 · prototype

```
void libyuv::ARGBToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050221"></a>

## libyuv::ABGRToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1169 · prototype

```
void libyuv::ABGRToYRow_SSSE3(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050222"></a>

## libyuv::ABGRToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1170 · prototype

```
void libyuv::ABGRToYJRow_SSSE3(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050223"></a>

## libyuv::ABGRToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1171 · prototype

```
void libyuv::ABGRToYJRow_AVX2(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050224"></a>

## libyuv::ABGRToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1172 · prototype

```
void libyuv::ABGRToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050225"></a>

## libyuv::RGBAToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1173 · prototype

```
void libyuv::RGBAToYJRow_AVX2(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050226"></a>

## libyuv::RGBAToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1174 · prototype

```
void libyuv::RGBAToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050227"></a>

## libyuv::RGBAToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1175 · prototype

```
void libyuv::RGBAToYJRow_SSSE3(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050228"></a>

## libyuv::BGRAToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1176 · prototype

```
void libyuv::BGRAToYRow_SSSE3(const uint8_t * src_bgra,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050229"></a>

## libyuv::ABGRToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1177 · prototype

```
void libyuv::ABGRToYRow_SSSE3(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050230"></a>

## libyuv::RGBAToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1178 · prototype

```
void libyuv::RGBAToYRow_SSSE3(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050231"></a>

## libyuv::RGB24ToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1179 · prototype

```
void libyuv::RGB24ToYRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050232"></a>

## libyuv::RGB24ToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1180 · prototype

```
void libyuv::RGB24ToYJRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050233"></a>

## libyuv::RAWToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1181 · prototype

```
void libyuv::RAWToYRow_SSSE3(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050234"></a>

## libyuv::RAWToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1182 · prototype

```
void libyuv::RAWToYJRow_SSSE3(const uint8_t * src_raw,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050235"></a>

## libyuv::RGB24ToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1183 · prototype

```
void libyuv::RGB24ToYJRow_AVX2(const uint8_t * src_rgb24,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050236"></a>

## libyuv::RAWToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1184 · prototype

```
void libyuv::RAWToYJRow_AVX2(const uint8_t * src_raw,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050237"></a>

## libyuv::ARGBToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1185 · prototype

```
void libyuv::ARGBToYRow_NEON(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050238"></a>

## libyuv::ARGBToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1186 · prototype

```
void libyuv::ARGBToYJRow_NEON(const uint8_t * src_argb,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050239"></a>

## libyuv::ABGRToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1187 · prototype

```
void libyuv::ABGRToYJRow_NEON(const uint8_t * src_abgr,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050240"></a>

## libyuv::RGBAToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1188 · prototype

```
void libyuv::RGBAToYJRow_NEON(const uint8_t * src_rgba,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050241"></a>

## libyuv::ARGBToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1189 · prototype

```
void libyuv::ARGBToYRow_MSA(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050242"></a>

## libyuv::ARGBToYJRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1190 · prototype

```
void libyuv::ARGBToYJRow_MSA(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050243"></a>

## libyuv::ARGBToYRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1191 · prototype

```
void libyuv::ARGBToYRow_LASX(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050244"></a>

## libyuv::ARGBToYJRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1192 · prototype

```
void libyuv::ARGBToYJRow_LSX(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050245"></a>

## libyuv::ARGBToYJRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1193 · prototype

```
void libyuv::ARGBToYJRow_LASX(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050246"></a>

## libyuv::ARGBToUV444Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1194 · prototype

```
void libyuv::ARGBToUV444Row_NEON(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050247"></a>

## libyuv::ARGBToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1198 · prototype

```
void libyuv::ARGBToUVRow_NEON(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050248"></a>

## libyuv::ARGBToUV444Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1203 · prototype

```
void libyuv::ARGBToUV444Row_MSA(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050249"></a>

## libyuv::ARGBToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1207 · prototype

```
void libyuv::ARGBToUVRow_MSA(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050250"></a>

## libyuv::ARGBToUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1212 · prototype

```
void libyuv::ARGBToUVRow_LASX(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050251"></a>

## libyuv::ARGBToUV444Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1217 · prototype

```
void libyuv::ARGBToUV444Row_LASX(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050252"></a>

## libyuv::ARGBToUVJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1221 · prototype

```
void libyuv::ARGBToUVJRow_NEON(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050253"></a>

## libyuv::ABGRToUVJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1226 · prototype

```
void libyuv::ABGRToUVJRow_NEON(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_uj,uint8_t * dst_vj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050254"></a>

## libyuv::BGRAToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1231 · prototype

```
void libyuv::BGRAToUVRow_NEON(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050255"></a>

## libyuv::ABGRToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1236 · prototype

```
void libyuv::ABGRToUVRow_NEON(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050256"></a>

## libyuv::RGBAToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1241 · prototype

```
void libyuv::RGBAToUVRow_NEON(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050257"></a>

## libyuv::RGB24ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1246 · prototype

```
void libyuv::RGB24ToUVRow_NEON(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050258"></a>

## libyuv::RAWToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1251 · prototype

```
void libyuv::RAWToUVRow_NEON(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050259"></a>

## libyuv::RGB24ToUVJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1256 · prototype

```
void libyuv::RGB24ToUVJRow_NEON(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050260"></a>

## libyuv::RAWToUVJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1261 · prototype

```
void libyuv::RAWToUVJRow_NEON(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050261"></a>

## libyuv::RGB565ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1266 · prototype

```
void libyuv::RGB565ToUVRow_NEON(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050262"></a>

## libyuv::ARGB1555ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1271 · prototype

```
void libyuv::ARGB1555ToUVRow_NEON(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050263"></a>

## libyuv::ARGB4444ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1276 · prototype

```
void libyuv::ARGB4444ToUVRow_NEON(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050264"></a>

## libyuv::ARGBToUVJRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1281 · prototype

```
void libyuv::ARGBToUVJRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050265"></a>

## libyuv::ABGRToUVJRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1286 · prototype

```
void libyuv::ABGRToUVJRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050266"></a>

## libyuv::BGRAToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1291 · prototype

```
void libyuv::BGRAToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050267"></a>

## libyuv::ABGRToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1296 · prototype

```
void libyuv::ABGRToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050268"></a>

## libyuv::RGBAToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1301 · prototype

```
void libyuv::RGBAToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050269"></a>

## libyuv::RGB24ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1306 · prototype

```
void libyuv::RGB24ToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050270"></a>

## libyuv::RAWToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1311 · prototype

```
void libyuv::RAWToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050271"></a>

## libyuv::RGB565ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1316 · prototype

```
void libyuv::RGB565ToUVRow_MSA(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050272"></a>

## libyuv::ARGB1555ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1321 · prototype

```
void libyuv::ARGB1555ToUVRow_MSA(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050273"></a>

## libyuv::BGRAToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1326 · prototype

```
void libyuv::BGRAToUVRow_LSX(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050274"></a>

## libyuv::ABGRToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1331 · prototype

```
void libyuv::ABGRToUVRow_LSX(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050275"></a>

## libyuv::RGBAToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1336 · prototype

```
void libyuv::RGBAToUVRow_LSX(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050276"></a>

## libyuv::ARGBToUVJRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1341 · prototype

```
void libyuv::ARGBToUVJRow_LSX(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050277"></a>

## libyuv::ARGBToUVJRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1346 · prototype

```
void libyuv::ARGBToUVJRow_LASX(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050278"></a>

## libyuv::ARGB1555ToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1351 · prototype

```
void libyuv::ARGB1555ToUVRow_LSX(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050279"></a>

## libyuv::ARGB1555ToUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1356 · prototype

```
void libyuv::ARGB1555ToUVRow_LASX(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050280"></a>

## libyuv::RGB565ToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1361 · prototype

```
void libyuv::RGB565ToUVRow_LSX(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050281"></a>

## libyuv::RGB565ToUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1366 · prototype

```
void libyuv::RGB565ToUVRow_LASX(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050282"></a>

## libyuv::RGB24ToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1371 · prototype

```
void libyuv::RGB24ToUVRow_LSX(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050283"></a>

## libyuv::RGB24ToUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1376 · prototype

```
void libyuv::RGB24ToUVRow_LASX(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050284"></a>

## libyuv::RAWToUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1381 · prototype

```
void libyuv::RAWToUVRow_LSX(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050285"></a>

## libyuv::RAWToUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1386 · prototype

```
void libyuv::RAWToUVRow_LASX(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050286"></a>

## libyuv::BGRAToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1391 · prototype

```
void libyuv::BGRAToYRow_NEON(const uint8_t * src_bgra,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050287"></a>

## libyuv::ABGRToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1392 · prototype

```
void libyuv::ABGRToYRow_NEON(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050288"></a>

## libyuv::RGBAToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1393 · prototype

```
void libyuv::RGBAToYRow_NEON(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050289"></a>

## libyuv::RGB24ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1394 · prototype

```
void libyuv::RGB24ToYRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050290"></a>

## libyuv::RGB24ToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1395 · prototype

```
void libyuv::RGB24ToYJRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050291"></a>

## libyuv::RAWToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1396 · prototype

```
void libyuv::RAWToYRow_NEON(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050292"></a>

## libyuv::RAWToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1397 · prototype

```
void libyuv::RAWToYJRow_NEON(const uint8_t * src_raw,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050293"></a>

## libyuv::RGB565ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1398 · prototype

```
void libyuv::RGB565ToYRow_NEON(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050294"></a>

## libyuv::ARGB1555ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1399 · prototype

```
void libyuv::ARGB1555ToYRow_NEON(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050295"></a>

## libyuv::ARGB4444ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1402 · prototype

```
void libyuv::ARGB4444ToYRow_NEON(const uint8_t * src_argb4444,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050296"></a>

## libyuv::BGRAToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1405 · prototype

```
void libyuv::BGRAToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050297"></a>

## libyuv::ABGRToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1406 · prototype

```
void libyuv::ABGRToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050298"></a>

## libyuv::RGBAToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1407 · prototype

```
void libyuv::RGBAToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050299"></a>

## libyuv::RGB24ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1408 · prototype

```
void libyuv::RGB24ToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050300"></a>

## libyuv::RAWToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1409 · prototype

```
void libyuv::RAWToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050301"></a>

## libyuv::RGB565ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1410 · prototype

```
void libyuv::RGB565ToYRow_MSA(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050302"></a>

## libyuv::ARGB1555ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1411 · prototype

```
void libyuv::ARGB1555ToYRow_MSA(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050303"></a>

## libyuv::BGRAToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1413 · prototype

```
void libyuv::BGRAToYRow_LSX(const uint8_t * src_bgra,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050304"></a>

## libyuv::ABGRToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1414 · prototype

```
void libyuv::ABGRToYRow_LSX(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050305"></a>

## libyuv::RGBAToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1415 · prototype

```
void libyuv::RGBAToYRow_LSX(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050306"></a>

## libyuv::ARGB1555ToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1416 · prototype

```
void libyuv::ARGB1555ToYRow_LSX(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050307"></a>

## libyuv::ARGB1555ToYRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1417 · prototype

```
void libyuv::ARGB1555ToYRow_LASX(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050308"></a>

## libyuv::RGB565ToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1420 · prototype

```
void libyuv::RGB565ToYRow_LSX(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050309"></a>

## libyuv::RGB565ToYRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1421 · prototype

```
void libyuv::RGB565ToYRow_LASX(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050310"></a>

## libyuv::RGB24ToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1422 · prototype

```
void libyuv::RGB24ToYRow_LSX(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050311"></a>

## libyuv::RGB24ToYRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1423 · prototype

```
void libyuv::RGB24ToYRow_LASX(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050312"></a>

## libyuv::RAWToYRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1424 · prototype

```
void libyuv::RAWToYRow_LSX(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050313"></a>

## libyuv::RAWToYRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1425 · prototype

```
void libyuv::RAWToYRow_LASX(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050314"></a>

## libyuv::ARGBToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1427 · prototype

```
void libyuv::ARGBToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050315"></a>

## libyuv::ARGBToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1428 · prototype

```
void libyuv::ARGBToYJRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050316"></a>

## libyuv::ABGRToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1429 · prototype

```
void libyuv::ABGRToYJRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050317"></a>

## libyuv::RGBAToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1430 · prototype

```
void libyuv::RGBAToYJRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050318"></a>

## libyuv::BGRAToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1431 · prototype

```
void libyuv::BGRAToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050319"></a>

## libyuv::ABGRToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1432 · prototype

```
void libyuv::ABGRToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050320"></a>

## libyuv::RGBAToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1433 · prototype

```
void libyuv::RGBAToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050321"></a>

## libyuv::RGB24ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1434 · prototype

```
void libyuv::RGB24ToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050322"></a>

## libyuv::RGB24ToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1435 · prototype

```
void libyuv::RGB24ToYJRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050323"></a>

## libyuv::RAWToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1436 · prototype

```
void libyuv::RAWToYRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050324"></a>

## libyuv::RAWToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1437 · prototype

```
void libyuv::RAWToYJRow_C(const uint8_t * src_rgb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050325"></a>

## libyuv::RGB565ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1438 · prototype

```
void libyuv::RGB565ToYRow_C(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050326"></a>

## libyuv::ARGB1555ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1439 · prototype

```
void libyuv::ARGB1555ToYRow_C(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050327"></a>

## libyuv::ARGB4444ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1440 · prototype

```
void libyuv::ARGB4444ToYRow_C(const uint8_t * src_argb4444,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050328"></a>

## libyuv::ARGBToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1441 · prototype

```
void libyuv::ARGBToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050329"></a>

## libyuv::ARGBToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1442 · prototype

```
void libyuv::ARGBToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050330"></a>

## libyuv::ABGRToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1443 · prototype

```
void libyuv::ABGRToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050331"></a>

## libyuv::RGBAToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1444 · prototype

```
void libyuv::RGBAToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050332"></a>

## libyuv::BGRAToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1445 · prototype

```
void libyuv::BGRAToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050333"></a>

## libyuv::ABGRToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1446 · prototype

```
void libyuv::ABGRToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050334"></a>

## libyuv::RGBAToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1447 · prototype

```
void libyuv::RGBAToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050335"></a>

## libyuv::RGB24ToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1448 · prototype

```
void libyuv::RGB24ToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050336"></a>

## libyuv::RGB24ToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1449 · prototype

```
void libyuv::RGB24ToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050337"></a>

## libyuv::RAWToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1452 · prototype

```
void libyuv::RAWToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050338"></a>

## libyuv::RAWToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1453 · prototype

```
void libyuv::RAWToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050339"></a>

## libyuv::RGB24ToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1454 · prototype

```
void libyuv::RGB24ToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050340"></a>

## libyuv::RAWToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1455 · prototype

```
void libyuv::RAWToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050341"></a>

## libyuv::ARGBToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1456 · prototype

```
void libyuv::ARGBToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050342"></a>

## libyuv::ARGBToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1457 · prototype

```
void libyuv::ARGBToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050343"></a>

## libyuv::ABGRToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1458 · prototype

```
void libyuv::ABGRToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050344"></a>

## libyuv::RGBAToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1459 · prototype

```
void libyuv::RGBAToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050345"></a>

## libyuv::BGRAToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1460 · prototype

```
void libyuv::BGRAToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050346"></a>

## libyuv::ABGRToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1461 · prototype

```
void libyuv::ABGRToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050347"></a>

## libyuv::RGBAToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1462 · prototype

```
void libyuv::RGBAToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050348"></a>

## libyuv::RGB24ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1463 · prototype

```
void libyuv::RGB24ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050349"></a>

## libyuv::RGB24ToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1464 · prototype

```
void libyuv::RGB24ToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050350"></a>

## libyuv::RAWToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1465 · prototype

```
void libyuv::RAWToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050351"></a>

## libyuv::RAWToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1466 · prototype

```
void libyuv::RAWToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050352"></a>

## libyuv::RGB565ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1467 · prototype

```
void libyuv::RGB565ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050353"></a>

## libyuv::ARGB1555ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1468 · prototype

```
void libyuv::ARGB1555ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050354"></a>

## libyuv::ARGB4444ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1471 · prototype

```
void libyuv::ARGB4444ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050355"></a>

## libyuv::BGRAToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1474 · prototype

```
void libyuv::BGRAToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050356"></a>

## libyuv::ABGRToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1475 · prototype

```
void libyuv::ABGRToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050357"></a>

## libyuv::RGBAToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1476 · prototype

```
void libyuv::RGBAToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050358"></a>

## libyuv::ARGBToYJRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1477 · prototype

```
void libyuv::ARGBToYJRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050359"></a>

## libyuv::ARGBToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1478 · prototype

```
void libyuv::ARGBToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050360"></a>

## libyuv::RGB24ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1479 · prototype

```
void libyuv::RGB24ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050361"></a>

## libyuv::RAWToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1480 · prototype

```
void libyuv::RAWToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050362"></a>

## libyuv::RGB565ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1481 · prototype

```
void libyuv::RGB565ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050363"></a>

## libyuv::ARGB1555ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1482 · prototype

```
void libyuv::ARGB1555ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050364"></a>

## libyuv::BGRAToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1486 · prototype

```
void libyuv::BGRAToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050365"></a>

## libyuv::ABGRToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1487 · prototype

```
void libyuv::ABGRToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050366"></a>

## libyuv::RGBAToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1488 · prototype

```
void libyuv::RGBAToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050367"></a>

## libyuv::ARGBToYJRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1489 · prototype

```
void libyuv::ARGBToYJRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050368"></a>

## libyuv::RGB24ToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1490 · prototype

```
void libyuv::RGB24ToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050369"></a>

## libyuv::RGB565ToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1491 · prototype

```
void libyuv::RGB565ToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050370"></a>

## libyuv::RAWToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1492 · prototype

```
void libyuv::RAWToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050371"></a>

## libyuv::ARGB1555ToYRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1493 · prototype

```
void libyuv::ARGB1555ToYRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050372"></a>

## libyuv::RGB565ToYRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1497 · prototype

```
void libyuv::RGB565ToYRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050373"></a>

## libyuv::RGB24ToYRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1498 · prototype

```
void libyuv::RGB24ToYRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050374"></a>

## libyuv::ARGBToYJRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1499 · prototype

```
void libyuv::ARGBToYJRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050375"></a>

## libyuv::ARGBToYRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1500 · prototype

```
void libyuv::ARGBToYRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050376"></a>

## libyuv::RAWToYRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1501 · prototype

```
void libyuv::RAWToYRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050377"></a>

## libyuv::ARGB1555ToYRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1502 · prototype

```
void libyuv::ARGB1555ToYRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050378"></a>

## libyuv::ARGBToUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1506 · prototype

```
void libyuv::ARGBToUVRow_AVX2(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050379"></a>

## libyuv::ABGRToUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1511 · prototype

```
void libyuv::ABGRToUVRow_AVX2(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050380"></a>

## libyuv::ARGBToUVJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1516 · prototype

```
void libyuv::ARGBToUVJRow_AVX2(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050381"></a>

## libyuv::ABGRToUVJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1521 · prototype

```
void libyuv::ABGRToUVJRow_AVX2(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050382"></a>

## libyuv::ARGBToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1526 · prototype

```
void libyuv::ARGBToUVRow_SSSE3(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050383"></a>

## libyuv::ARGBToUVJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1531 · prototype

```
void libyuv::ARGBToUVJRow_SSSE3(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050384"></a>

## libyuv::ABGRToUVJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1536 · prototype

```
void libyuv::ABGRToUVJRow_SSSE3(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050385"></a>

## libyuv::BGRAToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1541 · prototype

```
void libyuv::BGRAToUVRow_SSSE3(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050386"></a>

## libyuv::ABGRToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1546 · prototype

```
void libyuv::ABGRToUVRow_SSSE3(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050387"></a>

## libyuv::RGBAToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1551 · prototype

```
void libyuv::RGBAToUVRow_SSSE3(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050388"></a>

## libyuv::ARGBToUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1556 · prototype

```
void libyuv::ARGBToUVRow_Any_AVX2(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050389"></a>

## libyuv::ABGRToUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1561 · prototype

```
void libyuv::ABGRToUVRow_Any_AVX2(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050390"></a>

## libyuv::ARGBToUVJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1566 · prototype

```
void libyuv::ARGBToUVJRow_Any_AVX2(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050391"></a>

## libyuv::ABGRToUVJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1571 · prototype

```
void libyuv::ABGRToUVJRow_Any_AVX2(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050392"></a>

## libyuv::ARGBToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1576 · prototype

```
void libyuv::ARGBToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050393"></a>

## libyuv::ARGBToUVJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1581 · prototype

```
void libyuv::ARGBToUVJRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050394"></a>

## libyuv::ABGRToUVJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1586 · prototype

```
void libyuv::ABGRToUVJRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050395"></a>

## libyuv::BGRAToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1591 · prototype

```
void libyuv::BGRAToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050396"></a>

## libyuv::ABGRToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1596 · prototype

```
void libyuv::ABGRToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050397"></a>

## libyuv::RGBAToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1601 · prototype

```
void libyuv::RGBAToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050398"></a>

## libyuv::ARGBToUV444Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1606 · prototype

```
void libyuv::ARGBToUV444Row_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050399"></a>

## libyuv::ARGBToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1610 · prototype

```
void libyuv::ARGBToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050400"></a>

## libyuv::ARGBToUV444Row_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1615 · prototype

```
void libyuv::ARGBToUV444Row_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050401"></a>

## libyuv::ARGBToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1619 · prototype

```
void libyuv::ARGBToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050402"></a>

## libyuv::ARGBToUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1624 · prototype

```
void libyuv::ARGBToUVRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050403"></a>

## libyuv::ARGBToUV444Row_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1629 · prototype

```
void libyuv::ARGBToUV444Row_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050404"></a>

## libyuv::ARGBToUVJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1633 · prototype

```
void libyuv::ARGBToUVJRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050405"></a>

## libyuv::ABGRToUVJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1638 · prototype

```
void libyuv::ABGRToUVJRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050406"></a>

## libyuv::BGRAToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1643 · prototype

```
void libyuv::BGRAToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050407"></a>

## libyuv::ABGRToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1648 · prototype

```
void libyuv::ABGRToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050408"></a>

## libyuv::RGBAToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1653 · prototype

```
void libyuv::RGBAToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050409"></a>

## libyuv::RGB24ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1658 · prototype

```
void libyuv::RGB24ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050410"></a>

## libyuv::RAWToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1663 · prototype

```
void libyuv::RAWToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050411"></a>

## libyuv::RGB24ToUVJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1668 · prototype

```
void libyuv::RGB24ToUVJRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050412"></a>

## libyuv::RAWToUVJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1673 · prototype

```
void libyuv::RAWToUVJRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050413"></a>

## libyuv::RGB565ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1678 · prototype

```
void libyuv::RGB565ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050414"></a>

## libyuv::ARGB1555ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1683 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050415"></a>

## libyuv::ARGB4444ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1688 · prototype

```
void libyuv::ARGB4444ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050416"></a>

## libyuv::ARGBToUVJRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1693 · prototype

```
void libyuv::ARGBToUVJRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050417"></a>

## libyuv::BGRAToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1698 · prototype

```
void libyuv::BGRAToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050418"></a>

## libyuv::ABGRToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1703 · prototype

```
void libyuv::ABGRToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050419"></a>

## libyuv::RGBAToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1708 · prototype

```
void libyuv::RGBAToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050420"></a>

## libyuv::RGB24ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1713 · prototype

```
void libyuv::RGB24ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050421"></a>

## libyuv::RAWToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1718 · prototype

```
void libyuv::RAWToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050422"></a>

## libyuv::RGB565ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1723 · prototype

```
void libyuv::RGB565ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050423"></a>

## libyuv::ARGB1555ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1728 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050424"></a>

## libyuv::ABGRToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1733 · prototype

```
void libyuv::ABGRToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050425"></a>

## libyuv::BGRAToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1738 · prototype

```
void libyuv::BGRAToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050426"></a>

## libyuv::RGBAToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1743 · prototype

```
void libyuv::RGBAToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050427"></a>

## libyuv::ARGBToUVJRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1748 · prototype

```
void libyuv::ARGBToUVJRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050428"></a>

## libyuv::ARGBToUVJRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1753 · prototype

```
void libyuv::ARGBToUVJRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050429"></a>

## libyuv::ARGB1555ToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1758 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050430"></a>

## libyuv::ARGB1555ToUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1763 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050431"></a>

## libyuv::RGB565ToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1768 · prototype

```
void libyuv::RGB565ToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050432"></a>

## libyuv::RGB565ToUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1773 · prototype

```
void libyuv::RGB565ToUVRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050433"></a>

## libyuv::RGB24ToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1778 · prototype

```
void libyuv::RGB24ToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050434"></a>

## libyuv::RGB24ToUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1783 · prototype

```
void libyuv::RGB24ToUVRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050435"></a>

## libyuv::RAWToUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1788 · prototype

```
void libyuv::RAWToUVRow_Any_LSX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050436"></a>

## libyuv::RAWToUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1793 · prototype

```
void libyuv::RAWToUVRow_Any_LASX(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050437"></a>

## libyuv::ARGBToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1798 · prototype

```
void libyuv::ARGBToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050438"></a>

## libyuv::ARGBToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1803 · prototype

```
void libyuv::ARGBToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050439"></a>

## libyuv::ABGRToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1808 · prototype

```
void libyuv::ABGRToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050440"></a>

## libyuv::ARGBToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1813 · prototype

```
void libyuv::ARGBToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050441"></a>

## libyuv::BGRAToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1818 · prototype

```
void libyuv::BGRAToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050442"></a>

## libyuv::ABGRToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1823 · prototype

```
void libyuv::ABGRToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050443"></a>

## libyuv::RGBAToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1828 · prototype

```
void libyuv::RGBAToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050444"></a>

## libyuv::RGBAToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1833 · prototype

```
void libyuv::RGBAToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050445"></a>

## libyuv::RGB24ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1838 · prototype

```
void libyuv::RGB24ToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050446"></a>

## libyuv::RAWToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1843 · prototype

```
void libyuv::RAWToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050447"></a>

## libyuv::RGB24ToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1848 · prototype

```
void libyuv::RGB24ToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050448"></a>

## libyuv::RAWToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1853 · prototype

```
void libyuv::RAWToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050449"></a>

## libyuv::RGB565ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1858 · prototype

```
void libyuv::RGB565ToUVRow_C(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050450"></a>

## libyuv::ARGB1555ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1863 · prototype

```
void libyuv::ARGB1555ToUVRow_C(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050451"></a>

## libyuv::ARGB4444ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1868 · prototype

```
void libyuv::ARGB4444ToUVRow_C(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050452"></a>

## libyuv::ARGBToUV444Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1874 · prototype

```
void libyuv::ARGBToUV444Row_SSSE3(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050453"></a>

## libyuv::ARGBToUV444Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1878 · prototype

```
void libyuv::ARGBToUV444Row_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050454"></a>

## libyuv::ARGBToUV444Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1883 · prototype

```
void libyuv::ARGBToUV444Row_C(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050455"></a>

## libyuv::MirrorRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1888 · prototype

```
void libyuv::MirrorRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050456"></a>

## libyuv::MirrorRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1889 · prototype

```
void libyuv::MirrorRow_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050457"></a>

## libyuv::MirrorRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1890 · prototype

```
void libyuv::MirrorRow_NEON(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050458"></a>

## libyuv::MirrorRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1891 · prototype

```
void libyuv::MirrorRow_MSA(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050459"></a>

## libyuv::MirrorRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1892 · prototype

```
void libyuv::MirrorRow_LASX(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050460"></a>

## libyuv::MirrorRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1893 · prototype

```
void libyuv::MirrorRow_C(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050461"></a>

## libyuv::MirrorRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1894 · prototype

```
void libyuv::MirrorRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050462"></a>

## libyuv::MirrorRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1895 · prototype

```
void libyuv::MirrorRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050463"></a>

## libyuv::MirrorRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1896 · prototype

```
void libyuv::MirrorRow_Any_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050464"></a>

## libyuv::MirrorRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1897 · prototype

```
void libyuv::MirrorRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050465"></a>

## libyuv::MirrorRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1898 · prototype

```
void libyuv::MirrorRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050466"></a>

## libyuv::MirrorRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1899 · prototype

```
void libyuv::MirrorRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050467"></a>

## libyuv::MirrorUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1900 · prototype

```
void libyuv::MirrorUVRow_AVX2(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050468"></a>

## libyuv::MirrorUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1901 · prototype

```
void libyuv::MirrorUVRow_SSSE3(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050469"></a>

## libyuv::MirrorUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1902 · prototype

```
void libyuv::MirrorUVRow_NEON(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050470"></a>

## libyuv::MirrorUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1903 · prototype

```
void libyuv::MirrorUVRow_MSA(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050471"></a>

## libyuv::MirrorUVRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1904 · prototype

```
void libyuv::MirrorUVRow_LASX(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050472"></a>

## libyuv::MirrorUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1905 · prototype

```
void libyuv::MirrorUVRow_C(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050473"></a>

## libyuv::MirrorUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1906 · prototype

```
void libyuv::MirrorUVRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050474"></a>

## libyuv::MirrorUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1907 · prototype

```
void libyuv::MirrorUVRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050475"></a>

## libyuv::MirrorUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1908 · prototype

```
void libyuv::MirrorUVRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050476"></a>

## libyuv::MirrorUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1909 · prototype

```
void libyuv::MirrorUVRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050477"></a>

## libyuv::MirrorUVRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1910 · prototype

```
void libyuv::MirrorUVRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050478"></a>

## libyuv::MirrorSplitUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1912 · prototype

```
void libyuv::MirrorSplitUVRow_SSSE3(const uint8_t * src,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050479"></a>

## libyuv::MirrorSplitUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1916 · prototype

```
void libyuv::MirrorSplitUVRow_NEON(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050480"></a>

## libyuv::MirrorSplitUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1920 · prototype

```
void libyuv::MirrorSplitUVRow_MSA(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050481"></a>

## libyuv::MirrorSplitUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1924 · prototype

```
void libyuv::MirrorSplitUVRow_LSX(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050482"></a>

## libyuv::MirrorSplitUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1928 · prototype

```
void libyuv::MirrorSplitUVRow_C(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050483"></a>

## libyuv::ARGBMirrorRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1933 · prototype

```
void libyuv::ARGBMirrorRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050484"></a>

## libyuv::ARGBMirrorRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1934 · prototype

```
void libyuv::ARGBMirrorRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050485"></a>

## libyuv::ARGBMirrorRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1935 · prototype

```
void libyuv::ARGBMirrorRow_NEON(const uint8_t * src_argb,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050486"></a>

## libyuv::ARGBMirrorRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1936 · prototype

```
void libyuv::ARGBMirrorRow_MSA(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050487"></a>

## libyuv::ARGBMirrorRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1937 · prototype

```
void libyuv::ARGBMirrorRow_LASX(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050488"></a>

## libyuv::ARGBMirrorRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1938 · prototype

```
void libyuv::ARGBMirrorRow_C(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050489"></a>

## libyuv::ARGBMirrorRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1939 · prototype

```
void libyuv::ARGBMirrorRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050490"></a>

## libyuv::ARGBMirrorRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1942 · prototype

```
void libyuv::ARGBMirrorRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050491"></a>

## libyuv::ARGBMirrorRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1945 · prototype

```
void libyuv::ARGBMirrorRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050492"></a>

## libyuv::ARGBMirrorRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1948 · prototype

```
void libyuv::ARGBMirrorRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050493"></a>

## libyuv::ARGBMirrorRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1949 · prototype

```
void libyuv::ARGBMirrorRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050494"></a>

## libyuv::RGB24MirrorRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1953 · prototype

```
void libyuv::RGB24MirrorRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050495"></a>

## libyuv::RGB24MirrorRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1956 · prototype

```
void libyuv::RGB24MirrorRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050496"></a>

## libyuv::RGB24MirrorRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1959 · prototype

```
void libyuv::RGB24MirrorRow_C(const uint8_t * src_rgb24,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050497"></a>

## libyuv::RGB24MirrorRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1960 · prototype

```
void libyuv::RGB24MirrorRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050498"></a>

## libyuv::RGB24MirrorRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1963 · prototype

```
void libyuv::RGB24MirrorRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050499"></a>

## libyuv::SplitUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1967 · prototype

```
void libyuv::SplitUVRow_C(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050500"></a>

## libyuv::SplitUVRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1971 · prototype

```
void libyuv::SplitUVRow_SSE2(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050501"></a>

## libyuv::SplitUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1975 · prototype

```
void libyuv::SplitUVRow_AVX2(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050502"></a>

## libyuv::SplitUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1979 · prototype

```
void libyuv::SplitUVRow_NEON(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050503"></a>

## libyuv::SplitUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1983 · prototype

```
void libyuv::SplitUVRow_MSA(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050504"></a>

## libyuv::SplitUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1987 · prototype

```
void libyuv::SplitUVRow_LSX(const uint8_t * src_uv,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050505"></a>

## libyuv::SplitUVRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1991 · prototype

```
void libyuv::SplitUVRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050506"></a>

## libyuv::SplitUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1995 · prototype

```
void libyuv::SplitUVRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050507"></a>

## libyuv::SplitUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 1999 · prototype

```
void libyuv::SplitUVRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050508"></a>

## libyuv::SplitUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2003 · prototype

```
void libyuv::SplitUVRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050509"></a>

## libyuv::SplitUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2007 · prototype

```
void libyuv::SplitUVRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050510"></a>

## libyuv::DetileRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2011 · prototype

```
void libyuv::DetileRow_C(const uint8_t * src,ptrdiff_t src_tile_stride,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050511"></a>

## libyuv::DetileRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2016 · prototype

```
void libyuv::DetileRow_NEON(const uint8_t * src,ptrdiff_t src_tile_stride,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050512"></a>

## libyuv::DetileRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2020 · prototype

```
void libyuv::DetileRow_Any_NEON(const uint8_t * src,ptrdiff_t src_tile_stride,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050513"></a>

## libyuv::DetileRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2024 · prototype

```
void libyuv::DetileRow_SSE2(const uint8_t * src,ptrdiff_t src_tile_stride,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050514"></a>

## libyuv::DetileRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2028 · prototype

```
void libyuv::DetileRow_Any_SSE2(const uint8_t * src,ptrdiff_t src_tile_stride,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050515"></a>

## libyuv::DetileSplitUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2032 · prototype

```
void libyuv::DetileSplitUVRow_C(const uint8_t * src_uv,ptrdiff_t src_tile_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050516"></a>

## libyuv::DetileSplitUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2037 · prototype

```
void libyuv::DetileSplitUVRow_SSSE3(const uint8_t * src_uv,ptrdiff_t src_tile_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050517"></a>

## libyuv::DetileSplitUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2042 · prototype

```
void libyuv::DetileSplitUVRow_Any_SSSE3(const uint8_t * src_uv,ptrdiff_t src_tile_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050518"></a>

## libyuv::DetileSplitUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2047 · prototype

```
void libyuv::DetileSplitUVRow_NEON(const uint8_t * src_uv,ptrdiff_t src_tile_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050519"></a>

## libyuv::DetileSplitUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2052 · prototype

```
void libyuv::DetileSplitUVRow_Any_NEON(const uint8_t * src_uv,ptrdiff_t src_tile_stride,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050520"></a>

## libyuv::DetileToYUY2_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2057 · prototype

```
void libyuv::DetileToYUY2_C(const uint8_t * src_y,ptrdiff_t src_y_tile_stride,const uint8_t * src_uv,ptrdiff_t src_uv_tile_stride,uint8_t * dst_yuy2,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050521"></a>

## libyuv::DetileToYUY2_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2063 · prototype

```
void libyuv::DetileToYUY2_SSE2(const uint8_t * src_y,ptrdiff_t src_y_tile_stride,const uint8_t * src_uv,ptrdiff_t src_uv_tile_stride,uint8_t * dst_yuy2,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050522"></a>

## libyuv::DetileToYUY2_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2069 · prototype

```
void libyuv::DetileToYUY2_Any_SSE2(const uint8_t * src_y,ptrdiff_t src_y_tile_stride,const uint8_t * src_uv,ptrdiff_t src_uv_tile_stride,uint8_t * dst_yuy2,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050523"></a>

## libyuv::DetileToYUY2_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2075 · prototype

```
void libyuv::DetileToYUY2_NEON(const uint8_t * src_y,ptrdiff_t src_y_tile_stride,const uint8_t * src_uv,ptrdiff_t src_uv_tile_stride,uint8_t * dst_yuy2,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050524"></a>

## libyuv::DetileToYUY2_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2081 · prototype

```
void libyuv::DetileToYUY2_Any_NEON(const uint8_t * src_y,ptrdiff_t src_y_tile_stride,const uint8_t * src_uv,ptrdiff_t src_uv_tile_stride,uint8_t * dst_yuy2,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050525"></a>

## libyuv::MergeUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2087 · prototype

```
void libyuv::MergeUVRow_C(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050526"></a>

## libyuv::MergeUVRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2091 · prototype

```
void libyuv::MergeUVRow_SSE2(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050527"></a>

## libyuv::MergeUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2095 · prototype

```
void libyuv::MergeUVRow_AVX2(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050528"></a>

## libyuv::MergeUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2099 · prototype

```
void libyuv::MergeUVRow_NEON(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050529"></a>

## libyuv::MergeUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2103 · prototype

```
void libyuv::MergeUVRow_MSA(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050530"></a>

## libyuv::MergeUVRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2107 · prototype

```
void libyuv::MergeUVRow_LSX(const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050531"></a>

## libyuv::MergeUVRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2111 · prototype

```
void libyuv::MergeUVRow_Any_SSE2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050532"></a>

## libyuv::MergeUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2115 · prototype

```
void libyuv::MergeUVRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050533"></a>

## libyuv::MergeUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2119 · prototype

```
void libyuv::MergeUVRow_Any_NEON(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050534"></a>

## libyuv::MergeUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2123 · prototype

```
void libyuv::MergeUVRow_Any_MSA(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050535"></a>

## libyuv::MergeUVRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2127 · prototype

```
void libyuv::MergeUVRow_Any_LSX(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050536"></a>

## libyuv::HalfMergeUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2132 · prototype

```
void libyuv::HalfMergeUVRow_C(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050537"></a>

## libyuv::HalfMergeUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2139 · prototype

```
void libyuv::HalfMergeUVRow_NEON(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050538"></a>

## libyuv::HalfMergeUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2146 · prototype

```
void libyuv::HalfMergeUVRow_SSSE3(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050539"></a>

## libyuv::HalfMergeUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2153 · prototype

```
void libyuv::HalfMergeUVRow_AVX2(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050540"></a>

## libyuv::SplitRGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2160 · prototype

```
void libyuv::SplitRGBRow_C(const uint8_t * src_rgb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050541"></a>

## libyuv::SplitRGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2165 · prototype

```
void libyuv::SplitRGBRow_SSSE3(const uint8_t * src_rgb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050542"></a>

## libyuv::SplitRGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2170 · prototype

```
void libyuv::SplitRGBRow_NEON(const uint8_t * src_rgb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050543"></a>

## libyuv::SplitRGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2175 · prototype

```
void libyuv::SplitRGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050544"></a>

## libyuv::SplitRGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2180 · prototype

```
void libyuv::SplitRGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050545"></a>

## libyuv::MergeRGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2186 · prototype

```
void libyuv::MergeRGBRow_C(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050546"></a>

## libyuv::MergeRGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2191 · prototype

```
void libyuv::MergeRGBRow_SSSE3(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050547"></a>

## libyuv::MergeRGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2196 · prototype

```
void libyuv::MergeRGBRow_NEON(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050548"></a>

## libyuv::MergeRGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2201 · prototype

```
void libyuv::MergeRGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050549"></a>

## libyuv::MergeRGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2206 · prototype

```
void libyuv::MergeRGBRow_Any_NEON(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050550"></a>

## libyuv::MergeARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2211 · prototype

```
void libyuv::MergeARGBRow_C(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,const uint8_t * src_a,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050551"></a>

## libyuv::MergeARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2217 · prototype

```
void libyuv::MergeARGBRow_SSE2(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,const uint8_t * src_a,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050552"></a>

## libyuv::MergeARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2223 · prototype

```
void libyuv::MergeARGBRow_AVX2(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,const uint8_t * src_a,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050553"></a>

## libyuv::MergeARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2229 · prototype

```
void libyuv::MergeARGBRow_NEON(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,const uint8_t * src_a,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050554"></a>

## libyuv::MergeARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2235 · prototype

```
void libyuv::MergeARGBRow_Any_SSE2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050555"></a>

## libyuv::MergeARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2241 · prototype

```
void libyuv::MergeARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050556"></a>

## libyuv::MergeARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2247 · prototype

```
void libyuv::MergeARGBRow_Any_NEON(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050557"></a>

## libyuv::SplitARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2253 · prototype

```
void libyuv::SplitARGBRow_C(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050558"></a>

## libyuv::SplitARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2259 · prototype

```
void libyuv::SplitARGBRow_SSE2(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050559"></a>

## libyuv::SplitARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2265 · prototype

```
void libyuv::SplitARGBRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050560"></a>

## libyuv::SplitARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2271 · prototype

```
void libyuv::SplitARGBRow_AVX2(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050561"></a>

## libyuv::SplitARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2277 · prototype

```
void libyuv::SplitARGBRow_NEON(const uint8_t * src_rgba,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050562"></a>

## libyuv::SplitARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2283 · prototype

```
void libyuv::SplitARGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050563"></a>

## libyuv::SplitARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2289 · prototype

```
void libyuv::SplitARGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050564"></a>

## libyuv::SplitARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2295 · prototype

```
void libyuv::SplitARGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050565"></a>

## libyuv::SplitARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2301 · prototype

```
void libyuv::SplitARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050566"></a>

## libyuv::MergeXRGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2307 · prototype

```
void libyuv::MergeXRGBRow_C(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050567"></a>

## libyuv::MergeXRGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2312 · prototype

```
void libyuv::MergeXRGBRow_SSE2(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050568"></a>

## libyuv::MergeXRGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2317 · prototype

```
void libyuv::MergeXRGBRow_AVX2(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050569"></a>

## libyuv::MergeXRGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2322 · prototype

```
void libyuv::MergeXRGBRow_NEON(const uint8_t * src_r,const uint8_t * src_g,const uint8_t * src_b,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050570"></a>

## libyuv::MergeXRGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2327 · prototype

```
void libyuv::MergeXRGBRow_Any_SSE2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050571"></a>

## libyuv::MergeXRGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2332 · prototype

```
void libyuv::MergeXRGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050572"></a>

## libyuv::MergeXRGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2337 · prototype

```
void libyuv::MergeXRGBRow_Any_NEON(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050573"></a>

## libyuv::SplitXRGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2342 · prototype

```
void libyuv::SplitXRGBRow_C(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050574"></a>

## libyuv::SplitXRGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2347 · prototype

```
void libyuv::SplitXRGBRow_SSE2(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050575"></a>

## libyuv::SplitXRGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2352 · prototype

```
void libyuv::SplitXRGBRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050576"></a>

## libyuv::SplitXRGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2357 · prototype

```
void libyuv::SplitXRGBRow_AVX2(const uint8_t * src_argb,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050577"></a>

## libyuv::SplitXRGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2362 · prototype

```
void libyuv::SplitXRGBRow_NEON(const uint8_t * src_rgba,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050578"></a>

## libyuv::SplitXRGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2367 · prototype

```
void libyuv::SplitXRGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050579"></a>

## libyuv::SplitXRGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2372 · prototype

```
void libyuv::SplitXRGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050580"></a>

## libyuv::SplitXRGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2377 · prototype

```
void libyuv::SplitXRGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050581"></a>

## libyuv::SplitXRGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2382 · prototype

```
void libyuv::SplitXRGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_r,uint8_t * dst_g,uint8_t * dst_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050582"></a>

## libyuv::MergeXR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2388 · prototype

```
void libyuv::MergeXR30Row_C(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_ar30,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050583"></a>

## libyuv::MergeAR64Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2394 · prototype

```
void libyuv::MergeAR64Row_C(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050584"></a>

## libyuv::MergeARGB16To8Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2401 · prototype

```
void libyuv::MergeARGB16To8Row_C(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050585"></a>

## libyuv::MergeXR64Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2408 · prototype

```
void libyuv::MergeXR64Row_C(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050586"></a>

## libyuv::MergeXRGB16To8Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2414 · prototype

```
void libyuv::MergeXRGB16To8Row_C(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050587"></a>

## libyuv::MergeXR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2420 · prototype

```
void libyuv::MergeXR30Row_AVX2(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_ar30,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050588"></a>

## libyuv::MergeAR64Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2426 · prototype

```
void libyuv::MergeAR64Row_AVX2(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050589"></a>

## libyuv::MergeARGB16To8Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2433 · prototype

```
void libyuv::MergeARGB16To8Row_AVX2(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050590"></a>

## libyuv::MergeXR64Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2440 · prototype

```
void libyuv::MergeXR64Row_AVX2(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050591"></a>

## libyuv::MergeXRGB16To8Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2446 · prototype

```
void libyuv::MergeXRGB16To8Row_AVX2(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050592"></a>

## libyuv::MergeXR30Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2452 · prototype

```
void libyuv::MergeXR30Row_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_ar30,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050593"></a>

## libyuv::MergeXR30Row_10_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2458 · prototype

```
void libyuv::MergeXR30Row_10_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_ar30,int,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050594"></a>

## libyuv::MergeAR64Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2464 · prototype

```
void libyuv::MergeAR64Row_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050595"></a>

## libyuv::MergeARGB16To8Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2471 · prototype

```
void libyuv::MergeARGB16To8Row_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,const uint16_t * src_a,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050596"></a>

## libyuv::MergeXR64Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2478 · prototype

```
void libyuv::MergeXR64Row_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint16_t * dst_ar64,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050597"></a>

## libyuv::MergeXRGB16To8Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2484 · prototype

```
void libyuv::MergeXRGB16To8Row_NEON(const uint16_t * src_r,const uint16_t * src_g,const uint16_t * src_b,uint8_t * dst_argb,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050598"></a>

## libyuv::MergeXR30Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2490 · prototype

```
void libyuv::MergeXR30Row_Any_AVX2(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050599"></a>

## libyuv::MergeAR64Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2496 · prototype

```
void libyuv::MergeAR64Row_Any_AVX2(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,const uint16_t * a_buf,uint16_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050600"></a>

## libyuv::MergeXR64Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2503 · prototype

```
void libyuv::MergeXR64Row_Any_AVX2(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint16_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050601"></a>

## libyuv::MergeARGB16To8Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2509 · prototype

```
void libyuv::MergeARGB16To8Row_Any_AVX2(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,const uint16_t * a_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050602"></a>

## libyuv::MergeXRGB16To8Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2516 · prototype

```
void libyuv::MergeXRGB16To8Row_Any_AVX2(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050603"></a>

## libyuv::MergeXR30Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2522 · prototype

```
void libyuv::MergeXR30Row_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050604"></a>

## libyuv::MergeXR30Row_10_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2528 · prototype

```
void libyuv::MergeXR30Row_10_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050605"></a>

## libyuv::MergeAR64Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2534 · prototype

```
void libyuv::MergeAR64Row_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,const uint16_t * a_buf,uint16_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050606"></a>

## libyuv::MergeARGB16To8Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2541 · prototype

```
void libyuv::MergeARGB16To8Row_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,const uint16_t * a_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050607"></a>

## libyuv::MergeXR64Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2548 · prototype

```
void libyuv::MergeXR64Row_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint16_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050608"></a>

## libyuv::MergeXRGB16To8Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2554 · prototype

```
void libyuv::MergeXRGB16To8Row_Any_NEON(const uint16_t * r_buf,const uint16_t * g_buf,const uint16_t * b_buf,uint8_t * dst_ptr,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050609"></a>

## libyuv::MergeUVRow_16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2561 · prototype

```
void libyuv::MergeUVRow_16_C(const uint16_t * src_u,const uint16_t * src_v,uint16_t * dst_uv,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050610"></a>

## libyuv::MergeUVRow_16_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2566 · prototype

```
void libyuv::MergeUVRow_16_AVX2(const uint16_t * src_u,const uint16_t * src_v,uint16_t * dst_uv,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050611"></a>

## libyuv::MergeUVRow_16_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2571 · prototype

```
void libyuv::MergeUVRow_16_Any_AVX2(const uint16_t * src_u,const uint16_t * src_v,uint16_t * dst_uv,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050612"></a>

## libyuv::MergeUVRow_16_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2576 · prototype

```
void libyuv::MergeUVRow_16_NEON(const uint16_t * src_u,const uint16_t * src_v,uint16_t * dst_uv,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050613"></a>

## libyuv::MergeUVRow_16_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2581 · prototype

```
void libyuv::MergeUVRow_16_Any_NEON(const uint16_t * src_u,const uint16_t * src_v,uint16_t * dst_uv,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050614"></a>

## libyuv::SplitUVRow_16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2587 · prototype

```
void libyuv::SplitUVRow_16_C(const uint16_t * src_uv,uint16_t * dst_u,uint16_t * dst_v,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050615"></a>

## libyuv::SplitUVRow_16_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2592 · prototype

```
void libyuv::SplitUVRow_16_AVX2(const uint16_t * src_uv,uint16_t * dst_u,uint16_t * dst_v,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050616"></a>

## libyuv::SplitUVRow_16_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2597 · prototype

```
void libyuv::SplitUVRow_16_Any_AVX2(const uint16_t * src_uv,uint16_t * dst_u,uint16_t * dst_v,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050617"></a>

## libyuv::SplitUVRow_16_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2602 · prototype

```
void libyuv::SplitUVRow_16_NEON(const uint16_t * src_uv,uint16_t * dst_u,uint16_t * dst_v,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050618"></a>

## libyuv::SplitUVRow_16_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2607 · prototype

```
void libyuv::SplitUVRow_16_Any_NEON(const uint16_t * src_uv,uint16_t * dst_u,uint16_t * dst_v,int depth,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050619"></a>

## libyuv::MultiplyRow_16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2613 · prototype

```
void libyuv::MultiplyRow_16_C(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050620"></a>

## libyuv::MultiplyRow_16_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2617 · prototype

```
void libyuv::MultiplyRow_16_AVX2(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050621"></a>

## libyuv::MultiplyRow_16_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2621 · prototype

```
void libyuv::MultiplyRow_16_Any_AVX2(const uint16_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050622"></a>

## libyuv::MultiplyRow_16_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2625 · prototype

```
void libyuv::MultiplyRow_16_NEON(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050623"></a>

## libyuv::MultiplyRow_16_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2629 · prototype

```
void libyuv::MultiplyRow_16_Any_NEON(const uint16_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050624"></a>

## libyuv::DivideRow_16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2634 · prototype

```
void libyuv::DivideRow_16_C(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050625"></a>

## libyuv::DivideRow_16_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2638 · prototype

```
void libyuv::DivideRow_16_AVX2(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050626"></a>

## libyuv::DivideRow_16_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2642 · prototype

```
void libyuv::DivideRow_16_Any_AVX2(const uint16_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050627"></a>

## libyuv::DivideRow_16_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2646 · prototype

```
void libyuv::DivideRow_16_NEON(const uint16_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050628"></a>

## libyuv::DivideRow_16_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2650 · prototype

```
void libyuv::DivideRow_16_Any_NEON(const uint16_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050629"></a>

## libyuv::Convert8To16Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2655 · prototype

```
void libyuv::Convert8To16Row_C(const uint8_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050630"></a>

## libyuv::Convert8To16Row_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2659 · prototype

```
void libyuv::Convert8To16Row_SSE2(const uint8_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050631"></a>

## libyuv::Convert8To16Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2663 · prototype

```
void libyuv::Convert8To16Row_AVX2(const uint8_t * src_y,uint16_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050632"></a>

## libyuv::Convert8To16Row_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2667 · prototype

```
void libyuv::Convert8To16Row_Any_SSE2(const uint8_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050633"></a>

## libyuv::Convert8To16Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2671 · prototype

```
void libyuv::Convert8To16Row_Any_AVX2(const uint8_t * src_ptr,uint16_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050634"></a>

## libyuv::Convert16To8Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2676 · prototype

```
void libyuv::Convert16To8Row_C(const uint16_t * src_y,uint8_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050635"></a>

## libyuv::Convert16To8Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2680 · prototype

```
void libyuv::Convert16To8Row_SSSE3(const uint16_t * src_y,uint8_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050636"></a>

## libyuv::Convert16To8Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2684 · prototype

```
void libyuv::Convert16To8Row_AVX2(const uint16_t * src_y,uint8_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050637"></a>

## libyuv::Convert16To8Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2688 · prototype

```
void libyuv::Convert16To8Row_Any_SSSE3(const uint16_t * src_ptr,uint8_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050638"></a>

## libyuv::Convert16To8Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2692 · prototype

```
void libyuv::Convert16To8Row_Any_AVX2(const uint16_t * src_ptr,uint8_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050639"></a>

## libyuv::Convert16To8Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2696 · prototype

```
void libyuv::Convert16To8Row_NEON(const uint16_t * src_y,uint8_t * dst_y,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050640"></a>

## libyuv::Convert16To8Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2700 · prototype

```
void libyuv::Convert16To8Row_Any_NEON(const uint16_t * src_ptr,uint8_t * dst_ptr,int scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050641"></a>

## libyuv::CopyRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2705 · prototype

```
void libyuv::CopyRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050642"></a>

## libyuv::CopyRow_AVX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2706 · prototype

```
void libyuv::CopyRow_AVX(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050643"></a>

## libyuv::CopyRow_ERMS

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2707 · prototype

```
void libyuv::CopyRow_ERMS(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050644"></a>

## libyuv::CopyRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2708 · prototype

```
void libyuv::CopyRow_NEON(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050645"></a>

## libyuv::CopyRow_MIPS

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2709 · prototype

```
void libyuv::CopyRow_MIPS(const uint8_t * src,uint8_t * dst,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050646"></a>

## libyuv::CopyRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2710 · prototype

```
void libyuv::CopyRow_C(const uint8_t * src,uint8_t * dst,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050647"></a>

## libyuv::CopyRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2711 · prototype

```
void libyuv::CopyRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050648"></a>

## libyuv::CopyRow_Any_AVX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2712 · prototype

```
void libyuv::CopyRow_Any_AVX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050649"></a>

## libyuv::CopyRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2713 · prototype

```
void libyuv::CopyRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050650"></a>

## libyuv::CopyRow_16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2715 · prototype

```
void libyuv::CopyRow_16_C(const uint16_t * src,uint16_t * dst,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050651"></a>

## libyuv::ARGBCopyAlphaRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2717 · prototype

```
void libyuv::ARGBCopyAlphaRow_C(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050652"></a>

## libyuv::ARGBCopyAlphaRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2718 · prototype

```
void libyuv::ARGBCopyAlphaRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050653"></a>

## libyuv::ARGBCopyAlphaRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2719 · prototype

```
void libyuv::ARGBCopyAlphaRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050654"></a>

## libyuv::ARGBCopyAlphaRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2720 · prototype

```
void libyuv::ARGBCopyAlphaRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050655"></a>

## libyuv::ARGBCopyAlphaRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2723 · prototype

```
void libyuv::ARGBCopyAlphaRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050656"></a>

## libyuv::ARGBExtractAlphaRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2727 · prototype

```
void libyuv::ARGBExtractAlphaRow_C(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050657"></a>

## libyuv::ARGBExtractAlphaRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2728 · prototype

```
void libyuv::ARGBExtractAlphaRow_SSE2(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050658"></a>

## libyuv::ARGBExtractAlphaRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2731 · prototype

```
void libyuv::ARGBExtractAlphaRow_AVX2(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050659"></a>

## libyuv::ARGBExtractAlphaRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2734 · prototype

```
void libyuv::ARGBExtractAlphaRow_NEON(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050660"></a>

## libyuv::ARGBExtractAlphaRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2737 · prototype

```
void libyuv::ARGBExtractAlphaRow_MSA(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050661"></a>

## libyuv::ARGBExtractAlphaRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2740 · prototype

```
void libyuv::ARGBExtractAlphaRow_LSX(const uint8_t * src_argb,uint8_t * dst_a,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050662"></a>

## libyuv::ARGBExtractAlphaRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2743 · prototype

```
void libyuv::ARGBExtractAlphaRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050663"></a>

## libyuv::ARGBExtractAlphaRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2746 · prototype

```
void libyuv::ARGBExtractAlphaRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050664"></a>

## libyuv::ARGBExtractAlphaRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2749 · prototype

```
void libyuv::ARGBExtractAlphaRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050665"></a>

## libyuv::ARGBExtractAlphaRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2752 · prototype

```
void libyuv::ARGBExtractAlphaRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050666"></a>

## libyuv::ARGBExtractAlphaRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2755 · prototype

```
void libyuv::ARGBExtractAlphaRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050667"></a>

## libyuv::ARGBCopyYToAlphaRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2759 · prototype

```
void libyuv::ARGBCopyYToAlphaRow_C(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050668"></a>

## libyuv::ARGBCopyYToAlphaRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2760 · prototype

```
void libyuv::ARGBCopyYToAlphaRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050669"></a>

## libyuv::ARGBCopyYToAlphaRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2761 · prototype

```
void libyuv::ARGBCopyYToAlphaRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050670"></a>

## libyuv::ARGBCopyYToAlphaRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2762 · prototype

```
void libyuv::ARGBCopyYToAlphaRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050671"></a>

## libyuv::ARGBCopyYToAlphaRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2765 · prototype

```
void libyuv::ARGBCopyYToAlphaRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050672"></a>

## libyuv::SetRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2769 · prototype

```
void libyuv::SetRow_C(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050673"></a>

## libyuv::SetRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2770 · prototype

```
void libyuv::SetRow_MSA(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050674"></a>

## libyuv::SetRow_X86

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2771 · prototype

```
void libyuv::SetRow_X86(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050675"></a>

## libyuv::SetRow_ERMS

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2772 · prototype

```
void libyuv::SetRow_ERMS(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050676"></a>

## libyuv::SetRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2773 · prototype

```
void libyuv::SetRow_NEON(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050677"></a>

## libyuv::SetRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2774 · prototype

```
void libyuv::SetRow_LSX(uint8_t * dst,uint8_t v8,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050678"></a>

## libyuv::SetRow_Any_X86

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2775 · prototype

```
void libyuv::SetRow_Any_X86(uint8_t * dst_ptr,uint8_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050679"></a>

## libyuv::SetRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2776 · prototype

```
void libyuv::SetRow_Any_NEON(uint8_t * dst_ptr,uint8_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050680"></a>

## libyuv::SetRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2777 · prototype

```
void libyuv::SetRow_Any_LSX(uint8_t * dst_ptr,uint8_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050681"></a>

## libyuv::ARGBSetRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2779 · prototype

```
void libyuv::ARGBSetRow_C(uint8_t * dst_argb,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050682"></a>

## libyuv::ARGBSetRow_X86

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2780 · prototype

```
void libyuv::ARGBSetRow_X86(uint8_t * dst_argb,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050683"></a>

## libyuv::ARGBSetRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2781 · prototype

```
void libyuv::ARGBSetRow_NEON(uint8_t * dst,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050684"></a>

## libyuv::ARGBSetRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2782 · prototype

```
void libyuv::ARGBSetRow_Any_NEON(uint8_t * dst_ptr,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050685"></a>

## libyuv::ARGBSetRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2783 · prototype

```
void libyuv::ARGBSetRow_MSA(uint8_t * dst_argb,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050686"></a>

## libyuv::ARGBSetRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2784 · prototype

```
void libyuv::ARGBSetRow_Any_MSA(uint8_t * dst_ptr,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050687"></a>

## libyuv::ARGBSetRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2785 · prototype

```
void libyuv::ARGBSetRow_LSX(uint8_t * dst_argb,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050688"></a>

## libyuv::ARGBSetRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2786 · prototype

```
void libyuv::ARGBSetRow_Any_LSX(uint8_t * dst_ptr,uint32_t v32,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050689"></a>

## libyuv::ARGBShuffleRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2789 · prototype

```
void libyuv::ARGBShuffleRow_C(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Комментарий исходника

```
ARGBShufflers for BGRAToARGB etc.
```

<a id="sym-2050690"></a>

## libyuv::ARGBShuffleRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2793 · prototype

```
void libyuv::ARGBShuffleRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050691"></a>

## libyuv::ARGBShuffleRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2797 · prototype

```
void libyuv::ARGBShuffleRow_AVX2(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050692"></a>

## libyuv::ARGBShuffleRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2801 · prototype

```
void libyuv::ARGBShuffleRow_NEON(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050693"></a>

## libyuv::ARGBShuffleRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2805 · prototype

```
void libyuv::ARGBShuffleRow_MSA(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050694"></a>

## libyuv::ARGBShuffleRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2809 · prototype

```
void libyuv::ARGBShuffleRow_LASX(const uint8_t * src_argb,uint8_t * dst_argb,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050695"></a>

## libyuv::ARGBShuffleRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2813 · prototype

```
void libyuv::ARGBShuffleRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,const uint8_t * param,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050696"></a>

## libyuv::ARGBShuffleRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2817 · prototype

```
void libyuv::ARGBShuffleRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,const uint8_t * param,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050697"></a>

## libyuv::ARGBShuffleRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2821 · prototype

```
void libyuv::ARGBShuffleRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,const uint8_t * param,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050698"></a>

## libyuv::ARGBShuffleRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2825 · prototype

```
void libyuv::ARGBShuffleRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,const uint8_t * param,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050699"></a>

## libyuv::ARGBShuffleRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2829 · prototype

```
void libyuv::ARGBShuffleRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,const uint8_t * param,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050700"></a>

## libyuv::RGB24ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2834 · prototype

```
void libyuv::RGB24ToARGBRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050701"></a>

## libyuv::RAWToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2837 · prototype

```
void libyuv::RAWToARGBRow_SSSE3(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050702"></a>

## libyuv::RAWToRGBARow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2838 · prototype

```
void libyuv::RAWToRGBARow_SSSE3(const uint8_t * src_raw,uint8_t * dst_rgba,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050703"></a>

## libyuv::RAWToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2839 · prototype

```
void libyuv::RAWToRGB24Row_SSSE3(const uint8_t * src_raw,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050704"></a>

## libyuv::RGB565ToARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2840 · prototype

```
void libyuv::RGB565ToARGBRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050705"></a>

## libyuv::ARGB1555ToARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2841 · prototype

```
void libyuv::ARGB1555ToARGBRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050706"></a>

## libyuv::ARGB4444ToARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2842 · prototype

```
void libyuv::ARGB4444ToARGBRow_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050707"></a>

## libyuv::RGB565ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2843 · prototype

```
void libyuv::RGB565ToARGBRow_AVX2(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050708"></a>

## libyuv::ARGB1555ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2846 · prototype

```
void libyuv::ARGB1555ToARGBRow_AVX2(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050709"></a>

## libyuv::ARGB4444ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2849 · prototype

```
void libyuv::ARGB4444ToARGBRow_AVX2(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050710"></a>

## libyuv::RGB24ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2853 · prototype

```
void libyuv::RGB24ToARGBRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050711"></a>

## libyuv::RGB24ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2856 · prototype

```
void libyuv::RGB24ToARGBRow_MSA(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050712"></a>

## libyuv::RGB24ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2857 · prototype

```
void libyuv::RGB24ToARGBRow_LSX(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050713"></a>

## libyuv::RGB24ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2858 · prototype

```
void libyuv::RGB24ToARGBRow_LASX(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050714"></a>

## libyuv::RAWToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2861 · prototype

```
void libyuv::RAWToARGBRow_NEON(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050715"></a>

## libyuv::RAWToRGBARow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2862 · prototype

```
void libyuv::RAWToRGBARow_NEON(const uint8_t * src_raw,uint8_t * dst_rgba,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050716"></a>

## libyuv::RAWToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2863 · prototype

```
void libyuv::RAWToARGBRow_MSA(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050717"></a>

## libyuv::RAWToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2864 · prototype

```
void libyuv::RAWToARGBRow_LSX(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050718"></a>

## libyuv::RAWToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2865 · prototype

```
void libyuv::RAWToARGBRow_LASX(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050719"></a>

## libyuv::RAWToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2866 · prototype

```
void libyuv::RAWToRGB24Row_NEON(const uint8_t * src_raw,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050720"></a>

## libyuv::RAWToRGB24Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2867 · prototype

```
void libyuv::RAWToRGB24Row_MSA(const uint8_t * src_raw,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050721"></a>

## libyuv::RAWToRGB24Row_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2868 · prototype

```
void libyuv::RAWToRGB24Row_LSX(const uint8_t * src_raw,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050722"></a>

## libyuv::RGB565ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2869 · prototype

```
void libyuv::RGB565ToARGBRow_NEON(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050723"></a>

## libyuv::RGB565ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2872 · prototype

```
void libyuv::RGB565ToARGBRow_MSA(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050724"></a>

## libyuv::RGB565ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2875 · prototype

```
void libyuv::RGB565ToARGBRow_LSX(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050725"></a>

## libyuv::RGB565ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2878 · prototype

```
void libyuv::RGB565ToARGBRow_LASX(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050726"></a>

## libyuv::ARGB1555ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2881 · prototype

```
void libyuv::ARGB1555ToARGBRow_NEON(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050727"></a>

## libyuv::ARGB1555ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2884 · prototype

```
void libyuv::ARGB1555ToARGBRow_MSA(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050728"></a>

## libyuv::ARGB1555ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2887 · prototype

```
void libyuv::ARGB1555ToARGBRow_LSX(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050729"></a>

## libyuv::ARGB1555ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2890 · prototype

```
void libyuv::ARGB1555ToARGBRow_LASX(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050730"></a>

## libyuv::ARGB4444ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2893 · prototype

```
void libyuv::ARGB4444ToARGBRow_NEON(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050731"></a>

## libyuv::ARGB4444ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2896 · prototype

```
void libyuv::ARGB4444ToARGBRow_MSA(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050732"></a>

## libyuv::ARGB4444ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2899 · prototype

```
void libyuv::ARGB4444ToARGBRow_LSX(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050733"></a>

## libyuv::ARGB4444ToARGBRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2902 · prototype

```
void libyuv::ARGB4444ToARGBRow_LASX(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050734"></a>

## libyuv::RGB24ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2905 · prototype

```
void libyuv::RGB24ToARGBRow_C(const uint8_t * src_rgb24,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050735"></a>

## libyuv::RAWToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2906 · prototype

```
void libyuv::RAWToARGBRow_C(const uint8_t * src_raw,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050736"></a>

## libyuv::RAWToRGBARow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2907 · prototype

```
void libyuv::RAWToRGBARow_C(const uint8_t * src_raw,uint8_t * dst_rgba,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050737"></a>

## libyuv::RAWToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2908 · prototype

```
void libyuv::RAWToRGB24Row_C(const uint8_t * src_raw,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050738"></a>

## libyuv::RGB565ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2909 · prototype

```
void libyuv::RGB565ToARGBRow_C(const uint8_t * src_rgb565,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050739"></a>

## libyuv::ARGB1555ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2910 · prototype

```
void libyuv::ARGB1555ToARGBRow_C(const uint8_t * src_argb1555,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050740"></a>

## libyuv::ARGB4444ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2913 · prototype

```
void libyuv::ARGB4444ToARGBRow_C(const uint8_t * src_argb4444,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050741"></a>

## libyuv::AR30ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2916 · prototype

```
void libyuv::AR30ToARGBRow_C(const uint8_t * src_ar30,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050742"></a>

## libyuv::AR30ToABGRRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2917 · prototype

```
void libyuv::AR30ToABGRRow_C(const uint8_t * src_ar30,uint8_t * dst_abgr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050743"></a>

## libyuv::ARGBToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2918 · prototype

```
void libyuv::ARGBToAR30Row_C(const uint8_t * src_argb,uint8_t * dst_ar30,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050744"></a>

## libyuv::AR30ToAB30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2919 · prototype

```
void libyuv::AR30ToAB30Row_C(const uint8_t * src_ar30,uint8_t * dst_ab30,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050745"></a>

## libyuv::RGB24ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2921 · prototype

```
void libyuv::RGB24ToARGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050746"></a>

## libyuv::RAWToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2924 · prototype

```
void libyuv::RAWToARGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050747"></a>

## libyuv::RAWToRGBARow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2927 · prototype

```
void libyuv::RAWToRGBARow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050748"></a>

## libyuv::RAWToRGB24Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2930 · prototype

```
void libyuv::RAWToRGB24Row_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050749"></a>

## libyuv::RGB565ToARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2934 · prototype

```
void libyuv::RGB565ToARGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050750"></a>

## libyuv::ARGB1555ToARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2937 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050751"></a>

## libyuv::ARGB4444ToARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2940 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050752"></a>

## libyuv::RGB565ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2943 · prototype

```
void libyuv::RGB565ToARGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050753"></a>

## libyuv::ARGB1555ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2946 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050754"></a>

## libyuv::ARGB4444ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2949 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050755"></a>

## libyuv::RGB24ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2953 · prototype

```
void libyuv::RGB24ToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050756"></a>

## libyuv::RGB24ToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2956 · prototype

```
void libyuv::RGB24ToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050757"></a>

## libyuv::RGB24ToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2959 · prototype

```
void libyuv::RGB24ToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050758"></a>

## libyuv::RGB24ToARGBRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2962 · prototype

```
void libyuv::RGB24ToARGBRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050759"></a>

## libyuv::RAWToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2965 · prototype

```
void libyuv::RAWToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050760"></a>

## libyuv::RAWToRGBARow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2966 · prototype

```
void libyuv::RAWToRGBARow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050761"></a>

## libyuv::RAWToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2967 · prototype

```
void libyuv::RAWToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050762"></a>

## libyuv::RAWToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2968 · prototype

```
void libyuv::RAWToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050763"></a>

## libyuv::RAWToARGBRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2969 · prototype

```
void libyuv::RAWToARGBRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050764"></a>

## libyuv::RAWToRGB24Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2970 · prototype

```
void libyuv::RAWToRGB24Row_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050765"></a>

## libyuv::RAWToRGB24Row_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2973 · prototype

```
void libyuv::RAWToRGB24Row_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050766"></a>

## libyuv::RAWToRGB24Row_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2974 · prototype

```
void libyuv::RAWToRGB24Row_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050767"></a>

## libyuv::RGB565ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2975 · prototype

```
void libyuv::RGB565ToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050768"></a>

## libyuv::RGB565ToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2978 · prototype

```
void libyuv::RGB565ToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050769"></a>

## libyuv::RGB565ToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2981 · prototype

```
void libyuv::RGB565ToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050770"></a>

## libyuv::RGB565ToARGBRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2984 · prototype

```
void libyuv::RGB565ToARGBRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050771"></a>

## libyuv::ARGB1555ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2987 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050772"></a>

## libyuv::ARGB1555ToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2990 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050773"></a>

## libyuv::ARGB4444ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2993 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050774"></a>

## libyuv::ARGB1555ToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2996 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050775"></a>

## libyuv::ARGB1555ToARGBRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 2999 · prototype

```
void libyuv::ARGB1555ToARGBRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050776"></a>

## libyuv::ARGB4444ToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3003 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050777"></a>

## libyuv::ARGB4444ToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3006 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050778"></a>

## libyuv::ARGB4444ToARGBRow_Any_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3009 · prototype

```
void libyuv::ARGB4444ToARGBRow_Any_LASX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050779"></a>

## libyuv::ARGBToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3013 · prototype

```
void libyuv::ARGBToRGB24Row_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050780"></a>

## libyuv::ARGBToRAWRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3014 · prototype

```
void libyuv::ARGBToRAWRow_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050781"></a>

## libyuv::ARGBToRGB565Row_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3015 · prototype

```
void libyuv::ARGBToRGB565Row_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050782"></a>

## libyuv::ARGBToARGB1555Row_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3016 · prototype

```
void libyuv::ARGBToARGB1555Row_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050783"></a>

## libyuv::ARGBToARGB4444Row_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3017 · prototype

```
void libyuv::ARGBToARGB4444Row_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050784"></a>

## libyuv::ABGRToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3018 · prototype

```
void libyuv::ABGRToAR30Row_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050785"></a>

## libyuv::ARGBToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3019 · prototype

```
void libyuv::ARGBToAR30Row_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050786"></a>

## libyuv::ARGBToRAWRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3021 · prototype

```
void libyuv::ARGBToRAWRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050787"></a>

## libyuv::ARGBToRGB24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3022 · prototype

```
void libyuv::ARGBToRGB24Row_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050788"></a>

## libyuv::ARGBToRGB24Row_AVX512VBMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3024 · prototype

```
void libyuv::ARGBToRGB24Row_AVX512VBMI(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050789"></a>

## libyuv::ARGBToRGB565DitherRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3026 · prototype

```
void libyuv::ARGBToRGB565DitherRow_C(const uint8_t * src_argb,uint8_t * dst_rgb,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050790"></a>

## libyuv::ARGBToRGB565DitherRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3030 · prototype

```
void libyuv::ARGBToRGB565DitherRow_SSE2(const uint8_t * src,uint8_t * dst,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050791"></a>

## libyuv::ARGBToRGB565DitherRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3034 · prototype

```
void libyuv::ARGBToRGB565DitherRow_AVX2(const uint8_t * src,uint8_t * dst,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050792"></a>

## libyuv::ARGBToRGB565Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3039 · prototype

```
void libyuv::ARGBToRGB565Row_AVX2(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050793"></a>

## libyuv::ARGBToARGB1555Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3040 · prototype

```
void libyuv::ARGBToARGB1555Row_AVX2(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050794"></a>

## libyuv::ARGBToARGB4444Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3043 · prototype

```
void libyuv::ARGBToARGB4444Row_AVX2(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050795"></a>

## libyuv::ABGRToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3046 · prototype

```
void libyuv::ABGRToAR30Row_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050796"></a>

## libyuv::ARGBToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3047 · prototype

```
void libyuv::ARGBToAR30Row_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050797"></a>

## libyuv::ARGBToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3049 · prototype

```
void libyuv::ARGBToRGB24Row_NEON(const uint8_t * src_argb,uint8_t * dst_rgb24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050798"></a>

## libyuv::ARGBToRAWRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3052 · prototype

```
void libyuv::ARGBToRAWRow_NEON(const uint8_t * src_argb,uint8_t * dst_raw,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050799"></a>

## libyuv::ARGBToRGB565Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3053 · prototype

```
void libyuv::ARGBToRGB565Row_NEON(const uint8_t * src_argb,uint8_t * dst_rgb565,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050800"></a>

## libyuv::ARGBToARGB1555Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3056 · prototype

```
void libyuv::ARGBToARGB1555Row_NEON(const uint8_t * src_argb,uint8_t * dst_argb1555,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050801"></a>

## libyuv::ARGBToARGB4444Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3059 · prototype

```
void libyuv::ARGBToARGB4444Row_NEON(const uint8_t * src_argb,uint8_t * dst_argb4444,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050802"></a>

## libyuv::ARGBToRGB565DitherRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3062 · prototype

```
void libyuv::ARGBToRGB565DitherRow_NEON(const uint8_t * src_argb,uint8_t * dst_rgb,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050803"></a>

## libyuv::ARGBToRGB24Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3066 · prototype

```
void libyuv::ARGBToRGB24Row_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050804"></a>

## libyuv::ARGBToRAWRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3067 · prototype

```
void libyuv::ARGBToRAWRow_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050805"></a>

## libyuv::ARGBToRGB565Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3068 · prototype

```
void libyuv::ARGBToRGB565Row_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050806"></a>

## libyuv::ARGBToARGB1555Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3069 · prototype

```
void libyuv::ARGBToARGB1555Row_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050807"></a>

## libyuv::ARGBToARGB4444Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3072 · prototype

```
void libyuv::ARGBToARGB4444Row_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050808"></a>

## libyuv::ARGBToRGB565DitherRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3075 · prototype

```
void libyuv::ARGBToRGB565DitherRow_MSA(const uint8_t * src_argb,uint8_t * dst_rgb,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050809"></a>

## libyuv::ARGBToRGB565DitherRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3079 · prototype

```
void libyuv::ARGBToRGB565DitherRow_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,const uint32_t dither4,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050810"></a>

## libyuv::ARGBToRGB24Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3084 · prototype

```
void libyuv::ARGBToRGB24Row_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050811"></a>

## libyuv::ARGBToRAWRow_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3085 · prototype

```
void libyuv::ARGBToRAWRow_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050812"></a>

## libyuv::ARGBToRGB565Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3086 · prototype

```
void libyuv::ARGBToRGB565Row_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050813"></a>

## libyuv::ARGBToARGB1555Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3087 · prototype

```
void libyuv::ARGBToARGB1555Row_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050814"></a>

## libyuv::ARGBToARGB4444Row_LASX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3090 · prototype

```
void libyuv::ARGBToARGB4444Row_LASX(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050815"></a>

## libyuv::ARGBToRGBARow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3094 · prototype

```
void libyuv::ARGBToRGBARow_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050816"></a>

## libyuv::ARGBToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3095 · prototype

```
void libyuv::ARGBToRGB24Row_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050817"></a>

## libyuv::ARGBToRAWRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3096 · prototype

```
void libyuv::ARGBToRAWRow_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050818"></a>

## libyuv::ARGBToRGB565Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3097 · prototype

```
void libyuv::ARGBToRGB565Row_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050819"></a>

## libyuv::ARGBToARGB1555Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3098 · prototype

```
void libyuv::ARGBToARGB1555Row_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050820"></a>

## libyuv::ARGBToARGB4444Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3099 · prototype

```
void libyuv::ARGBToARGB4444Row_C(const uint8_t * src_argb,uint8_t * dst_rgb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050821"></a>

## libyuv::ABGRToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3100 · prototype

```
void libyuv::ABGRToAR30Row_C(const uint8_t * src_abgr,uint8_t * dst_ar30,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050822"></a>

## libyuv::ARGBToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3101 · prototype

```
void libyuv::ARGBToAR30Row_C(const uint8_t * src_argb,uint8_t * dst_ar30,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050823"></a>

## libyuv::ARGBToAR64Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3103 · prototype

```
void libyuv::ARGBToAR64Row_C(const uint8_t * src_argb,uint16_t * dst_ar64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050824"></a>

## libyuv::ARGBToAB64Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3104 · prototype

```
void libyuv::ARGBToAB64Row_C(const uint8_t * src_argb,uint16_t * dst_ab64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050825"></a>

## libyuv::AR64ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3105 · prototype

```
void libyuv::AR64ToARGBRow_C(const uint16_t * src_ar64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050826"></a>

## libyuv::AB64ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3106 · prototype

```
void libyuv::AB64ToARGBRow_C(const uint16_t * src_ab64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050827"></a>

## libyuv::AR64ShuffleRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3107 · prototype

```
void libyuv::AR64ShuffleRow_C(const uint8_t * src_ar64,uint8_t * dst_ar64,const uint8_t * shuffler,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050828"></a>

## libyuv::ARGBToAR64Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3111 · prototype

```
void libyuv::ARGBToAR64Row_SSSE3(const uint8_t * src_argb,uint16_t * dst_ar64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050829"></a>

## libyuv::ARGBToAB64Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3114 · prototype

```
void libyuv::ARGBToAB64Row_SSSE3(const uint8_t * src_argb,uint16_t * dst_ab64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050830"></a>

## libyuv::AR64ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3117 · prototype

```
void libyuv::AR64ToARGBRow_SSSE3(const uint16_t * src_ar64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050831"></a>

## libyuv::AB64ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3120 · prototype

```
void libyuv::AB64ToARGBRow_SSSE3(const uint16_t * src_ab64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050832"></a>

## libyuv::ARGBToAR64Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3123 · prototype

```
void libyuv::ARGBToAR64Row_AVX2(const uint8_t * src_argb,uint16_t * dst_ar64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050833"></a>

## libyuv::ARGBToAB64Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3124 · prototype

```
void libyuv::ARGBToAB64Row_AVX2(const uint8_t * src_argb,uint16_t * dst_ab64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050834"></a>

## libyuv::AR64ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3125 · prototype

```
void libyuv::AR64ToARGBRow_AVX2(const uint16_t * src_ar64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050835"></a>

## libyuv::AB64ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3126 · prototype

```
void libyuv::AB64ToARGBRow_AVX2(const uint16_t * src_ab64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050836"></a>

## libyuv::ARGBToAR64Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3127 · prototype

```
void libyuv::ARGBToAR64Row_NEON(const uint8_t * src_argb,uint16_t * dst_ar64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050837"></a>

## libyuv::ARGBToAB64Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3128 · prototype

```
void libyuv::ARGBToAB64Row_NEON(const uint8_t * src_argb,uint16_t * dst_ab64,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050838"></a>

## libyuv::AR64ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3129 · prototype

```
void libyuv::AR64ToARGBRow_NEON(const uint16_t * src_ar64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050839"></a>

## libyuv::AB64ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3130 · prototype

```
void libyuv::AB64ToARGBRow_NEON(const uint16_t * src_ab64,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050840"></a>

## libyuv::ARGBToAR64Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3131 · prototype

```
void libyuv::ARGBToAR64Row_Any_SSSE3(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050841"></a>

## libyuv::ARGBToAB64Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3134 · prototype

```
void libyuv::ARGBToAB64Row_Any_SSSE3(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050842"></a>

## libyuv::AR64ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3137 · prototype

```
void libyuv::AR64ToARGBRow_Any_SSSE3(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050843"></a>

## libyuv::AB64ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3140 · prototype

```
void libyuv::AB64ToARGBRow_Any_SSSE3(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050844"></a>

## libyuv::ARGBToAR64Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3143 · prototype

```
void libyuv::ARGBToAR64Row_Any_AVX2(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050845"></a>

## libyuv::ARGBToAB64Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3146 · prototype

```
void libyuv::ARGBToAB64Row_Any_AVX2(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050846"></a>

## libyuv::AR64ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3149 · prototype

```
void libyuv::AR64ToARGBRow_Any_AVX2(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050847"></a>

## libyuv::AB64ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3152 · prototype

```
void libyuv::AB64ToARGBRow_Any_AVX2(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050848"></a>

## libyuv::ARGBToAR64Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3155 · prototype

```
void libyuv::ARGBToAR64Row_Any_NEON(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050849"></a>

## libyuv::ARGBToAB64Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3158 · prototype

```
void libyuv::ARGBToAB64Row_Any_NEON(const uint8_t * src_ptr,uint16_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050850"></a>

## libyuv::AR64ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3161 · prototype

```
void libyuv::AR64ToARGBRow_Any_NEON(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050851"></a>

## libyuv::AB64ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3164 · prototype

```
void libyuv::AB64ToARGBRow_Any_NEON(const uint16_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050852"></a>

## libyuv::J400ToARGBRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3168 · prototype

```
void libyuv::J400ToARGBRow_SSE2(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050853"></a>

## libyuv::J400ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3169 · prototype

```
void libyuv::J400ToARGBRow_AVX2(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050854"></a>

## libyuv::J400ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3170 · prototype

```
void libyuv::J400ToARGBRow_NEON(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050855"></a>

## libyuv::J400ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3171 · prototype

```
void libyuv::J400ToARGBRow_MSA(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050856"></a>

## libyuv::J400ToARGBRow_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3172 · prototype

```
void libyuv::J400ToARGBRow_LSX(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050857"></a>

## libyuv::J400ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3173 · prototype

```
void libyuv::J400ToARGBRow_C(const uint8_t * src_y,uint8_t * dst_argb,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050858"></a>

## libyuv::J400ToARGBRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3174 · prototype

```
void libyuv::J400ToARGBRow_Any_SSE2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050859"></a>

## libyuv::J400ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3177 · prototype

```
void libyuv::J400ToARGBRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050860"></a>

## libyuv::J400ToARGBRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3180 · prototype

```
void libyuv::J400ToARGBRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050861"></a>

## libyuv::J400ToARGBRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3183 · prototype

```
void libyuv::J400ToARGBRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050862"></a>

## libyuv::J400ToARGBRow_Any_LSX

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3184 · prototype

```
void libyuv::J400ToARGBRow_Any_LSX(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050863"></a>

## libyuv::I444ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3186 · prototype

```
void libyuv::I444ToARGBRow_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050864"></a>

## libyuv::I444ToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3192 · prototype

```
void libyuv::I444ToRGB24Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050865"></a>

## libyuv::I422ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3198 · prototype

```
void libyuv::I422ToARGBRow_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050866"></a>

## libyuv::I422ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3204 · prototype

```
void libyuv::I422ToAR30Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050867"></a>

## libyuv::I210ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3210 · prototype

```
void libyuv::I210ToAR30Row_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050868"></a>

## libyuv::I210ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3216 · prototype

```
void libyuv::I210ToARGBRow_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050869"></a>

## libyuv::I212ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3222 · prototype

```
void libyuv::I212ToAR30Row_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050870"></a>

## libyuv::I212ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3228 · prototype

```
void libyuv::I212ToARGBRow_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050871"></a>

## libyuv::I410ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3234 · prototype

```
void libyuv::I410ToAR30Row_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050872"></a>

## libyuv::I410ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3240 · prototype

```
void libyuv::I410ToARGBRow_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050873"></a>

## libyuv::I210AlphaToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3246 · prototype

```
void libyuv::I210AlphaToARGBRow_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,const uint16_t * src_a,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050874"></a>

## libyuv::I410AlphaToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3253 · prototype

```
void libyuv::I410AlphaToARGBRow_C(const uint16_t * src_y,const uint16_t * src_u,const uint16_t * src_v,const uint16_t * src_a,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050875"></a>

## libyuv::I444AlphaToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3260 · prototype

```
void libyuv::I444AlphaToARGBRow_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050876"></a>

## libyuv::I422AlphaToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3267 · prototype

```
void libyuv::I422AlphaToARGBRow_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050877"></a>

## libyuv::NV12ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3274 · prototype

```
void libyuv::NV12ToARGBRow_C(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050878"></a>

## libyuv::NV12ToRGB565Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3279 · prototype

```
void libyuv::NV12ToRGB565Row_C(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050879"></a>

## libyuv::NV21ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3284 · prototype

```
void libyuv::NV21ToARGBRow_C(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050880"></a>

## libyuv::NV12ToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3289 · prototype

```
void libyuv::NV12ToRGB24Row_C(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050881"></a>

## libyuv::NV21ToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3294 · prototype

```
void libyuv::NV21ToRGB24Row_C(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050882"></a>

## libyuv::NV21ToYUV24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3299 · prototype

```
void libyuv::NV21ToYUV24Row_C(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_yuv24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050883"></a>

## libyuv::YUY2ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3303 · prototype

```
void libyuv::YUY2ToARGBRow_C(const uint8_t * src_yuy2,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050884"></a>

## libyuv::UYVYToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3307 · prototype

```
void libyuv::UYVYToARGBRow_C(const uint8_t * src_uyvy,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050885"></a>

## libyuv::P210ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3311 · prototype

```
void libyuv::P210ToARGBRow_C(const uint16_t * src_y,const uint16_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050886"></a>

## libyuv::P410ToARGBRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3316 · prototype

```
void libyuv::P410ToARGBRow_C(const uint16_t * src_y,const uint16_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050887"></a>

## libyuv::P210ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3321 · prototype

```
void libyuv::P210ToAR30Row_C(const uint16_t * src_y,const uint16_t * src_uv,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050888"></a>

## libyuv::P410ToAR30Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3326 · prototype

```
void libyuv::P410ToAR30Row_C(const uint16_t * src_y,const uint16_t * src_uv,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050889"></a>

## libyuv::I422ToRGBARow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3332 · prototype

```
void libyuv::I422ToRGBARow_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050890"></a>

## libyuv::I422ToRGB24Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3338 · prototype

```
void libyuv::I422ToRGB24Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * rgb_buf,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050891"></a>

## libyuv::I422ToARGB4444Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3344 · prototype

```
void libyuv::I422ToARGB4444Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050892"></a>

## libyuv::I422ToARGB1555Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3350 · prototype

```
void libyuv::I422ToARGB1555Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050893"></a>

## libyuv::I422ToRGB565Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3356 · prototype

```
void libyuv::I422ToRGB565Row_C(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050894"></a>

## libyuv::I422ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3362 · prototype

```
void libyuv::I422ToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050895"></a>

## libyuv::I422ToARGBRow_AVX512BW

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3368 · prototype

```
void libyuv::I422ToARGBRow_AVX512BW(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050896"></a>

## libyuv::I422ToRGBARow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3374 · prototype

```
void libyuv::I422ToRGBARow_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050897"></a>

## libyuv::I444ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3380 · prototype

```
void libyuv::I444ToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050898"></a>

## libyuv::I444ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3386 · prototype

```
void libyuv::I444ToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050899"></a>

## libyuv::I444ToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3392 · prototype

```
void libyuv::I444ToRGB24Row_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050900"></a>

## libyuv::I444ToRGB24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3398 · prototype

```
void libyuv::I444ToRGB24Row_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050901"></a>

## libyuv::I422ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3404 · prototype

```
void libyuv::I422ToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050902"></a>

## libyuv::I422ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3411 · prototype

```
void libyuv::I422ToAR30Row_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050903"></a>

## libyuv::I210ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3417 · prototype

```
void libyuv::I210ToAR30Row_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050904"></a>

## libyuv::I210ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3423 · prototype

```
void libyuv::I210ToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050905"></a>

## libyuv::I212ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3429 · prototype

```
void libyuv::I212ToAR30Row_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050906"></a>

## libyuv::I212ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3435 · prototype

```
void libyuv::I212ToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050907"></a>

## libyuv::I410ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3441 · prototype

```
void libyuv::I410ToAR30Row_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050908"></a>

## libyuv::I410ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3447 · prototype

```
void libyuv::I410ToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050909"></a>

## libyuv::I210AlphaToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3453 · prototype

```
void libyuv::I210AlphaToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050910"></a>

## libyuv::I410AlphaToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3460 · prototype

```
void libyuv::I410AlphaToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050911"></a>

## libyuv::I422ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3467 · prototype

```
void libyuv::I422ToAR30Row_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050912"></a>

## libyuv::I210ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3473 · prototype

```
void libyuv::I210ToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050913"></a>

## libyuv::I210ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3479 · prototype

```
void libyuv::I210ToAR30Row_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050914"></a>

## libyuv::I212ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3485 · prototype

```
void libyuv::I212ToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050915"></a>

## libyuv::I212ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3491 · prototype

```
void libyuv::I212ToAR30Row_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050916"></a>

## libyuv::I410ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3497 · prototype

```
void libyuv::I410ToAR30Row_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050917"></a>

## libyuv::I410ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3503 · prototype

```
void libyuv::I410ToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050918"></a>

## libyuv::I210AlphaToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3509 · prototype

```
void libyuv::I210AlphaToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050919"></a>

## libyuv::I410AlphaToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3516 · prototype

```
void libyuv::I410AlphaToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050920"></a>

## libyuv::I444AlphaToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3523 · prototype

```
void libyuv::I444AlphaToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050921"></a>

## libyuv::I444AlphaToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3530 · prototype

```
void libyuv::I444AlphaToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050922"></a>

## libyuv::I422AlphaToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3537 · prototype

```
void libyuv::I422AlphaToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050923"></a>

## libyuv::I422AlphaToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3544 · prototype

```
void libyuv::I422AlphaToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050924"></a>

## libyuv::NV12ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3551 · prototype

```
void libyuv::NV12ToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050925"></a>

## libyuv::NV12ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3556 · prototype

```
void libyuv::NV12ToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050926"></a>

## libyuv::NV12ToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3561 · prototype

```
void libyuv::NV12ToRGB24Row_SSSE3(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050927"></a>

## libyuv::NV21ToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3566 · prototype

```
void libyuv::NV21ToRGB24Row_SSSE3(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050928"></a>

## libyuv::NV12ToRGB565Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3571 · prototype

```
void libyuv::NV12ToRGB565Row_SSSE3(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050929"></a>

## libyuv::NV12ToRGB24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3576 · prototype

```
void libyuv::NV12ToRGB24Row_AVX2(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050930"></a>

## libyuv::NV21ToRGB24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3581 · prototype

```
void libyuv::NV21ToRGB24Row_AVX2(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050931"></a>

## libyuv::NV21ToYUV24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3586 · prototype

```
void libyuv::NV21ToYUV24Row_SSSE3(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_yuv24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050932"></a>

## libyuv::NV21ToYUV24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3590 · prototype

```
void libyuv::NV21ToYUV24Row_AVX2(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_yuv24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050933"></a>

## libyuv::NV12ToRGB565Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3594 · prototype

```
void libyuv::NV12ToRGB565Row_AVX2(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050934"></a>

## libyuv::NV21ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3599 · prototype

```
void libyuv::NV21ToARGBRow_SSSE3(const uint8_t * y_buf,const uint8_t * vu_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050935"></a>

## libyuv::NV21ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3604 · prototype

```
void libyuv::NV21ToARGBRow_AVX2(const uint8_t * y_buf,const uint8_t * vu_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050936"></a>

## libyuv::YUY2ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3609 · prototype

```
void libyuv::YUY2ToARGBRow_SSSE3(const uint8_t * yuy2_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050937"></a>

## libyuv::UYVYToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3613 · prototype

```
void libyuv::UYVYToARGBRow_SSSE3(const uint8_t * uyvy_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050938"></a>

## libyuv::YUY2ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3617 · prototype

```
void libyuv::YUY2ToARGBRow_AVX2(const uint8_t * yuy2_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050939"></a>

## libyuv::UYVYToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3621 · prototype

```
void libyuv::UYVYToARGBRow_AVX2(const uint8_t * uyvy_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050940"></a>

## libyuv::P210ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3626 · prototype

```
void libyuv::P210ToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050941"></a>

## libyuv::P410ToARGBRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3631 · prototype

```
void libyuv::P410ToARGBRow_SSSE3(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050942"></a>

## libyuv::P210ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3636 · prototype

```
void libyuv::P210ToAR30Row_SSSE3(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050943"></a>

## libyuv::P410ToAR30Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3641 · prototype

```
void libyuv::P410ToAR30Row_SSSE3(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050944"></a>

## libyuv::P210ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3646 · prototype

```
void libyuv::P210ToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050945"></a>

## libyuv::P410ToARGBRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3651 · prototype

```
void libyuv::P410ToARGBRow_AVX2(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050946"></a>

## libyuv::P210ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3656 · prototype

```
void libyuv::P210ToAR30Row_AVX2(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050947"></a>

## libyuv::P410ToAR30Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3661 · prototype

```
void libyuv::P410ToAR30Row_AVX2(const uint16_t * y_buf,const uint16_t * uv_buf,uint8_t * dst_ar30,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050948"></a>

## libyuv::I422ToRGBARow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3667 · prototype

```
void libyuv::I422ToRGBARow_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_rgba,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050949"></a>

## libyuv::I422ToARGB4444Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3673 · prototype

```
void libyuv::I422ToARGB4444Row_SSSE3(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050950"></a>

## libyuv::I422ToARGB4444Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3679 · prototype

```
void libyuv::I422ToARGB4444Row_AVX2(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050951"></a>

## libyuv::I422ToARGB1555Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3685 · prototype

```
void libyuv::I422ToARGB1555Row_SSSE3(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050952"></a>

## libyuv::I422ToARGB1555Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3691 · prototype

```
void libyuv::I422ToARGB1555Row_AVX2(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050953"></a>

## libyuv::I422ToRGB565Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3697 · prototype

```
void libyuv::I422ToRGB565Row_SSSE3(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050954"></a>

## libyuv::I422ToRGB565Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3703 · prototype

```
void libyuv::I422ToRGB565Row_AVX2(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050955"></a>

## libyuv::I422ToRGB24Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3709 · prototype

```
void libyuv::I422ToRGB24Row_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050956"></a>

## libyuv::I422ToRGB24Row_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3715 · prototype

```
void libyuv::I422ToRGB24Row_AVX2(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050957"></a>

## libyuv::I422ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3721 · prototype

```
void libyuv::I422ToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050958"></a>

## libyuv::I422ToARGBRow_Any_AVX512BW

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3727 · prototype

```
void libyuv::I422ToARGBRow_Any_AVX512BW(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050959"></a>

## libyuv::I422ToRGBARow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3733 · prototype

```
void libyuv::I422ToRGBARow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050960"></a>

## libyuv::I444ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3739 · prototype

```
void libyuv::I444ToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050961"></a>

## libyuv::I444ToRGB24Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3745 · prototype

```
void libyuv::I444ToRGB24Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050962"></a>

## libyuv::I444ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3751 · prototype

```
void libyuv::I444ToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050963"></a>

## libyuv::I444ToRGB24Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3757 · prototype

```
void libyuv::I444ToRGB24Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050964"></a>

## libyuv::I422ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3763 · prototype

```
void libyuv::I422ToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050965"></a>

## libyuv::I422ToAR30Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3769 · prototype

```
void libyuv::I422ToAR30Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050966"></a>

## libyuv::I210ToAR30Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3775 · prototype

```
void libyuv::I210ToAR30Row_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050967"></a>

## libyuv::I210ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3781 · prototype

```
void libyuv::I210ToARGBRow_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050968"></a>

## libyuv::I212ToAR30Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3787 · prototype

```
void libyuv::I212ToAR30Row_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050969"></a>

## libyuv::I212ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3793 · prototype

```
void libyuv::I212ToARGBRow_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050970"></a>

## libyuv::I410ToAR30Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3799 · prototype

```
void libyuv::I410ToAR30Row_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050971"></a>

## libyuv::I410ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3805 · prototype

```
void libyuv::I410ToARGBRow_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050972"></a>

## libyuv::I210AlphaToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3811 · prototype

```
void libyuv::I210AlphaToARGBRow_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050973"></a>

## libyuv::I410AlphaToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3818 · prototype

```
void libyuv::I410AlphaToARGBRow_Any_SSSE3(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050974"></a>

## libyuv::I422ToAR30Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3825 · prototype

```
void libyuv::I422ToAR30Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050975"></a>

## libyuv::I210ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3831 · prototype

```
void libyuv::I210ToARGBRow_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050976"></a>

## libyuv::I210ToAR30Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3837 · prototype

```
void libyuv::I210ToAR30Row_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050977"></a>

## libyuv::I212ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3843 · prototype

```
void libyuv::I212ToARGBRow_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050978"></a>

## libyuv::I212ToAR30Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3849 · prototype

```
void libyuv::I212ToAR30Row_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050979"></a>

## libyuv::I410ToAR30Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3855 · prototype

```
void libyuv::I410ToAR30Row_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050980"></a>

## libyuv::I410ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3861 · prototype

```
void libyuv::I410ToARGBRow_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050981"></a>

## libyuv::I210AlphaToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3867 · prototype

```
void libyuv::I210AlphaToARGBRow_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050982"></a>

## libyuv::I410AlphaToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3874 · prototype

```
void libyuv::I410AlphaToARGBRow_Any_AVX2(const uint16_t * y_buf,const uint16_t * u_buf,const uint16_t * v_buf,const uint16_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050983"></a>

## libyuv::I444AlphaToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3881 · prototype

```
void libyuv::I444AlphaToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050984"></a>

## libyuv::I444AlphaToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3888 · prototype

```
void libyuv::I444AlphaToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050985"></a>

## libyuv::I422AlphaToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3895 · prototype

```
void libyuv::I422AlphaToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050986"></a>

## libyuv::I422AlphaToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3902 · prototype

```
void libyuv::I422AlphaToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * u_buf,const uint8_t * v_buf,const uint8_t * a_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050987"></a>

## libyuv::NV12ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3909 · prototype

```
void libyuv::NV12ToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050988"></a>

## libyuv::NV12ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3914 · prototype

```
void libyuv::NV12ToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050989"></a>

## libyuv::NV21ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3919 · prototype

```
void libyuv::NV21ToARGBRow_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050990"></a>

## libyuv::NV21ToARGBRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3924 · prototype

```
void libyuv::NV21ToARGBRow_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050991"></a>

## libyuv::NV12ToRGB24Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3929 · prototype

```
void libyuv::NV12ToRGB24Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050992"></a>

## libyuv::NV21ToRGB24Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3934 · prototype

```
void libyuv::NV21ToRGB24Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050993"></a>

## libyuv::NV12ToRGB24Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3939 · prototype

```
void libyuv::NV12ToRGB24Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050994"></a>

## libyuv::NV21ToRGB24Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3944 · prototype

```
void libyuv::NV21ToRGB24Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050995"></a>

## libyuv::NV21ToYUV24Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3949 · prototype

```
void libyuv::NV21ToYUV24Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050996"></a>

## libyuv::NV21ToYUV24Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3953 · prototype

```
void libyuv::NV21ToYUV24Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050997"></a>

## libyuv::NV12ToRGB565Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3957 · prototype

```
void libyuv::NV12ToRGB565Row_Any_SSSE3(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050998"></a>

## libyuv::NV12ToRGB565Row_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3962 · prototype

```
void libyuv::NV12ToRGB565Row_Any_AVX2(const uint8_t * y_buf,const uint8_t * uv_buf,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2050999"></a>

## libyuv::YUY2ToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3967 · prototype

```
void libyuv::YUY2ToARGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2051000"></a>

## libyuv::UYVYToARGBRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libyuv/include/libyuv/row.h, строка 3971 · prototype

```
void libyuv::UYVYToARGBRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

