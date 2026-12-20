# Записи 2043001–2044000

[По модулям](README.md) · [Предыдущий том](symbols-2043.md) · [Следующий том](symbols-2045.md)

<a id="sym-2043001"></a>

## vp9_quantize_fp_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 381 · prototype

```
void vp9_quantize_fp_avx2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043002"></a>

## vp9_quantize_fp_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 399 · prototype

```
void vp9_quantize_fp_32x32_c(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043003"></a>

## vp9_quantize_fp_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 407 · prototype

```
void vp9_quantize_fp_32x32_ssse3(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043004"></a>

## vp9_quantize_fp_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 415 · prototype

```
void vp9_quantize_fp_32x32_avx2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043005"></a>

## vp9_scale_and_extend_frame_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 433 · prototype

```
void vp9_scale_and_extend_frame_c(const struct yv12_buffer_config * src,struct yv12_buffer_config * dst,INTERP_FILTER filter_type,int phase_scaler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043006"></a>

## vp9_scale_and_extend_frame_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 437 · prototype

```
void vp9_scale_and_extend_frame_ssse3(const struct yv12_buffer_config * src,struct yv12_buffer_config * dst,INTERP_FILTER filter_type,int phase_scaler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043007"></a>

## vp9_rtcd

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 447 · prototype

```
void vp9_rtcd(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043008"></a>

## setup_rtcd_internal

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vp9_rtcd.h, строка 451 · function

```
void setup_rtcd_internal(void)
```

AST · строки 451–490

```
452 Объявляет — int flags = x86_simd_caps();
454 Операция — (void)flags
456 Записывает в vp9_block_error значение vp9_block_error_sse2
457 Если (flags & HAS_AVX2)
458   Записывает в vp9_block_error значение vp9_block_error_avx2
459 Записывает в vp9_block_error_fp значение vp9_block_error_fp_sse2
460 Если (flags & HAS_AVX2)
461   Записывает в vp9_block_error_fp значение vp9_block_error_fp_avx2
462 Записывает в vp9_highbd_iht16x16_256_add значение vp9_highbd_iht16x16_256_add_c
463 Если (flags & HAS_SSE4_1)
464   Записывает в vp9_highbd_iht16x16_256_add значение vp9_highbd_iht16x16_256_add_sse4_1
465 Записывает в vp9_highbd_iht4x4_16_add значение vp9_highbd_iht4x4_16_add_c
466 Если (flags & HAS_SSE4_1)
467   Записывает в vp9_highbd_iht4x4_16_add значение vp9_highbd_iht4x4_16_add_sse4_1
468 Записывает в vp9_highbd_iht8x8_64_add значение vp9_highbd_iht8x8_64_add_c
469 Если (flags & HAS_SSE4_1)
470   Записывает в vp9_highbd_iht8x8_64_add значение vp9_highbd_iht8x8_64_add_sse4_1
471 Записывает в vp9_highbd_quantize_fp значение vp9_highbd_quantize_fp_c
472 Если (flags & HAS_AVX2)
473   Записывает в vp9_highbd_quantize_fp значение vp9_highbd_quantize_fp_avx2
474 Записывает в vp9_highbd_quantize_fp_32x32 значение vp9_highbd_quantize_fp_32x32_c
475 Если (flags & HAS_AVX2)
476   Записывает в vp9_highbd_quantize_fp_32x32 значение vp9_highbd_quantize_fp_32x32_avx2
477 Записывает в vp9_quantize_fp значение vp9_quantize_fp_sse2
478 Если (flags & HAS_SSSE3)
479   Записывает в vp9_quantize_fp значение vp9_quantize_fp_ssse3
480 Если (flags & HAS_AVX2)
481   Записывает в vp9_quantize_fp значение vp9_quantize_fp_avx2
482 Записывает в vp9_quantize_fp_32x32 значение vp9_quantize_fp_32x32_c
483 Если (flags & HAS_SSSE3)
484   Записывает в vp9_quantize_fp_32x32 значение vp9_quantize_fp_32x32_ssse3
485 Если (flags & HAS_AVX2)
486   Записывает в vp9_quantize_fp_32x32 значение vp9_quantize_fp_32x32_avx2
487 Записывает в vp9_scale_and_extend_frame значение vp9_scale_and_extend_frame_c
488 Если (flags & HAS_SSSE3)
489   Записывает в vp9_scale_and_extend_frame значение vp9_scale_and_extend_frame_ssse3
```

<a id="sym-2043009"></a>

## vpx_avg_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 27 · prototype

```
unsigned int vpx_avg_4x4_c(const uint8_t *,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043010"></a>

## vpx_avg_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 28 · prototype

```
unsigned int vpx_avg_4x4_sse2(const uint8_t *,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043011"></a>

## vpx_avg_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 31 · prototype

```
unsigned int vpx_avg_8x8_c(const uint8_t *,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043012"></a>

## vpx_avg_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 32 · prototype

```
unsigned int vpx_avg_8x8_sse2(const uint8_t *,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043013"></a>

## vpx_comp_avg_pred_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 35 · prototype

```
void vpx_comp_avg_pred_c(uint8_t * comp_pred,const uint8_t * pred,int width,int height,const uint8_t * ref,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043014"></a>

## vpx_comp_avg_pred_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 41 · prototype

```
void vpx_comp_avg_pred_sse2(uint8_t * comp_pred,const uint8_t * pred,int width,int height,const uint8_t * ref,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043015"></a>

## vpx_comp_avg_pred_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 47 · prototype

```
void vpx_comp_avg_pred_avx2(uint8_t * comp_pred,const uint8_t * pred,int width,int height,const uint8_t * ref,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043016"></a>

## vpx_convolve8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 60 · prototype

```
void vpx_convolve8_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043017"></a>

## vpx_convolve8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 71 · prototype

```
void vpx_convolve8_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043018"></a>

## vpx_convolve8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 82 · prototype

```
void vpx_convolve8_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043019"></a>

## vpx_convolve8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 93 · prototype

```
void vpx_convolve8_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043020"></a>

## vpx_convolve8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 116 · prototype

```
void vpx_convolve8_avg_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043021"></a>

## vpx_convolve8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 127 · prototype

```
void vpx_convolve8_avg_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043022"></a>

## vpx_convolve8_avg_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 138 · prototype

```
void vpx_convolve8_avg_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043023"></a>

## vpx_convolve8_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 149 · prototype

```
void vpx_convolve8_avg_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043024"></a>

## vpx_convolve8_avg_horiz_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 172 · prototype

```
void vpx_convolve8_avg_horiz_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043025"></a>

## vpx_convolve8_avg_horiz_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 183 · prototype

```
void vpx_convolve8_avg_horiz_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043026"></a>

## vpx_convolve8_avg_horiz_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 194 · prototype

```
void vpx_convolve8_avg_horiz_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043027"></a>

## vpx_convolve8_avg_horiz_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 205 · prototype

```
void vpx_convolve8_avg_horiz_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043028"></a>

## vpx_convolve8_avg_vert_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 228 · prototype

```
void vpx_convolve8_avg_vert_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043029"></a>

## vpx_convolve8_avg_vert_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 239 · prototype

```
void vpx_convolve8_avg_vert_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043030"></a>

## vpx_convolve8_avg_vert_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 250 · prototype

```
void vpx_convolve8_avg_vert_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043031"></a>

## vpx_convolve8_avg_vert_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 261 · prototype

```
void vpx_convolve8_avg_vert_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043032"></a>

## vpx_convolve8_horiz_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 284 · prototype

```
void vpx_convolve8_horiz_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043033"></a>

## vpx_convolve8_horiz_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 295 · prototype

```
void vpx_convolve8_horiz_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043034"></a>

## vpx_convolve8_horiz_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 306 · prototype

```
void vpx_convolve8_horiz_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043035"></a>

## vpx_convolve8_horiz_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 317 · prototype

```
void vpx_convolve8_horiz_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043036"></a>

## vpx_convolve8_vert_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 340 · prototype

```
void vpx_convolve8_vert_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043037"></a>

## vpx_convolve8_vert_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 351 · prototype

```
void vpx_convolve8_vert_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043038"></a>

## vpx_convolve8_vert_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 362 · prototype

```
void vpx_convolve8_vert_ssse3(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043039"></a>

## vpx_convolve8_vert_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 373 · prototype

```
void vpx_convolve8_vert_avx2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043040"></a>

## vpx_convolve_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 396 · prototype

```
void vpx_convolve_avg_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043041"></a>

## vpx_convolve_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 407 · prototype

```
void vpx_convolve_avg_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043042"></a>

## vpx_convolve_copy_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 420 · prototype

```
void vpx_convolve_copy_c(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043043"></a>

## vpx_convolve_copy_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 431 · prototype

```
void vpx_convolve_copy_sse2(const uint8_t * src,ptrdiff_t src_stride,uint8_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043044"></a>

## vpx_d117_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 444 · prototype

```
void vpx_d117_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043045"></a>

## vpx_d117_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 450 · prototype

```
void vpx_d117_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043046"></a>

## vpx_d117_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 456 · prototype

```
void vpx_d117_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043047"></a>

## vpx_d117_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 462 · prototype

```
void vpx_d117_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043048"></a>

## vpx_d135_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 468 · prototype

```
void vpx_d135_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043049"></a>

## vpx_d135_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 474 · prototype

```
void vpx_d135_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043050"></a>

## vpx_d135_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 480 · prototype

```
void vpx_d135_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043051"></a>

## vpx_d135_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 486 · prototype

```
void vpx_d135_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043052"></a>

## vpx_d153_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 492 · prototype

```
void vpx_d153_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043053"></a>

## vpx_d153_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 496 · prototype

```
void vpx_d153_predictor_16x16_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043054"></a>

## vpx_d153_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 505 · prototype

```
void vpx_d153_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043055"></a>

## vpx_d153_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 509 · prototype

```
void vpx_d153_predictor_32x32_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043056"></a>

## vpx_d153_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 518 · prototype

```
void vpx_d153_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043057"></a>

## vpx_d153_predictor_4x4_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 522 · prototype

```
void vpx_d153_predictor_4x4_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043058"></a>

## vpx_d153_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 531 · prototype

```
void vpx_d153_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043059"></a>

## vpx_d153_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 535 · prototype

```
void vpx_d153_predictor_8x8_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043060"></a>

## vpx_d207_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 544 · prototype

```
void vpx_d207_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043061"></a>

## vpx_d207_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 548 · prototype

```
void vpx_d207_predictor_16x16_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043062"></a>

## vpx_d207_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 557 · prototype

```
void vpx_d207_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043063"></a>

## vpx_d207_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 561 · prototype

```
void vpx_d207_predictor_32x32_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043064"></a>

## vpx_d207_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 570 · prototype

```
void vpx_d207_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043065"></a>

## vpx_d207_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 574 · prototype

```
void vpx_d207_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043066"></a>

## vpx_d207_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 580 · prototype

```
void vpx_d207_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043067"></a>

## vpx_d207_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 584 · prototype

```
void vpx_d207_predictor_8x8_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043068"></a>

## vpx_d45_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 593 · prototype

```
void vpx_d45_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043069"></a>

## vpx_d45_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 597 · prototype

```
void vpx_d45_predictor_16x16_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043070"></a>

## vpx_d45_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 606 · prototype

```
void vpx_d45_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043071"></a>

## vpx_d45_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 610 · prototype

```
void vpx_d45_predictor_32x32_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043072"></a>

## vpx_d45_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 619 · prototype

```
void vpx_d45_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043073"></a>

## vpx_d45_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 623 · prototype

```
void vpx_d45_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043074"></a>

## vpx_d45_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 629 · prototype

```
void vpx_d45_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043075"></a>

## vpx_d45_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 633 · prototype

```
void vpx_d45_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043076"></a>

## vpx_d45e_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 639 · prototype

```
void vpx_d45e_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043077"></a>

## vpx_d63_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 645 · prototype

```
void vpx_d63_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043078"></a>

## vpx_d63_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 649 · prototype

```
void vpx_d63_predictor_16x16_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043079"></a>

## vpx_d63_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 658 · prototype

```
void vpx_d63_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043080"></a>

## vpx_d63_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 662 · prototype

```
void vpx_d63_predictor_32x32_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043081"></a>

## vpx_d63_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 671 · prototype

```
void vpx_d63_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043082"></a>

## vpx_d63_predictor_4x4_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 675 · prototype

```
void vpx_d63_predictor_4x4_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043083"></a>

## vpx_d63_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 684 · prototype

```
void vpx_d63_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043084"></a>

## vpx_d63_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 688 · prototype

```
void vpx_d63_predictor_8x8_ssse3(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043085"></a>

## vpx_d63e_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 697 · prototype

```
void vpx_d63e_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043086"></a>

## vpx_dc_128_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 703 · prototype

```
void vpx_dc_128_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043087"></a>

## vpx_dc_128_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 707 · prototype

```
void vpx_dc_128_predictor_16x16_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043088"></a>

## vpx_dc_128_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 713 · prototype

```
void vpx_dc_128_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043089"></a>

## vpx_dc_128_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 717 · prototype

```
void vpx_dc_128_predictor_32x32_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043090"></a>

## vpx_dc_128_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 723 · prototype

```
void vpx_dc_128_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043091"></a>

## vpx_dc_128_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 727 · prototype

```
void vpx_dc_128_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043092"></a>

## vpx_dc_128_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 733 · prototype

```
void vpx_dc_128_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043093"></a>

## vpx_dc_128_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 737 · prototype

```
void vpx_dc_128_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043094"></a>

## vpx_dc_left_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 743 · prototype

```
void vpx_dc_left_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043095"></a>

## vpx_dc_left_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 747 · prototype

```
void vpx_dc_left_predictor_16x16_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043096"></a>

## vpx_dc_left_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 753 · prototype

```
void vpx_dc_left_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043097"></a>

## vpx_dc_left_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 757 · prototype

```
void vpx_dc_left_predictor_32x32_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043098"></a>

## vpx_dc_left_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 763 · prototype

```
void vpx_dc_left_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043099"></a>

## vpx_dc_left_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 767 · prototype

```
void vpx_dc_left_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043100"></a>

## vpx_dc_left_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 773 · prototype

```
void vpx_dc_left_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043101"></a>

## vpx_dc_left_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 777 · prototype

```
void vpx_dc_left_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043102"></a>

## vpx_dc_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 783 · prototype

```
void vpx_dc_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043103"></a>

## vpx_dc_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 787 · prototype

```
void vpx_dc_predictor_16x16_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043104"></a>

## vpx_dc_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 793 · prototype

```
void vpx_dc_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043105"></a>

## vpx_dc_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 797 · prototype

```
void vpx_dc_predictor_32x32_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043106"></a>

## vpx_dc_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 803 · prototype

```
void vpx_dc_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043107"></a>

## vpx_dc_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 807 · prototype

```
void vpx_dc_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043108"></a>

## vpx_dc_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 813 · prototype

```
void vpx_dc_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043109"></a>

## vpx_dc_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 817 · prototype

```
void vpx_dc_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043110"></a>

## vpx_dc_top_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 823 · prototype

```
void vpx_dc_top_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043111"></a>

## vpx_dc_top_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 827 · prototype

```
void vpx_dc_top_predictor_16x16_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043112"></a>

## vpx_dc_top_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 833 · prototype

```
void vpx_dc_top_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043113"></a>

## vpx_dc_top_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 837 · prototype

```
void vpx_dc_top_predictor_32x32_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043114"></a>

## vpx_dc_top_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 843 · prototype

```
void vpx_dc_top_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043115"></a>

## vpx_dc_top_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 847 · prototype

```
void vpx_dc_top_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043116"></a>

## vpx_dc_top_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 853 · prototype

```
void vpx_dc_top_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043117"></a>

## vpx_dc_top_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 857 · prototype

```
void vpx_dc_top_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043118"></a>

## vpx_fdct16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 863 · prototype

```
void vpx_fdct16x16_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043119"></a>

## vpx_fdct16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 864 · prototype

```
void vpx_fdct16x16_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043120"></a>

## vpx_fdct16x16_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 867 · prototype

```
void vpx_fdct16x16_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043121"></a>

## vpx_fdct16x16_1_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 868 · prototype

```
void vpx_fdct16x16_1_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043122"></a>

## vpx_fdct32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 871 · prototype

```
void vpx_fdct32x32_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043123"></a>

## vpx_fdct32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 872 · prototype

```
void vpx_fdct32x32_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043124"></a>

## vpx_fdct32x32_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 875 · prototype

```
void vpx_fdct32x32_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043125"></a>

## vpx_fdct32x32_1_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 876 · prototype

```
void vpx_fdct32x32_1_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043126"></a>

## vpx_fdct32x32_rd_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 879 · prototype

```
void vpx_fdct32x32_rd_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043127"></a>

## vpx_fdct32x32_rd_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 880 · prototype

```
void vpx_fdct32x32_rd_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043128"></a>

## vpx_fdct4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 885 · prototype

```
void vpx_fdct4x4_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043129"></a>

## vpx_fdct4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 886 · prototype

```
void vpx_fdct4x4_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043130"></a>

## vpx_fdct4x4_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 889 · prototype

```
void vpx_fdct4x4_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043131"></a>

## vpx_fdct4x4_1_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 890 · prototype

```
void vpx_fdct4x4_1_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043132"></a>

## vpx_fdct8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 893 · prototype

```
void vpx_fdct8x8_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043133"></a>

## vpx_fdct8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 894 · prototype

```
void vpx_fdct8x8_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043134"></a>

## vpx_fdct8x8_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 897 · prototype

```
void vpx_fdct8x8_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043135"></a>

## vpx_fdct8x8_1_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 898 · prototype

```
void vpx_fdct8x8_1_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043136"></a>

## vpx_get16x16var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 901 · prototype

```
void vpx_get16x16var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043137"></a>

## vpx_get16x16var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 907 · prototype

```
void vpx_get16x16var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043138"></a>

## vpx_get16x16var_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 913 · prototype

```
void vpx_get16x16var_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043139"></a>

## vpx_get4x4sse_cs_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 926 · prototype

```
unsigned int vpx_get4x4sse_cs_c(const unsigned char * src_ptr,int src_stride,const unsigned char * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043140"></a>

## vpx_get8x8var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 932 · prototype

```
void vpx_get8x8var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043141"></a>

## vpx_get8x8var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 938 · prototype

```
void vpx_get8x8var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043142"></a>

## vpx_get_mb_ss_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 946 · prototype

```
unsigned int vpx_get_mb_ss_c(const int16_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043143"></a>

## vpx_get_mb_ss_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 947 · prototype

```
unsigned int vpx_get_mb_ss_sse2(const int16_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043144"></a>

## vpx_h_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 950 · prototype

```
void vpx_h_predictor_16x16_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043145"></a>

## vpx_h_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 954 · prototype

```
void vpx_h_predictor_16x16_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043146"></a>

## vpx_h_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 960 · prototype

```
void vpx_h_predictor_32x32_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043147"></a>

## vpx_h_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 964 · prototype

```
void vpx_h_predictor_32x32_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043148"></a>

## vpx_h_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 970 · prototype

```
void vpx_h_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043149"></a>

## vpx_h_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 974 · prototype

```
void vpx_h_predictor_4x4_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043150"></a>

## vpx_h_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 980 · prototype

```
void vpx_h_predictor_8x8_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043151"></a>

## vpx_h_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 984 · prototype

```
void vpx_h_predictor_8x8_sse2(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043152"></a>

## vpx_hadamard_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 990 · prototype

```
void vpx_hadamard_16x16_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043153"></a>

## vpx_hadamard_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 993 · prototype

```
void vpx_hadamard_16x16_sse2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043154"></a>

## vpx_hadamard_16x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 996 · prototype

```
void vpx_hadamard_16x16_avx2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043155"></a>

## vpx_hadamard_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1003 · prototype

```
void vpx_hadamard_32x32_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043156"></a>

## vpx_hadamard_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1006 · prototype

```
void vpx_hadamard_32x32_sse2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043157"></a>

## vpx_hadamard_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1009 · prototype

```
void vpx_hadamard_32x32_avx2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043158"></a>

## vpx_hadamard_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1016 · prototype

```
void vpx_hadamard_8x8_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043159"></a>

## vpx_hadamard_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1019 · prototype

```
void vpx_hadamard_8x8_sse2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043160"></a>

## vpx_hadamard_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1022 · prototype

```
void vpx_hadamard_8x8_ssse3(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043161"></a>

## vpx_he_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1029 · prototype

```
void vpx_he_predictor_4x4_c(uint8_t * dst,ptrdiff_t stride,const uint8_t * above,const uint8_t * left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043162"></a>

## vpx_highbd_10_get16x16var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1035 · prototype

```
void vpx_highbd_10_get16x16var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043163"></a>

## vpx_highbd_10_get16x16var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1041 · prototype

```
void vpx_highbd_10_get16x16var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043164"></a>

## vpx_highbd_10_get8x8var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1049 · prototype

```
void vpx_highbd_10_get8x8var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043165"></a>

## vpx_highbd_10_get8x8var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1055 · prototype

```
void vpx_highbd_10_get8x8var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043166"></a>

## vpx_highbd_10_mse16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1063 · prototype

```
unsigned int vpx_highbd_10_mse16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043167"></a>

## vpx_highbd_10_mse16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1068 · prototype

```
unsigned int vpx_highbd_10_mse16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043168"></a>

## vpx_highbd_10_mse16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1075 · prototype

```
unsigned int vpx_highbd_10_mse16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043169"></a>

## vpx_highbd_10_mse8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1082 · prototype

```
unsigned int vpx_highbd_10_mse8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043170"></a>

## vpx_highbd_10_mse8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1089 · prototype

```
unsigned int vpx_highbd_10_mse8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043171"></a>

## vpx_highbd_10_mse8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1094 · prototype

```
unsigned int vpx_highbd_10_mse8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043172"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1101 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043173"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1110 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043174"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1122 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043175"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1131 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043176"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1143 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043177"></a>

## vpx_highbd_10_sub_pixel_avg_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1151 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043178"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1163 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043179"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1172 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043180"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1184 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043181"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1193 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043182"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1205 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043183"></a>

## vpx_highbd_10_sub_pixel_avg_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1214 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043184"></a>

## vpx_highbd_10_sub_pixel_avg_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1226 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043185"></a>

## vpx_highbd_10_sub_pixel_avg_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1237 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043186"></a>

## vpx_highbd_10_sub_pixel_avg_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1248 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043187"></a>

## vpx_highbd_10_sub_pixel_avg_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1257 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043188"></a>

## vpx_highbd_10_sub_pixel_avg_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1269 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043189"></a>

## vpx_highbd_10_sub_pixel_avg_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1278 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043190"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1290 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043191"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1298 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043192"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1310 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043193"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1318 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043194"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1330 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043195"></a>

## vpx_highbd_10_sub_pixel_avg_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1338 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_avg_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043196"></a>

## vpx_highbd_10_sub_pixel_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1350 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043197"></a>

## vpx_highbd_10_sub_pixel_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1357 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043198"></a>

## vpx_highbd_10_sub_pixel_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1367 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043199"></a>

## vpx_highbd_10_sub_pixel_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1374 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043200"></a>

## vpx_highbd_10_sub_pixel_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1384 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043201"></a>

## vpx_highbd_10_sub_pixel_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1391 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043202"></a>

## vpx_highbd_10_sub_pixel_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1401 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043203"></a>

## vpx_highbd_10_sub_pixel_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1408 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043204"></a>

## vpx_highbd_10_sub_pixel_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1418 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043205"></a>

## vpx_highbd_10_sub_pixel_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1425 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043206"></a>

## vpx_highbd_10_sub_pixel_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1435 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043207"></a>

## vpx_highbd_10_sub_pixel_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1442 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043208"></a>

## vpx_highbd_10_sub_pixel_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1452 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043209"></a>

## vpx_highbd_10_sub_pixel_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1462 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043210"></a>

## vpx_highbd_10_sub_pixel_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1472 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043211"></a>

## vpx_highbd_10_sub_pixel_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1479 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043212"></a>

## vpx_highbd_10_sub_pixel_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1489 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043213"></a>

## vpx_highbd_10_sub_pixel_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1496 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043214"></a>

## vpx_highbd_10_sub_pixel_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1506 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043215"></a>

## vpx_highbd_10_sub_pixel_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1513 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043216"></a>

## vpx_highbd_10_sub_pixel_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1523 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043217"></a>

## vpx_highbd_10_sub_pixel_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1530 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043218"></a>

## vpx_highbd_10_sub_pixel_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1540 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043219"></a>

## vpx_highbd_10_sub_pixel_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1547 · prototype

```
uint32_t vpx_highbd_10_sub_pixel_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043220"></a>

## vpx_highbd_10_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1557 · prototype

```
unsigned int vpx_highbd_10_variance16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043221"></a>

## vpx_highbd_10_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1562 · prototype

```
unsigned int vpx_highbd_10_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043222"></a>

## vpx_highbd_10_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1569 · prototype

```
unsigned int vpx_highbd_10_variance16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043223"></a>

## vpx_highbd_10_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1574 · prototype

```
unsigned int vpx_highbd_10_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043224"></a>

## vpx_highbd_10_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1581 · prototype

```
unsigned int vpx_highbd_10_variance16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043225"></a>

## vpx_highbd_10_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1586 · prototype

```
unsigned int vpx_highbd_10_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043226"></a>

## vpx_highbd_10_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1593 · prototype

```
unsigned int vpx_highbd_10_variance32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043227"></a>

## vpx_highbd_10_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1598 · prototype

```
unsigned int vpx_highbd_10_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043228"></a>

## vpx_highbd_10_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1605 · prototype

```
unsigned int vpx_highbd_10_variance32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043229"></a>

## vpx_highbd_10_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1610 · prototype

```
unsigned int vpx_highbd_10_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043230"></a>

## vpx_highbd_10_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1617 · prototype

```
unsigned int vpx_highbd_10_variance32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043231"></a>

## vpx_highbd_10_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1622 · prototype

```
unsigned int vpx_highbd_10_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043232"></a>

## vpx_highbd_10_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1629 · prototype

```
unsigned int vpx_highbd_10_variance4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043233"></a>

## vpx_highbd_10_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1636 · prototype

```
unsigned int vpx_highbd_10_variance4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043234"></a>

## vpx_highbd_10_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1643 · prototype

```
unsigned int vpx_highbd_10_variance64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043235"></a>

## vpx_highbd_10_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1648 · prototype

```
unsigned int vpx_highbd_10_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043236"></a>

## vpx_highbd_10_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1655 · prototype

```
unsigned int vpx_highbd_10_variance64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043237"></a>

## vpx_highbd_10_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1660 · prototype

```
unsigned int vpx_highbd_10_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043238"></a>

## vpx_highbd_10_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1667 · prototype

```
unsigned int vpx_highbd_10_variance8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043239"></a>

## vpx_highbd_10_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1672 · prototype

```
unsigned int vpx_highbd_10_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043240"></a>

## vpx_highbd_10_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1679 · prototype

```
unsigned int vpx_highbd_10_variance8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043241"></a>

## vpx_highbd_10_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1686 · prototype

```
unsigned int vpx_highbd_10_variance8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043242"></a>

## vpx_highbd_10_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1691 · prototype

```
unsigned int vpx_highbd_10_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043243"></a>

## vpx_highbd_12_get16x16var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1698 · prototype

```
void vpx_highbd_12_get16x16var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043244"></a>

## vpx_highbd_12_get16x16var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1704 · prototype

```
void vpx_highbd_12_get16x16var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043245"></a>

## vpx_highbd_12_get8x8var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1712 · prototype

```
void vpx_highbd_12_get8x8var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043246"></a>

## vpx_highbd_12_get8x8var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1718 · prototype

```
void vpx_highbd_12_get8x8var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043247"></a>

## vpx_highbd_12_mse16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1726 · prototype

```
unsigned int vpx_highbd_12_mse16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043248"></a>

## vpx_highbd_12_mse16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1731 · prototype

```
unsigned int vpx_highbd_12_mse16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043249"></a>

## vpx_highbd_12_mse16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1738 · prototype

```
unsigned int vpx_highbd_12_mse16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043250"></a>

## vpx_highbd_12_mse8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1745 · prototype

```
unsigned int vpx_highbd_12_mse8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043251"></a>

## vpx_highbd_12_mse8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1752 · prototype

```
unsigned int vpx_highbd_12_mse8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043252"></a>

## vpx_highbd_12_mse8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1757 · prototype

```
unsigned int vpx_highbd_12_mse8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043253"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1764 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043254"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1773 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043255"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1785 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043256"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1794 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043257"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1806 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043258"></a>

## vpx_highbd_12_sub_pixel_avg_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1814 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043259"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1826 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043260"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1835 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043261"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1847 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043262"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1856 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043263"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1868 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043264"></a>

## vpx_highbd_12_sub_pixel_avg_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1877 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043265"></a>

## vpx_highbd_12_sub_pixel_avg_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1889 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043266"></a>

## vpx_highbd_12_sub_pixel_avg_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1900 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043267"></a>

## vpx_highbd_12_sub_pixel_avg_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1911 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043268"></a>

## vpx_highbd_12_sub_pixel_avg_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1920 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043269"></a>

## vpx_highbd_12_sub_pixel_avg_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1932 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043270"></a>

## vpx_highbd_12_sub_pixel_avg_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1941 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043271"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1953 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043272"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1961 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043273"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1973 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043274"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1981 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043275"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 1993 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043276"></a>

## vpx_highbd_12_sub_pixel_avg_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2001 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_avg_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043277"></a>

## vpx_highbd_12_sub_pixel_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2013 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043278"></a>

## vpx_highbd_12_sub_pixel_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2020 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043279"></a>

## vpx_highbd_12_sub_pixel_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2030 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043280"></a>

## vpx_highbd_12_sub_pixel_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2037 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043281"></a>

## vpx_highbd_12_sub_pixel_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2047 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043282"></a>

## vpx_highbd_12_sub_pixel_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2054 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043283"></a>

## vpx_highbd_12_sub_pixel_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2064 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043284"></a>

## vpx_highbd_12_sub_pixel_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2071 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043285"></a>

## vpx_highbd_12_sub_pixel_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2081 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043286"></a>

## vpx_highbd_12_sub_pixel_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2088 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043287"></a>

## vpx_highbd_12_sub_pixel_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2098 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043288"></a>

## vpx_highbd_12_sub_pixel_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2105 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043289"></a>

## vpx_highbd_12_sub_pixel_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2115 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043290"></a>

## vpx_highbd_12_sub_pixel_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2125 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043291"></a>

## vpx_highbd_12_sub_pixel_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2135 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043292"></a>

## vpx_highbd_12_sub_pixel_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2142 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043293"></a>

## vpx_highbd_12_sub_pixel_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2152 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043294"></a>

## vpx_highbd_12_sub_pixel_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2159 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043295"></a>

## vpx_highbd_12_sub_pixel_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2169 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043296"></a>

## vpx_highbd_12_sub_pixel_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2176 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043297"></a>

## vpx_highbd_12_sub_pixel_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2186 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043298"></a>

## vpx_highbd_12_sub_pixel_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2193 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043299"></a>

## vpx_highbd_12_sub_pixel_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2203 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043300"></a>

## vpx_highbd_12_sub_pixel_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2210 · prototype

```
uint32_t vpx_highbd_12_sub_pixel_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043301"></a>

## vpx_highbd_12_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2220 · prototype

```
unsigned int vpx_highbd_12_variance16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043302"></a>

## vpx_highbd_12_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2225 · prototype

```
unsigned int vpx_highbd_12_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043303"></a>

## vpx_highbd_12_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2232 · prototype

```
unsigned int vpx_highbd_12_variance16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043304"></a>

## vpx_highbd_12_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2237 · prototype

```
unsigned int vpx_highbd_12_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043305"></a>

## vpx_highbd_12_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2244 · prototype

```
unsigned int vpx_highbd_12_variance16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043306"></a>

## vpx_highbd_12_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2249 · prototype

```
unsigned int vpx_highbd_12_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043307"></a>

## vpx_highbd_12_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2256 · prototype

```
unsigned int vpx_highbd_12_variance32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043308"></a>

## vpx_highbd_12_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2261 · prototype

```
unsigned int vpx_highbd_12_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043309"></a>

## vpx_highbd_12_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2268 · prototype

```
unsigned int vpx_highbd_12_variance32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043310"></a>

## vpx_highbd_12_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2273 · prototype

```
unsigned int vpx_highbd_12_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043311"></a>

## vpx_highbd_12_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2280 · prototype

```
unsigned int vpx_highbd_12_variance32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043312"></a>

## vpx_highbd_12_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2285 · prototype

```
unsigned int vpx_highbd_12_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043313"></a>

## vpx_highbd_12_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2292 · prototype

```
unsigned int vpx_highbd_12_variance4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043314"></a>

## vpx_highbd_12_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2299 · prototype

```
unsigned int vpx_highbd_12_variance4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043315"></a>

## vpx_highbd_12_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2306 · prototype

```
unsigned int vpx_highbd_12_variance64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043316"></a>

## vpx_highbd_12_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2311 · prototype

```
unsigned int vpx_highbd_12_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043317"></a>

## vpx_highbd_12_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2318 · prototype

```
unsigned int vpx_highbd_12_variance64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043318"></a>

## vpx_highbd_12_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2323 · prototype

```
unsigned int vpx_highbd_12_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043319"></a>

## vpx_highbd_12_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2330 · prototype

```
unsigned int vpx_highbd_12_variance8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043320"></a>

## vpx_highbd_12_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2335 · prototype

```
unsigned int vpx_highbd_12_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043321"></a>

## vpx_highbd_12_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2342 · prototype

```
unsigned int vpx_highbd_12_variance8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043322"></a>

## vpx_highbd_12_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2349 · prototype

```
unsigned int vpx_highbd_12_variance8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043323"></a>

## vpx_highbd_12_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2354 · prototype

```
unsigned int vpx_highbd_12_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043324"></a>

## vpx_highbd_8_get16x16var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2361 · prototype

```
void vpx_highbd_8_get16x16var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043325"></a>

## vpx_highbd_8_get16x16var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2367 · prototype

```
void vpx_highbd_8_get16x16var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043326"></a>

## vpx_highbd_8_get8x8var_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2375 · prototype

```
void vpx_highbd_8_get8x8var_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043327"></a>

## vpx_highbd_8_get8x8var_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2381 · prototype

```
void vpx_highbd_8_get8x8var_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse,int * sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043328"></a>

## vpx_highbd_8_mse16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2389 · prototype

```
unsigned int vpx_highbd_8_mse16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043329"></a>

## vpx_highbd_8_mse16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2394 · prototype

```
unsigned int vpx_highbd_8_mse16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043330"></a>

## vpx_highbd_8_mse16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2401 · prototype

```
unsigned int vpx_highbd_8_mse16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043331"></a>

## vpx_highbd_8_mse8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2408 · prototype

```
unsigned int vpx_highbd_8_mse8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043332"></a>

## vpx_highbd_8_mse8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2415 · prototype

```
unsigned int vpx_highbd_8_mse8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043333"></a>

## vpx_highbd_8_mse8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2420 · prototype

```
unsigned int vpx_highbd_8_mse8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043334"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2427 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043335"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2435 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043336"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2447 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043337"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2455 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043338"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2467 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043339"></a>

## vpx_highbd_8_sub_pixel_avg_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2475 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043340"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2487 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043341"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2495 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043342"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2507 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043343"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2515 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043344"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2527 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043345"></a>

## vpx_highbd_8_sub_pixel_avg_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2535 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043346"></a>

## vpx_highbd_8_sub_pixel_avg_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2547 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043347"></a>

## vpx_highbd_8_sub_pixel_avg_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2558 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043348"></a>

## vpx_highbd_8_sub_pixel_avg_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2569 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043349"></a>

## vpx_highbd_8_sub_pixel_avg_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2577 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043350"></a>

## vpx_highbd_8_sub_pixel_avg_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2589 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043351"></a>

## vpx_highbd_8_sub_pixel_avg_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2597 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043352"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2609 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043353"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2617 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043354"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2629 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043355"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2637 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043356"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2649 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043357"></a>

## vpx_highbd_8_sub_pixel_avg_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2657 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_avg_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043358"></a>

## vpx_highbd_8_sub_pixel_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2669 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043359"></a>

## vpx_highbd_8_sub_pixel_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2676 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043360"></a>

## vpx_highbd_8_sub_pixel_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2686 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043361"></a>

## vpx_highbd_8_sub_pixel_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2693 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043362"></a>

## vpx_highbd_8_sub_pixel_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2703 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043363"></a>

## vpx_highbd_8_sub_pixel_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2710 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043364"></a>

## vpx_highbd_8_sub_pixel_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2720 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043365"></a>

## vpx_highbd_8_sub_pixel_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2727 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043366"></a>

## vpx_highbd_8_sub_pixel_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2737 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043367"></a>

## vpx_highbd_8_sub_pixel_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2744 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043368"></a>

## vpx_highbd_8_sub_pixel_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2754 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043369"></a>

## vpx_highbd_8_sub_pixel_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2761 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043370"></a>

## vpx_highbd_8_sub_pixel_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2771 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance4x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043371"></a>

## vpx_highbd_8_sub_pixel_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2780 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance4x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043372"></a>

## vpx_highbd_8_sub_pixel_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2789 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance64x32_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043373"></a>

## vpx_highbd_8_sub_pixel_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2796 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043374"></a>

## vpx_highbd_8_sub_pixel_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2806 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance64x64_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043375"></a>

## vpx_highbd_8_sub_pixel_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2813 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043376"></a>

## vpx_highbd_8_sub_pixel_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2823 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x16_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043377"></a>

## vpx_highbd_8_sub_pixel_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2830 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043378"></a>

## vpx_highbd_8_sub_pixel_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2840 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x4_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043379"></a>

## vpx_highbd_8_sub_pixel_variance8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2847 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x4_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043380"></a>

## vpx_highbd_8_sub_pixel_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2857 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x8_c(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043381"></a>

## vpx_highbd_8_sub_pixel_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2864 · prototype

```
uint32_t vpx_highbd_8_sub_pixel_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,int x_offset,int y_offset,const uint8_t * ref_ptr,int ref_stride,uint32_t * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043382"></a>

## vpx_highbd_8_variance16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2874 · prototype

```
unsigned int vpx_highbd_8_variance16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043383"></a>

## vpx_highbd_8_variance16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2879 · prototype

```
unsigned int vpx_highbd_8_variance16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043384"></a>

## vpx_highbd_8_variance16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2886 · prototype

```
unsigned int vpx_highbd_8_variance16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043385"></a>

## vpx_highbd_8_variance16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2891 · prototype

```
unsigned int vpx_highbd_8_variance16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043386"></a>

## vpx_highbd_8_variance16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2898 · prototype

```
unsigned int vpx_highbd_8_variance16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043387"></a>

## vpx_highbd_8_variance16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2903 · prototype

```
unsigned int vpx_highbd_8_variance16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043388"></a>

## vpx_highbd_8_variance32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2910 · prototype

```
unsigned int vpx_highbd_8_variance32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043389"></a>

## vpx_highbd_8_variance32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2915 · prototype

```
unsigned int vpx_highbd_8_variance32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043390"></a>

## vpx_highbd_8_variance32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2922 · prototype

```
unsigned int vpx_highbd_8_variance32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043391"></a>

## vpx_highbd_8_variance32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2927 · prototype

```
unsigned int vpx_highbd_8_variance32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043392"></a>

## vpx_highbd_8_variance32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2934 · prototype

```
unsigned int vpx_highbd_8_variance32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043393"></a>

## vpx_highbd_8_variance32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2939 · prototype

```
unsigned int vpx_highbd_8_variance32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043394"></a>

## vpx_highbd_8_variance4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2946 · prototype

```
unsigned int vpx_highbd_8_variance4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043395"></a>

## vpx_highbd_8_variance4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2953 · prototype

```
unsigned int vpx_highbd_8_variance4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043396"></a>

## vpx_highbd_8_variance64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2960 · prototype

```
unsigned int vpx_highbd_8_variance64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043397"></a>

## vpx_highbd_8_variance64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2965 · prototype

```
unsigned int vpx_highbd_8_variance64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043398"></a>

## vpx_highbd_8_variance64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2972 · prototype

```
unsigned int vpx_highbd_8_variance64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043399"></a>

## vpx_highbd_8_variance64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2977 · prototype

```
unsigned int vpx_highbd_8_variance64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043400"></a>

## vpx_highbd_8_variance8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2984 · prototype

```
unsigned int vpx_highbd_8_variance8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043401"></a>

## vpx_highbd_8_variance8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2989 · prototype

```
unsigned int vpx_highbd_8_variance8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043402"></a>

## vpx_highbd_8_variance8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 2996 · prototype

```
unsigned int vpx_highbd_8_variance8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043403"></a>

## vpx_highbd_8_variance8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3003 · prototype

```
unsigned int vpx_highbd_8_variance8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043404"></a>

## vpx_highbd_8_variance8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3008 · prototype

```
unsigned int vpx_highbd_8_variance8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043405"></a>

## vpx_highbd_avg_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3015 · prototype

```
unsigned int vpx_highbd_avg_4x4_c(const uint8_t * s8,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043406"></a>

## vpx_highbd_avg_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3016 · prototype

```
unsigned int vpx_highbd_avg_4x4_sse2(const uint8_t * s8,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043407"></a>

## vpx_highbd_avg_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3019 · prototype

```
unsigned int vpx_highbd_avg_8x8_c(const uint8_t * s8,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043408"></a>

## vpx_highbd_avg_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3020 · prototype

```
unsigned int vpx_highbd_avg_8x8_sse2(const uint8_t * s8,int p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043409"></a>

## vpx_highbd_comp_avg_pred_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3023 · prototype

```
void vpx_highbd_comp_avg_pred_c(uint16_t * comp_pred,const uint16_t * pred,int width,int height,const uint16_t * ref,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043410"></a>

## vpx_highbd_comp_avg_pred_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3029 · prototype

```
void vpx_highbd_comp_avg_pred_sse2(uint16_t * comp_pred,const uint16_t * pred,int width,int height,const uint16_t * ref,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043411"></a>

## vpx_highbd_convolve8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3037 · prototype

```
void vpx_highbd_convolve8_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043412"></a>

## vpx_highbd_convolve8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3049 · prototype

```
void vpx_highbd_convolve8_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043413"></a>

## vpx_highbd_convolve8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3061 · prototype

```
void vpx_highbd_convolve8_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043414"></a>

## vpx_highbd_convolve8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3086 · prototype

```
void vpx_highbd_convolve8_avg_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043415"></a>

## vpx_highbd_convolve8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3098 · prototype

```
void vpx_highbd_convolve8_avg_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043416"></a>

## vpx_highbd_convolve8_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3110 · prototype

```
void vpx_highbd_convolve8_avg_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043417"></a>

## vpx_highbd_convolve8_avg_horiz_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3135 · prototype

```
void vpx_highbd_convolve8_avg_horiz_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043418"></a>

## vpx_highbd_convolve8_avg_horiz_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3147 · prototype

```
void vpx_highbd_convolve8_avg_horiz_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043419"></a>

## vpx_highbd_convolve8_avg_horiz_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3159 · prototype

```
void vpx_highbd_convolve8_avg_horiz_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043420"></a>

## vpx_highbd_convolve8_avg_vert_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3184 · prototype

```
void vpx_highbd_convolve8_avg_vert_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043421"></a>

## vpx_highbd_convolve8_avg_vert_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3196 · prototype

```
void vpx_highbd_convolve8_avg_vert_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043422"></a>

## vpx_highbd_convolve8_avg_vert_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3208 · prototype

```
void vpx_highbd_convolve8_avg_vert_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043423"></a>

## vpx_highbd_convolve8_horiz_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3233 · prototype

```
void vpx_highbd_convolve8_horiz_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043424"></a>

## vpx_highbd_convolve8_horiz_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3245 · prototype

```
void vpx_highbd_convolve8_horiz_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043425"></a>

## vpx_highbd_convolve8_horiz_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3257 · prototype

```
void vpx_highbd_convolve8_horiz_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043426"></a>

## vpx_highbd_convolve8_vert_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3282 · prototype

```
void vpx_highbd_convolve8_vert_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043427"></a>

## vpx_highbd_convolve8_vert_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3294 · prototype

```
void vpx_highbd_convolve8_vert_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043428"></a>

## vpx_highbd_convolve8_vert_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3306 · prototype

```
void vpx_highbd_convolve8_vert_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043429"></a>

## vpx_highbd_convolve_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3331 · prototype

```
void vpx_highbd_convolve_avg_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043430"></a>

## vpx_highbd_convolve_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3343 · prototype

```
void vpx_highbd_convolve_avg_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043431"></a>

## vpx_highbd_convolve_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3355 · prototype

```
void vpx_highbd_convolve_avg_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043432"></a>

## vpx_highbd_convolve_copy_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3380 · prototype

```
void vpx_highbd_convolve_copy_c(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043433"></a>

## vpx_highbd_convolve_copy_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3392 · prototype

```
void vpx_highbd_convolve_copy_sse2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043434"></a>

## vpx_highbd_convolve_copy_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3404 · prototype

```
void vpx_highbd_convolve_copy_avx2(const uint16_t * src,ptrdiff_t src_stride,uint16_t * dst,ptrdiff_t dst_stride,const InterpKernel * filter,int x0_q4,int x_step_q4,int y0_q4,int y_step_q4,int w,int h,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043435"></a>

## vpx_highbd_d117_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3429 · prototype

```
void vpx_highbd_d117_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043436"></a>

## vpx_highbd_d117_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3434 · prototype

```
void vpx_highbd_d117_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043437"></a>

## vpx_highbd_d117_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3445 · prototype

```
void vpx_highbd_d117_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043438"></a>

## vpx_highbd_d117_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3450 · prototype

```
void vpx_highbd_d117_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043439"></a>

## vpx_highbd_d117_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3461 · prototype

```
void vpx_highbd_d117_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043440"></a>

## vpx_highbd_d117_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3466 · prototype

```
void vpx_highbd_d117_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043441"></a>

## vpx_highbd_d117_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3473 · prototype

```
void vpx_highbd_d117_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043442"></a>

## vpx_highbd_d117_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3478 · prototype

```
void vpx_highbd_d117_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043443"></a>

## vpx_highbd_d135_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3489 · prototype

```
void vpx_highbd_d135_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043444"></a>

## vpx_highbd_d135_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3494 · prototype

```
void vpx_highbd_d135_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043445"></a>

## vpx_highbd_d135_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3505 · prototype

```
void vpx_highbd_d135_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043446"></a>

## vpx_highbd_d135_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3510 · prototype

```
void vpx_highbd_d135_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043447"></a>

## vpx_highbd_d135_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3521 · prototype

```
void vpx_highbd_d135_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043448"></a>

## vpx_highbd_d135_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3526 · prototype

```
void vpx_highbd_d135_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043449"></a>

## vpx_highbd_d135_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3533 · prototype

```
void vpx_highbd_d135_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043450"></a>

## vpx_highbd_d135_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3538 · prototype

```
void vpx_highbd_d135_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043451"></a>

## vpx_highbd_d153_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3549 · prototype

```
void vpx_highbd_d153_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043452"></a>

## vpx_highbd_d153_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3554 · prototype

```
void vpx_highbd_d153_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043453"></a>

## vpx_highbd_d153_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3565 · prototype

```
void vpx_highbd_d153_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043454"></a>

## vpx_highbd_d153_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3570 · prototype

```
void vpx_highbd_d153_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043455"></a>

## vpx_highbd_d153_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3581 · prototype

```
void vpx_highbd_d153_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043456"></a>

## vpx_highbd_d153_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3586 · prototype

```
void vpx_highbd_d153_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043457"></a>

## vpx_highbd_d153_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3593 · prototype

```
void vpx_highbd_d153_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043458"></a>

## vpx_highbd_d153_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3598 · prototype

```
void vpx_highbd_d153_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043459"></a>

## vpx_highbd_d207_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3609 · prototype

```
void vpx_highbd_d207_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043460"></a>

## vpx_highbd_d207_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3614 · prototype

```
void vpx_highbd_d207_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043461"></a>

## vpx_highbd_d207_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3625 · prototype

```
void vpx_highbd_d207_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043462"></a>

## vpx_highbd_d207_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3630 · prototype

```
void vpx_highbd_d207_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043463"></a>

## vpx_highbd_d207_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3641 · prototype

```
void vpx_highbd_d207_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043464"></a>

## vpx_highbd_d207_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3646 · prototype

```
void vpx_highbd_d207_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043465"></a>

## vpx_highbd_d207_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3653 · prototype

```
void vpx_highbd_d207_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043466"></a>

## vpx_highbd_d207_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3658 · prototype

```
void vpx_highbd_d207_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043467"></a>

## vpx_highbd_d45_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3669 · prototype

```
void vpx_highbd_d45_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043468"></a>

## vpx_highbd_d45_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3674 · prototype

```
void vpx_highbd_d45_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043469"></a>

## vpx_highbd_d45_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3685 · prototype

```
void vpx_highbd_d45_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043470"></a>

## vpx_highbd_d45_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3690 · prototype

```
void vpx_highbd_d45_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043471"></a>

## vpx_highbd_d45_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3701 · prototype

```
void vpx_highbd_d45_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043472"></a>

## vpx_highbd_d45_predictor_4x4_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3706 · prototype

```
void vpx_highbd_d45_predictor_4x4_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043473"></a>

## vpx_highbd_d45_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3717 · prototype

```
void vpx_highbd_d45_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043474"></a>

## vpx_highbd_d45_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3722 · prototype

```
void vpx_highbd_d45_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043475"></a>

## vpx_highbd_d63_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3733 · prototype

```
void vpx_highbd_d63_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043476"></a>

## vpx_highbd_d63_predictor_16x16_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3738 · prototype

```
void vpx_highbd_d63_predictor_16x16_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043477"></a>

## vpx_highbd_d63_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3749 · prototype

```
void vpx_highbd_d63_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043478"></a>

## vpx_highbd_d63_predictor_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3754 · prototype

```
void vpx_highbd_d63_predictor_32x32_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043479"></a>

## vpx_highbd_d63_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3765 · prototype

```
void vpx_highbd_d63_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043480"></a>

## vpx_highbd_d63_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3770 · prototype

```
void vpx_highbd_d63_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043481"></a>

## vpx_highbd_d63_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3777 · prototype

```
void vpx_highbd_d63_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043482"></a>

## vpx_highbd_d63_predictor_8x8_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3782 · prototype

```
void vpx_highbd_d63_predictor_8x8_ssse3(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043483"></a>

## vpx_highbd_dc_128_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3793 · prototype

```
void vpx_highbd_dc_128_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043484"></a>

## vpx_highbd_dc_128_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3798 · prototype

```
void vpx_highbd_dc_128_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043485"></a>

## vpx_highbd_dc_128_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3805 · prototype

```
void vpx_highbd_dc_128_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043486"></a>

## vpx_highbd_dc_128_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3810 · prototype

```
void vpx_highbd_dc_128_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043487"></a>

## vpx_highbd_dc_128_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3817 · prototype

```
void vpx_highbd_dc_128_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043488"></a>

## vpx_highbd_dc_128_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3822 · prototype

```
void vpx_highbd_dc_128_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043489"></a>

## vpx_highbd_dc_128_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3829 · prototype

```
void vpx_highbd_dc_128_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043490"></a>

## vpx_highbd_dc_128_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3834 · prototype

```
void vpx_highbd_dc_128_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043491"></a>

## vpx_highbd_dc_left_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3841 · prototype

```
void vpx_highbd_dc_left_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043492"></a>

## vpx_highbd_dc_left_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3846 · prototype

```
void vpx_highbd_dc_left_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043493"></a>

## vpx_highbd_dc_left_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3854 · prototype

```
void vpx_highbd_dc_left_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043494"></a>

## vpx_highbd_dc_left_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3859 · prototype

```
void vpx_highbd_dc_left_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043495"></a>

## vpx_highbd_dc_left_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3867 · prototype

```
void vpx_highbd_dc_left_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043496"></a>

## vpx_highbd_dc_left_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3872 · prototype

```
void vpx_highbd_dc_left_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043497"></a>

## vpx_highbd_dc_left_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3879 · prototype

```
void vpx_highbd_dc_left_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043498"></a>

## vpx_highbd_dc_left_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3884 · prototype

```
void vpx_highbd_dc_left_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043499"></a>

## vpx_highbd_dc_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3891 · prototype

```
void vpx_highbd_dc_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043500"></a>

## vpx_highbd_dc_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3896 · prototype

```
void vpx_highbd_dc_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043501"></a>

## vpx_highbd_dc_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3903 · prototype

```
void vpx_highbd_dc_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043502"></a>

## vpx_highbd_dc_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3908 · prototype

```
void vpx_highbd_dc_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043503"></a>

## vpx_highbd_dc_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3915 · prototype

```
void vpx_highbd_dc_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043504"></a>

## vpx_highbd_dc_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3920 · prototype

```
void vpx_highbd_dc_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043505"></a>

## vpx_highbd_dc_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3927 · prototype

```
void vpx_highbd_dc_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043506"></a>

## vpx_highbd_dc_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3932 · prototype

```
void vpx_highbd_dc_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043507"></a>

## vpx_highbd_dc_top_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3939 · prototype

```
void vpx_highbd_dc_top_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043508"></a>

## vpx_highbd_dc_top_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3944 · prototype

```
void vpx_highbd_dc_top_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043509"></a>

## vpx_highbd_dc_top_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3951 · prototype

```
void vpx_highbd_dc_top_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043510"></a>

## vpx_highbd_dc_top_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3956 · prototype

```
void vpx_highbd_dc_top_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043511"></a>

## vpx_highbd_dc_top_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3963 · prototype

```
void vpx_highbd_dc_top_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043512"></a>

## vpx_highbd_dc_top_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3968 · prototype

```
void vpx_highbd_dc_top_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043513"></a>

## vpx_highbd_dc_top_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3975 · prototype

```
void vpx_highbd_dc_top_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043514"></a>

## vpx_highbd_dc_top_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3980 · prototype

```
void vpx_highbd_dc_top_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043515"></a>

## vpx_highbd_fdct16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3987 · prototype

```
void vpx_highbd_fdct16x16_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 723](symbols-2050.md#sym-2049367)

<a id="sym-2043516"></a>

## vpx_highbd_fdct16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3990 · prototype

```
void vpx_highbd_fdct16x16_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043517"></a>

## vpx_highbd_fdct16x16_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 3995 · prototype

```
void vpx_highbd_fdct16x16_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043518"></a>

## vpx_highbd_fdct32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4000 · prototype

```
void vpx_highbd_fdct32x32_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043519"></a>

## vpx_highbd_fdct32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4003 · prototype

```
void vpx_highbd_fdct32x32_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043520"></a>

## vpx_highbd_fdct32x32_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4008 · prototype

```
void vpx_highbd_fdct32x32_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043521"></a>

## vpx_highbd_fdct32x32_rd_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4013 · prototype

```
void vpx_highbd_fdct32x32_rd_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043522"></a>

## vpx_highbd_fdct32x32_rd_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4016 · prototype

```
void vpx_highbd_fdct32x32_rd_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043523"></a>

## vpx_highbd_fdct4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4021 · prototype

```
void vpx_highbd_fdct4x4_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 101](symbols-2050.md#sym-2049365)

<a id="sym-2043524"></a>

## vpx_highbd_fdct4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4022 · prototype

```
void vpx_highbd_fdct4x4_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043525"></a>

## vpx_highbd_fdct8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4027 · prototype

```
void vpx_highbd_fdct8x8_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 316](symbols-2050.md#sym-2049366)

<a id="sym-2043526"></a>

## vpx_highbd_fdct8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4028 · prototype

```
void vpx_highbd_fdct8x8_sse2(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043527"></a>

## vpx_highbd_fdct8x8_1_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4033 · prototype

```
void vpx_highbd_fdct8x8_1_c(const int16_t * input,tran_low_t * output,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043528"></a>

## vpx_highbd_h_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4038 · prototype

```
void vpx_highbd_h_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043529"></a>

## vpx_highbd_h_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4043 · prototype

```
void vpx_highbd_h_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043530"></a>

## vpx_highbd_h_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4050 · prototype

```
void vpx_highbd_h_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043531"></a>

## vpx_highbd_h_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4055 · prototype

```
void vpx_highbd_h_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043532"></a>

## vpx_highbd_h_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4062 · prototype

```
void vpx_highbd_h_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043533"></a>

## vpx_highbd_h_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4067 · prototype

```
void vpx_highbd_h_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043534"></a>

## vpx_highbd_h_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4074 · prototype

```
void vpx_highbd_h_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043535"></a>

## vpx_highbd_h_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4079 · prototype

```
void vpx_highbd_h_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043536"></a>

## vpx_highbd_hadamard_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4086 · prototype

```
void vpx_highbd_hadamard_16x16_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043537"></a>

## vpx_highbd_hadamard_16x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4089 · prototype

```
void vpx_highbd_hadamard_16x16_avx2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043538"></a>

## vpx_highbd_hadamard_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4096 · prototype

```
void vpx_highbd_hadamard_32x32_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043539"></a>

## vpx_highbd_hadamard_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4099 · prototype

```
void vpx_highbd_hadamard_32x32_avx2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043540"></a>

## vpx_highbd_hadamard_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4106 · prototype

```
void vpx_highbd_hadamard_8x8_c(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043541"></a>

## vpx_highbd_hadamard_8x8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4109 · prototype

```
void vpx_highbd_hadamard_8x8_avx2(const int16_t * src_diff,ptrdiff_t src_stride,tran_low_t * coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043542"></a>

## vpx_highbd_idct16x16_10_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4116 · prototype

```
void vpx_highbd_idct16x16_10_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043543"></a>

## vpx_highbd_idct16x16_10_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4120 · prototype

```
void vpx_highbd_idct16x16_10_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043544"></a>

## vpx_highbd_idct16x16_10_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4124 · prototype

```
void vpx_highbd_idct16x16_10_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043545"></a>

## vpx_highbd_idct16x16_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4133 · prototype

```
void vpx_highbd_idct16x16_1_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043546"></a>

## vpx_highbd_idct16x16_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4137 · prototype

```
void vpx_highbd_idct16x16_1_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043547"></a>

## vpx_highbd_idct16x16_256_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4143 · prototype

```
void vpx_highbd_idct16x16_256_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043548"></a>

## vpx_highbd_idct16x16_256_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4147 · prototype

```
void vpx_highbd_idct16x16_256_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043549"></a>

## vpx_highbd_idct16x16_256_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4151 · prototype

```
void vpx_highbd_idct16x16_256_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043550"></a>

## vpx_highbd_idct16x16_38_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4160 · prototype

```
void vpx_highbd_idct16x16_38_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043551"></a>

## vpx_highbd_idct16x16_38_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4164 · prototype

```
void vpx_highbd_idct16x16_38_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043552"></a>

## vpx_highbd_idct16x16_38_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4168 · prototype

```
void vpx_highbd_idct16x16_38_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043553"></a>

## vpx_highbd_idct32x32_1024_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4177 · prototype

```
void vpx_highbd_idct32x32_1024_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043554"></a>

## vpx_highbd_idct32x32_1024_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4181 · prototype

```
void vpx_highbd_idct32x32_1024_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043555"></a>

## vpx_highbd_idct32x32_1024_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4185 · prototype

```
void vpx_highbd_idct32x32_1024_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043556"></a>

## vpx_highbd_idct32x32_135_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4194 · prototype

```
void vpx_highbd_idct32x32_135_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043557"></a>

## vpx_highbd_idct32x32_135_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4198 · prototype

```
void vpx_highbd_idct32x32_135_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043558"></a>

## vpx_highbd_idct32x32_135_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4202 · prototype

```
void vpx_highbd_idct32x32_135_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043559"></a>

## vpx_highbd_idct32x32_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4211 · prototype

```
void vpx_highbd_idct32x32_1_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043560"></a>

## vpx_highbd_idct32x32_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4215 · prototype

```
void vpx_highbd_idct32x32_1_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043561"></a>

## vpx_highbd_idct32x32_34_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4221 · prototype

```
void vpx_highbd_idct32x32_34_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043562"></a>

## vpx_highbd_idct32x32_34_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4225 · prototype

```
void vpx_highbd_idct32x32_34_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043563"></a>

## vpx_highbd_idct32x32_34_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4229 · prototype

```
void vpx_highbd_idct32x32_34_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043564"></a>

## vpx_highbd_idct4x4_16_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4238 · prototype

```
void vpx_highbd_idct4x4_16_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043565"></a>

## vpx_highbd_idct4x4_16_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4242 · prototype

```
void vpx_highbd_idct4x4_16_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043566"></a>

## vpx_highbd_idct4x4_16_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4246 · prototype

```
void vpx_highbd_idct4x4_16_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043567"></a>

## vpx_highbd_idct4x4_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4255 · prototype

```
void vpx_highbd_idct4x4_1_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043568"></a>

## vpx_highbd_idct4x4_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4259 · prototype

```
void vpx_highbd_idct4x4_1_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043569"></a>

## vpx_highbd_idct8x8_12_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4265 · prototype

```
void vpx_highbd_idct8x8_12_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043570"></a>

## vpx_highbd_idct8x8_12_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4269 · prototype

```
void vpx_highbd_idct8x8_12_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043571"></a>

## vpx_highbd_idct8x8_12_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4273 · prototype

```
void vpx_highbd_idct8x8_12_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043572"></a>

## vpx_highbd_idct8x8_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4282 · prototype

```
void vpx_highbd_idct8x8_1_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043573"></a>

## vpx_highbd_idct8x8_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4286 · prototype

```
void vpx_highbd_idct8x8_1_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043574"></a>

## vpx_highbd_idct8x8_64_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4292 · prototype

```
void vpx_highbd_idct8x8_64_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043575"></a>

## vpx_highbd_idct8x8_64_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4296 · prototype

```
void vpx_highbd_idct8x8_64_add_sse2(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043576"></a>

## vpx_highbd_idct8x8_64_add_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4300 · prototype

```
void vpx_highbd_idct8x8_64_add_sse4_1(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043577"></a>

## vpx_highbd_iwht4x4_16_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4309 · prototype

```
void vpx_highbd_iwht4x4_16_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043578"></a>

## vpx_highbd_iwht4x4_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4315 · prototype

```
void vpx_highbd_iwht4x4_1_add_c(const tran_low_t * input,uint16_t * dest,int stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043579"></a>

## vpx_highbd_lpf_horizontal_16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4321 · prototype

```
void vpx_highbd_lpf_horizontal_16_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043580"></a>

## vpx_highbd_lpf_horizontal_16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4327 · prototype

```
void vpx_highbd_lpf_horizontal_16_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043581"></a>

## vpx_highbd_lpf_horizontal_16_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4335 · prototype

```
void vpx_highbd_lpf_horizontal_16_dual_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043582"></a>

## vpx_highbd_lpf_horizontal_16_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4341 · prototype

```
void vpx_highbd_lpf_horizontal_16_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043583"></a>

## vpx_highbd_lpf_horizontal_4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4349 · prototype

```
void vpx_highbd_lpf_horizontal_4_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043584"></a>

## vpx_highbd_lpf_horizontal_4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4355 · prototype

```
void vpx_highbd_lpf_horizontal_4_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043585"></a>

## vpx_highbd_lpf_horizontal_4_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4363 · prototype

```
void vpx_highbd_lpf_horizontal_4_dual_c(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043586"></a>

## vpx_highbd_lpf_horizontal_4_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4372 · prototype

```
void vpx_highbd_lpf_horizontal_4_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043587"></a>

## vpx_highbd_lpf_horizontal_8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4383 · prototype

```
void vpx_highbd_lpf_horizontal_8_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043588"></a>

## vpx_highbd_lpf_horizontal_8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4389 · prototype

```
void vpx_highbd_lpf_horizontal_8_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043589"></a>

## vpx_highbd_lpf_horizontal_8_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4397 · prototype

```
void vpx_highbd_lpf_horizontal_8_dual_c(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043590"></a>

## vpx_highbd_lpf_horizontal_8_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4406 · prototype

```
void vpx_highbd_lpf_horizontal_8_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043591"></a>

## vpx_highbd_lpf_vertical_16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4417 · prototype

```
void vpx_highbd_lpf_vertical_16_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043592"></a>

## vpx_highbd_lpf_vertical_16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4423 · prototype

```
void vpx_highbd_lpf_vertical_16_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043593"></a>

## vpx_highbd_lpf_vertical_16_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4431 · prototype

```
void vpx_highbd_lpf_vertical_16_dual_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043594"></a>

## vpx_highbd_lpf_vertical_16_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4437 · prototype

```
void vpx_highbd_lpf_vertical_16_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043595"></a>

## vpx_highbd_lpf_vertical_4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4445 · prototype

```
void vpx_highbd_lpf_vertical_4_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043596"></a>

## vpx_highbd_lpf_vertical_4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4451 · prototype

```
void vpx_highbd_lpf_vertical_4_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043597"></a>

## vpx_highbd_lpf_vertical_4_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4459 · prototype

```
void vpx_highbd_lpf_vertical_4_dual_c(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043598"></a>

## vpx_highbd_lpf_vertical_4_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4468 · prototype

```
void vpx_highbd_lpf_vertical_4_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043599"></a>

## vpx_highbd_lpf_vertical_8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4479 · prototype

```
void vpx_highbd_lpf_vertical_8_c(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043600"></a>

## vpx_highbd_lpf_vertical_8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4485 · prototype

```
void vpx_highbd_lpf_vertical_8_sse2(uint16_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043601"></a>

## vpx_highbd_lpf_vertical_8_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4493 · prototype

```
void vpx_highbd_lpf_vertical_8_dual_c(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043602"></a>

## vpx_highbd_lpf_vertical_8_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4502 · prototype

```
void vpx_highbd_lpf_vertical_8_dual_sse2(uint16_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043603"></a>

## vpx_highbd_minmax_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4513 · prototype

```
void vpx_highbd_minmax_8x8_c(const uint8_t * s8,int p,const uint8_t * d8,int dp,int * min,int * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043604"></a>

## vpx_highbd_quantize_b_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4521 · prototype

```
void vpx_highbd_quantize_b_c(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043605"></a>

## vpx_highbd_quantize_b_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4529 · prototype

```
void vpx_highbd_quantize_b_sse2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043606"></a>

## vpx_highbd_quantize_b_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4537 · prototype

```
void vpx_highbd_quantize_b_avx2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043607"></a>

## vpx_highbd_quantize_b_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4555 · prototype

```
void vpx_highbd_quantize_b_32x32_c(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043608"></a>

## vpx_highbd_quantize_b_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4563 · prototype

```
void vpx_highbd_quantize_b_32x32_sse2(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043609"></a>

## vpx_highbd_quantize_b_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4571 · prototype

```
void vpx_highbd_quantize_b_32x32_avx2(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043610"></a>

## vpx_highbd_sad16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4588 · prototype

```
unsigned int vpx_highbd_sad16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043611"></a>

## vpx_highbd_sad16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4592 · prototype

```
unsigned int vpx_highbd_sad16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043612"></a>

## vpx_highbd_sad16x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4596 · prototype

```
unsigned int vpx_highbd_sad16x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043613"></a>

## vpx_highbd_sad16x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4605 · prototype

```
unsigned int vpx_highbd_sad16x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043614"></a>

## vpx_highbd_sad16x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4610 · prototype

```
unsigned int vpx_highbd_sad16x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043615"></a>

## vpx_highbd_sad16x16_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4615 · prototype

```
unsigned int vpx_highbd_sad16x16_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043616"></a>

## vpx_highbd_sad16x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4626 · prototype

```
void vpx_highbd_sad16x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043617"></a>

## vpx_highbd_sad16x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4631 · prototype

```
void vpx_highbd_sad16x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043618"></a>

## vpx_highbd_sad16x16x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4636 · prototype

```
void vpx_highbd_sad16x16x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043619"></a>

## vpx_highbd_sad16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4647 · prototype

```
unsigned int vpx_highbd_sad16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043620"></a>

## vpx_highbd_sad16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4651 · prototype

```
unsigned int vpx_highbd_sad16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043621"></a>

## vpx_highbd_sad16x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4655 · prototype

```
unsigned int vpx_highbd_sad16x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043622"></a>

## vpx_highbd_sad16x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4664 · prototype

```
unsigned int vpx_highbd_sad16x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043623"></a>

## vpx_highbd_sad16x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4669 · prototype

```
unsigned int vpx_highbd_sad16x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043624"></a>

## vpx_highbd_sad16x32_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4674 · prototype

```
unsigned int vpx_highbd_sad16x32_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043625"></a>

## vpx_highbd_sad16x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4685 · prototype

```
void vpx_highbd_sad16x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043626"></a>

## vpx_highbd_sad16x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4690 · prototype

```
void vpx_highbd_sad16x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043627"></a>

## vpx_highbd_sad16x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4695 · prototype

```
void vpx_highbd_sad16x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043628"></a>

## vpx_highbd_sad16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4706 · prototype

```
unsigned int vpx_highbd_sad16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043629"></a>

## vpx_highbd_sad16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4710 · prototype

```
unsigned int vpx_highbd_sad16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043630"></a>

## vpx_highbd_sad16x8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4714 · prototype

```
unsigned int vpx_highbd_sad16x8_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043631"></a>

## vpx_highbd_sad16x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4723 · prototype

```
unsigned int vpx_highbd_sad16x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043632"></a>

## vpx_highbd_sad16x8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4728 · prototype

```
unsigned int vpx_highbd_sad16x8_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043633"></a>

## vpx_highbd_sad16x8_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4733 · prototype

```
unsigned int vpx_highbd_sad16x8_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043634"></a>

## vpx_highbd_sad16x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4744 · prototype

```
void vpx_highbd_sad16x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043635"></a>

## vpx_highbd_sad16x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4749 · prototype

```
void vpx_highbd_sad16x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043636"></a>

## vpx_highbd_sad16x8x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4754 · prototype

```
void vpx_highbd_sad16x8x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043637"></a>

## vpx_highbd_sad32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4765 · prototype

```
unsigned int vpx_highbd_sad32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043638"></a>

## vpx_highbd_sad32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4769 · prototype

```
unsigned int vpx_highbd_sad32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043639"></a>

## vpx_highbd_sad32x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4773 · prototype

```
unsigned int vpx_highbd_sad32x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043640"></a>

## vpx_highbd_sad32x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4782 · prototype

```
unsigned int vpx_highbd_sad32x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043641"></a>

## vpx_highbd_sad32x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4787 · prototype

```
unsigned int vpx_highbd_sad32x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043642"></a>

## vpx_highbd_sad32x16_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4792 · prototype

```
unsigned int vpx_highbd_sad32x16_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043643"></a>

## vpx_highbd_sad32x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4803 · prototype

```
void vpx_highbd_sad32x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043644"></a>

## vpx_highbd_sad32x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4808 · prototype

```
void vpx_highbd_sad32x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043645"></a>

## vpx_highbd_sad32x16x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4813 · prototype

```
void vpx_highbd_sad32x16x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043646"></a>

## vpx_highbd_sad32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4824 · prototype

```
unsigned int vpx_highbd_sad32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043647"></a>

## vpx_highbd_sad32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4828 · prototype

```
unsigned int vpx_highbd_sad32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043648"></a>

## vpx_highbd_sad32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4832 · prototype

```
unsigned int vpx_highbd_sad32x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043649"></a>

## vpx_highbd_sad32x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4841 · prototype

```
unsigned int vpx_highbd_sad32x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043650"></a>

## vpx_highbd_sad32x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4846 · prototype

```
unsigned int vpx_highbd_sad32x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043651"></a>

## vpx_highbd_sad32x32_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4851 · prototype

```
unsigned int vpx_highbd_sad32x32_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043652"></a>

## vpx_highbd_sad32x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4862 · prototype

```
void vpx_highbd_sad32x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043653"></a>

## vpx_highbd_sad32x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4867 · prototype

```
void vpx_highbd_sad32x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043654"></a>

## vpx_highbd_sad32x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4872 · prototype

```
void vpx_highbd_sad32x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043655"></a>

## vpx_highbd_sad32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4883 · prototype

```
unsigned int vpx_highbd_sad32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043656"></a>

## vpx_highbd_sad32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4887 · prototype

```
unsigned int vpx_highbd_sad32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043657"></a>

## vpx_highbd_sad32x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4891 · prototype

```
unsigned int vpx_highbd_sad32x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043658"></a>

## vpx_highbd_sad32x64_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4900 · prototype

```
unsigned int vpx_highbd_sad32x64_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043659"></a>

## vpx_highbd_sad32x64_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4905 · prototype

```
unsigned int vpx_highbd_sad32x64_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043660"></a>

## vpx_highbd_sad32x64_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4910 · prototype

```
unsigned int vpx_highbd_sad32x64_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043661"></a>

## vpx_highbd_sad32x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4921 · prototype

```
void vpx_highbd_sad32x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043662"></a>

## vpx_highbd_sad32x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4926 · prototype

```
void vpx_highbd_sad32x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043663"></a>

## vpx_highbd_sad32x64x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4931 · prototype

```
void vpx_highbd_sad32x64x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043664"></a>

## vpx_highbd_sad4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4942 · prototype

```
unsigned int vpx_highbd_sad4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043665"></a>

## vpx_highbd_sad4x4_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4948 · prototype

```
unsigned int vpx_highbd_sad4x4_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043666"></a>

## vpx_highbd_sad4x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4955 · prototype

```
void vpx_highbd_sad4x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043667"></a>

## vpx_highbd_sad4x4x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4960 · prototype

```
void vpx_highbd_sad4x4x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043668"></a>

## vpx_highbd_sad4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4967 · prototype

```
unsigned int vpx_highbd_sad4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043669"></a>

## vpx_highbd_sad4x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4973 · prototype

```
unsigned int vpx_highbd_sad4x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043670"></a>

## vpx_highbd_sad4x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4980 · prototype

```
void vpx_highbd_sad4x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043671"></a>

## vpx_highbd_sad4x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4985 · prototype

```
void vpx_highbd_sad4x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043672"></a>

## vpx_highbd_sad64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4992 · prototype

```
unsigned int vpx_highbd_sad64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043673"></a>

## vpx_highbd_sad64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 4996 · prototype

```
unsigned int vpx_highbd_sad64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043674"></a>

## vpx_highbd_sad64x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5000 · prototype

```
unsigned int vpx_highbd_sad64x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043675"></a>

## vpx_highbd_sad64x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5009 · prototype

```
unsigned int vpx_highbd_sad64x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043676"></a>

## vpx_highbd_sad64x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5014 · prototype

```
unsigned int vpx_highbd_sad64x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043677"></a>

## vpx_highbd_sad64x32_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5019 · prototype

```
unsigned int vpx_highbd_sad64x32_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043678"></a>

## vpx_highbd_sad64x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5030 · prototype

```
void vpx_highbd_sad64x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043679"></a>

## vpx_highbd_sad64x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5035 · prototype

```
void vpx_highbd_sad64x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043680"></a>

## vpx_highbd_sad64x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5040 · prototype

```
void vpx_highbd_sad64x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043681"></a>

## vpx_highbd_sad64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5051 · prototype

```
unsigned int vpx_highbd_sad64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043682"></a>

## vpx_highbd_sad64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5055 · prototype

```
unsigned int vpx_highbd_sad64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043683"></a>

## vpx_highbd_sad64x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5059 · prototype

```
unsigned int vpx_highbd_sad64x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043684"></a>

## vpx_highbd_sad64x64_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5068 · prototype

```
unsigned int vpx_highbd_sad64x64_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043685"></a>

## vpx_highbd_sad64x64_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5073 · prototype

```
unsigned int vpx_highbd_sad64x64_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043686"></a>

## vpx_highbd_sad64x64_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5078 · prototype

```
unsigned int vpx_highbd_sad64x64_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043687"></a>

## vpx_highbd_sad64x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5089 · prototype

```
void vpx_highbd_sad64x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043688"></a>

## vpx_highbd_sad64x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5094 · prototype

```
void vpx_highbd_sad64x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043689"></a>

## vpx_highbd_sad64x64x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5099 · prototype

```
void vpx_highbd_sad64x64x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043690"></a>

## vpx_highbd_sad8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5110 · prototype

```
unsigned int vpx_highbd_sad8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043691"></a>

## vpx_highbd_sad8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5114 · prototype

```
unsigned int vpx_highbd_sad8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043692"></a>

## vpx_highbd_sad8x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5120 · prototype

```
unsigned int vpx_highbd_sad8x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043693"></a>

## vpx_highbd_sad8x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5125 · prototype

```
unsigned int vpx_highbd_sad8x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043694"></a>

## vpx_highbd_sad8x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5132 · prototype

```
void vpx_highbd_sad8x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043695"></a>

## vpx_highbd_sad8x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5137 · prototype

```
void vpx_highbd_sad8x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043696"></a>

## vpx_highbd_sad8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5144 · prototype

```
unsigned int vpx_highbd_sad8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043697"></a>

## vpx_highbd_sad8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5148 · prototype

```
unsigned int vpx_highbd_sad8x4_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043698"></a>

## vpx_highbd_sad8x4_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5154 · prototype

```
unsigned int vpx_highbd_sad8x4_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043699"></a>

## vpx_highbd_sad8x4_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5159 · prototype

```
unsigned int vpx_highbd_sad8x4_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043700"></a>

## vpx_highbd_sad8x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5166 · prototype

```
void vpx_highbd_sad8x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043701"></a>

## vpx_highbd_sad8x4x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5171 · prototype

```
void vpx_highbd_sad8x4x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043702"></a>

## vpx_highbd_sad8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5178 · prototype

```
unsigned int vpx_highbd_sad8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043703"></a>

## vpx_highbd_sad8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5182 · prototype

```
unsigned int vpx_highbd_sad8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043704"></a>

## vpx_highbd_sad8x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5188 · prototype

```
unsigned int vpx_highbd_sad8x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043705"></a>

## vpx_highbd_sad8x8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5193 · prototype

```
unsigned int vpx_highbd_sad8x8_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043706"></a>

## vpx_highbd_sad8x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5200 · prototype

```
void vpx_highbd_sad8x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043707"></a>

## vpx_highbd_sad8x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5205 · prototype

```
void vpx_highbd_sad8x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043708"></a>

## vpx_highbd_sad_skip_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5212 · prototype

```
unsigned int vpx_highbd_sad_skip_16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043709"></a>

## vpx_highbd_sad_skip_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5216 · prototype

```
unsigned int vpx_highbd_sad_skip_16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043710"></a>

## vpx_highbd_sad_skip_16x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5220 · prototype

```
unsigned int vpx_highbd_sad_skip_16x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043711"></a>

## vpx_highbd_sad_skip_16x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5229 · prototype

```
void vpx_highbd_sad_skip_16x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043712"></a>

## vpx_highbd_sad_skip_16x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5234 · prototype

```
void vpx_highbd_sad_skip_16x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043713"></a>

## vpx_highbd_sad_skip_16x16x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5239 · prototype

```
void vpx_highbd_sad_skip_16x16x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043714"></a>

## vpx_highbd_sad_skip_16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5251 · prototype

```
unsigned int vpx_highbd_sad_skip_16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043715"></a>

## vpx_highbd_sad_skip_16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5255 · prototype

```
unsigned int vpx_highbd_sad_skip_16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043716"></a>

## vpx_highbd_sad_skip_16x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5259 · prototype

```
unsigned int vpx_highbd_sad_skip_16x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043717"></a>

## vpx_highbd_sad_skip_16x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5268 · prototype

```
void vpx_highbd_sad_skip_16x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043718"></a>

## vpx_highbd_sad_skip_16x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5273 · prototype

```
void vpx_highbd_sad_skip_16x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043719"></a>

## vpx_highbd_sad_skip_16x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5278 · prototype

```
void vpx_highbd_sad_skip_16x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043720"></a>

## vpx_highbd_sad_skip_16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5290 · prototype

```
unsigned int vpx_highbd_sad_skip_16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043721"></a>

## vpx_highbd_sad_skip_16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5294 · prototype

```
unsigned int vpx_highbd_sad_skip_16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043722"></a>

## vpx_highbd_sad_skip_16x8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5298 · prototype

```
unsigned int vpx_highbd_sad_skip_16x8_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043723"></a>

## vpx_highbd_sad_skip_16x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5307 · prototype

```
void vpx_highbd_sad_skip_16x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043724"></a>

## vpx_highbd_sad_skip_16x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5312 · prototype

```
void vpx_highbd_sad_skip_16x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043725"></a>

## vpx_highbd_sad_skip_16x8x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5317 · prototype

```
void vpx_highbd_sad_skip_16x8x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043726"></a>

## vpx_highbd_sad_skip_32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5329 · prototype

```
unsigned int vpx_highbd_sad_skip_32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043727"></a>

## vpx_highbd_sad_skip_32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5333 · prototype

```
unsigned int vpx_highbd_sad_skip_32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043728"></a>

## vpx_highbd_sad_skip_32x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5337 · prototype

```
unsigned int vpx_highbd_sad_skip_32x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043729"></a>

## vpx_highbd_sad_skip_32x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5346 · prototype

```
void vpx_highbd_sad_skip_32x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043730"></a>

## vpx_highbd_sad_skip_32x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5351 · prototype

```
void vpx_highbd_sad_skip_32x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043731"></a>

## vpx_highbd_sad_skip_32x16x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5356 · prototype

```
void vpx_highbd_sad_skip_32x16x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043732"></a>

## vpx_highbd_sad_skip_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5368 · prototype

```
unsigned int vpx_highbd_sad_skip_32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043733"></a>

## vpx_highbd_sad_skip_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5372 · prototype

```
unsigned int vpx_highbd_sad_skip_32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043734"></a>

## vpx_highbd_sad_skip_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5376 · prototype

```
unsigned int vpx_highbd_sad_skip_32x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043735"></a>

## vpx_highbd_sad_skip_32x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5385 · prototype

```
void vpx_highbd_sad_skip_32x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043736"></a>

## vpx_highbd_sad_skip_32x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5390 · prototype

```
void vpx_highbd_sad_skip_32x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043737"></a>

## vpx_highbd_sad_skip_32x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5395 · prototype

```
void vpx_highbd_sad_skip_32x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043738"></a>

## vpx_highbd_sad_skip_32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5407 · prototype

```
unsigned int vpx_highbd_sad_skip_32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043739"></a>

## vpx_highbd_sad_skip_32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5411 · prototype

```
unsigned int vpx_highbd_sad_skip_32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043740"></a>

## vpx_highbd_sad_skip_32x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5415 · prototype

```
unsigned int vpx_highbd_sad_skip_32x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043741"></a>

## vpx_highbd_sad_skip_32x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5424 · prototype

```
void vpx_highbd_sad_skip_32x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043742"></a>

## vpx_highbd_sad_skip_32x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5429 · prototype

```
void vpx_highbd_sad_skip_32x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043743"></a>

## vpx_highbd_sad_skip_32x64x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5434 · prototype

```
void vpx_highbd_sad_skip_32x64x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043744"></a>

## vpx_highbd_sad_skip_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5446 · prototype

```
unsigned int vpx_highbd_sad_skip_4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043745"></a>

## vpx_highbd_sad_skip_4x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5452 · prototype

```
void vpx_highbd_sad_skip_4x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043746"></a>

## vpx_highbd_sad_skip_4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5459 · prototype

```
unsigned int vpx_highbd_sad_skip_4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043747"></a>

## vpx_highbd_sad_skip_4x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5465 · prototype

```
void vpx_highbd_sad_skip_4x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043748"></a>

## vpx_highbd_sad_skip_4x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5470 · prototype

```
void vpx_highbd_sad_skip_4x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043749"></a>

## vpx_highbd_sad_skip_64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5477 · prototype

```
unsigned int vpx_highbd_sad_skip_64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043750"></a>

## vpx_highbd_sad_skip_64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5481 · prototype

```
unsigned int vpx_highbd_sad_skip_64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043751"></a>

## vpx_highbd_sad_skip_64x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5485 · prototype

```
unsigned int vpx_highbd_sad_skip_64x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043752"></a>

## vpx_highbd_sad_skip_64x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5494 · prototype

```
void vpx_highbd_sad_skip_64x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043753"></a>

## vpx_highbd_sad_skip_64x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5499 · prototype

```
void vpx_highbd_sad_skip_64x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043754"></a>

## vpx_highbd_sad_skip_64x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5504 · prototype

```
void vpx_highbd_sad_skip_64x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043755"></a>

## vpx_highbd_sad_skip_64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5516 · prototype

```
unsigned int vpx_highbd_sad_skip_64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043756"></a>

## vpx_highbd_sad_skip_64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5520 · prototype

```
unsigned int vpx_highbd_sad_skip_64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043757"></a>

## vpx_highbd_sad_skip_64x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5524 · prototype

```
unsigned int vpx_highbd_sad_skip_64x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043758"></a>

## vpx_highbd_sad_skip_64x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5533 · prototype

```
void vpx_highbd_sad_skip_64x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043759"></a>

## vpx_highbd_sad_skip_64x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5538 · prototype

```
void vpx_highbd_sad_skip_64x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043760"></a>

## vpx_highbd_sad_skip_64x64x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5543 · prototype

```
void vpx_highbd_sad_skip_64x64x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043761"></a>

## vpx_highbd_sad_skip_8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5555 · prototype

```
unsigned int vpx_highbd_sad_skip_8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043762"></a>

## vpx_highbd_sad_skip_8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5559 · prototype

```
unsigned int vpx_highbd_sad_skip_8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043763"></a>

## vpx_highbd_sad_skip_8x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5565 · prototype

```
void vpx_highbd_sad_skip_8x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043764"></a>

## vpx_highbd_sad_skip_8x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5570 · prototype

```
void vpx_highbd_sad_skip_8x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043765"></a>

## vpx_highbd_sad_skip_8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5577 · prototype

```
unsigned int vpx_highbd_sad_skip_8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043766"></a>

## vpx_highbd_sad_skip_8x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5583 · prototype

```
void vpx_highbd_sad_skip_8x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043767"></a>

## vpx_highbd_sad_skip_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5590 · prototype

```
unsigned int vpx_highbd_sad_skip_8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043768"></a>

## vpx_highbd_sad_skip_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5594 · prototype

```
unsigned int vpx_highbd_sad_skip_8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043769"></a>

## vpx_highbd_sad_skip_8x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5600 · prototype

```
void vpx_highbd_sad_skip_8x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043770"></a>

## vpx_highbd_sad_skip_8x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5605 · prototype

```
void vpx_highbd_sad_skip_8x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043771"></a>

## vpx_highbd_satd_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5612 · prototype

```
int vpx_highbd_satd_c(const tran_low_t * coeff,int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043772"></a>

## vpx_highbd_satd_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5613 · prototype

```
int vpx_highbd_satd_avx2(const tran_low_t * coeff,int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043773"></a>

## vpx_highbd_sse_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5616 · prototype

```
int64_t vpx_highbd_sse_c(const uint8_t * a8,int a_stride,const uint8_t * b8,int b_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043774"></a>

## vpx_highbd_sse_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5622 · prototype

```
int64_t vpx_highbd_sse_sse4_1(const uint8_t * a8,int a_stride,const uint8_t * b8,int b_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043775"></a>

## vpx_highbd_sse_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5628 · prototype

```
int64_t vpx_highbd_sse_avx2(const uint8_t * a8,int a_stride,const uint8_t * b8,int b_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043776"></a>

## vpx_highbd_subtract_block_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5641 · prototype

```
void vpx_highbd_subtract_block_c(int rows,int cols,int16_t * diff_ptr,ptrdiff_t diff_stride,const uint8_t * src8_ptr,ptrdiff_t src_stride,const uint8_t * pred8_ptr,ptrdiff_t pred_stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043777"></a>

## vpx_highbd_subtract_block_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5650 · prototype

```
void vpx_highbd_subtract_block_avx2(int rows,int cols,int16_t * diff_ptr,ptrdiff_t diff_stride,const uint8_t * src8_ptr,ptrdiff_t src_stride,const uint8_t * pred8_ptr,ptrdiff_t pred_stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043778"></a>

## vpx_highbd_tm_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5669 · prototype

```
void vpx_highbd_tm_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043779"></a>

## vpx_highbd_tm_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5674 · prototype

```
void vpx_highbd_tm_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043780"></a>

## vpx_highbd_tm_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5681 · prototype

```
void vpx_highbd_tm_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043781"></a>

## vpx_highbd_tm_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5686 · prototype

```
void vpx_highbd_tm_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043782"></a>

## vpx_highbd_tm_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5693 · prototype

```
void vpx_highbd_tm_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043783"></a>

## vpx_highbd_tm_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5698 · prototype

```
void vpx_highbd_tm_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043784"></a>

## vpx_highbd_tm_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5705 · prototype

```
void vpx_highbd_tm_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043785"></a>

## vpx_highbd_tm_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5710 · prototype

```
void vpx_highbd_tm_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043786"></a>

## vpx_highbd_v_predictor_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5717 · prototype

```
void vpx_highbd_v_predictor_16x16_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043787"></a>

## vpx_highbd_v_predictor_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5722 · prototype

```
void vpx_highbd_v_predictor_16x16_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043788"></a>

## vpx_highbd_v_predictor_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5729 · prototype

```
void vpx_highbd_v_predictor_32x32_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043789"></a>

## vpx_highbd_v_predictor_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5734 · prototype

```
void vpx_highbd_v_predictor_32x32_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043790"></a>

## vpx_highbd_v_predictor_4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5741 · prototype

```
void vpx_highbd_v_predictor_4x4_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043791"></a>

## vpx_highbd_v_predictor_4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5746 · prototype

```
void vpx_highbd_v_predictor_4x4_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043792"></a>

## vpx_highbd_v_predictor_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5753 · prototype

```
void vpx_highbd_v_predictor_8x8_c(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043793"></a>

## vpx_highbd_v_predictor_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5758 · prototype

```
void vpx_highbd_v_predictor_8x8_sse2(uint16_t * dst,ptrdiff_t stride,const uint16_t * above,const uint16_t * left,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043794"></a>

## vpx_idct16x16_10_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5765 · prototype

```
void vpx_idct16x16_10_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043795"></a>

## vpx_idct16x16_10_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5766 · prototype

```
void vpx_idct16x16_10_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043796"></a>

## vpx_idct16x16_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5771 · prototype

```
void vpx_idct16x16_1_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043797"></a>

## vpx_idct16x16_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5772 · prototype

```
void vpx_idct16x16_1_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043798"></a>

## vpx_idct16x16_256_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5777 · prototype

```
void vpx_idct16x16_256_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043799"></a>

## vpx_idct16x16_256_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5780 · prototype

```
void vpx_idct16x16_256_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043800"></a>

## vpx_idct16x16_256_add_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5783 · prototype

```
void vpx_idct16x16_256_add_avx2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043801"></a>

## vpx_idct16x16_38_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5790 · prototype

```
void vpx_idct16x16_38_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043802"></a>

## vpx_idct16x16_38_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5791 · prototype

```
void vpx_idct16x16_38_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043803"></a>

## vpx_idct32x32_1024_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5796 · prototype

```
void vpx_idct32x32_1024_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043804"></a>

## vpx_idct32x32_1024_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5799 · prototype

```
void vpx_idct32x32_1024_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043805"></a>

## vpx_idct32x32_1024_add_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5802 · prototype

```
void vpx_idct32x32_1024_add_avx2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043806"></a>

## vpx_idct32x32_135_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5809 · prototype

```
void vpx_idct32x32_135_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043807"></a>

## vpx_idct32x32_135_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5812 · prototype

```
void vpx_idct32x32_135_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043808"></a>

## vpx_idct32x32_135_add_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5815 · prototype

```
void vpx_idct32x32_135_add_ssse3(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043809"></a>

## vpx_idct32x32_135_add_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5818 · prototype

```
void vpx_idct32x32_135_add_avx2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043810"></a>

## vpx_idct32x32_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5825 · prototype

```
void vpx_idct32x32_1_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043811"></a>

## vpx_idct32x32_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5826 · prototype

```
void vpx_idct32x32_1_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043812"></a>

## vpx_idct32x32_34_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5831 · prototype

```
void vpx_idct32x32_34_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043813"></a>

## vpx_idct32x32_34_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5832 · prototype

```
void vpx_idct32x32_34_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043814"></a>

## vpx_idct32x32_34_add_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5835 · prototype

```
void vpx_idct32x32_34_add_ssse3(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043815"></a>

## vpx_idct4x4_16_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5842 · prototype

```
void vpx_idct4x4_16_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043816"></a>

## vpx_idct4x4_16_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5843 · prototype

```
void vpx_idct4x4_16_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043817"></a>

## vpx_idct4x4_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5848 · prototype

```
void vpx_idct4x4_1_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043818"></a>

## vpx_idct4x4_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5849 · prototype

```
void vpx_idct4x4_1_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043819"></a>

## vpx_idct8x8_12_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5852 · prototype

```
void vpx_idct8x8_12_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043820"></a>

## vpx_idct8x8_12_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5853 · prototype

```
void vpx_idct8x8_12_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043821"></a>

## vpx_idct8x8_12_add_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5856 · prototype

```
void vpx_idct8x8_12_add_ssse3(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043822"></a>

## vpx_idct8x8_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5863 · prototype

```
void vpx_idct8x8_1_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043823"></a>

## vpx_idct8x8_1_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5864 · prototype

```
void vpx_idct8x8_1_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043824"></a>

## vpx_idct8x8_64_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5867 · prototype

```
void vpx_idct8x8_64_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043825"></a>

## vpx_idct8x8_64_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5868 · prototype

```
void vpx_idct8x8_64_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043826"></a>

## vpx_int_pro_col_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5873 · prototype

```
int16_t vpx_int_pro_col_c(const uint8_t * ref,const int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043827"></a>

## vpx_int_pro_col_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5874 · prototype

```
int16_t vpx_int_pro_col_sse2(const uint8_t * ref,const int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043828"></a>

## vpx_int_pro_row_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5877 · prototype

```
void vpx_int_pro_row_c(int16_t hbuf[16],const uint8_t * ref,const int ref_stride,const int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043829"></a>

## vpx_int_pro_row_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5881 · prototype

```
void vpx_int_pro_row_sse2(int16_t hbuf[16],const uint8_t * ref,const int ref_stride,const int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043830"></a>

## vpx_iwht4x4_16_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5887 · prototype

```
void vpx_iwht4x4_16_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043831"></a>

## vpx_iwht4x4_16_add_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5888 · prototype

```
void vpx_iwht4x4_16_add_sse2(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043832"></a>

## vpx_iwht4x4_1_add_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5893 · prototype

```
void vpx_iwht4x4_1_add_c(const tran_low_t * input,uint8_t * dest,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043833"></a>

## vpx_lpf_horizontal_16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5896 · prototype

```
void vpx_lpf_horizontal_16_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043834"></a>

## vpx_lpf_horizontal_16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5901 · prototype

```
void vpx_lpf_horizontal_16_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043835"></a>

## vpx_lpf_horizontal_16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5906 · prototype

```
void vpx_lpf_horizontal_16_avx2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043836"></a>

## vpx_lpf_horizontal_16_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5917 · prototype

```
void vpx_lpf_horizontal_16_dual_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043837"></a>

## vpx_lpf_horizontal_16_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5922 · prototype

```
void vpx_lpf_horizontal_16_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043838"></a>

## vpx_lpf_horizontal_16_dual_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5927 · prototype

```
void vpx_lpf_horizontal_16_dual_avx2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043839"></a>

## vpx_lpf_horizontal_4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5938 · prototype

```
void vpx_lpf_horizontal_4_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043840"></a>

## vpx_lpf_horizontal_4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5943 · prototype

```
void vpx_lpf_horizontal_4_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043841"></a>

## vpx_lpf_horizontal_4_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5950 · prototype

```
void vpx_lpf_horizontal_4_dual_c(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043842"></a>

## vpx_lpf_horizontal_4_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5958 · prototype

```
void vpx_lpf_horizontal_4_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043843"></a>

## vpx_lpf_horizontal_8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5968 · prototype

```
void vpx_lpf_horizontal_8_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043844"></a>

## vpx_lpf_horizontal_8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5973 · prototype

```
void vpx_lpf_horizontal_8_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043845"></a>

## vpx_lpf_horizontal_8_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5980 · prototype

```
void vpx_lpf_horizontal_8_dual_c(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043846"></a>

## vpx_lpf_horizontal_8_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5988 · prototype

```
void vpx_lpf_horizontal_8_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043847"></a>

## vpx_lpf_vertical_16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 5998 · prototype

```
void vpx_lpf_vertical_16_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043848"></a>

## vpx_lpf_vertical_16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6003 · prototype

```
void vpx_lpf_vertical_16_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043849"></a>

## vpx_lpf_vertical_16_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6010 · prototype

```
void vpx_lpf_vertical_16_dual_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043850"></a>

## vpx_lpf_vertical_16_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6015 · prototype

```
void vpx_lpf_vertical_16_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043851"></a>

## vpx_lpf_vertical_4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6022 · prototype

```
void vpx_lpf_vertical_4_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043852"></a>

## vpx_lpf_vertical_4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6027 · prototype

```
void vpx_lpf_vertical_4_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043853"></a>

## vpx_lpf_vertical_4_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6034 · prototype

```
void vpx_lpf_vertical_4_dual_c(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043854"></a>

## vpx_lpf_vertical_4_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6042 · prototype

```
void vpx_lpf_vertical_4_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043855"></a>

## vpx_lpf_vertical_8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6052 · prototype

```
void vpx_lpf_vertical_8_c(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043856"></a>

## vpx_lpf_vertical_8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6057 · prototype

```
void vpx_lpf_vertical_8_sse2(uint8_t * s,int pitch,const uint8_t * blimit,const uint8_t * limit,const uint8_t * thresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043857"></a>

## vpx_lpf_vertical_8_dual_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6064 · prototype

```
void vpx_lpf_vertical_8_dual_c(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043858"></a>

## vpx_lpf_vertical_8_dual_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6072 · prototype

```
void vpx_lpf_vertical_8_dual_sse2(uint8_t * s,int pitch,const uint8_t * blimit0,const uint8_t * limit0,const uint8_t * thresh0,const uint8_t * blimit1,const uint8_t * limit1,const uint8_t * thresh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043859"></a>

## vpx_mbpost_proc_across_ip_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6082 · prototype

```
void vpx_mbpost_proc_across_ip_c(unsigned char * src,int pitch,int rows,int cols,int flimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043860"></a>

## vpx_mbpost_proc_across_ip_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6087 · prototype

```
void vpx_mbpost_proc_across_ip_sse2(unsigned char * src,int pitch,int rows,int cols,int flimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043861"></a>

## vpx_mbpost_proc_down_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6094 · prototype

```
void vpx_mbpost_proc_down_c(unsigned char * dst,int pitch,int rows,int cols,int flimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043862"></a>

## vpx_mbpost_proc_down_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6099 · prototype

```
void vpx_mbpost_proc_down_sse2(unsigned char * dst,int pitch,int rows,int cols,int flimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043863"></a>

## vpx_minmax_8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6106 · prototype

```
void vpx_minmax_8x8_c(const uint8_t * s,int p,const uint8_t * d,int dp,int * min,int * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043864"></a>

## vpx_minmax_8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6112 · prototype

```
void vpx_minmax_8x8_sse2(const uint8_t * s,int p,const uint8_t * d,int dp,int * min,int * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043865"></a>

## vpx_mse16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6120 · prototype

```
unsigned int vpx_mse16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043866"></a>

## vpx_mse16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6125 · prototype

```
unsigned int vpx_mse16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043867"></a>

## vpx_mse16x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6130 · prototype

```
unsigned int vpx_mse16x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043868"></a>

## vpx_mse16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6141 · prototype

```
unsigned int vpx_mse16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043869"></a>

## vpx_mse16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6146 · prototype

```
unsigned int vpx_mse16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043870"></a>

## vpx_mse16x8_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6151 · prototype

```
unsigned int vpx_mse16x8_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043871"></a>

## vpx_mse8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6162 · prototype

```
unsigned int vpx_mse8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043872"></a>

## vpx_mse8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6167 · prototype

```
unsigned int vpx_mse8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043873"></a>

## vpx_mse8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6174 · prototype

```
unsigned int vpx_mse8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043874"></a>

## vpx_mse8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6179 · prototype

```
unsigned int vpx_mse8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,unsigned int * sse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043875"></a>

## vpx_plane_add_noise_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6186 · prototype

```
void vpx_plane_add_noise_c(uint8_t * start,const int8_t * noise,int blackclamp,int whiteclamp,int width,int height,int pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043876"></a>

## vpx_plane_add_noise_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6193 · prototype

```
void vpx_plane_add_noise_sse2(uint8_t * start,const int8_t * noise,int blackclamp,int whiteclamp,int width,int height,int pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043877"></a>

## vpx_post_proc_down_and_across_mb_row_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6202 · prototype

```
void vpx_post_proc_down_and_across_mb_row_c(unsigned char * src,unsigned char * dst,int src_pitch,int dst_pitch,int cols,unsigned char * flimits,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043878"></a>

## vpx_post_proc_down_and_across_mb_row_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6209 · prototype

```
void vpx_post_proc_down_and_across_mb_row_sse2(unsigned char * src,unsigned char * dst,int src_pitch,int dst_pitch,int cols,unsigned char * flimits,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043879"></a>

## vpx_quantize_b_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6219 · prototype

```
void vpx_quantize_b_c(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043880"></a>

## vpx_quantize_b_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6227 · prototype

```
void vpx_quantize_b_sse2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043881"></a>

## vpx_quantize_b_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6235 · prototype

```
void vpx_quantize_b_ssse3(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043882"></a>

## vpx_quantize_b_avx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6243 · prototype

```
void vpx_quantize_b_avx(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043883"></a>

## vpx_quantize_b_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6251 · prototype

```
void vpx_quantize_b_avx2(const tran_low_t * coeff_ptr,intptr_t n_coeffs,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043884"></a>

## vpx_quantize_b_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6269 · prototype

```
void vpx_quantize_b_32x32_c(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043885"></a>

## vpx_quantize_b_32x32_ssse3

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6276 · prototype

```
void vpx_quantize_b_32x32_ssse3(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043886"></a>

## vpx_quantize_b_32x32_avx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6283 · prototype

```
void vpx_quantize_b_32x32_avx(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043887"></a>

## vpx_quantize_b_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6290 · prototype

```
void vpx_quantize_b_32x32_avx2(const tran_low_t * coeff_ptr,const struct macroblock_plane * const mb_plane,tran_low_t * qcoeff_ptr,tran_low_t * dqcoeff_ptr,const int16_t * dequant_ptr,uint16_t * eob_ptr,const struct ScanOrder * const scan_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043888"></a>

## vpx_sad16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6306 · prototype

```
unsigned int vpx_sad16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043889"></a>

## vpx_sad16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6310 · prototype

```
unsigned int vpx_sad16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043890"></a>

## vpx_sad16x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6316 · prototype

```
unsigned int vpx_sad16x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043891"></a>

## vpx_sad16x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6321 · prototype

```
unsigned int vpx_sad16x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043892"></a>

## vpx_sad16x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6328 · prototype

```
void vpx_sad16x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043893"></a>

## vpx_sad16x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6333 · prototype

```
void vpx_sad16x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043894"></a>

## vpx_sad16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6340 · prototype

```
unsigned int vpx_sad16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043895"></a>

## vpx_sad16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6344 · prototype

```
unsigned int vpx_sad16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043896"></a>

## vpx_sad16x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6350 · prototype

```
unsigned int vpx_sad16x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043897"></a>

## vpx_sad16x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6355 · prototype

```
unsigned int vpx_sad16x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043898"></a>

## vpx_sad16x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6362 · prototype

```
void vpx_sad16x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043899"></a>

## vpx_sad16x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6367 · prototype

```
void vpx_sad16x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043900"></a>

## vpx_sad16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6374 · prototype

```
unsigned int vpx_sad16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043901"></a>

## vpx_sad16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6378 · prototype

```
unsigned int vpx_sad16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043902"></a>

## vpx_sad16x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6384 · prototype

```
unsigned int vpx_sad16x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043903"></a>

## vpx_sad16x8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6389 · prototype

```
unsigned int vpx_sad16x8_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043904"></a>

## vpx_sad16x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6396 · prototype

```
void vpx_sad16x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043905"></a>

## vpx_sad16x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6401 · prototype

```
void vpx_sad16x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043906"></a>

## vpx_sad32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6408 · prototype

```
unsigned int vpx_sad32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043907"></a>

## vpx_sad32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6412 · prototype

```
unsigned int vpx_sad32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043908"></a>

## vpx_sad32x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6416 · prototype

```
unsigned int vpx_sad32x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043909"></a>

## vpx_sad32x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6425 · prototype

```
unsigned int vpx_sad32x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043910"></a>

## vpx_sad32x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6430 · prototype

```
unsigned int vpx_sad32x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043911"></a>

## vpx_sad32x16_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6435 · prototype

```
unsigned int vpx_sad32x16_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043912"></a>

## vpx_sad32x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6446 · prototype

```
void vpx_sad32x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043913"></a>

## vpx_sad32x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6451 · prototype

```
void vpx_sad32x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043914"></a>

## vpx_sad32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6458 · prototype

```
unsigned int vpx_sad32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043915"></a>

## vpx_sad32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6462 · prototype

```
unsigned int vpx_sad32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043916"></a>

## vpx_sad32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6466 · prototype

```
unsigned int vpx_sad32x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043917"></a>

## vpx_sad32x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6475 · prototype

```
unsigned int vpx_sad32x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043918"></a>

## vpx_sad32x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6480 · prototype

```
unsigned int vpx_sad32x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043919"></a>

## vpx_sad32x32_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6485 · prototype

```
unsigned int vpx_sad32x32_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043920"></a>

## vpx_sad32x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6496 · prototype

```
void vpx_sad32x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043921"></a>

## vpx_sad32x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6501 · prototype

```
void vpx_sad32x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043922"></a>

## vpx_sad32x32x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6506 · prototype

```
void vpx_sad32x32x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043923"></a>

## vpx_sad32x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6517 · prototype

```
unsigned int vpx_sad32x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043924"></a>

## vpx_sad32x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6521 · prototype

```
unsigned int vpx_sad32x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043925"></a>

## vpx_sad32x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6525 · prototype

```
unsigned int vpx_sad32x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043926"></a>

## vpx_sad32x64_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6534 · prototype

```
unsigned int vpx_sad32x64_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043927"></a>

## vpx_sad32x64_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6539 · prototype

```
unsigned int vpx_sad32x64_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043928"></a>

## vpx_sad32x64_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6544 · prototype

```
unsigned int vpx_sad32x64_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043929"></a>

## vpx_sad32x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6555 · prototype

```
void vpx_sad32x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043930"></a>

## vpx_sad32x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6560 · prototype

```
void vpx_sad32x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043931"></a>

## vpx_sad4x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6567 · prototype

```
unsigned int vpx_sad4x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043932"></a>

## vpx_sad4x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6571 · prototype

```
unsigned int vpx_sad4x4_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043933"></a>

## vpx_sad4x4_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6577 · prototype

```
unsigned int vpx_sad4x4_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043934"></a>

## vpx_sad4x4_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6582 · prototype

```
unsigned int vpx_sad4x4_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043935"></a>

## vpx_sad4x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6589 · prototype

```
void vpx_sad4x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043936"></a>

## vpx_sad4x4x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6594 · prototype

```
void vpx_sad4x4x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043937"></a>

## vpx_sad4x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6601 · prototype

```
unsigned int vpx_sad4x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043938"></a>

## vpx_sad4x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6605 · prototype

```
unsigned int vpx_sad4x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043939"></a>

## vpx_sad4x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6611 · prototype

```
unsigned int vpx_sad4x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043940"></a>

## vpx_sad4x8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6616 · prototype

```
unsigned int vpx_sad4x8_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043941"></a>

## vpx_sad4x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6623 · prototype

```
void vpx_sad4x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043942"></a>

## vpx_sad4x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6628 · prototype

```
void vpx_sad4x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043943"></a>

## vpx_sad64x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6635 · prototype

```
unsigned int vpx_sad64x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043944"></a>

## vpx_sad64x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6639 · prototype

```
unsigned int vpx_sad64x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043945"></a>

## vpx_sad64x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6643 · prototype

```
unsigned int vpx_sad64x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043946"></a>

## vpx_sad64x32_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6652 · prototype

```
unsigned int vpx_sad64x32_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043947"></a>

## vpx_sad64x32_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6657 · prototype

```
unsigned int vpx_sad64x32_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043948"></a>

## vpx_sad64x32_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6662 · prototype

```
unsigned int vpx_sad64x32_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043949"></a>

## vpx_sad64x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6673 · prototype

```
void vpx_sad64x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043950"></a>

## vpx_sad64x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6678 · prototype

```
void vpx_sad64x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043951"></a>

## vpx_sad64x64_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6685 · prototype

```
unsigned int vpx_sad64x64_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043952"></a>

## vpx_sad64x64_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6689 · prototype

```
unsigned int vpx_sad64x64_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043953"></a>

## vpx_sad64x64_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6693 · prototype

```
unsigned int vpx_sad64x64_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043954"></a>

## vpx_sad64x64_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6702 · prototype

```
unsigned int vpx_sad64x64_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043955"></a>

## vpx_sad64x64_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6707 · prototype

```
unsigned int vpx_sad64x64_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043956"></a>

## vpx_sad64x64_avg_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6712 · prototype

```
unsigned int vpx_sad64x64_avg_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043957"></a>

## vpx_sad64x64x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6723 · prototype

```
void vpx_sad64x64x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043958"></a>

## vpx_sad64x64x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6728 · prototype

```
void vpx_sad64x64x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043959"></a>

## vpx_sad64x64x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6733 · prototype

```
void vpx_sad64x64x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043960"></a>

## vpx_sad8x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6744 · prototype

```
unsigned int vpx_sad8x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043961"></a>

## vpx_sad8x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6748 · prototype

```
unsigned int vpx_sad8x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043962"></a>

## vpx_sad8x16_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6754 · prototype

```
unsigned int vpx_sad8x16_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043963"></a>

## vpx_sad8x16_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6759 · prototype

```
unsigned int vpx_sad8x16_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043964"></a>

## vpx_sad8x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6766 · prototype

```
void vpx_sad8x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043965"></a>

## vpx_sad8x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6771 · prototype

```
void vpx_sad8x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043966"></a>

## vpx_sad8x4_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6778 · prototype

```
unsigned int vpx_sad8x4_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043967"></a>

## vpx_sad8x4_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6782 · prototype

```
unsigned int vpx_sad8x4_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043968"></a>

## vpx_sad8x4_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6788 · prototype

```
unsigned int vpx_sad8x4_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043969"></a>

## vpx_sad8x4_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6793 · prototype

```
unsigned int vpx_sad8x4_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043970"></a>

## vpx_sad8x4x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6800 · prototype

```
void vpx_sad8x4x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043971"></a>

## vpx_sad8x4x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6805 · prototype

```
void vpx_sad8x4x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043972"></a>

## vpx_sad8x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6812 · prototype

```
unsigned int vpx_sad8x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043973"></a>

## vpx_sad8x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6816 · prototype

```
unsigned int vpx_sad8x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043974"></a>

## vpx_sad8x8_avg_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6822 · prototype

```
unsigned int vpx_sad8x8_avg_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043975"></a>

## vpx_sad8x8_avg_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6827 · prototype

```
unsigned int vpx_sad8x8_avg_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043976"></a>

## vpx_sad8x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6834 · prototype

```
void vpx_sad8x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043977"></a>

## vpx_sad8x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6839 · prototype

```
void vpx_sad8x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043978"></a>

## vpx_sad_skip_16x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6846 · prototype

```
unsigned int vpx_sad_skip_16x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043979"></a>

## vpx_sad_skip_16x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6850 · prototype

```
unsigned int vpx_sad_skip_16x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043980"></a>

## vpx_sad_skip_16x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6856 · prototype

```
void vpx_sad_skip_16x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043981"></a>

## vpx_sad_skip_16x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6861 · prototype

```
void vpx_sad_skip_16x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043982"></a>

## vpx_sad_skip_16x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6868 · prototype

```
unsigned int vpx_sad_skip_16x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043983"></a>

## vpx_sad_skip_16x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6872 · prototype

```
unsigned int vpx_sad_skip_16x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043984"></a>

## vpx_sad_skip_16x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6878 · prototype

```
void vpx_sad_skip_16x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043985"></a>

## vpx_sad_skip_16x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6883 · prototype

```
void vpx_sad_skip_16x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043986"></a>

## vpx_sad_skip_16x8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6890 · prototype

```
unsigned int vpx_sad_skip_16x8_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043987"></a>

## vpx_sad_skip_16x8_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6894 · prototype

```
unsigned int vpx_sad_skip_16x8_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043988"></a>

## vpx_sad_skip_16x8x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6900 · prototype

```
void vpx_sad_skip_16x8x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043989"></a>

## vpx_sad_skip_16x8x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6905 · prototype

```
void vpx_sad_skip_16x8x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043990"></a>

## vpx_sad_skip_32x16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6912 · prototype

```
unsigned int vpx_sad_skip_32x16_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043991"></a>

## vpx_sad_skip_32x16_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6916 · prototype

```
unsigned int vpx_sad_skip_32x16_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043992"></a>

## vpx_sad_skip_32x16_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6920 · prototype

```
unsigned int vpx_sad_skip_32x16_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043993"></a>

## vpx_sad_skip_32x16x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6929 · prototype

```
void vpx_sad_skip_32x16x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043994"></a>

## vpx_sad_skip_32x16x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6934 · prototype

```
void vpx_sad_skip_32x16x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043995"></a>

## vpx_sad_skip_32x16x4d_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6939 · prototype

```
void vpx_sad_skip_32x16x4d_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2043996"></a>

## vpx_sad_skip_32x32_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6950 · prototype

```
unsigned int vpx_sad_skip_32x32_c(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043997"></a>

## vpx_sad_skip_32x32_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6954 · prototype

```
unsigned int vpx_sad_skip_32x32_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043998"></a>

## vpx_sad_skip_32x32_avx2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6958 · prototype

```
unsigned int vpx_sad_skip_32x32_avx2(const uint8_t * src_ptr,int src_stride,const uint8_t * ref_ptr,int ref_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2043999"></a>

## vpx_sad_skip_32x32x4d_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6967 · prototype

```
void vpx_sad_skip_32x32x4d_c(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2044000"></a>

## vpx_sad_skip_32x32x4d_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/config/win/x64/vpx_dsp_rtcd.h, строка 6972 · prototype

```
void vpx_sad_skip_32x32x4d_sse2(const uint8_t * src_ptr,int src_stride,const uint8_t * const ref_array[4],int ref_stride,uint32_t sad_array[4])
```

Реализация для этой записи пока не установлена.

