# Записи 2048001–2049000

[По модулям](README.md) · [Предыдущий том](symbols-2048.md) · [Следующий том](symbols-2050.md)

<a id="sym-2048001"></a>

## vp8_initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 245 · prototype

```
void vp8_initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2048002"></a>

## vp8_create_compressor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 247 · prototype

```
struct:VP8_COMP * vp8_create_compressor(const VP8_CONFIG * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048003"></a>

## vp8_remove_compressor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 248 · prototype

```
void vp8_remove_compressor(struct VP8_COMP ** comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048004"></a>

## vp8_init_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 250 · prototype

```
void vp8_init_config(struct VP8_COMP * onyx,VP8_CONFIG * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048005"></a>

## vp8_change_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 251 · prototype

```
void vp8_change_config(struct VP8_COMP * cpi,const VP8_CONFIG * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048006"></a>

## vp8_receive_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 253 · prototype

```
int vp8_receive_raw_frame(struct VP8_COMP * cpi,unsigned int frame_flags,YV12_BUFFER_CONFIG * sd,int64_t time_stamp,int64_t end_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048007"></a>

## vp8_get_compressed_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 256 · prototype

```
int vp8_get_compressed_data(struct VP8_COMP * cpi,unsigned int * frame_flags,size_t * size,unsigned char * dest,unsigned char * dest_end,int64_t * time_stamp,int64_t * time_end,int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048008"></a>

## vp8_get_preview_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 260 · prototype

```
int vp8_get_preview_raw_frame(struct VP8_COMP * cpi,YV12_BUFFER_CONFIG * dest,vp8_ppflags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048009"></a>

## vp8_use_as_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 263 · prototype

```
int vp8_use_as_reference(struct VP8_COMP * cpi,int ref_frame_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048010"></a>

## vp8_update_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 264 · prototype

```
int vp8_update_reference(struct VP8_COMP * cpi,int ref_frame_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048011"></a>

## vp8_get_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 265 · prototype

```
int vp8_get_reference(struct VP8_COMP * cpi,enum vpx_ref_frame_type ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048012"></a>

## vp8_set_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 268 · prototype

```
int vp8_set_reference(struct VP8_COMP * cpi,enum vpx_ref_frame_type ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048013"></a>

## vp8_update_entropy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 271 · prototype

```
int vp8_update_entropy(struct VP8_COMP * cpi,int update)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048014"></a>

## vp8_set_roimap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 272 · prototype

```
int vp8_set_roimap(struct VP8_COMP * cpi,unsigned char * map,unsigned int rows,unsigned int cols,int delta_q[4],int delta_lf[4],unsigned int threshold[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048015"></a>

## vp8_set_active_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 275 · prototype

```
int vp8_set_active_map(struct VP8_COMP * cpi,unsigned char * map,unsigned int rows,unsigned int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048016"></a>

## vp8_set_internal_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 277 · prototype

```
int vp8_set_internal_size(struct VP8_COMP * cpi,VPX_SCALING_MODE horiz_mode,VPX_SCALING_MODE vert_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048017"></a>

## vp8_get_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyx.h, строка 279 · prototype

```
int vp8_get_quantizer(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048018"></a>

## vp8dx_initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 38 · prototype

```
void vp8dx_initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048019"></a>

## vp8dx_set_setting

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 40 · prototype

```
void vp8dx_set_setting(struct VP8D_COMP * comp,VP8D_SETTING oxst,int x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048020"></a>

## vp8dx_get_setting

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 42 · prototype

```
int vp8dx_get_setting(struct VP8D_COMP * comp,VP8D_SETTING oxst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048021"></a>

## vp8dx_receive_compressed_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 44 · prototype

```
int vp8dx_receive_compressed_data(struct VP8D_COMP * pbi,int64_t time_stamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048022"></a>

## vp8dx_get_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 45 · prototype

```
int vp8dx_get_raw_frame(struct VP8D_COMP * pbi,YV12_BUFFER_CONFIG * sd,int64_t * time_stamp,int64_t * time_end_stamp,vp8_ppflags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048023"></a>

## vp8dx_references_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 48 · prototype

```
int vp8dx_references_buffer(struct VP8Common * oci,int ref_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048024"></a>

## vp8dx_get_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 50 · prototype

```
vpx_codec_err_t vp8dx_get_reference(struct VP8D_COMP * pbi,enum vpx_ref_frame_type ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048025"></a>

## vp8dx_set_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 53 · prototype

```
vpx_codec_err_t vp8dx_set_reference(struct VP8D_COMP * pbi,enum vpx_ref_frame_type ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048026"></a>

## vp8dx_get_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/onyxd.h, строка 56 · prototype

```
int vp8dx_get_quantizer(const struct VP8D_COMP * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048027"></a>

## vp8_post_proc_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/postproc.h, строка 29 · prototype

```
int vp8_post_proc_frame(struct VP8Common * oci,YV12_BUFFER_CONFIG * dest,vp8_ppflags_t * ppflags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048028"></a>

## vp8_de_noise

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/postproc.h, строка 32 · prototype

```
void vp8_de_noise(struct VP8Common * cm,YV12_BUFFER_CONFIG * source,int q,int uvfilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048029"></a>

## vp8_deblock

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/postproc.h, строка 35 · prototype

```
void vp8_deblock(struct VP8Common * cm,YV12_BUFFER_CONFIG * source,YV12_BUFFER_CONFIG * post,int q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048030"></a>

## vp8_multiframe_quality_enhance

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/postproc.h, строка 40 · prototype

```
void vp8_multiframe_quality_enhance(struct VP8Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048031"></a>

## vp8_ac_yquant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 22 · prototype

```
int vp8_ac_yquant(int QIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048032"></a>

## vp8_dc_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 23 · prototype

```
int vp8_dc_quant(int QIndex,int Delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048033"></a>

## vp8_dc2quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 24 · prototype

```
int vp8_dc2quant(int QIndex,int Delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048034"></a>

## vp8_ac2quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 25 · prototype

```
int vp8_ac2quant(int QIndex,int Delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048035"></a>

## vp8_dc_uv_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 26 · prototype

```
int vp8_dc_uv_quant(int QIndex,int Delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048036"></a>

## vp8_ac_uv_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/quant_common.h, строка 27 · prototype

```
int vp8_ac_uv_quant(int QIndex,int Delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048037"></a>

## vp8_build_inter_predictors_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 18 · prototype

```
void vp8_build_inter_predictors_mb(MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048038"></a>

## vp8_build_inter16x16_predictors_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 19 · prototype

```
void vp8_build_inter16x16_predictors_mb(MACROBLOCKD * x,unsigned char * dst_y,unsigned char * dst_u,unsigned char * dst_v,int dst_ystride,int dst_uvstride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048039"></a>

## vp8_build_inter16x16_predictors_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 24 · prototype

```
void vp8_build_inter16x16_predictors_mby(MACROBLOCKD * x,unsigned char * dst_y,int dst_ystride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048040"></a>

## vp8_build_inter_predictors_b

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 26 · prototype

```
void vp8_build_inter_predictors_b(BLOCKD * d,int pitch,unsigned char * base_pre,int pre_stride,vp8_subpix_fn_t sppf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048041"></a>

## vp8_build_inter16x16_predictors_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 29 · prototype

```
void vp8_build_inter16x16_predictors_mbuv(MACROBLOCKD * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048042"></a>

## vp8_build_inter4x4_predictors_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconinter.h, строка 30 · prototype

```
void vp8_build_inter4x4_predictors_mbuv(MACROBLOCKD * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048043"></a>

## vp8_build_intra_predictors_mby_s

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra.h, строка 20 · prototype

```
void vp8_build_intra_predictors_mby_s(MACROBLOCKD * x,unsigned char * yabove_row,unsigned char * yleft,int left_stride,unsigned char * ypred_ptr,int y_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048044"></a>

## vp8_build_intra_predictors_mbuv_s

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra.h, строка 24 · prototype

```
void vp8_build_intra_predictors_mbuv_s(MACROBLOCKD * x,unsigned char * uabove_row,unsigned char * vabove_row,unsigned char * uleft,unsigned char * vleft,int left_stride,unsigned char * upred_ptr,unsigned char * vpred_ptr,int pred_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048045"></a>

## vp8_init_intra_predictors

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra.h, строка 29 · prototype

```
void vp8_init_intra_predictors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048046"></a>

## intra_prediction_down_copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra4x4.h, строка 19 · function

```
INLINE void intra_prediction_down_copy(MACROBLOCKD * xd,unsigned char * above_right_src)
```

AST · строки 19–32

```
21 Объявляет — int dst_stride = xd->dst.y_stride;
22 Объявляет — unsigned char *above_right_dst = xd->dst.y_buffer - dst_stride + 16;
24 Объявляет — unsigned int *src_ptr = (unsigned int *)above_right_src;
25 Объявляет — unsigned int *dst_ptr0 = (unsigned int *)(above_right_dst + 4 * dst_stride);
26 Объявляет — unsigned int *dst_ptr1 = (unsigned int *)(above_right_dst + 8 * dst_stride);
27 Объявляет — unsigned int *dst_ptr2 = (unsigned int *)(above_right_dst + 12 * dst_stride);
29 Записывает в *dst_ptr0 значение *src_ptr
30 Записывает в *dst_ptr1 значение *src_ptr
31 Записывает в *dst_ptr2 значение *src_ptr
```

<a id="sym-2048047"></a>

## vp8_intra4x4_predict

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra4x4.h, строка 34 · prototype

```
void vp8_intra4x4_predict(unsigned char * above,unsigned char * yleft,int left_stride,B_PREDICTION_MODE b_mode,unsigned char * dst,int dst_stride,unsigned char top_left)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048048"></a>

## vp8_init_intra4x4_predictors_internal

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/reconintra4x4.h, строка 39 · prototype

```
void vp8_init_intra4x4_predictors_internal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048049"></a>

## vp8_setup_intra_recon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/setupintrarecon.h, строка 20 · prototype

```
void vp8_setup_intra_recon(YV12_BUFFER_CONFIG * ybf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048050"></a>

## vp8_setup_intra_recon_top_line

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/setupintrarecon.h, строка 21 · prototype

```
void vp8_setup_intra_recon_top_line(YV12_BUFFER_CONFIG * ybf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048051"></a>

## setup_intra_recon_left

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/setupintrarecon.h, строка 23 · function

```
INLINE void setup_intra_recon_left(unsigned char * y_buffer,unsigned char * u_buffer,unsigned char * v_buffer,int y_stride,int uv_stride)
```

AST · строки 23–34

```
27 Объявляет — int i;
29 Цикл — for (i = 0; i < 16; ++i)
29   Записывает в y_buffer[y_stride * i] значение (unsigned char)129
31 Цикл — for (i = 0; i < 8; ++i)
31   Записывает в u_buffer[uv_stride * i] значение (unsigned char)129
33 Цикл — for (i = 0; i < 8; ++i)
33   Записывает в v_buffer[uv_stride * i] значение (unsigned char)129
```

<a id="sym-2048052"></a>

## vp8_swap_yv12_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/swapyv12buffer.h, строка 20 · prototype

```
void vp8_swap_yv12_buffer(YV12_BUFFER_CONFIG * new_frame,YV12_BUFFER_CONFIG * last_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048053"></a>

## vp8_machine_specific_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/systemdependent.h, строка 21 · prototype

```
void vp8_machine_specific_config(struct VP8Common *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048054"></a>

## vp8_atomic_spin_wait

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/threading.h, строка 207 · function

```
INLINE void vp8_atomic_spin_wait(int mb_col,const vpx_atomic_int * last_row_current_mb_col,const int nsync)
```

AST · строки 207–214

```
210 Цикл с условием — while (mb_col > (vpx_atomic_load_acquire(last_row_current_mb_col) - nsync))
211   Вызывает x86_pause_hint()
212   Вызывает thread_sleep(0)
```

<a id="sym-2048055"></a>

## vp8_tokens_from_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/treecoder.h, строка 53 · prototype

```
void vp8_tokens_from_tree(struct vp8_token_struct *,vp8_tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048056"></a>

## vp8_tokens_from_tree_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/treecoder.h, строка 54 · prototype

```
void vp8_tokens_from_tree_offset(struct vp8_token_struct *,vp8_tree,int offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048057"></a>

## vp8_tree_probs_from_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/treecoder.h, строка 62 · prototype

```
void vp8_tree_probs_from_distribution(int n,vp8_token tok[],vp8_tree tree,vp8_prob probs[],unsigned int branch_ct[][2],const unsigned int num_events[],unsigned int Pfactor,int Round)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048058"></a>

## vp8bc_tree_probs_from_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/treecoder.h, строка 71 · prototype

```
void vp8bc_tree_probs_from_distribution(int n,vp8_token tok[],vp8_tree tree,vp8_prob probs[],unsigned int branch_ct[][2],const unsigned int num_events[],c_bool_coder_spec * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048059"></a>

## vp8_compute_skin_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/vp8_skin_detection.h, строка 33 · prototype

```
int vp8_compute_skin_block(const uint8_t * y,const uint8_t * u,const uint8_t * v,int stride,int strideuv,SKIN_DETECTION_BLOCK_SIZE bsize,int consec_zeromv,int curr_motion_magn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048060"></a>

## vp8_compute_skin_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/common/vp8_skin_detection.h, строка 40 · prototype

```
void vp8_compute_skin_map(struct VP8_COMP * const cpi,FILE * yuv_skinmap_file)
```

Комментарий исходника

```
For viewing skin map on input source.
```

<a id="sym-2048061"></a>

## vp8dx_start_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/dboolhuff.h, строка 48 · prototype

```
int vp8dx_start_decode(BOOL_DECODER * br,const unsigned char * source,unsigned int source_sz,vpx_decrypt_cb decrypt_cb,void * decrypt_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048062"></a>

## vp8dx_bool_decoder_fill

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/dboolhuff.h, строка 52 · prototype

```
void vp8dx_bool_decoder_fill(BOOL_DECODER * br)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 65](symbols-2049.md#sym-2048063)

<a id="sym-2048063"></a>

## vp8dx_decode_bool

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/dboolhuff.h, строка 54 · function

```
VPX_NO_UNSIGNED_SHIFT_CHECK int vp8dx_decode_bool(BOOL_DECODER * br,int probability)
```

AST · строки 54–91

```
56 Объявляет — unsigned int bit = 0;
57 Объявляет — VP8_BD_VALUE value;
58 Объявляет — unsigned int split;
59 Объявляет — VP8_BD_VALUE bigsplit;
60 Объявляет — int count;
61 Объявляет — unsigned int range;
63 Записывает в split значение 1 + (((br->range - 1) * probability) >> 8)
65 Если (br->count < 0)
65   Вызывает vp8dx_bool_decoder_fill(br)
67 Записывает в value значение br->value
68 Записывает в count значение br->count
70 Записывает в bigsplit значение (VP8_BD_VALUE)split << (VP8_BD_VALUE_SIZE - 8)
72 Записывает в range значение split
74 Если (value >= bigsplit)
75   Записывает в range значение br->range - split
76   Записывает в value значение value - bigsplit
77   Записывает в bit значение 1
81 Объявляет — const unsigned char shift = vp8_norm[(unsigned char)range];
82 Обновляет range операцией <<= с shift
83 Обновляет value операцией <<= с shift
84 Обновляет count операцией -= с shift
86 Записывает в br->value значение value
87 Записывает в br->count значение count
88 Записывает в br->range значение range
90 Возвращает bit
```

<a id="sym-2048064"></a>

## vp8_decode_value

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/dboolhuff.h, строка 93 · function

```
INLINE int vp8_decode_value(BOOL_DECODER * br,int bits)
```

AST · строки 93–102

```
94 Объявляет — int z = 0;
95 Объявляет — int bit;
97 Цикл — for (bit = bits - 1; bit >= 0; bit--)
98   Обновляет z операцией |= с (vp8dx_decode_bool(br, 0x80) << bit)
101 Возвращает z
```

<a id="sym-2048065"></a>

## vp8dx_bool_error

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/dboolhuff.h, строка 104 · function

```
INLINE int vp8dx_bool_error(BOOL_DECODER * br)
```

AST · строки 104–126

```
117 Если ((br->count > VP8_BD_VALUE_SIZE) && (br->count < VP8_LOTS_OF_BITS))
121   Возвращает 1
125 Возвращает 0
```

<a id="sym-2048066"></a>

## vp8_decode_mode_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decodemv.h, строка 20 · prototype

```
void vp8_decode_mode_mvs(VP8D_COMP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048067"></a>

## vp8mt_decode_mb_rows

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decoderthreading.h, строка 19 · prototype

```
int vp8mt_decode_mb_rows(VP8D_COMP * pbi,MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048068"></a>

## vp8_decoder_remove_threads

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decoderthreading.h, строка 20 · prototype

```
void vp8_decoder_remove_threads(VP8D_COMP * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048069"></a>

## vp8_decoder_create_threads

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decoderthreading.h, строка 21 · prototype

```
void vp8_decoder_create_threads(VP8D_COMP * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048070"></a>

## vp8mt_alloc_temp_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decoderthreading.h, строка 22 · prototype

```
void vp8mt_alloc_temp_buffers(VP8D_COMP * pbi,int width,int prev_mb_rows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048071"></a>

## vp8mt_de_alloc_temp_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/decoderthreading.h, строка 23 · prototype

```
void vp8mt_de_alloc_temp_buffers(VP8D_COMP * pbi,int mb_rows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048072"></a>

## vp8_reset_mb_tokens_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/detokenize.h, строка 20 · prototype

```
void vp8_reset_mb_tokens_context(MACROBLOCKD * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048073"></a>

## vp8_decode_mb_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/detokenize.h, строка 21 · prototype

```
int vp8_decode_mb_tokens(VP8D_COMP *,MACROBLOCKD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048074"></a>

## vp8_alloc_overlap_lists

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/error_concealment.h, строка 22 · prototype

```
int vp8_alloc_overlap_lists(VP8D_COMP * pbi)
```

Комментарий исходника

```
Allocate memory for the overlap lists
```

<a id="sym-2048075"></a>

## vp8_de_alloc_overlap_lists

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/error_concealment.h, строка 25 · prototype

```
void vp8_de_alloc_overlap_lists(VP8D_COMP * pbi)
```

Комментарий исходника

```
Deallocate the overlap lists
```

<a id="sym-2048076"></a>

## vp8_estimate_missing_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/error_concealment.h, строка 28 · prototype

```
void vp8_estimate_missing_mvs(VP8D_COMP * pbi)
```

Комментарий исходника

```
Estimate all missing motion vectors.
```

<a id="sym-2048077"></a>

## vp8_interpolate_motion

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/error_concealment.h, строка 34 · prototype

```
void vp8_interpolate_motion(MACROBLOCKD * mb,int mb_row,int mb_col,int mb_rows,int mb_cols)
```

Комментарий исходника

```
Interpolates all motion vectors for a macroblock mb at position
(mb_row, mb_col).
```

<a id="sym-2048078"></a>

## vp8cx_init_de_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/onyxd_int.h, строка 131 · prototype

```
void vp8cx_init_de_quantizer(VP8D_COMP * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048079"></a>

## vp8_mb_init_dequantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/onyxd_int.h, строка 132 · prototype

```
void vp8_mb_init_dequantizer(VP8D_COMP * pbi,MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048080"></a>

## vp8_decode_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/onyxd_int.h, строка 133 · prototype

```
int vp8_decode_frame(VP8D_COMP * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048081"></a>

## vp8_create_decoder_instances

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/onyxd_int.h, строка 135 · prototype

```
int vp8_create_decoder_instances(struct frame_buffers * fb,VP8D_CONFIG * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048082"></a>

## vp8_remove_decoder_instances

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/onyxd_int.h, строка 136 · prototype

```
int vp8_remove_decoder_instances(struct frame_buffers * fb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048083"></a>

## vp8_treed_read

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/decoder/treereader.h, строка 30 · function

```
INLINE int vp8_treed_read(vp8_reader * const r,vp8_tree t,const vp8_prob * const p)
```

AST · строки 30–39

```
33 Объявляет — vp8_tree_index i = 0;
35 Цикл с условием — while ((i = t[i + vp8_read(r, p[i >> 1])]) > 0)
38 Возвращает -i
```

<a id="sym-2048084"></a>

## vp8_pack_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/bitstream.h, строка 21 · prototype

```
void vp8_pack_tokens(vp8_writer * w,const TOKENEXTRA * p,int xcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048085"></a>

## vp8_convert_rfct_to_prob

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/bitstream.h, строка 22 · prototype

```
void vp8_convert_rfct_to_prob(struct VP8_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048086"></a>

## vp8_calc_ref_frame_costs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/bitstream.h, строка 23 · prototype

```
void vp8_calc_ref_frame_costs(int * ref_frame_cost,int prob_intra,int prob_last,int prob_garf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048087"></a>

## vp8_estimate_entropy_savings

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/bitstream.h, строка 25 · prototype

```
int vp8_estimate_entropy_savings(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048088"></a>

## vp8_update_coef_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/bitstream.h, строка 26 · prototype

```
void vp8_update_coef_probs(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048089"></a>

## vp8_start_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/boolhuff.h, строка 38 · prototype

```
void vp8_start_encode(BOOL_CODER * bc,unsigned char * source,unsigned char * source_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048090"></a>

## vp8_encode_value

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/boolhuff.h, строка 41 · prototype

```
void vp8_encode_value(BOOL_CODER * bc,int data,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048091"></a>

## vp8_stop_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/boolhuff.h, строка 42 · prototype

```
void vp8_stop_encode(BOOL_CODER * bc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048092"></a>

## validate_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/boolhuff.h, строка 47 · function

```
int validate_buffer(const unsigned char * start,size_t len,const unsigned char * end,struct vpx_internal_error_info * error)
```

AST · строки 47–58

```
50 Если (start + len > start && start + len < end)
51   Возвращает 1
52 Иначе
53   Вызывает vpx_internal_error(error, VPX_CODEC_CORRUPT_FRAME, "Truncated packet or corrupt partition ")
57 Возвращает 0
```

<a id="sym-2048093"></a>

## vp8_encode_bool

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/boolhuff.h, строка 59 · function

```
void vp8_encode_bool(BOOL_CODER * bc,int bit,int probability)
```

AST · строки 59–106

```
60 Объявляет — unsigned int split;
61 Объявляет — int count = bc->count;
62 Объявляет — unsigned int range = bc->range;
63 Объявляет — unsigned int lowvalue = bc->lowvalue;
64 Объявляет — int shift;
66 Записывает в split значение 1 + (((range - 1) * probability) >> 8)
68 Записывает в range значение split
70 Если (bit)
71   Обновляет lowvalue операцией += с split
72   Записывает в range значение bc->range - split
75 Записывает в shift значение vp8_norm[range]
77 Обновляет range операцией <<= с shift
78 Обновляет count операцией += с shift
80 Если (count >= 0)
81   Объявляет — int offset = shift - count;
83   Если ((lowvalue << (offset - 1)) & 0x80000000)
84     Объявляет — int x = bc->pos - 1;
86     Цикл с условием — while (x >= 0 && bc->buffer[x] == 0xff)
87       Записывает в bc->buffer[x] значение (unsigned char)0
88       Операция — x--
91     Обновляет bc->buffer[x] операцией += с 1
94   Вызывает validate_buffer(bc->buffer + bc->pos, 1, bc->buffer_end, bc->error)
95   Записывает в bc->buffer[bc->pos++] значение (lowvalue >> (24 - offset) & 0xff)
97   Записывает в shift значение count
98   Записывает в lowvalue значение (int)(((uint64_t)lowvalue << offset) & 0xffffff)
99   Обновляет count операцией -= с 8
102 Обновляет lowvalue операцией <<= с shift
103 Записывает в bc->count значение count
104 Записывает в bc->lowvalue значение lowvalue
105 Записывает в bc->range значение range
```

<a id="sym-2048094"></a>

## vp8_denoiser_allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/denoising.h, строка 86 · prototype

```
int vp8_denoiser_allocate(VP8_DENOISER * denoiser,int width,int height,int num_mb_rows,int num_mb_cols,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048095"></a>

## vp8_denoiser_free

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/denoising.h, строка 89 · prototype

```
void vp8_denoiser_free(VP8_DENOISER * denoiser)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048096"></a>

## vp8_denoiser_set_parameters

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/denoising.h, строка 91 · prototype

```
void vp8_denoiser_set_parameters(VP8_DENOISER * denoiser,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048097"></a>

## vp8_denoiser_denoise_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/denoising.h, строка 93 · prototype

```
void vp8_denoiser_denoise_mb(VP8_DENOISER * denoiser,MACROBLOCK * x,unsigned int best_sse,unsigned int zero_mv_sse,int recon_yoffset,int recon_uvoffset,loop_filter_info_n * lfi_n,int mb_row,int mb_col,int block_index,int consec_zero_last)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048098"></a>

## vp8_activity_masking

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 22 · prototype

```
void vp8_activity_masking(struct VP8_COMP * cpi,MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048099"></a>

## vp8_build_block_offsets

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 24 · prototype

```
void vp8_build_block_offsets(struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048100"></a>

## vp8_setup_block_ptrs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 26 · prototype

```
void vp8_setup_block_ptrs(struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048101"></a>

## vp8_encode_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 28 · prototype

```
void vp8_encode_frame(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048102"></a>

## vp8cx_encode_inter_macroblock

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 30 · prototype

```
int vp8cx_encode_inter_macroblock(struct VP8_COMP * cpi,struct macroblock * x,TOKENEXTRA ** t,int recon_yoffset,int recon_uvoffset,int mb_row,int mb_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048103"></a>

## vp8cx_encode_intra_macroblock

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeframe.h, строка 34 · prototype

```
int vp8cx_encode_intra_macroblock(struct VP8_COMP * cpi,struct macroblock * x,TOKENEXTRA ** t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048104"></a>

## vp8_encode_intra

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeintra.h, строка 19 · prototype

```
int vp8_encode_intra(MACROBLOCK * x,int use_dc_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048105"></a>

## vp8_encode_intra16x16mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeintra.h, строка 20 · prototype

```
void vp8_encode_intra16x16mby(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048106"></a>

## vp8_encode_intra16x16mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeintra.h, строка 21 · prototype

```
void vp8_encode_intra16x16mbuv(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048107"></a>

## vp8_encode_intra4x4mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeintra.h, строка 22 · prototype

```
void vp8_encode_intra4x4mby(MACROBLOCK * mb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048108"></a>

## vp8_encode_intra4x4block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodeintra.h, строка 23 · prototype

```
void vp8_encode_intra4x4block(MACROBLOCK * x,int ib)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048109"></a>

## vp8_encode_inter16x16

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 19 · prototype

```
void vp8_encode_inter16x16(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048110"></a>

## vp8_subtract_b

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 21 · prototype

```
void vp8_subtract_b(BLOCK * be,BLOCKD * bd,int pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048111"></a>

## vp8_subtract_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 22 · prototype

```
void vp8_subtract_mbuv(short * diff,unsigned char * usrc,unsigned char * vsrc,int src_stride,unsigned char * upred,unsigned char * vpred,int pred_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048112"></a>

## vp8_subtract_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 25 · prototype

```
void vp8_subtract_mby(short * diff,unsigned char * src,int src_stride,unsigned char * pred,int pred_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048113"></a>

## vp8_build_dcblock

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 28 · prototype

```
void vp8_build_dcblock(MACROBLOCK * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048114"></a>

## vp8_transform_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 29 · prototype

```
void vp8_transform_mb(MACROBLOCK * mb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048115"></a>

## vp8_transform_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 30 · prototype

```
void vp8_transform_mbuv(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048116"></a>

## vp8_transform_intra_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 31 · prototype

```
void vp8_transform_intra_mby(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048117"></a>

## vp8_optimize_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 33 · prototype

```
void vp8_optimize_mby(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048118"></a>

## vp8_optimize_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 34 · prototype

```
void vp8_optimize_mbuv(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048119"></a>

## vp8_encode_inter16x16y

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemb.h, строка 35 · prototype

```
void vp8_encode_inter16x16y(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048120"></a>

## vp8_write_mvprobs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemv.h, строка 20 · prototype

```
void vp8_write_mvprobs(VP8_COMP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048121"></a>

## vp8_encode_motion_vector

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemv.h, строка 21 · prototype

```
void vp8_encode_motion_vector(vp8_writer *,const MV *,const MV_CONTEXT *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048122"></a>

## vp8_build_component_cost_table

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/encodemv.h, строка 22 · prototype

```
void vp8_build_component_cost_table(int * mvcost[2],const MV_CONTEXT * mvc,int mvc_flag[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048123"></a>

## vp8cx_init_mbrthread_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ethreading.h, строка 23 · prototype

```
void vp8cx_init_mbrthread_data(struct VP8_COMP * cpi,struct macroblock * x,MB_ROW_COMP * mbr_ei,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048124"></a>

## vp8cx_create_encoder_threads

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ethreading.h, строка 25 · prototype

```
int vp8cx_create_encoder_threads(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048125"></a>

## vp8cx_remove_encoder_threads

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ethreading.h, строка 26 · prototype

```
void vp8cx_remove_encoder_threads(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048126"></a>

## vp8_init_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 18 · prototype

```
void vp8_init_first_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048127"></a>

## vp8_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 19 · prototype

```
void vp8_first_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048128"></a>

## vp8_end_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 20 · prototype

```
void vp8_end_first_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048129"></a>

## vp8_init_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 22 · prototype

```
void vp8_init_second_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048130"></a>

## vp8_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 23 · prototype

```
void vp8_second_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048131"></a>

## vp8_end_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 24 · prototype

```
void vp8_end_second_pass(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048132"></a>

## vp8_firstpass_stats_sz

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/firstpass.h, строка 26 · prototype

```
size_t vp8_firstpass_stats_sz(unsigned int mb_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048133"></a>

## vp8_lookahead_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 35 · prototype

```
struct:lookahead_ctx * vp8_lookahead_init(unsigned int width,unsigned int height,unsigned int depth)
```

Комментарий исходника

```
\brief Initializes the lookahead stage

The lookahead stage is a queue of frame buffers on which some analysis
may be done when buffers are enqueued.
```

<a id="sym-2048134"></a>

## vp8_lookahead_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 42 · prototype

```
void vp8_lookahead_destroy(struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Destroys the lookahead stage
```

<a id="sym-2048135"></a>

## vp8_lookahead_push

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 59 · prototype

```
int vp8_lookahead_push(struct lookahead_ctx * ctx,YV12_BUFFER_CONFIG * src,int64_t ts_start,int64_t ts_end,unsigned int flags,unsigned char * active_map)
```

Комментарий исходника

```
\brief Enqueue a source buffer

This function will copy the source image into a new framebuffer with
the expected stride/border.

If active_map is non-NULL and there is only one frame in the queue, then copy
only active macroblocks.

\param[in] ctx         Pointer to the lookahead context
\param[in] src         Pointer to the image to enqueue
\param[in] ts_start    Timestamp for the start of this frame
\param[in] ts_end      Timestamp for the end of this frame
\param[in] flags       Flags set on this frame
\param[in] active_map  Map that specifies which macroblock is active
```

<a id="sym-2048136"></a>

## vp8_lookahead_pop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 74 · prototype

```
struct:lookahead_entry * vp8_lookahead_pop(struct lookahead_ctx * ctx,int drain)
```

Комментарий исходника

```
\brief Get the next source buffer to encode


\param[in] ctx       Pointer to the lookahead context
\param[in] drain     Flag indicating the buffer should be drained
                     (return a buffer regardless of the current queue depth)

\retval NULL, if drain set and queue is empty
\retval NULL, if drain not set and queue not of the configured depth
```

<a id="sym-2048137"></a>

## vp8_lookahead_peek

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 86 · prototype

```
struct:lookahead_entry * vp8_lookahead_peek(struct lookahead_ctx * ctx,unsigned int index,int direction)
```

Комментарий исходника

```
\brief Get a future source buffer to encode

\param[in] ctx       Pointer to the lookahead context
\param[in] index     Index of the frame to be returned, 0 == next frame

\retval NULL, if no buffer exists at the specified index
```

<a id="sym-2048138"></a>

## vp8_lookahead_depth

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/lookahead.h, строка 93 · prototype

```
unsigned int vp8_lookahead_depth(struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Get the number of frames currently in the lookahead queue

\param[in] ctx       Pointer to the lookahead context
```

<a id="sym-2048139"></a>

## vp8_mv_bit_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mcomp.h, строка 32 · prototype

```
int vp8_mv_bit_cost(int_mv * mv,int_mv * ref,int * mvcost[2],int Weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048140"></a>

## vp8_init_dsmotion_compensation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mcomp.h, строка 33 · prototype

```
void vp8_init_dsmotion_compensation(MACROBLOCK * x,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048141"></a>

## vp8_init3smotion_compensation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mcomp.h, строка 34 · prototype

```
void vp8_init3smotion_compensation(MACROBLOCK * x,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048142"></a>

## vp8_hex_search

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mcomp.h, строка 36 · prototype

```
int vp8_hex_search(MACROBLOCK * x,BLOCK * b,BLOCKD * d,int_mv * ref_mv,int_mv * best_mv,int search_param,int sad_per_bit,const vp8_variance_fn_ptr_t * vfp,int * mvsadcost[2],int_mv * center_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048143"></a>

## vp8_full_search_sad

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mcomp.h, строка 53 · prototype

```
int vp8_full_search_sad(MACROBLOCK * x,BLOCK * b,BLOCKD * d,int_mv * ref_mv,int sad_per_bit,int distance,vp8_variance_fn_ptr_t * fn_ptr,int * mvcost[2],int_mv * center_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048144"></a>

## vp8_init_mode_costs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/modecosts.h, строка 20 · prototype

```
void vp8_init_mode_costs(struct VP8_COMP * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048145"></a>

## vp8_cal_low_res_mb_cols

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mr_dissim.h, строка 19 · prototype

```
void vp8_cal_low_res_mb_cols(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048146"></a>

## vp8_cal_dissimilarity

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mr_dissim.h, строка 20 · prototype

```
void vp8_cal_dissimilarity(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048147"></a>

## vp8_store_drop_frame_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/mr_dissim.h, строка 21 · prototype

```
void vp8_store_drop_frame_info(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048148"></a>

## vp8_initialize_enc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 717 · prototype

```
void vp8_initialize_enc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048149"></a>

## vp8_alloc_compressor_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 719 · prototype

```
void vp8_alloc_compressor_data(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048150"></a>

## vp8_reverse_trans

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 720 · prototype

```
int vp8_reverse_trans(int x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048151"></a>

## vp8_reset_temporal_layer_change

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 721 · prototype

```
void vp8_reset_temporal_layer_change(VP8_COMP * cpi,const VP8_CONFIG * oxcf,const int prev_num_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048152"></a>

## vp8_init_temporal_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 723 · prototype

```
void vp8_init_temporal_layer_context(VP8_COMP * cpi,const VP8_CONFIG * oxcf,const int layer,double prev_layer_framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048153"></a>

## vp8_update_layer_contexts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 726 · prototype

```
void vp8_update_layer_contexts(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048154"></a>

## vp8_save_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 727 · prototype

```
void vp8_save_layer_context(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048155"></a>

## vp8_restore_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 728 · prototype

```
void vp8_restore_layer_context(VP8_COMP * cpi,const int layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048156"></a>

## vp8_new_framerate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 729 · prototype

```
void vp8_new_framerate(VP8_COMP * cpi,double framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048157"></a>

## vp8_loopfilter_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 730 · prototype

```
void vp8_loopfilter_frame(VP8_COMP * cpi,VP8_COMMON * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048158"></a>

## vp8_pack_bitstream

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 732 · prototype

```
void vp8_pack_bitstream(VP8_COMP * cpi,unsigned char * dest,unsigned char * dest_end,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048159"></a>

## vp8_tokenize_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 735 · prototype

```
void vp8_tokenize_mb(VP8_COMP *,MACROBLOCK *,TOKENEXTRA **)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048160"></a>

## vp8_set_speed_features

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 737 · prototype

```
void vp8_set_speed_features(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048161"></a>

## vp8_check_drop_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/onyx_int.h, строка 739 · prototype

```
int vp8_check_drop_buffer(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048162"></a>

## vp8_pick_inter_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/pickinter.h, строка 20 · prototype

```
void vp8_pick_inter_mode(VP8_COMP * cpi,MACROBLOCK * x,int recon_yoffset,int recon_uvoffset,int * returnrate,int * returndistortion,int * returnintra,int mb_row,int mb_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048163"></a>

## vp8_pick_intra_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/pickinter.h, строка 24 · prototype

```
void vp8_pick_intra_mode(MACROBLOCK * x,int * rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048164"></a>

## vp8_get_inter_mbpred_error

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/pickinter.h, строка 26 · prototype

```
int vp8_get_inter_mbpred_error(MACROBLOCK * mb,const vp8_variance_fn_ptr_t * vfp,unsigned int * sse,int_mv this_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048165"></a>

## vp8cx_pick_filter_level_fast

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/picklpf.h, строка 21 · prototype

```
void vp8cx_pick_filter_level_fast(struct yv12_buffer_config * sd,struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048166"></a>

## vp8cx_set_alt_lf_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/picklpf.h, строка 23 · prototype

```
void vp8cx_set_alt_lf_level(struct VP8_COMP * cpi,int filt_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048167"></a>

## vp8cx_pick_filter_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/picklpf.h, строка 24 · prototype

```
void vp8cx_pick_filter_level(struct yv12_buffer_config * sd,VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048168"></a>

## vp8_quantize_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 20 · prototype

```
void vp8_quantize_mb(struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048169"></a>

## vp8_quantize_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 21 · prototype

```
void vp8_quantize_mby(struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048170"></a>

## vp8_quantize_mbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 22 · prototype

```
void vp8_quantize_mbuv(struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048171"></a>

## vp8_set_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 23 · prototype

```
void vp8_set_quantizer(struct VP8_COMP * cpi,int Q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048172"></a>

## vp8cx_frame_init_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 24 · prototype

```
void vp8cx_frame_init_quantizer(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048173"></a>

## vp8_update_zbin_extra

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 25 · prototype

```
void vp8_update_zbin_extra(struct VP8_COMP * cpi,struct macroblock * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048174"></a>

## vp8cx_mb_init_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 26 · prototype

```
void vp8cx_mb_init_quantizer(struct VP8_COMP * cpi,struct macroblock * x,int ok_to_skip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048175"></a>

## vp8cx_init_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/quantize.h, строка 28 · prototype

```
void vp8cx_init_quantizer(struct VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048176"></a>

## vp8_save_coding_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 20 · prototype

```
void vp8_save_coding_context(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048177"></a>

## vp8_restore_coding_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 21 · prototype

```
void vp8_restore_coding_context(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048178"></a>

## vp8_setup_key_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 23 · prototype

```
void vp8_setup_key_frame(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048179"></a>

## vp8_update_rate_correction_factors

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 24 · prototype

```
void vp8_update_rate_correction_factors(VP8_COMP * cpi,int damp_var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048180"></a>

## vp8_regulate_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 25 · prototype

```
int vp8_regulate_q(VP8_COMP * cpi,int target_bits_per_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048181"></a>

## vp8_adjust_key_frame_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 26 · prototype

```
void vp8_adjust_key_frame_context(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048182"></a>

## vp8_compute_frame_size_bounds

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 27 · prototype

```
void vp8_compute_frame_size_bounds(VP8_COMP * cpi,int * frame_under_shoot_limit,int * frame_over_shoot_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048183"></a>

## vp8_pick_frame_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 32 · prototype

```
int vp8_pick_frame_size(VP8_COMP * cpi)
```

Комментарий исходника

```
return of 0 means drop frame
```

<a id="sym-2048184"></a>

## vp8_drop_encodedframe_overshoot

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/ratectrl.h, строка 34 · prototype

```
int vp8_drop_encodedframe_overshoot(VP8_COMP * cpi,int Q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048185"></a>

## vp8cx_initialize_me_consts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 22 · prototype

```
void vp8cx_initialize_me_consts(VP8_COMP * cpi,int QIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048186"></a>

## vp8_auto_select_speed

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 23 · prototype

```
void vp8_auto_select_speed(VP8_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048187"></a>

## insertsortmv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 25 · function

```
INLINE void insertsortmv(int arr[],int len)
```

AST · строки 25–41

```
26 Объявляет — int i, j, k;
28 Цикл — for (i = 1; i <= len - 1; ++i)
29   Цикл — for (j = 0; j < i; ++j)
30     Если (arr[j] > arr[i])
31       Объявляет — int temp;
33       Записывает в temp значение arr[i]
35       Цикл — for (k = i; k > j; k--)
35         Записывает в arr[k] значение arr[k - 1]
37       Записывает в arr[j] значение temp
```

<a id="sym-2048188"></a>

## insertsortsad

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 43 · function

```
INLINE void insertsortsad(int arr[],int idx[],int len)
```

AST · строки 43–64

```
44 Объявляет — int i, j, k;
46 Цикл — for (i = 1; i <= len - 1; ++i)
47   Цикл — for (j = 0; j < i; ++j)
48     Если (arr[j] > arr[i])
49       Объявляет — int temp, tempi;
51       Записывает в temp значение arr[i]
52       Записывает в tempi значение idx[i]
54       Цикл — for (k = i; k > j; k--)
55         Записывает в arr[k] значение arr[k - 1]
56         Записывает в idx[k] значение idx[k - 1]
59       Записывает в arr[j] значение temp
60       Записывает в idx[j] значение tempi
```

<a id="sym-2048189"></a>

## vp8_initialize_rd_consts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 66 · prototype

```
void vp8_initialize_rd_consts(VP8_COMP * cpi,MACROBLOCK * x,int Qvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048190"></a>

## vp8_rd_pick_inter_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 67 · prototype

```
void vp8_rd_pick_inter_mode(VP8_COMP * cpi,MACROBLOCK * x,int recon_yoffset,int recon_uvoffset,int * returnrate,int * returndistortion,int * returnintra,int mb_row,int mb_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048191"></a>

## vp8_rd_pick_intra_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 71 · prototype

```
void vp8_rd_pick_intra_mode(MACROBLOCK * x,int * rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048192"></a>

## get_plane_pointers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 73 · function

```
INLINE void get_plane_pointers(const YV12_BUFFER_CONFIG * fb,unsigned char * plane[3],unsigned int recon_yoffset,unsigned int recon_uvoffset)
```

AST · строки 73–80

```
77 Записывает в plane[0] значение fb->y_buffer + recon_yoffset
78 Записывает в plane[1] значение fb->u_buffer + recon_uvoffset
79 Записывает в plane[2] значение fb->v_buffer + recon_uvoffset
```

<a id="sym-2048193"></a>

## get_predictor_pointers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 82 · function

```
INLINE void get_predictor_pointers(const VP8_COMP * cpi,unsigned char * plane[4][3],unsigned int recon_yoffset,unsigned int recon_uvoffset)
```

AST · строки 82–100

```
86 Если (cpi->ref_frame_flags & VP8_LAST_FRAME)
87   Вызывает get_plane_pointers(&cpi->common.yv12_fb[cpi->common.lst_fb_idx], plane[LAST_FRAME], recon_yoffset, recon_uvoffset)
91 Если (cpi->ref_frame_flags & VP8_GOLD_FRAME)
92   Вызывает get_plane_pointers(&cpi->common.yv12_fb[cpi->common.gld_fb_idx], plane[GOLDEN_FRAME], recon_yoffset, recon_uvoffset)
96 Если (cpi->ref_frame_flags & VP8_ALTR_FRAME)
97   Вызывает get_plane_pointers(&cpi->common.yv12_fb[cpi->common.alt_fb_idx], plane[ALTREF_FRAME], recon_yoffset, recon_uvoffset)
```

<a id="sym-2048194"></a>

## get_reference_search_order

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 102 · function

```
INLINE void get_reference_search_order(const VP8_COMP * cpi,int ref_frame_map[4])
```

AST · строки 102–111

```
104 Объявляет — int i = 0;
106 Записывает в ref_frame_map[i++] значение INTRA_FRAME
107 Если (cpi->ref_frame_flags & VP8_LAST_FRAME)
107   Записывает в ref_frame_map[i++] значение LAST_FRAME
108 Если (cpi->ref_frame_flags & VP8_GOLD_FRAME)
108   Записывает в ref_frame_map[i++] значение GOLDEN_FRAME
109 Если (cpi->ref_frame_flags & VP8_ALTR_FRAME)
109   Записывает в ref_frame_map[i++] значение ALTREF_FRAME
110 Цикл — for (; i < 4; ++i)
110   Записывает в ref_frame_map[i] значение -1
```

<a id="sym-2048195"></a>

## vp8_mv_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 113 · prototype

```
void vp8_mv_pred(VP8_COMP * cpi,MACROBLOCKD * xd,const MODE_INFO * here,int_mv * mvp,int refframe,int * ref_frame_sign_bias,int * sr,int near_sadidx[])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048196"></a>

## vp8_cal_sad

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 116 · prototype

```
void vp8_cal_sad(VP8_COMP * cpi,MACROBLOCKD * xd,MACROBLOCK * x,int recon_yoffset,int near_sadidx[])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048197"></a>

## VP8_UVSSE

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 118 · prototype

```
int VP8_UVSSE(MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048198"></a>

## vp8_cost_mv_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 119 · prototype

```
int vp8_cost_mv_ref(MB_PREDICTION_MODE m,const int near_mv_ref_ct[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048199"></a>

## vp8_set_mbmode_and_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/rdopt.h, строка 120 · prototype

```
void vp8_set_mbmode_and_mvs(MACROBLOCK * x,MB_PREDICTION_MODE mb,int_mv * mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048200"></a>

## vp8_update_gf_usage_maps

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/segmentation.h, строка 22 · prototype

```
void vp8_update_gf_usage_maps(VP8_COMP * cpi,VP8_COMMON * cm,MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048201"></a>

## vp8_temporal_filter_prepare_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/temporal_filter.h, строка 20 · prototype

```
void vp8_temporal_filter_prepare_c(struct VP8_COMP * cpi,int distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048202"></a>

## vp8_tokenize_initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/tokenize.h, строка 21 · prototype

```
void vp8_tokenize_initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2048203"></a>

## rd_cost_mby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/tokenize.h, строка 35 · prototype

```
int rd_cost_mby(MACROBLOCKD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048204"></a>

## vp8_cost_branch

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 49 · function

```
INLINE unsigned int vp8_cost_branch(const unsigned int ct[2],vp8_prob p)
```

AST · строки 49–56

```
53 Возвращает (unsigned int)(((((uint64_t)ct[0]) * vp8_cost_zero(p)) + (((uint64_t)ct[1]) * vp8_cost_one(p))) >> 8)
```

<a id="sym-2048205"></a>

## vp8_treed_write

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 61 · function

```
void vp8_treed_write(vp8_writer * const w,vp8_tree t,const vp8_prob * const p,int v,int n)
```

AST · строки 61–71

```
64 Объявляет — vp8_tree_index i = 0;
66 Тело цикла — do
67   Объявляет — const int b = (v >> --n) & 1;
68   Вызывает vp8_write(w, b, p[i >> 1])
69   Записывает в i значение t[i + b]
66 Условие продолжения — (n)
```

<a id="sym-2048206"></a>

## vp8_write_token

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 72 · function

```
INLINE void vp8_write_token(vp8_writer * const w,vp8_tree t,const vp8_prob * const p,vp8_token * const x)
```

Передаёт управление vp8_treed_write с аргументами w, t, p, x->value, x->Len. Сам вызов записан как отдельная инструкция.

AST · строки 72–76

```
75 Вызывает vp8_treed_write(w, t, p, x->value, x->Len)
```

<a id="sym-2048207"></a>

## vp8_treed_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 78 · function

```
int vp8_treed_cost(vp8_tree t,const vp8_prob * const p,int v,int n)
```

AST · строки 78–90

```
80 Объявляет — int c = 0;
81 Объявляет — vp8_tree_index i = 0;
83 Тело цикла — do
84   Объявляет — const int b = (v >> --n) & 1;
85   Обновляет c операцией += с vp8_cost_bit(p[i >> 1], b)
86   Записывает в i значение t[i + b]
83 Условие продолжения — (n)
89 Возвращает c
```

<a id="sym-2048208"></a>

## vp8_cost_token

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 91 · function

```
INLINE int vp8_cost_token(vp8_tree t,const vp8_prob * const p,vp8_token * const x)
```

Возвращает результат vp8_treed_cost с аргументами t, p, x->value, x->Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает vp8_treed_cost(t, p, x->value, x->Len)
```

<a id="sym-2048209"></a>

## vp8_cost_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 98 · prototype

```
void vp8_cost_tokens(int * c,const vp8_prob *,vp8_tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048210"></a>

## vp8_cost_tokens2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/encoder/treewriter.h, строка 100 · prototype

```
void vp8_cost_tokens2(int * c,const vp8_prob *,vp8_tree,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048211"></a>

## libvpx::VP8RateControlRtcConfig::VP8RateControlRtcConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 25 · function

```
libvpx::VP8RateControlRtcConfig::VP8RateControlRtcConfig()
```

AST · строки 25–28

```
26 Вызывает memset(&layer_target_bitrate, 0, sizeof(layer_target_bitrate))
27 Вызывает memset(&ts_rate_decimator, 0, sizeof(ts_rate_decimator))
```

<a id="sym-2048212"></a>

## libvpx::VP8RateControlRTC::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 38 · prototype

```
std::unique_ptr<VP8RateControlRTC> libvpx::VP8RateControlRTC::Create(const VP8RateControlRtcConfig & cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048213"></a>

## libvpx::VP8RateControlRTC::~VP8RateControlRTC

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 40 · prototype

```
libvpx::VP8RateControlRTC::~VP8RateControlRTC()
```

Реализация для этой записи пока не установлена.

<a id="sym-2048214"></a>

## libvpx::VP8RateControlRTC::UpdateRateControl

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 42 · prototype

```
bool libvpx::VP8RateControlRTC::UpdateRateControl(const VP8RateControlRtcConfig & rc_cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048215"></a>

## libvpx::VP8RateControlRTC::GetQP

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 44 · prototype

```
int libvpx::VP8RateControlRTC::GetQP() const
```

Комментарий исходника

```
GetQP() needs to be called after ComputeQP() to get the latest QP
```

<a id="sym-2048216"></a>

## libvpx::VP8RateControlRTC::GetLoopfilterLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 47 · prototype

```
int libvpx::VP8RateControlRTC::GetLoopfilterLevel() const
```

Комментарий исходника

```
GetLoopfilterLevel() needs to be called after ComputeQP() since loopfilter
level is calculated from frame qp.
```

<a id="sym-2048217"></a>

## libvpx::VP8RateControlRTC::ComputeQP

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 51 · prototype

```
FrameDropDecision libvpx::VP8RateControlRTC::ComputeQP(const VP8FrameParamsQpRTC & frame_params)
```

Комментарий исходника

```
ComputeQP computes the QP if the frame is not dropped (kOk return),
otherwise it returns kDrop and subsequent GetQP and PostEncodeUpdate
are not to be called.
```

<a id="sym-2048218"></a>

## libvpx::VP8RateControlRTC::PostEncodeUpdate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 53 · prototype

```
void libvpx::VP8RateControlRTC::PostEncodeUpdate(uint64_t encoded_frame_size)
```

Комментарий исходника

```
Feedback to rate control with the size of current encoded frame
```

<a id="sym-2048219"></a>

## libvpx::VP8RateControlRTC::VP8RateControlRTC

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 56 · function

```
libvpx::VP8RateControlRTC::VP8RateControlRTC()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-2048220"></a>

## libvpx::VP8RateControlRTC::InitRateControl

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp8/vp8_ratectrl_rtc.h, строка 57 · prototype

```
bool libvpx::VP8RateControlRTC::InitRateControl(const VP8RateControlRtcConfig & cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048221"></a>

## iadst4

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 23 · function

```
INLINE void iadst4(int16x8_t * const io)
```

AST · строки 23–58

```
24 Объявляет — const int32x4_t c3 = vdupq_n_s32(sinpi_3_9);
25 Объявляет — int16x4_t x[4];
26 Объявляет — int32x4_t s[8], output[4];
27 Объявляет — const int16x4_t c = create_s16x4_neon(sinpi_1_9, sinpi_2_9, sinpi_3_9, sinpi_4_9);
30 Записывает в x[0] значение vget_low_s16(io[0])
31 Записывает в x[1] значение vget_low_s16(io[1])
32 Записывает в x[2] значение vget_high_s16(io[0])
33 Записывает в x[3] значение vget_high_s16(io[1])
35 Записывает в s[0] значение vmull_lane_s16(x[0], c, 0)
36 Записывает в s[1] значение vmull_lane_s16(x[0], c, 1)
37 Записывает в s[2] значение vmull_lane_s16(x[1], c, 2)
38 Записывает в s[3] значение vmull_lane_s16(x[2], c, 3)
39 Записывает в s[4] значение vmull_lane_s16(x[2], c, 0)
40 Записывает в s[5] значение vmull_lane_s16(x[3], c, 1)
41 Записывает в s[6] значение vmull_lane_s16(x[3], c, 3)
42 Записывает в s[7] значение vaddl_s16(x[0], x[3])
43 Записывает в s[7] значение vsubw_s16(s[7], x[2])
45 Записывает в s[0] значение vaddq_s32(s[0], s[3])
46 Записывает в s[0] значение vaddq_s32(s[0], s[5])
47 Записывает в s[1] значение vsubq_s32(s[1], s[4])
48 Записывает в s[1] значение vsubq_s32(s[1], s[6])
49 Записывает в s[3] значение s[2]
50 Записывает в s[2] значение vmulq_s32(c3, s[7])
52 Записывает в output[0] значение vaddq_s32(s[0], s[3])
53 Записывает в output[1] значение vaddq_s32(s[1], s[3])
54 Записывает в output[2] значение s[2]
55 Записывает в output[3] значение vaddq_s32(s[0], s[1])
56 Записывает в output[3] значение vsubq_s32(output[3], s[3])
57 Вызывает dct_const_round_shift_low_8_dual(output, &io[0], &io[1])
```

<a id="sym-2048222"></a>

## iadst_half_butterfly_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 60 · function

```
INLINE void iadst_half_butterfly_neon(int16x8_t * const x,const int16x4_t c)
```

AST · строки 60–75

```
63 Объявляет — const int32x4_t x0_lo = vmull_lane_s16(vget_low_s16(x[0]), c, 0);
64 Объявляет — const int32x4_t x0_hi = vmull_lane_s16(vget_high_s16(x[0]), c, 0);
65 Объявляет — const int32x4_t x1_lo = vmull_lane_s16(vget_low_s16(x[1]), c, 0);
66 Объявляет — const int32x4_t x1_hi = vmull_lane_s16(vget_high_s16(x[1]), c, 0);
67 Объявляет — int32x4_t t0[2], t1[2];
69 Записывает в t0[0] значение vaddq_s32(x0_lo, x1_lo)
70 Записывает в t0[1] значение vaddq_s32(x0_hi, x1_hi)
71 Записывает в t1[0] значение vsubq_s32(x0_lo, x1_lo)
72 Записывает в t1[1] значение vsubq_s32(x0_hi, x1_hi)
73 Записывает в x[0] значение dct_const_round_shift_low_8(t0)
74 Записывает в x[1] значение dct_const_round_shift_low_8(t1)
```

<a id="sym-2048223"></a>

## iadst_half_butterfly_neg_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 77 · function

```
INLINE void iadst_half_butterfly_neg_neon(int16x8_t * const x0,int16x8_t * const x1,const int16x4_t c)
```

AST · строки 77–93

```
81 Объявляет — const int32x4_t x0_lo = vmull_lane_s16(vget_low_s16(*x0), c, 1);
82 Объявляет — const int32x4_t x0_hi = vmull_lane_s16(vget_high_s16(*x0), c, 1);
83 Объявляет — const int32x4_t x1_lo = vmull_lane_s16(vget_low_s16(*x1), c, 1);
84 Объявляет — const int32x4_t x1_hi = vmull_lane_s16(vget_high_s16(*x1), c, 1);
85 Объявляет — int32x4_t t0[2], t1[2];
87 Записывает в t0[0] значение vaddq_s32(x0_lo, x1_lo)
88 Записывает в t0[1] значение vaddq_s32(x0_hi, x1_hi)
89 Записывает в t1[0] значение vsubq_s32(x0_lo, x1_lo)
90 Записывает в t1[1] значение vsubq_s32(x0_hi, x1_hi)
91 Записывает в *x1 значение dct_const_round_shift_low_8(t0)
92 Записывает в *x0 значение dct_const_round_shift_low_8(t1)
```

<a id="sym-2048224"></a>

## iadst_half_butterfly_pos_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 95 · function

```
INLINE void iadst_half_butterfly_pos_neon(int16x8_t * const x0,int16x8_t * const x1,const int16x4_t c)
```

AST · строки 95–111

```
99 Объявляет — const int32x4_t x0_lo = vmull_lane_s16(vget_low_s16(*x0), c, 0);
100 Объявляет — const int32x4_t x0_hi = vmull_lane_s16(vget_high_s16(*x0), c, 0);
101 Объявляет — const int32x4_t x1_lo = vmull_lane_s16(vget_low_s16(*x1), c, 0);
102 Объявляет — const int32x4_t x1_hi = vmull_lane_s16(vget_high_s16(*x1), c, 0);
103 Объявляет — int32x4_t t0[2], t1[2];
105 Записывает в t0[0] значение vaddq_s32(x0_lo, x1_lo)
106 Записывает в t0[1] значение vaddq_s32(x0_hi, x1_hi)
107 Записывает в t1[0] значение vsubq_s32(x0_lo, x1_lo)
108 Записывает в t1[1] значение vsubq_s32(x0_hi, x1_hi)
109 Записывает в *x1 значение dct_const_round_shift_low_8(t0)
110 Записывает в *x0 значение dct_const_round_shift_low_8(t1)
```

<a id="sym-2048225"></a>

## iadst_butterfly_lane_0_1_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 113 · function

```
INLINE void iadst_butterfly_lane_0_1_neon(const int16x8_t in0,const int16x8_t in1,const int16x4_t c,int32x4_t * const s0,int32x4_t * const s1)
```

AST · строки 113–127

```
118 Записывает в s0[0] значение vmull_lane_s16(vget_low_s16(in0), c, 0)
119 Записывает в s0[1] значение vmull_lane_s16(vget_high_s16(in0), c, 0)
120 Записывает в s1[0] значение vmull_lane_s16(vget_low_s16(in0), c, 1)
121 Записывает в s1[1] значение vmull_lane_s16(vget_high_s16(in0), c, 1)
123 Записывает в s0[0] значение vmlal_lane_s16(s0[0], vget_low_s16(in1), c, 1)
124 Записывает в s0[1] значение vmlal_lane_s16(s0[1], vget_high_s16(in1), c, 1)
125 Записывает в s1[0] значение vmlsl_lane_s16(s1[0], vget_low_s16(in1), c, 0)
126 Записывает в s1[1] значение vmlsl_lane_s16(s1[1], vget_high_s16(in1), c, 0)
```

<a id="sym-2048226"></a>

## iadst_butterfly_lane_2_3_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 129 · function

```
INLINE void iadst_butterfly_lane_2_3_neon(const int16x8_t in0,const int16x8_t in1,const int16x4_t c,int32x4_t * const s0,int32x4_t * const s1)
```

AST · строки 129–143

```
134 Записывает в s0[0] значение vmull_lane_s16(vget_low_s16(in0), c, 2)
135 Записывает в s0[1] значение vmull_lane_s16(vget_high_s16(in0), c, 2)
136 Записывает в s1[0] значение vmull_lane_s16(vget_low_s16(in0), c, 3)
137 Записывает в s1[1] значение vmull_lane_s16(vget_high_s16(in0), c, 3)
139 Записывает в s0[0] значение vmlal_lane_s16(s0[0], vget_low_s16(in1), c, 3)
140 Записывает в s0[1] значение vmlal_lane_s16(s0[1], vget_high_s16(in1), c, 3)
141 Записывает в s1[0] значение vmlsl_lane_s16(s1[0], vget_low_s16(in1), c, 2)
142 Записывает в s1[1] значение vmlsl_lane_s16(s1[1], vget_high_s16(in1), c, 2)
```

<a id="sym-2048227"></a>

## iadst_butterfly_lane_1_0_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 145 · function

```
INLINE void iadst_butterfly_lane_1_0_neon(const int16x8_t in0,const int16x8_t in1,const int16x4_t c,int32x4_t * const s0,int32x4_t * const s1)
```

AST · строки 145–159

```
150 Записывает в s0[0] значение vmull_lane_s16(vget_low_s16(in0), c, 1)
151 Записывает в s0[1] значение vmull_lane_s16(vget_high_s16(in0), c, 1)
152 Записывает в s1[0] значение vmull_lane_s16(vget_low_s16(in0), c, 0)
153 Записывает в s1[1] значение vmull_lane_s16(vget_high_s16(in0), c, 0)
155 Записывает в s0[0] значение vmlal_lane_s16(s0[0], vget_low_s16(in1), c, 0)
156 Записывает в s0[1] значение vmlal_lane_s16(s0[1], vget_high_s16(in1), c, 0)
157 Записывает в s1[0] значение vmlsl_lane_s16(s1[0], vget_low_s16(in1), c, 1)
158 Записывает в s1[1] значение vmlsl_lane_s16(s1[1], vget_high_s16(in1), c, 1)
```

<a id="sym-2048228"></a>

## iadst_butterfly_lane_3_2_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 161 · function

```
INLINE void iadst_butterfly_lane_3_2_neon(const int16x8_t in0,const int16x8_t in1,const int16x4_t c,int32x4_t * const s0,int32x4_t * const s1)
```

AST · строки 161–175

```
166 Записывает в s0[0] значение vmull_lane_s16(vget_low_s16(in0), c, 3)
167 Записывает в s0[1] значение vmull_lane_s16(vget_high_s16(in0), c, 3)
168 Записывает в s1[0] значение vmull_lane_s16(vget_low_s16(in0), c, 2)
169 Записывает в s1[1] значение vmull_lane_s16(vget_high_s16(in0), c, 2)
171 Записывает в s0[0] значение vmlal_lane_s16(s0[0], vget_low_s16(in1), c, 2)
172 Записывает в s0[1] значение vmlal_lane_s16(s0[1], vget_high_s16(in1), c, 2)
173 Записывает в s1[0] значение vmlsl_lane_s16(s1[0], vget_low_s16(in1), c, 3)
174 Записывает в s1[1] значение vmlsl_lane_s16(s1[1], vget_high_s16(in1), c, 3)
```

<a id="sym-2048229"></a>

## add_dct_const_round_shift_low_8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 177 · function

```
INLINE int16x8_t add_dct_const_round_shift_low_8(const int32x4_t * const in0,const int32x4_t * const in1)
```

AST · строки 177–184

```
179 Объявляет — int32x4_t sum[2];
181 Записывает в sum[0] значение vaddq_s32(in0[0], in1[0])
182 Записывает в sum[1] значение vaddq_s32(in0[1], in1[1])
183 Возвращает dct_const_round_shift_low_8(sum)
```

<a id="sym-2048230"></a>

## sub_dct_const_round_shift_low_8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 186 · function

```
INLINE int16x8_t sub_dct_const_round_shift_low_8(const int32x4_t * const in0,const int32x4_t * const in1)
```

AST · строки 186–193

```
188 Объявляет — int32x4_t sum[2];
190 Записывает в sum[0] значение vsubq_s32(in0[0], in1[0])
191 Записывает в sum[1] значение vsubq_s32(in0[1], in1[1])
192 Возвращает dct_const_round_shift_low_8(sum)
```

<a id="sym-2048231"></a>

## iadst8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 195 · function

```
INLINE void iadst8(int16x8_t * const io)
```

AST · строки 195–258

```
196 Объявляет — const int16x4_t c0 = create_s16x4_neon(cospi_2_64, cospi_30_64, cospi_10_64, cospi_22_64);
198 Объявляет — const int16x4_t c1 = create_s16x4_neon(cospi_18_64, cospi_14_64, cospi_26_64, cospi_6_64);
200 Объявляет — const int16x4_t c2 = create_s16x4_neon(cospi_16_64, 0, cospi_8_64, cospi_24_64);
202 Объявляет — int16x8_t x[8], t[4];
203 Объявляет — int32x4_t s0[2], s1[2], s2[2], s3[2], s4[2], s5[2], s6[2], s7[2];
205 Записывает в x[0] значение io[7]
206 Записывает в x[1] значение io[0]
207 Записывает в x[2] значение io[5]
208 Записывает в x[3] значение io[2]
209 Записывает в x[4] значение io[3]
210 Записывает в x[5] значение io[4]
211 Записывает в x[6] значение io[1]
212 Записывает в x[7] значение io[6]
215 Вызывает iadst_butterfly_lane_0_1_neon(x[0], x[1], c0, s0, s1)
216 Вызывает iadst_butterfly_lane_2_3_neon(x[2], x[3], c0, s2, s3)
217 Вызывает iadst_butterfly_lane_0_1_neon(x[4], x[5], c1, s4, s5)
218 Вызывает iadst_butterfly_lane_2_3_neon(x[6], x[7], c1, s6, s7)
220 Записывает в x[0] значение add_dct_const_round_shift_low_8(s0, s4)
221 Записывает в x[1] значение add_dct_const_round_shift_low_8(s1, s5)
222 Записывает в x[2] значение add_dct_const_round_shift_low_8(s2, s6)
223 Записывает в x[3] значение add_dct_const_round_shift_low_8(s3, s7)
224 Записывает в x[4] значение sub_dct_const_round_shift_low_8(s0, s4)
225 Записывает в x[5] значение sub_dct_const_round_shift_low_8(s1, s5)
226 Записывает в x[6] значение sub_dct_const_round_shift_low_8(s2, s6)
227 Записывает в x[7] значение sub_dct_const_round_shift_low_8(s3, s7)
230 Записывает в t[0] значение x[0]
231 Записывает в t[1] значение x[1]
232 Записывает в t[2] значение x[2]
233 Записывает в t[3] значение x[3]
234 Вызывает iadst_butterfly_lane_2_3_neon(x[4], x[5], c2, s4, s5)
235 Вызывает iadst_butterfly_lane_3_2_neon(x[7], x[6], c2, s7, s6)
237 Записывает в x[0] значение vaddq_s16(t[0], t[2])
238 Записывает в x[1] значение vaddq_s16(t[1], t[3])
239 Записывает в x[2] значение vsubq_s16(t[0], t[2])
240 Записывает в x[3] значение vsubq_s16(t[1], t[3])
241 Записывает в x[4] значение add_dct_const_round_shift_low_8(s4, s6)
242 Записывает в x[5] значение add_dct_const_round_shift_low_8(s5, s7)
243 Записывает в x[6] значение sub_dct_const_round_shift_low_8(s4, s6)
244 Записывает в x[7] значение sub_dct_const_round_shift_low_8(s5, s7)
247 Вызывает iadst_half_butterfly_neon(x + 2, c2)
248 Вызывает iadst_half_butterfly_neon(x + 6, c2)
250 Записывает в io[0] значение x[0]
251 Записывает в io[1] значение vnegq_s16(x[4])
252 Записывает в io[2] значение x[6]
253 Записывает в io[3] значение vnegq_s16(x[2])
254 Записывает в io[4] значение x[3]
255 Записывает в io[5] значение vnegq_s16(x[7])
256 Записывает в io[6] значение x[5]
257 Записывает в io[7] значение vnegq_s16(x[1])
```

<a id="sym-2048232"></a>

## vpx_iadst16x16_256_add_half1d

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/arm/neon/vp9_iht_neon.h, строка 260 · prototype

```
void vpx_iadst16x16_256_add_half1d(const void * const input,int16_t * output,void * const dest,const int stride,const int highbd_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048233"></a>

## vp9_remove_common

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 23 · prototype

```
void vp9_remove_common(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048234"></a>

## vp9_alloc_loop_filter

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 25 · prototype

```
int vp9_alloc_loop_filter(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048235"></a>

## vp9_alloc_context_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 26 · prototype

```
int vp9_alloc_context_buffers(struct VP9Common * cm,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048236"></a>

## vp9_init_context_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 27 · prototype

```
void vp9_init_context_buffers(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048237"></a>

## vp9_free_context_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 28 · prototype

```
void vp9_free_context_buffers(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048238"></a>

## vp9_free_ref_frame_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 30 · prototype

```
void vp9_free_ref_frame_buffers(struct BufferPool * pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048239"></a>

## vp9_free_postproc_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 31 · prototype

```
void vp9_free_postproc_buffers(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048240"></a>

## vp9_alloc_state_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 33 · prototype

```
int vp9_alloc_state_buffers(struct VP9Common * cm,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048241"></a>

## vp9_free_state_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 34 · prototype

```
void vp9_free_state_buffers(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048242"></a>

## vp9_set_mi_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 36 · prototype

```
void vp9_set_mi_size(int * mi_rows,int * mi_cols,int * mi_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048243"></a>

## vp9_set_mb_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 38 · prototype

```
void vp9_set_mb_size(int * mb_rows,int * mb_cols,int * mb_num,int mi_rows,int mi_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048244"></a>

## vp9_set_mb_mi

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 41 · prototype

```
void vp9_set_mb_mi(struct VP9Common * cm,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048245"></a>

## vp9_swap_current_and_last_seg_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_alloccommon.h, строка 43 · prototype

```
void vp9_swap_current_and_last_seg_map(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048246"></a>

## is_inter_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 40 · function

```
INLINE int is_inter_mode(PREDICTION_MODE mode)
```

AST · строки 40–42

```
41 Возвращает mode >= NEARESTMV && mode <= NEWMV
```

<a id="sym-2048247"></a>

## mv_ref_frame_to_inter_ref_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 67 · function

```
INLINE int mv_ref_frame_to_inter_ref_idx(MV_REFERENCE_FRAME mv_ref_frame)
```

AST · строки 67–71

```
69 Вызывает assert(mv_ref_frame >= LAST_FRAME && mv_ref_frame < MAX_REF_FRAMES)
70 Возвращает mv_ref_frame - 1
```

<a id="sym-2048248"></a>

## get_y_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 99 · function

```
INLINE PREDICTION_MODE get_y_mode(const MODE_INFO * mi,int block)
```

AST · строки 99–101

```
100 Возвращает mi->sb_type < BLOCK_8X8 ? mi->bmi[block].as_mode : mi->mode
```

<a id="sym-2048249"></a>

## is_inter_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 103 · function

```
INLINE int is_inter_block(const MODE_INFO * mi)
```

AST · строки 103–105

```
104 Возвращает mi->ref_frame[0] > INTRA_FRAME
```

<a id="sym-2048250"></a>

## has_second_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 107 · function

```
INLINE int has_second_ref(const MODE_INFO * mi)
```

AST · строки 107–109

```
108 Возвращает mi->ref_frame[1] > INTRA_FRAME
```

<a id="sym-2048251"></a>

## vp9_left_block_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 111 · prototype

```
PREDICTION_MODE vp9_left_block_mode(const MODE_INFO * cur_mi,const MODE_INFO * left_mi,int b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048252"></a>

## vp9_above_block_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 114 · prototype

```
PREDICTION_MODE vp9_above_block_mode(const MODE_INFO * cur_mi,const MODE_INFO * above_mi,int b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048253"></a>

## get_plane_type

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 210 · function

```
INLINE PLANE_TYPE get_plane_type(int plane)
```

AST · строки 210–212

```
211 Возвращает (PLANE_TYPE)(plane > 0)
```

<a id="sym-2048254"></a>

## get_subsize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 214 · function

```
INLINE BLOCK_SIZE get_subsize(BLOCK_SIZE bsize,PARTITION_TYPE partition)
```

AST · строки 214–217

```
216 Возвращает subsize_lookup[partition][bsize]
```

<a id="sym-2048255"></a>

## get_tx_type

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 221 · function

```
INLINE TX_TYPE get_tx_type(PLANE_TYPE plane_type,const MACROBLOCKD * xd)
```

AST · строки 221–229

```
223 Объявляет — const MODE_INFO *const mi = xd->mi[0];
225 Если (plane_type != PLANE_TYPE_Y || xd->lossless || is_inter_block(mi))
226   Возвращает DCT_DCT
228 Возвращает intra_mode_to_tx_type_lookup[mi->mode]
```

<a id="sym-2048256"></a>

## get_tx_type_4x4

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 231 · function

```
INLINE TX_TYPE get_tx_type_4x4(PLANE_TYPE plane_type,const MACROBLOCKD * xd,int ib)
```

AST · строки 231–239

```
233 Объявляет — const MODE_INFO *const mi = xd->mi[0];
235 Если (plane_type != PLANE_TYPE_Y || xd->lossless || is_inter_block(mi))
236   Возвращает DCT_DCT
238 Возвращает intra_mode_to_tx_type_lookup[get_y_mode(mi, ib)]
```

<a id="sym-2048257"></a>

## vp9_setup_block_planes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 241 · prototype

```
void vp9_setup_block_planes(MACROBLOCKD * xd,int ss_x,int ss_y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048258"></a>

## get_uv_tx_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 243 · function

```
INLINE TX_SIZE get_uv_tx_size(const MODE_INFO * mi,const struct macroblockd_plane * pd)
```

AST · строки 243–250

```
245 Вызывает assert(mi->sb_type < BLOCK_8X8 || ss_size_lookup[mi->sb_type][pd->subsampling_x][pd->subsampling_y] != BLOCK_INVALID)
248 Возвращает uv_txsize_lookup[mi->sb_type][mi->tx_size][pd->subsampling_x] [pd->subsampling_y]
```

<a id="sym-2048259"></a>

## get_plane_block_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 253 · function

```
INLINE BLOCK_SIZE get_plane_block_size(BLOCK_SIZE bsize,const struct macroblockd_plane * pd)
```

AST · строки 253–255

```
254 Возвращает ss_size_lookup[bsize][pd->subsampling_x][pd->subsampling_y]
```

<a id="sym-2048260"></a>

## reset_skip_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 257 · function

```
INLINE void reset_skip_context(MACROBLOCKD * xd,BLOCK_SIZE bsize)
```

AST · строки 257–267

```
258 Объявляет — int i;
259 Цикл — for (i = 0; i < MAX_MB_PLANE; i++)
260   Объявляет — struct macroblockd_plane *const pd = &xd->plane[i];
261   Объявляет — const BLOCK_SIZE plane_bsize = get_plane_block_size(bsize, pd);
262   Вызывает memset(pd->above_context, 0, sizeof(ENTROPY_CONTEXT) * num_4x4_blocks_wide_lookup[plane_bsize])
264   Вызывает memset(pd->left_context, 0, sizeof(ENTROPY_CONTEXT) * num_4x4_blocks_high_lookup[plane_bsize])
```

<a id="sym-2048261"></a>

## get_y_mode_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 269 · function

```
INLINE const vpx_prob * get_y_mode_probs(const MODE_INFO * mi,const MODE_INFO * above_mi,const MODE_INFO * left_mi,int block)
```

AST · строки 269–276

```
273 Объявляет — const PREDICTION_MODE above = vp9_above_block_mode(mi, above_mi, block);
274 Объявляет — const PREDICTION_MODE left = vp9_left_block_mode(mi, left_mi, block);
275 Возвращает vp9_kf_y_mode_prob[above][left]
```

<a id="sym-2048262"></a>

## vp9_foreach_transformed_block_in_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 283 · prototype

```
void vp9_foreach_transformed_block_in_plane(const MACROBLOCKD * const xd,BLOCK_SIZE bsize,int plane,foreach_transformed_block_visitor visit,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048263"></a>

## vp9_foreach_transformed_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 287 · prototype

```
void vp9_foreach_transformed_block(const MACROBLOCKD * const xd,BLOCK_SIZE bsize,foreach_transformed_block_visitor visit,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048264"></a>

## vp9_set_contexts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 292 · prototype

```
void vp9_set_contexts(const MACROBLOCKD * xd,struct macroblockd_plane * pd,BLOCK_SIZE plane_bsize,TX_SIZE tx_size,int has_eob,int aoff,int loff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048265"></a>

## mi_to_pixel_loc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 298 · function

```
INLINE void mi_to_pixel_loc(int * pixel_c,int * pixel_r,int mi_col,int mi_row,int tx_blk_col,int tx_blk_row,int subsampling_x,int subsampling_y)
```

AST · строки 298–305

```
301 Записывает в *pixel_c значение ((mi_col << MI_SIZE_LOG2) >> subsampling_x) + (tx_blk_col << TX_UNIT_SIZE_LOG2)
303 Записывает в *pixel_r значение ((mi_row << MI_SIZE_LOG2) >> subsampling_y) + (tx_blk_row << TX_UNIT_SIZE_LOG2)
```

<a id="sym-2048266"></a>

## get_block_width

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 307 · function

```
INLINE int get_block_width(BLOCK_SIZE bsize)
```

AST · строки 307–310

```
308 Объявляет — const int num_4x4_w = num_4x4_blocks_wide_lookup[bsize];
309 Возвращает 4 * num_4x4_w
```

<a id="sym-2048267"></a>

## get_block_height

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_blockd.h, строка 312 · function

```
INLINE int get_block_height(BLOCK_SIZE bsize)
```

AST · строки 312–315

```
313 Объявляет — const int num_4x4_h = num_4x4_blocks_high_lookup[bsize];
314 Возвращает 4 * num_4x4_h
```

<a id="sym-2048268"></a>

## get_unsigned_bits

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_common.h, строка 45 · function

```
INLINE int get_unsigned_bits(unsigned int num_values)
```

AST · строки 45–47

```
46 Возвращает num_values > 0 ? get_msb(num_values) + 1 : 0
```

<a id="sym-2048269"></a>

## vp9_default_coef_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 121 · prototype

```
void vp9_default_coef_probs(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048270"></a>

## vp9_adapt_coef_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 122 · prototype

```
void vp9_adapt_coef_probs(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048271"></a>

## get_band_translate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 132 · function

```
INLINE const uint8_t * get_band_translate(TX_SIZE tx_size)
```

AST · строки 132–135

```
133 Возвращает tx_size == TX_4X4 ? vp9_coefband_trans_4x4 : vp9_coefband_trans_8x8plus
```

<a id="sym-2048272"></a>

## vp9_model_to_full_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 157 · prototype

```
void vp9_model_to_full_probs(const vpx_prob * model,vpx_prob * full)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048273"></a>

## combine_entropy_contexts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 161 · function

```
INLINE int combine_entropy_contexts(ENTROPY_CONTEXT a,ENTROPY_CONTEXT b)
```

AST · строки 161–164

```
163 Возвращает (a != 0) + (b != 0)
```

<a id="sym-2048274"></a>

## get_entropy_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropy.h, строка 166 · function

```
INLINE int get_entropy_context(TX_SIZE tx_size,const ENTROPY_CONTEXT * a,const ENTROPY_CONTEXT * l)
```

AST · строки 166–191

```
168 Объявляет — ENTROPY_CONTEXT above_ec = 0, left_ec = 0;
170 Выбор ветви — switch (tx_size)
171   Ветка TX_4X4
172     Записывает в above_ec значение a[0] != 0
173     Записывает в left_ec значение l[0] != 0
174     Выходит из ближайшего цикла или switch — break;
175   Ветка TX_8X8
176     Записывает в above_ec значение !!*(const uint16_t *)a
177     Записывает в left_ec значение !!*(const uint16_t *)l
178     Выходит из ближайшего цикла или switch — break;
179   Ветка TX_16X16
180     Записывает в above_ec значение !!*(const uint32_t *)a
181     Записывает в left_ec значение !!*(const uint32_t *)l
182     Выходит из ближайшего цикла или switch — break;
183   Ветка TX_32X32
184     Записывает в above_ec значение !!*(const uint64_t *)a
185     Записывает в left_ec значение !!*(const uint64_t *)l
186     Выходит из ближайшего цикла или switch — break;
187   Ветка default
187     Вызывает assert(0 && "Invalid transform size.")
187     Выходит из ближайшего цикла или switch — break;
190 Возвращает combine_entropy_contexts(above_ec, left_ec)
```

<a id="sym-2048275"></a>

## vp9_setup_past_independence

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymode.h, строка 92 · prototype

```
void vp9_setup_past_independence(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048276"></a>

## vp9_adapt_mode_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymode.h, строка 94 · prototype

```
void vp9_adapt_mode_probs(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048277"></a>

## tx_counts_to_branch_counts_32x32

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymode.h, строка 96 · prototype

```
void tx_counts_to_branch_counts_32x32(const unsigned int * tx_count_32x32p,unsigned int (* ct_32x32p)[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048278"></a>

## tx_counts_to_branch_counts_16x16

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymode.h, строка 98 · prototype

```
void tx_counts_to_branch_counts_16x16(const unsigned int * tx_count_16x16p,unsigned int (* ct_16x16p)[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048279"></a>

## tx_counts_to_branch_counts_8x8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymode.h, строка 100 · prototype

```
void tx_counts_to_branch_counts_8x8(const unsigned int * tx_count_8x8p,unsigned int (* ct_8x8p)[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048280"></a>

## vp9_init_mv_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 26 · prototype

```
void vp9_init_mv_probs(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048281"></a>

## vp9_adapt_mv_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 28 · prototype

```
void vp9_adapt_mv_probs(struct VP9Common * cm,int allow_hp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048282"></a>

## use_mv_hp

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 30 · function

```
INLINE int use_mv_hp(const MV * ref)
```

AST · строки 30–33

```
31 Объявляет — const int kMvRefThresh = 64;
32 Возвращает abs(ref->row) < kMvRefThresh && abs(ref->col) < kMvRefThresh
```

<a id="sym-2048283"></a>

## mv_joint_vertical

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 46 · function

```
INLINE int mv_joint_vertical(MV_JOINT_TYPE type)
```

AST · строки 46–48

```
47 Возвращает type == MV_JOINT_HZVNZ || type == MV_JOINT_HNZVNZ
```

<a id="sym-2048284"></a>

## mv_joint_horizontal

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 50 · function

```
INLINE int mv_joint_horizontal(MV_JOINT_TYPE type)
```

AST · строки 50–52

```
51 Возвращает type == MV_JOINT_HNZVZ || type == MV_JOINT_HNZVNZ
```

<a id="sym-2048285"></a>

## vp9_get_mv_joint

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 104 · function

```
INLINE MV_JOINT_TYPE vp9_get_mv_joint(const MV * mv)
```

AST · строки 104–110

```
105 Если (mv->row == 0)
106   Возвращает mv->col == 0 ? MV_JOINT_ZERO : MV_JOINT_HNZVZ
107 Иначе
108   Возвращает mv->col == 0 ? MV_JOINT_HZVNZ : MV_JOINT_HNZVNZ
```

<a id="sym-2048286"></a>

## vp9_get_mv_class

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 112 · prototype

```
MV_CLASS_TYPE vp9_get_mv_class(int z,int * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048287"></a>

## vp9_inc_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_entropymv.h, строка 130 · prototype

```
void vp9_inc_mv(const MV * mv,nmv_context_counts * counts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048288"></a>

## vp9_alloc_internal_frame_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_frame_buffers.h, строка 33 · prototype

```
int vp9_alloc_internal_frame_buffers(InternalFrameBufferList * list)
```

Комментарий исходника

```
Initializes |list|. Returns 0 on success.
```

<a id="sym-2048289"></a>

## vp9_free_internal_frame_buffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_frame_buffers.h, строка 36 · prototype

```
void vp9_free_internal_frame_buffers(InternalFrameBufferList * list)
```

Комментарий исходника

```
Free any data allocated to the frame buffers.
```

<a id="sym-2048290"></a>

## vp9_get_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_frame_buffers.h, строка 42 · prototype

```
int vp9_get_frame_buffer(void * cb_priv,size_t min_size,vpx_codec_frame_buffer_t * fb)
```

Комментарий исходника

```
Callback used by libvpx to request an external frame buffer. |cb_priv|
Callback private data, which points to an InternalFrameBufferList.
|min_size| is the minimum size in bytes needed to decode the next frame.
|fb| pointer to the frame buffer.
```

<a id="sym-2048291"></a>

## vp9_release_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_frame_buffers.h, строка 47 · prototype

```
int vp9_release_frame_buffer(void * cb_priv,vpx_codec_frame_buffer_t * fb)
```

Комментарий исходника

```
Callback used by libvpx when there are no references to the frame buffer.
|cb_priv| is not used. |fb| pointer to the frame buffer.
```

<a id="sym-2048292"></a>

## vp9_iwht4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 41 · prototype

```
void vp9_iwht4x4_add(const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048293"></a>

## vp9_idct4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 43 · prototype

```
void vp9_idct4x4_add(const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048294"></a>

## vp9_idct8x8_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 45 · prototype

```
void vp9_idct8x8_add(const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048295"></a>

## vp9_idct16x16_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 47 · prototype

```
void vp9_idct16x16_add(const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048296"></a>

## vp9_idct32x32_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 49 · prototype

```
void vp9_idct32x32_add(const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048297"></a>

## vp9_iht4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 52 · prototype

```
void vp9_iht4x4_add(TX_TYPE tx_type,const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048298"></a>

## vp9_iht8x8_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 54 · prototype

```
void vp9_iht8x8_add(TX_TYPE tx_type,const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048299"></a>

## vp9_iht16x16_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 56 · prototype

```
void vp9_iht16x16_add(TX_TYPE tx_type,const tran_low_t * input,uint8_t * dest,int stride,int eob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048300"></a>

## vp9_highbd_iwht4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 60 · prototype

```
void vp9_highbd_iwht4x4_add(const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048301"></a>

## vp9_highbd_idct4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 62 · prototype

```
void vp9_highbd_idct4x4_add(const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048302"></a>

## vp9_highbd_idct8x8_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 64 · prototype

```
void vp9_highbd_idct8x8_add(const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048303"></a>

## vp9_highbd_idct16x16_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 66 · prototype

```
void vp9_highbd_idct16x16_add(const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048304"></a>

## vp9_highbd_idct32x32_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 68 · prototype

```
void vp9_highbd_idct32x32_add(const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048305"></a>

## vp9_highbd_iht4x4_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 70 · prototype

```
void vp9_highbd_iht4x4_add(TX_TYPE tx_type,const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048306"></a>

## vp9_highbd_iht8x8_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 72 · prototype

```
void vp9_highbd_iht8x8_add(TX_TYPE tx_type,const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048307"></a>

## vp9_highbd_iht16x16_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_idct.h, строка 74 · prototype

```
void vp9_highbd_iht16x16_add(TX_TYPE tx_type,const tran_low_t * input,uint16_t * dest,int stride,int eob,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048308"></a>

## __anon853647e00108::DECLARE_ALIGNED

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 41 · prototype

```
__anon853647e00108::DECLARE_ALIGNED(SIMD_WIDTH,uint8_t,mblim[SIMD_WIDTH])
```

[Одноимённые определения макроса](macros.md#macro-226)

<a id="sym-2048309"></a>

## __anon853647e00108::DECLARE_ALIGNED

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 42 · prototype

```
__anon853647e00108::DECLARE_ALIGNED(SIMD_WIDTH,uint8_t,lim[SIMD_WIDTH])
```

[Одноимённые определения макроса](macros.md#macro-226)

<a id="sym-2048310"></a>

## __anon853647e00108::DECLARE_ALIGNED

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 43 · prototype

```
__anon853647e00108::DECLARE_ALIGNED(SIMD_WIDTH,uint8_t,hev_thr[SIMD_WIDTH])
```

[Одноимённые определения макроса](macros.md#macro-226)

<a id="sym-2048311"></a>

## vp9_setup_mask

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 99 · prototype

```
void vp9_setup_mask(struct VP9Common * const cm,const int mi_row,const int mi_col,MODE_INFO ** mi8x8,const int mode_info_stride,LOOP_FILTER_MASK * lfm)
```

Комментарий исходника

```
This function sets up the bit masks for the entire 64x64 region represented
by mi_row, mi_col.
```

<a id="sym-2048312"></a>

## vp9_filter_block_plane_ss00

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 103 · prototype

```
void vp9_filter_block_plane_ss00(struct VP9Common * const cm,struct macroblockd_plane * const plane,int mi_row,LOOP_FILTER_MASK * lfm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048313"></a>

## vp9_filter_block_plane_ss11

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 107 · prototype

```
void vp9_filter_block_plane_ss11(struct VP9Common * const cm,struct macroblockd_plane * const plane,int mi_row,LOOP_FILTER_MASK * lfm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048314"></a>

## vp9_filter_block_plane_non420

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 111 · prototype

```
void vp9_filter_block_plane_non420(struct VP9Common * cm,struct macroblockd_plane * plane,MODE_INFO ** mi_8x8,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048315"></a>

## vp9_loop_filter_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 115 · prototype

```
void vp9_loop_filter_init(struct VP9Common * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048316"></a>

## vp9_loop_filter_frame_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 120 · prototype

```
void vp9_loop_filter_frame_init(struct VP9Common * cm,int default_filt_lvl)
```

Комментарий исходника

```
Update the loop filter for the current frame.
This should be called before vp9_loop_filter_frame(), vp9_build_mask_frame()
calls this function directly.
```

<a id="sym-2048317"></a>

## vp9_loop_filter_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 122 · prototype

```
void vp9_loop_filter_frame(YV12_BUFFER_CONFIG * frame,struct VP9Common * cm,struct macroblockd * xd,int frame_filter_level,int y_only,int partial_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048318"></a>

## get_lfm

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 127 · function

```
INLINE LOOP_FILTER_MASK * get_lfm(const struct loopfilter * lf,const int mi_row,const int mi_col)
```

Границы Ctags · строки 127–130

```
129 Возвращает &lf->lfm[(mi_col >> 3) + ((mi_row >> 3) * lf->lfm_stride)]
```

<a id="sym-2048319"></a>

## vp9_build_mask

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 132 · prototype

```
void vp9_build_mask(struct VP9Common * cm,const MODE_INFO * mi,int mi_row,int mi_col,int bw,int bh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048320"></a>

## vp9_adjust_mask

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 134 · prototype

```
void vp9_adjust_mask(struct VP9Common * const cm,const int mi_row,const int mi_col,LOOP_FILTER_MASK * lfm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048321"></a>

## vp9_build_mask_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 136 · prototype

```
void vp9_build_mask_frame(struct VP9Common * cm,int frame_filter_level,int partial_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048322"></a>

## vp9_reset_lfm

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 138 · prototype

```
void vp9_reset_lfm(struct VP9Common * const cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048323"></a>

## vp9_loop_filter_data_reset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 150 · prototype

```
void vp9_loop_filter_data_reset(LFWorkerData * lf_data,YV12_BUFFER_CONFIG * frame_buffer,struct VP9Common * cm,const struct macroblockd_plane planes[MAX_MB_PLANE])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048324"></a>

## vp9_loop_filter_worker

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_loopfilter.h, строка 155 · prototype

```
int vp9_loop_filter_worker(void * arg1,void * unused)
```

Комментарий исходника

```
Operates on the rows described by 'arg1' (cast to LFWorkerData *).
```

<a id="sym-2048325"></a>

## vp9_mfqe

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mfqe.h, строка 25 · prototype

```
void vp9_mfqe(struct VP9Common * cm)
```

Комментарий исходника

```
Multiframe Quality Enhancement.
The aim for MFQE is to replace pixel blocks in the current frame with
the correlated pixel blocks (with higher quality) in the last frame.
The replacement can only be taken in stationary blocks by checking
the motion of the blocks and other conditions such as the SAD of
the current block and correlated block, the variance of the block
difference, etc.
```

<a id="sym-2048326"></a>

## is_zero_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mv.h, строка 39 · function

```
INLINE int is_zero_mv(const MV * mv)
```

AST · строки 39–41

```
40 Возвращает *((const uint32_t *)mv) == 0
```

<a id="sym-2048327"></a>

## is_equal_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mv.h, строка 43 · function

```
INLINE int is_equal_mv(const MV * a,const MV * b)
```

AST · строки 43–45

```
44 Возвращает *((const uint32_t *)a) == *((const uint32_t *)b)
```

<a id="sym-2048328"></a>

## clamp_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mv.h, строка 47 · function

```
INLINE void clamp_mv(MV * mv,int min_col,int max_col,int min_row,int max_row)
```

AST · строки 47–51

```
49 Записывает в mv->col значение clamp(mv->col, min_col, max_col)
50 Записывает в mv->row значение clamp(mv->row, min_row, max_row)
```

<a id="sym-2048329"></a>

## clamp_mv_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 216 · function

```
INLINE void clamp_mv_ref(MV * mv,const MACROBLOCKD * xd)
```

Передаёт управление clamp_mv с аргументами mv, xd->mb_to_left_edge - MV_BORDER, xd->mb_to_right_edge + MV_BORDER, xd->mb_to_top_edge - MV_BORDER, xd->mb_to_bottom_edge + MV_BORDER. Сам вызов записан как отдельная инструкция.

AST · строки 216–220

```
217 Вызывает clamp_mv(mv, xd->mb_to_left_edge - MV_BORDER, xd->mb_to_right_edge + MV_BORDER, xd->mb_to_top_edge - MV_BORDER, xd->mb_to_bottom_edge + MV_BORDER)
```

<a id="sym-2048330"></a>

## get_sub_block_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 224 · function

```
INLINE int_mv get_sub_block_mv(const MODE_INFO * candidate,int which_mv,int search_col,int block_idx)
```

AST · строки 224–231

```
226 Возвращает block_idx >= 0 && candidate->sb_type < BLOCK_8X8 ? candidate ->bmi[idx_n_column_to_subblock[block_idx][search_col == 0]] .as_mv[which_mv] : candidate->mv[which_mv]
```

<a id="sym-2048331"></a>

## scale_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 234 · function

```
INLINE int_mv scale_mv(const MODE_INFO * mi,int ref,const MV_REFERENCE_FRAME this_ref_frame,const int * ref_sign_bias)
```

AST · строки 234–243

```
237 Объявляет — int_mv mv = mi->mv[ref];
238 Если (ref_sign_bias[mi->ref_frame[ref]] != ref_sign_bias[this_ref_frame])
239   Обновляет mv.as_mv.row операцией *= с -1
240   Обновляет mv.as_mv.col операцией *= с -1
242 Возвращает mv
```

<a id="sym-2048332"></a>

## is_inside

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 278 · function

```
INLINE int is_inside(const TileInfo * const tile,int mi_col,int mi_row,int mi_rows,const POSITION * mi_pos)
```

AST · строки 278–284

```
280 Возвращает !(mi_row + mi_pos->row < 0 || mi_col + mi_pos->col < tile->mi_col_start || mi_row + mi_pos->row >= mi_rows || mi_col + mi_pos->col >= tile->mi_col_end)
```

<a id="sym-2048333"></a>

## clamp_mv2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 287 · function

```
INLINE void clamp_mv2(MV * mv,const MACROBLOCKD * xd)
```

Передаёт управление clamp_mv с аргументами mv, xd->mb_to_left_edge - LEFT_TOP_MARGIN, xd->mb_to_right_edge + RIGHT_BOTTOM_MARGIN, xd->mb_to_top_edge - LEFT_TOP_MARGIN, xd->mb_to_bottom_edge + RIGHT_BOTTOM_MARGIN. Сам вызов записан как отдельная инструкция.

AST · строки 287–292

```
288 Вызывает clamp_mv(mv, xd->mb_to_left_edge - LEFT_TOP_MARGIN, xd->mb_to_right_edge + RIGHT_BOTTOM_MARGIN, xd->mb_to_top_edge - LEFT_TOP_MARGIN, xd->mb_to_bottom_edge + RIGHT_BOTTOM_MARGIN)
```

<a id="sym-2048334"></a>

## lower_mv_precision

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 294 · function

```
INLINE void lower_mv_precision(MV * mv,int allow_hp)
```

AST · строки 294–300

```
295 Объявляет — const int use_hp = allow_hp && use_mv_hp(mv);
296 Если (!use_hp)
297   Если (mv->row & 1)
297     Обновляет mv->row операцией += с (mv->row > 0 ? -1 : 1)
298   Если (mv->col & 1)
298     Обновляет mv->col операцией += с (mv->col > 0 ? -1 : 1)
```

<a id="sym-2048335"></a>

## vp9_find_mv_refs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 303 · prototype

```
void vp9_find_mv_refs(const VP9_COMMON * cm,const MACROBLOCKD * xd,MODE_INFO * mi,MV_REFERENCE_FRAME ref_frame,int_mv * mv_ref_list,int mi_row,int mi_col,uint8_t * mode_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048336"></a>

## vp9_find_best_ref_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 311 · prototype

```
void vp9_find_best_ref_mvs(MACROBLOCKD * xd,int allow_hp,int_mv * mvlist,int_mv * nearest_mv,int_mv * near_mv)
```

Комментарий исходника

```
check a list of motion vectors by sad score using a number rows of pixels
above and a number cols of pixels in the left to select the one with best
score to use as ref motion vector
```

<a id="sym-2048337"></a>

## vp9_append_sub8x8_mvs_for_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_mvref_common.h, строка 314 · prototype

```
void vp9_append_sub8x8_mvs_for_idx(VP9_COMMON * cm,MACROBLOCKD * xd,int block,int ref,int mi_row,int mi_col,int_mv * nearest_mv,int_mv * near_mv,uint8_t * mode_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048338"></a>

## init_frame_indexes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 273 · function

```
INLINE void init_frame_indexes(VP9_COMMON * cm)
```

AST · строки 273–276

```
274 Записывает в cm->current_video_frame значение 0
275 Записывает в cm->current_frame_coding_index значение 0
```

<a id="sym-2048339"></a>

## update_frame_indexes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 278 · function

```
INLINE void update_frame_indexes(VP9_COMMON * cm,int show_frame)
```

AST · строки 278–285

```
279 Если (show_frame)
282   Операция — ++cm->current_video_frame
284 Операция — ++cm->current_frame_coding_index
```

<a id="sym-2048340"></a>

## init_frame_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 300 · function

```
INLINE void init_frame_info(FRAME_INFO * frame_info,const VP9_COMMON * cm)
```

AST · строки 300–313

```
302 Записывает в frame_info->frame_width значение cm->width
303 Записывает в frame_info->frame_height значение cm->height
304 Записывает в frame_info->render_frame_width значение cm->render_width
305 Записывает в frame_info->render_frame_height значение cm->render_height
306 Записывает в frame_info->mi_cols значение cm->mi_cols
307 Записывает в frame_info->mi_rows значение cm->mi_rows
308 Записывает в frame_info->mb_cols значение cm->mb_cols
309 Записывает в frame_info->mb_rows значение cm->mb_rows
310 Записывает в frame_info->num_mbs значение cm->MBs
311 Записывает в frame_info->bit_depth значение cm->bit_depth
```

<a id="sym-2048341"></a>

## get_buf_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 315 · function

```
INLINE YV12_BUFFER_CONFIG * get_buf_frame(VP9_COMMON * cm,int index)
```

Границы Ctags · строки 315–319

```
316 Если (index < 0 || index >= FRAME_BUFFERS)
316   Возвращает NULL
317 Если (cm->error.error_code != VPX_CODEC_OK)
317   Возвращает NULL
318 Возвращает &cm->buffer_pool->frame_bufs[index].buf
```

<a id="sym-2048342"></a>

## get_ref_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 321 · function

```
INLINE YV12_BUFFER_CONFIG * get_ref_frame(VP9_COMMON * cm,int index)
```

Границы Ctags · строки 321–326

```
322 Если (index < 0 || index >= REF_FRAMES)
322   Возвращает NULL
323 Если (cm->ref_frame_map[index] < 0)
323   Возвращает NULL
324 Вызывает assert(cm->ref_frame_map[index] < FRAME_BUFFERS)
325 Возвращает &cm->buffer_pool->frame_bufs[cm->ref_frame_map[index]].buf
```

<a id="sym-2048343"></a>

## get_frame_new_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 328 · function

```
INLINE YV12_BUFFER_CONFIG * get_frame_new_buffer(VP9_COMMON * cm)
```

Границы Ctags · строки 328–330

```
329 Возвращает &cm->buffer_pool->frame_bufs[cm->new_fb_idx].buf
```

<a id="sym-2048344"></a>

## get_free_fb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 332 · function

```
INLINE int get_free_fb(VP9_COMMON * cm)
```

AST · строки 332–347

```
333 Объявляет — RefCntBuffer *const frame_bufs = cm->buffer_pool->frame_bufs;
334 Объявляет — int i;
336 Цикл — for (i = 0; i < FRAME_BUFFERS; ++i)
337   Если (frame_bufs[i].ref_count == 0)
337     Выходит из ближайшего цикла или switch — break;
339 Если (i != FRAME_BUFFERS)
340   Записывает в frame_bufs[i].ref_count значение 1
341 Иначе
343   Записывает в i значение INVALID_IDX
346 Возвращает i
```

<a id="sym-2048345"></a>

## ref_cnt_fb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 349 · function

```
INLINE void ref_cnt_fb(RefCntBuffer * bufs,int * idx,int new_idx)
```

AST · строки 349–358

```
350 Объявляет — const int ref_index = *idx;
352 Если (ref_index >= 0 && bufs[ref_index].ref_count > 0)
353   Операция — bufs[ref_index].ref_count--
355 Записывает в *idx значение new_idx
357 Операция — bufs[new_idx].ref_count++
```

<a id="sym-2048346"></a>

## mi_cols_aligned_to_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 360 · function

```
INLINE int mi_cols_aligned_to_sb(int n_mis)
```

Возвращает результат ALIGN_POWER_OF_TWO с аргументами n_mis, MI_BLOCK_SIZE_LOG2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–362

```
361 Возвращает ALIGN_POWER_OF_TWO(n_mis, MI_BLOCK_SIZE_LOG2)
```

<a id="sym-2048347"></a>

## frame_is_intra_only

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 364 · function

```
INLINE int frame_is_intra_only(const VP9_COMMON * const cm)
```

AST · строки 364–366

```
365 Возвращает cm->frame_type == KEY_FRAME || cm->intra_only
```

<a id="sym-2048348"></a>

## set_partition_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 368 · function

```
INLINE void set_partition_probs(const VP9_COMMON * const cm,MACROBLOCKD * const xd)
```

AST · строки 368–374

```
370 Записывает в xd->partition_probs значение frame_is_intra_only(cm) ? &vp9_kf_partition_probs[0] : (const vpx_prob(*)[PARTITION_TYPES - 1]) cm->fc->partition_prob
```

<a id="sym-2048349"></a>

## vp9_init_macroblockd

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 376 · function

```
INLINE void vp9_init_macroblockd(VP9_COMMON * cm,MACROBLOCKD * xd,tran_low_t * dqcoeff)
```

AST · строки 376–399

```
378 Объявляет — int i;
380 Цикл — for (i = 0; i < MAX_MB_PLANE; ++i)
381   Записывает в xd->plane[i].dqcoeff значение dqcoeff
382   Записывает в xd->above_context[i] значение cm->above_context + i * sizeof(*cm->above_context) * 2 * mi_cols_aligned_to_sb(cm->mi_cols)
386   Если (get_plane_type(i) == PLANE_TYPE_Y)
387     Вызывает memcpy(xd->plane[i].seg_dequant, cm->y_dequant, sizeof(cm->y_dequant))
388   Иначе
389     Вызывает memcpy(xd->plane[i].seg_dequant, cm->uv_dequant, sizeof(cm->uv_dequant))
391   Записывает в xd->fc значение cm->fc
394 Записывает в xd->above_seg_context значение cm->above_seg_context
395 Записывает в xd->mi_stride значение cm->mi_stride
396 Записывает в xd->error_info значение &cm->error
398 Вызывает set_partition_probs(cm, xd)
```

<a id="sym-2048350"></a>

## get_partition_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 401 · function

```
INLINE const vpx_prob * get_partition_probs(const MACROBLOCKD * xd,int ctx)
```

Возвращает результат индексирования xd->partition_probs значением ctx. Проверка допустимости индекса внутри оператора [] зависит от типа xd->partition_probs.

AST · строки 401–404

```
403 Возвращает xd->partition_probs[ctx]
```

<a id="sym-2048351"></a>

## set_skip_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 406 · function

```
INLINE void set_skip_context(MACROBLOCKD * xd,int mi_row,int mi_col)
```

AST · строки 406–415

```
407 Объявляет — const int above_idx = mi_col * 2;
408 Объявляет — const int left_idx = (mi_row * 2) & 15;
409 Объявляет — int i;
410 Цикл — for (i = 0; i < MAX_MB_PLANE; ++i)
411   Объявляет — struct macroblockd_plane *const pd = &xd->plane[i];
412   Записывает в pd->above_context значение &xd->above_context[i][above_idx >> pd->subsampling_x]
413   Записывает в pd->left_context значение &xd->left_context[i][left_idx >> pd->subsampling_y]
```

<a id="sym-2048352"></a>

## calc_mi_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 417 · function

```
INLINE int calc_mi_size(int len)
```

AST · строки 417–420

```
419 Возвращает len + MI_BLOCK_SIZE
```

<a id="sym-2048353"></a>

## set_mi_row_col

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 422 · function

```
INLINE void set_mi_row_col(MACROBLOCKD * xd,const TileInfo * const tile,int mi_row,int bh,int mi_col,int bw,int mi_rows,int mi_cols)
```

AST · строки 422–433

```
425 Записывает в xd->mb_to_top_edge значение -((mi_row * MI_SIZE) * 8)
426 Записывает в xd->mb_to_bottom_edge значение ((mi_rows - bh - mi_row) * MI_SIZE) * 8
427 Записывает в xd->mb_to_left_edge значение -((mi_col * MI_SIZE) * 8)
428 Записывает в xd->mb_to_right_edge значение ((mi_cols - bw - mi_col) * MI_SIZE) * 8
431 Записывает в xd->above_mi значение (mi_row != 0) ? xd->mi[-xd->mi_stride] : NULL
432 Записывает в xd->left_mi значение (mi_col > tile->mi_col_start) ? xd->mi[-1] : NULL
```

<a id="sym-2048354"></a>

## update_partition_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 435 · function

```
INLINE void update_partition_context(MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE subsize,BLOCK_SIZE bsize)
```

AST · строки 435–449

```
438 Объявляет — PARTITION_CONTEXT *const above_ctx = xd->above_seg_context + mi_col;
439 Объявляет — PARTITION_CONTEXT *const left_ctx = xd->left_seg_context + (mi_row & MI_MASK);
442 Объявляет — const int bs = num_8x8_blocks_wide_lookup[bsize];
447 Вызывает memset(above_ctx, partition_context_lookup[subsize].above, bs)
448 Вызывает memset(left_ctx, partition_context_lookup[subsize].left, bs)
```

<a id="sym-2048355"></a>

## partition_plane_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_onyxc_int.h, строка 451 · function

```
INLINE int partition_plane_context(const MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE bsize)
```

AST · строки 451–462

```
453 Объявляет — const PARTITION_CONTEXT *above_ctx = xd->above_seg_context + mi_col;
454 Объявляет — const PARTITION_CONTEXT *left_ctx = xd->left_seg_context + (mi_row & MI_MASK);
455 Объявляет — const int bsl = mi_width_log2_lookup[bsize];
456 Объявляет — int above = (*above_ctx >> bsl) & 1, left = (*left_ctx >> bsl) & 1;
458 Вызывает assert(b_width_log2_lookup[bsize] == b_height_log2_lookup[bsize])
459 Вызывает assert(bsl >= 0)
461 Возвращает (left * 2 + above) + bsl * PARTITION_PLOFFSET
```

<a id="sym-2048356"></a>

## vp9_post_proc_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_postproc.h, строка 40 · prototype

```
int vp9_post_proc_frame(struct VP9Common * cm,YV12_BUFFER_CONFIG * dest,vp9_ppflags_t * ppflags,int unscaled_width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048357"></a>

## vp9_denoise

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_postproc.h, строка 43 · prototype

```
void vp9_denoise(struct VP9Common * cm,const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst,int q,uint8_t * limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048358"></a>

## vp9_deblock

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_postproc.h, строка 46 · prototype

```
void vp9_deblock(struct VP9Common * cm,const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst,int q,uint8_t * limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048359"></a>

## get_segment_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 22 · function

```
INLINE int get_segment_id(const VP9_COMMON * cm,const uint8_t * segment_ids,BLOCK_SIZE bsize,int mi_row,int mi_col)
```

AST · строки 22–39

```
25 Объявляет — const int mi_offset = mi_row * cm->mi_cols + mi_col;
26 Объявляет — const int bw = num_8x8_blocks_wide_lookup[bsize];
27 Объявляет — const int bh = num_8x8_blocks_high_lookup[bsize];
28 Объявляет — const int xmis = VPXMIN(cm->mi_cols - mi_col, bw);
29 Объявляет — const int ymis = VPXMIN(cm->mi_rows - mi_row, bh);
30 Объявляет — int x, y, segment_id = MAX_SEGMENTS;
32 Цикл — for (y = 0; y < ymis; ++y)
33   Цикл — for (x = 0; x < xmis; ++x)
34     Записывает в segment_id значение VPXMIN(segment_id, segment_ids[mi_offset + y * cm->mi_cols + x])
37 Вызывает assert(segment_id >= 0 && segment_id < MAX_SEGMENTS)
38 Возвращает segment_id
```

<a id="sym-2048360"></a>

## vp9_get_pred_context_seg_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 41 · function

```
INLINE int vp9_get_pred_context_seg_id(const MACROBLOCKD * xd)
```

AST · строки 41–48

```
42 Объявляет — const MODE_INFO *const above_mi = xd->above_mi;
43 Объявляет — const MODE_INFO *const left_mi = xd->left_mi;
44 Объявляет — const int above_sip = (above_mi != NULL) ? above_mi->seg_id_predicted : 0;
45 Объявляет — const int left_sip = (left_mi != NULL) ? left_mi->seg_id_predicted : 0;
47 Возвращает above_sip + left_sip
```

<a id="sym-2048361"></a>

## vp9_get_pred_prob_seg_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 50 · function

```
INLINE vpx_prob vp9_get_pred_prob_seg_id(const struct segmentation * seg,const MACROBLOCKD * xd)
```

AST · строки 50–53

```
52 Возвращает seg->pred_probs[vp9_get_pred_context_seg_id(xd)]
```

<a id="sym-2048362"></a>

## vp9_get_skip_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 55 · function

```
INLINE int vp9_get_skip_context(const MACROBLOCKD * xd)
```

AST · строки 55–61

```
56 Объявляет — const MODE_INFO *const above_mi = xd->above_mi;
57 Объявляет — const MODE_INFO *const left_mi = xd->left_mi;
58 Объявляет — const int above_skip = (above_mi != NULL) ? above_mi->skip : 0;
59 Объявляет — const int left_skip = (left_mi != NULL) ? left_mi->skip : 0;
60 Возвращает above_skip + left_skip
```

<a id="sym-2048363"></a>

## vp9_get_skip_prob

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 63 · function

```
INLINE vpx_prob vp9_get_skip_prob(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 63–66

```
65 Возвращает cm->fc->skip_probs[vp9_get_skip_context(xd)]
```

<a id="sym-2048364"></a>

## get_pred_context_switchable_interp

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 69 · function

```
INLINE int get_pred_context_switchable_interp(const MACROBLOCKD * xd)
```

AST · строки 69–88

```
74 Объявляет — const MODE_INFO *const left_mi = xd->left_mi;
75 Объявляет — const int left_type = left_mi ? left_mi->interp_filter : SWITCHABLE_FILTERS;
76 Объявляет — const MODE_INFO *const above_mi = xd->above_mi;
77 Объявляет — const int above_type = above_mi ? above_mi->interp_filter : SWITCHABLE_FILTERS;
80 Если (left_type == above_type)
81   Возвращает left_type
82 Иначе
82   Если (left_type == SWITCHABLE_FILTERS)
83     Возвращает above_type
84   Иначе
84     Если (above_type == SWITCHABLE_FILTERS)
85       Возвращает left_type
86     Иначе
87       Возвращает SWITCHABLE_FILTERS
```

<a id="sym-2048365"></a>

## get_intra_inter_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 97 · function

```
INLINE int get_intra_inter_context(const MACROBLOCKD * xd)
```

AST · строки 97–111

```
98 Объявляет — const MODE_INFO *const above_mi = xd->above_mi;
99 Объявляет — const MODE_INFO *const left_mi = xd->left_mi;
100 Объявляет — const int has_above = !!above_mi;
101 Объявляет — const int has_left = !!left_mi;
103 Если (has_above && has_left)
104   Объявляет — const int above_intra = !is_inter_block(above_mi);
105   Объявляет — const int left_intra = !is_inter_block(left_mi);
106   Возвращает left_intra && above_intra ? 3 : left_intra || above_intra
107 Иначе
107   Если (has_above || has_left)
108     Возвращает 2 * !is_inter_block(has_above ? above_mi : left_mi)
110 Возвращает 0
```

<a id="sym-2048366"></a>

## vp9_get_intra_inter_prob

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 113 · function

```
INLINE vpx_prob vp9_get_intra_inter_prob(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 113–116

```
115 Возвращает cm->fc->intra_inter_prob[get_intra_inter_context(xd)]
```

<a id="sym-2048367"></a>

## vp9_get_reference_mode_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 118 · prototype

```
int vp9_get_reference_mode_context(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048368"></a>

## vp9_get_reference_mode_prob

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 120 · function

```
INLINE vpx_prob vp9_get_reference_mode_prob(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 120–123

```
122 Возвращает cm->fc->comp_inter_prob[vp9_get_reference_mode_context(cm, xd)]
```

<a id="sym-2048369"></a>

## vp9_get_pred_context_comp_ref_p

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 125 · prototype

```
int vp9_get_pred_context_comp_ref_p(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048370"></a>

## vp9_get_pred_prob_comp_ref_p

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 128 · function

```
INLINE vpx_prob vp9_get_pred_prob_comp_ref_p(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 128–132

```
130 Объявляет — const int pred_context = vp9_get_pred_context_comp_ref_p(cm, xd);
131 Возвращает cm->fc->comp_ref_prob[pred_context]
```

<a id="sym-2048371"></a>

## vp9_get_pred_context_single_ref_p1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 134 · prototype

```
int vp9_get_pred_context_single_ref_p1(const MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048372"></a>

## vp9_get_pred_prob_single_ref_p1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 136 · function

```
INLINE vpx_prob vp9_get_pred_prob_single_ref_p1(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 136–139

```
138 Возвращает cm->fc->single_ref_prob[vp9_get_pred_context_single_ref_p1(xd)][0]
```

<a id="sym-2048373"></a>

## vp9_get_pred_context_single_ref_p2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 141 · prototype

```
int vp9_get_pred_context_single_ref_p2(const MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048374"></a>

## vp9_get_pred_prob_single_ref_p2

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 143 · function

```
INLINE vpx_prob vp9_get_pred_prob_single_ref_p2(const VP9_COMMON * cm,const MACROBLOCKD * xd)
```

AST · строки 143–146

```
145 Возвращает cm->fc->single_ref_prob[vp9_get_pred_context_single_ref_p2(xd)][1]
```

<a id="sym-2048375"></a>

## vp9_compound_reference_allowed

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 148 · prototype

```
int vp9_compound_reference_allowed(const VP9_COMMON * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048376"></a>

## vp9_setup_compound_reference_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 150 · prototype

```
void vp9_setup_compound_reference_mode(VP9_COMMON * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048377"></a>

## get_tx_size_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 156 · function

```
INLINE int get_tx_size_context(const MACROBLOCKD * xd)
```

AST · строки 156–171

```
157 Объявляет — const int max_tx_size = max_txsize_lookup[xd->mi[0]->sb_type];
158 Объявляет — const MODE_INFO *const above_mi = xd->above_mi;
159 Объявляет — const MODE_INFO *const left_mi = xd->left_mi;
160 Объявляет — const int has_above = !!above_mi;
161 Объявляет — const int has_left = !!left_mi;
162 Объявляет — int above_ctx = (has_above && !above_mi->skip) ? (int)above_mi->tx_size : max_tx_size;
164 Объявляет — int left_ctx = (has_left && !left_mi->skip) ? (int)left_mi->tx_size : max_tx_size;
166 Если (!has_left)
166   Записывает в left_ctx значение above_ctx
168 Если (!has_above)
168   Записывает в above_ctx значение left_ctx
170 Возвращает (above_ctx + left_ctx) > max_tx_size
```

<a id="sym-2048378"></a>

## get_tx_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 173 · function

```
INLINE const vpx_prob * get_tx_probs(TX_SIZE max_tx_size,int ctx,const struct tx_probs * tx_probs)
```

AST · строки 173–181

```
175 Выбор ветви — switch (max_tx_size)
176   Ветка TX_8X8
176     Возвращает tx_probs->p8x8[ctx]
177   Ветка TX_16X16
177     Возвращает tx_probs->p16x16[ctx]
178   Ветка TX_32X32
178     Возвращает tx_probs->p32x32[ctx]
179   Ветка default
179     Вызывает assert(0 && "Invalid max_tx_size.")
179     Возвращает NULL
```

<a id="sym-2048379"></a>

## get_tx_counts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_pred_common.h, строка 183 · function

```
INLINE unsigned int * get_tx_counts(TX_SIZE max_tx_size,int ctx,struct tx_counts * tx_counts)
```

AST · строки 183–191

```
185 Выбор ветви — switch (max_tx_size)
186   Ветка TX_8X8
186     Возвращает tx_counts->p8x8[ctx]
187   Ветка TX_16X16
187     Возвращает tx_counts->p16x16[ctx]
188   Ветка TX_32X32
188     Возвращает tx_counts->p32x32[ctx]
189   Ветка default
189     Вызывает assert(0 && "Invalid max_tx_size.")
189     Возвращает NULL
```

<a id="sym-2048380"></a>

## vp9_dc_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_quant_common.h, строка 26 · prototype

```
int16_t vp9_dc_quant(int qindex,int delta,vpx_bit_depth_t bit_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048381"></a>

## vp9_ac_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_quant_common.h, строка 27 · prototype

```
int16_t vp9_ac_quant(int qindex,int delta,vpx_bit_depth_t bit_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048382"></a>

## vp9_get_qindex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_quant_common.h, строка 29 · prototype

```
int vp9_get_qindex(const struct segmentation * seg,int segment_id,int base_qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048383"></a>

## inter_predictor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 23 · function

```
INLINE void inter_predictor(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,const int subpel_x,const int subpel_y,const struct scale_factors * sf,int w,int h,int ref,const InterpKernel * kernel,int xs,int ys)
```

AST · строки 23–32

```
29 Вызывает sf->predict[subpel_x != 0][subpel_y != 0][ref](src, src_stride, dst, dst_stride, kernel, subpel_x, xs, subpel_y, ys, w, h)
```

<a id="sym-2048384"></a>

## highbd_inter_predictor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 35 · function

```
INLINE void highbd_inter_predictor(const uint16_t * src,int src_stride,uint16_t * dst,int dst_stride,const int subpel_x,const int subpel_y,const struct scale_factors * sf,int w,int h,int ref,const InterpKernel * kernel,int xs,int ys,int bd)
```

AST · строки 35–42

```
39 Вызывает sf->highbd_predict[subpel_x != 0][subpel_y != 0][ref]( src, src_stride, dst, dst_stride, kernel, subpel_x, xs, subpel_y, ys, w, h, bd)
```

<a id="sym-2048385"></a>

## average_split_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 45 · prototype

```
MV average_split_mvs(const struct macroblockd_plane * pd,const MODE_INFO * mi,int ref,int block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048386"></a>

## clamp_mv_to_umv_border_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 48 · prototype

```
MV clamp_mv_to_umv_border_sb(const MACROBLOCKD * xd,const MV * src_mv,int bw,int bh,int ss_x,int ss_y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048387"></a>

## vp9_build_inter_predictors_sby

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 51 · prototype

```
void vp9_build_inter_predictors_sby(MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048388"></a>

## vp9_build_inter_predictors_sbp

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 54 · prototype

```
void vp9_build_inter_predictors_sbp(MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE bsize,int plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048389"></a>

## vp9_build_inter_predictors_sbuv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 57 · prototype

```
void vp9_build_inter_predictors_sbuv(MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048390"></a>

## vp9_build_inter_predictors_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 60 · prototype

```
void vp9_build_inter_predictors_sb(MACROBLOCKD * xd,int mi_row,int mi_col,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048391"></a>

## vp9_build_inter_predictor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 63 · prototype

```
void vp9_build_inter_predictor(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,const MV * src_mv,const struct scale_factors * sf,int w,int h,int ref,const InterpKernel * kernel,enum mv_precision precision,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048392"></a>

## vp9_highbd_build_inter_predictor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 70 · prototype

```
void vp9_highbd_build_inter_predictor(const uint16_t * src,int src_stride,uint16_t * dst,int dst_stride,const MV * src_mv,const struct scale_factors * sf,int w,int h,int ref,const InterpKernel * kernel,enum mv_precision precision,int x,int y,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048393"></a>

## scaled_buffer_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 77 · function

```
INLINE int64_t scaled_buffer_offset(int x_offset,int y_offset,int stride,const struct scale_factors * sf)
```

AST · строки 77–83

```
80 Объявляет — const int x = sf ? sf->scale_value_x(x_offset, sf) : x_offset;
81 Объявляет — const int y = sf ? sf->scale_value_y(y_offset, sf) : y_offset;
82 Возвращает (int64_t)y * stride + x
```

<a id="sym-2048394"></a>

## setup_pred_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 85 · function

```
INLINE void setup_pred_plane(struct buf_2d * dst,uint8_t * src,int stride,int mi_row,int mi_col,const struct scale_factors * scale,int subsampling_x,int subsampling_y)
```

AST · строки 85–93

```
89 Объявляет — const int x = (MI_SIZE * mi_col) >> subsampling_x;
90 Объявляет — const int y = (MI_SIZE * mi_row) >> subsampling_y;
91 Записывает в dst->buf значение src + scaled_buffer_offset(x, y, stride, scale)
92 Записывает в dst->stride значение stride
```

<a id="sym-2048395"></a>

## vp9_setup_dst_planes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 95 · prototype

```
void vp9_setup_dst_planes(struct macroblockd_plane planes[MAX_MB_PLANE],const YV12_BUFFER_CONFIG * src,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048396"></a>

## vp9_setup_pre_planes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconinter.h, строка 99 · prototype

```
void vp9_setup_pre_planes(MACROBLOCKD * xd,int idx,const YV12_BUFFER_CONFIG * src,int mi_row,int mi_col,const struct scale_factors * sf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048397"></a>

## vp9_init_intra_predictors

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconintra.h, строка 21 · prototype

```
void vp9_init_intra_predictors(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048398"></a>

## vp9_predict_intra_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_reconintra.h, строка 23 · prototype

```
void vp9_predict_intra_block(const MACROBLOCKD * xd,int bwl_in,TX_SIZE tx_size,PREDICTION_MODE mode,const uint8_t * ref,int ref_stride,uint8_t * dst,int dst_stride,int aoff,int loff,int plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048399"></a>

## vp9_scale_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 40 · prototype

```
MV32 vp9_scale_mv(const MV * mv,int x,int y,const struct scale_factors * sf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048400"></a>

## vp9_setup_scale_factors_for_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 43 · prototype

```
void vp9_setup_scale_factors_for_frame(struct scale_factors * sf,int other_w,int other_h,int this_w,int this_h,int use_highbd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048401"></a>

## vp9_setup_scale_factors_for_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 47 · prototype

```
void vp9_setup_scale_factors_for_frame(struct scale_factors * sf,int other_w,int other_h,int this_w,int this_h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048402"></a>

## vp9_is_valid_scale

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 51 · function

```
INLINE int vp9_is_valid_scale(const struct scale_factors * sf)
```

AST · строки 51–54

```
52 Возвращает sf->x_scale_fp != REF_INVALID_SCALE && sf->y_scale_fp != REF_INVALID_SCALE
```

<a id="sym-2048403"></a>

## vp9_is_scaled

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 56 · function

```
INLINE int vp9_is_scaled(const struct scale_factors * sf)
```

AST · строки 56–59

```
57 Возвращает vp9_is_valid_scale(sf) && (sf->x_scale_fp != REF_NO_SCALE || sf->y_scale_fp != REF_NO_SCALE)
```

<a id="sym-2048404"></a>

## valid_ref_frame_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scale.h, строка 61 · function

```
INLINE int valid_ref_frame_size(int ref_width,int ref_height,int this_width,int this_height)
```

AST · строки 61–65

```
63 Возвращает 2 * this_width >= ref_width && 2 * this_height >= ref_height && this_width <= 16 * ref_width && this_height <= 16 * ref_height
```

<a id="sym-2048405"></a>

## get_coef_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scan.h, строка 35 · function

```
INLINE int get_coef_context(const int16_t * neighbors,const uint8_t * token_cache,int c)
```

AST · строки 35–40

```
37 Возвращает (1 + token_cache[neighbors[MAX_NEIGHBORS * c + 0]] + token_cache[neighbors[MAX_NEIGHBORS * c + 1]]) >> 1
```

<a id="sym-2048406"></a>

## get_scan

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_scan.h, строка 42 · function

```
INLINE const ScanOrder * get_scan(const MACROBLOCKD * xd,TX_SIZE tx_size,PLANE_TYPE type,int block_idx)
```

AST · строки 42–52

```
44 Объявляет — const MODE_INFO *const mi = xd->mi[0];
46 Если (is_inter_block(mi) || type != PLANE_TYPE_Y || xd->lossless)
47   Возвращает &vp9_default_scan_orders[tx_size]
48 Иначе
49   Объявляет — const PREDICTION_MODE mode = get_y_mode(mi, block_idx);
50   Возвращает &vp9_scan_orders[tx_size][intra_mode_to_tx_type_lookup[mode]]
```

<a id="sym-2048407"></a>

## segfeature_active

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 57 · function

```
INLINE int segfeature_active(const struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id)
```

AST · строки 57–61

```
60 Возвращает seg->enabled && (seg->feature_mask[segment_id] & (1 << feature_id))
```

<a id="sym-2048408"></a>

## vp9_clearall_segfeatures

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 63 · prototype

```
void vp9_clearall_segfeatures(struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048409"></a>

## vp9_enable_segfeature

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 65 · prototype

```
void vp9_enable_segfeature(struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048410"></a>

## vp9_seg_feature_data_max

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 68 · prototype

```
int vp9_seg_feature_data_max(SEG_LVL_FEATURES feature_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048411"></a>

## vp9_is_segfeature_signed

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 70 · prototype

```
int vp9_is_segfeature_signed(SEG_LVL_FEATURES feature_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048412"></a>

## vp9_set_segdata

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 72 · prototype

```
void vp9_set_segdata(struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id,int seg_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048413"></a>

## get_segdata

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_seg_common.h, строка 75 · function

```
INLINE int get_segdata(const struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id)
```

AST · строки 75–78

```
77 Возвращает seg->feature_data[segment_id][feature_id]
```

<a id="sym-2048414"></a>

## vp9_loop_filter_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 52 · prototype

```
void vp9_loop_filter_alloc(VP9LfSync * lf_sync,struct VP9Common * cm,int rows,int width,int num_workers)
```

Комментарий исходника

```
Allocate memory for loopfilter row synchronization.
```

<a id="sym-2048415"></a>

## vp9_loop_filter_dealloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 56 · prototype

```
void vp9_loop_filter_dealloc(VP9LfSync * lf_sync)
```

Комментарий исходника

```
Deallocate loopfilter synchronization related mutex and data.
```

<a id="sym-2048416"></a>

## vp9_loop_filter_frame_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 59 · prototype

```
void vp9_loop_filter_frame_mt(YV12_BUFFER_CONFIG * frame,struct VP9Common * cm,struct macroblockd_plane planes[MAX_MB_PLANE],int frame_filter_level,int y_only,int partial_frame,VPxWorker * workers,int num_workers,VP9LfSync * lf_sync)
```

Комментарий исходника

```
Multi-threaded loopfilter that uses the tile threads.
```

<a id="sym-2048417"></a>

## vp9_lpf_mt_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 66 · prototype

```
void vp9_lpf_mt_init(VP9LfSync * lf_sync,struct VP9Common * cm,int frame_filter_level,int num_workers)
```

Комментарий исходника

```
Multi-threaded loopfilter initialisations
```

<a id="sym-2048418"></a>

## vp9_loopfilter_rows

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 69 · prototype

```
void vp9_loopfilter_rows(LFWorkerData * lf_data,VP9LfSync * lf_sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048419"></a>

## vp9_set_row

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 71 · prototype

```
void vp9_set_row(VP9LfSync * lf_sync,int num_tiles,int row,int is_last_row,int corrupted)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048420"></a>

## vp9_loopfilter_job

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 74 · prototype

```
void vp9_loopfilter_job(LFWorkerData * lf_data,VP9LfSync * lf_sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048421"></a>

## vp9_accumulate_frame_counts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_thread_common.h, строка 76 · prototype

```
void vp9_accumulate_frame_counts(struct FRAME_COUNTS * accum,const struct FRAME_COUNTS * counts,int is_dec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048422"></a>

## vp9_tile_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_tile_common.h, строка 27 · prototype

```
void vp9_tile_init(TileInfo * tile,const struct VP9Common * cm,int row,int col)
```

Комментарий исходника

```
initializes 'tile->mi_(row|col)_(start|end)' for (row, col) based on
'cm->log2_tile_(rows|cols)' & 'cm->mi_(rows|cols)'
```

<a id="sym-2048423"></a>

## vp9_tile_set_row

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_tile_common.h, строка 30 · prototype

```
void vp9_tile_set_row(TileInfo * tile,const struct VP9Common * cm,int row)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048424"></a>

## vp9_tile_set_col

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_tile_common.h, строка 31 · prototype

```
void vp9_tile_set_col(TileInfo * tile,const struct VP9Common * cm,int col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048425"></a>

## vp9_get_tile_n_bits

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/common/vp9_tile_common.h, строка 33 · prototype

```
void vp9_get_tile_n_bits(int mi_cols,int * min_log2_tile_cols,int * max_log2_tile_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048426"></a>

## vp9_read_sync_code

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decodeframe.h, строка 23 · prototype

```
int vp9_read_sync_code(struct vpx_read_bit_buffer * const rb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048427"></a>

## vp9_read_frame_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decodeframe.h, строка 24 · prototype

```
void vp9_read_frame_size(struct vpx_read_bit_buffer * rb,int * width,int * height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048428"></a>

## vp9_read_profile

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decodeframe.h, строка 26 · prototype

```
BITSTREAM_PROFILE vp9_read_profile(struct vpx_read_bit_buffer * rb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048429"></a>

## vp9_decode_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decodeframe.h, строка 28 · prototype

```
void vp9_decode_frame(struct VP9Decoder * pbi,const uint8_t * data,const uint8_t * data_end,const uint8_t ** p_data_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048430"></a>

## vp9_read_mode_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decodemv.h, строка 22 · prototype

```
void vp9_read_mode_info(TileWorkerData * twd,VP9Decoder * const pbi,int mi_row,int mi_col,int x_mis,int y_mis)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048431"></a>

## vp9_receive_compressed_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 129 · prototype

```
int vp9_receive_compressed_data(struct VP9Decoder * pbi,size_t size,const uint8_t ** psource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048432"></a>

## vp9_get_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 132 · prototype

```
int vp9_get_raw_frame(struct VP9Decoder * pbi,YV12_BUFFER_CONFIG * sd,vp9_ppflags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048433"></a>

## vp9_copy_reference_dec

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 135 · prototype

```
vpx_codec_err_t vp9_copy_reference_dec(struct VP9Decoder * pbi,VP9_REFFRAME ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048434"></a>

## vp9_set_reference_dec

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 139 · prototype

```
vpx_codec_err_t vp9_set_reference_dec(VP9_COMMON * cm,VP9_REFFRAME ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048435"></a>

## read_marker

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 143 · function

```
INLINE uint8_t read_marker(vpx_decrypt_cb decrypt_cb,void * decrypt_state,const uint8_t * data)
```

AST · строки 143–151

```
145 Если (decrypt_cb)
146   Объявляет — uint8_t marker;
147   Вызывает decrypt_cb(decrypt_state, data, &marker, 1)
148   Возвращает marker
150 Возвращает *data
```

<a id="sym-2048436"></a>

## vp9_parse_superframe_index

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 155 · prototype

```
vpx_codec_err_t vp9_parse_superframe_index(const uint8_t * data,size_t data_sz,uint32_t sizes[8],int * count,vpx_decrypt_cb decrypt_cb,void * decrypt_state)
```

Комментарий исходника

```
This function is exposed for use in tests, as well as the inlined function
"read_marker".
```

<a id="sym-2048437"></a>

## vp9_decoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 160 · prototype

```
struct:VP9Decoder * vp9_decoder_create(BufferPool * const pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048438"></a>

## vp9_decoder_remove

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 162 · prototype

```
void vp9_decoder_remove(struct VP9Decoder * pbi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048439"></a>

## vp9_dec_alloc_row_mt_mem

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 164 · prototype

```
void vp9_dec_alloc_row_mt_mem(RowMTWorkerData * row_mt_worker_data,VP9_COMMON * cm,int num_sbs,int max_threads,int num_jobs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048440"></a>

## vp9_dec_free_row_mt_mem

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 167 · prototype

```
void vp9_dec_free_row_mt_mem(RowMTWorkerData * row_mt_worker_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048441"></a>

## decrease_ref_count

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_decoder.h, строка 169 · function

```
INLINE void decrease_ref_count(int idx,RefCntBuffer * const frame_bufs,BufferPool * const pool)
```

AST · строки 169–183

```
171 Если (idx >= 0 && frame_bufs[idx].ref_count > 0)
172   Операция — --frame_bufs[idx].ref_count
177   Если (!frame_bufs[idx].released && frame_bufs[idx].ref_count == 0 && frame_bufs[idx].raw_frame_buffer.priv)
179     Вызывает pool->release_fb_cb(pool->cb_priv, &frame_bufs[idx].raw_frame_buffer)
180     Записывает в frame_bufs[idx].released значение 1
```

<a id="sym-2048442"></a>

## vp9_decode_block_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_detokenize.h, строка 22 · prototype

```
int vp9_decode_block_tokens(TileWorkerData * twd,int plane,const ScanOrder * sc,int x,int y,TX_SIZE tx_size,int seg_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048443"></a>

## vp9_diff_update_prob

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_dsubexp.h, строка 20 · prototype

```
void vp9_diff_update_prob(vpx_reader * r,vpx_prob * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048444"></a>

## vp9_jobq_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 37 · prototype

```
void vp9_jobq_init(JobQueueRowMt * jobq,uint8_t * buf,size_t buf_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048445"></a>

## vp9_jobq_reset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 38 · prototype

```
void vp9_jobq_reset(JobQueueRowMt * jobq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048446"></a>

## vp9_jobq_deinit

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 39 · prototype

```
void vp9_jobq_deinit(JobQueueRowMt * jobq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048447"></a>

## vp9_jobq_terminate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 40 · prototype

```
void vp9_jobq_terminate(JobQueueRowMt * jobq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048448"></a>

## vp9_jobq_queue

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 41 · prototype

```
int vp9_jobq_queue(JobQueueRowMt * jobq,void * job,size_t job_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048449"></a>

## vp9_jobq_dequeue

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/decoder/vp9_job_queue.h, строка 42 · prototype

```
int vp9_jobq_dequeue(JobQueueRowMt * jobq,void * job,size_t job_size,int blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048450"></a>

## vp9_alt_ref_aq_create

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 57 · prototype

```
struct:ALT_REF_AQ * vp9_alt_ref_aq_create(void)
```

Комментарий исходника

```
!\brief Constructor

\return Instance of the class
```

<a id="sym-2048451"></a>

## vp9_alt_ref_aq_upload_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 64 · prototype

```
void vp9_alt_ref_aq_upload_map(struct ALT_REF_AQ * const self,const struct MATX_8U * segmentation_map)
```

Комментарий исходника

```
!\brief Upload segmentation_map to self object

\param    self             Instance of the class
\param    segmentation_map Segmentation map to upload
```

<a id="sym-2048452"></a>

## vp9_alt_ref_aq_disable_if

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 75 · prototype

```
int vp9_alt_ref_aq_disable_if(const struct ALT_REF_AQ * self,int segmentation_overhead,int bandwidth)
```

Комментарий исходника

```
!\brief Return pointer to the altref segmentation map

\param    self                    Instance of the class
\param    segmentation_overhead   Segmentation overhead in bytes
\param    bandwidth               Current frame bandwidth in bytes

\return  Boolean value to disable segmentation
```

<a id="sym-2048453"></a>

## vp9_alt_ref_aq_set_nsegments

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 87 · prototype

```
void vp9_alt_ref_aq_set_nsegments(struct ALT_REF_AQ * const self,int nsegments)
```

Комментарий исходника

```
!\brief Set number of segments

It is used for delta quantizer computations
and thus it can be larger than
maximum value of the segmentation map

\param    self        Instance of the class
\param    nsegments   Maximum number of segments
```

<a id="sym-2048454"></a>

## vp9_alt_ref_aq_setup_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 98 · prototype

```
void vp9_alt_ref_aq_setup_mode(struct ALT_REF_AQ * const self,struct VP9_COMP * const cpi)
```

Комментарий исходника

```
!\brief Set up LOOKAHEAD_AQ segmentation mode

Set up segmentation mode to LOOKAHEAD_AQ
(expected future frames prediction
 quality refering to the current frame).

\param    self    Instance of the class
\param    cpi     Encoder context
```

<a id="sym-2048455"></a>

## vp9_alt_ref_aq_setup_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 106 · prototype

```
void vp9_alt_ref_aq_setup_map(struct ALT_REF_AQ * const self,struct VP9_COMP * const cpi)
```

Комментарий исходника

```
!\brief Set up LOOKAHEAD_AQ segmentation map and delta quantizers

\param    self    Instance of the class
\param    cpi     Encoder context
```

<a id="sym-2048456"></a>

## vp9_alt_ref_aq_unset_all

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 114 · prototype

```
void vp9_alt_ref_aq_unset_all(struct ALT_REF_AQ * const self,struct VP9_COMP * const cpi)
```

Комментарий исходника

```
!\brief Restore main segmentation map mode and reset the class variables

\param    self    Instance of the class
\param    cpi     Encoder context
```

<a id="sym-2048457"></a>

## vp9_alt_ref_aq_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_alt_ref_aq.h, строка 121 · prototype

```
void vp9_alt_ref_aq_destroy(struct ALT_REF_AQ * const self)
```

Комментарий исходника

```
!\brief Destructor

\param    self    Instance of the class
```

<a id="sym-2048458"></a>

## vp9_360aq_segment_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_360.h, строка 20 · prototype

```
unsigned int vp9_360aq_segment_id(int mi_row,int mi_rows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048459"></a>

## vp9_360aq_frame_setup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_360.h, строка 21 · prototype

```
void vp9_360aq_frame_setup(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048460"></a>

## vp9_caq_select_segment

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_complexity.h, строка 24 · prototype

```
void vp9_caq_select_segment(struct VP9_COMP * cpi,struct macroblock *,BLOCK_SIZE bs,int mi_row,int mi_col,int projected_rate)
```

Комментарий исходника

```
Select a segment for the current Block.
```

<a id="sym-2048461"></a>

## vp9_setup_in_frame_q_adj

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_complexity.h, строка 30 · prototype

```
void vp9_setup_in_frame_q_adj(struct VP9_COMP * cpi)
```

Комментарий исходника

```
This function sets up a set of segments with delta Q values around
the baseline frame quantizer.
```

<a id="sym-2048462"></a>

## vp9_cyclic_refresh_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 80 · prototype

```
CYCLIC_REFRESH * vp9_cyclic_refresh_alloc(int mi_rows,int mi_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048463"></a>

## vp9_cyclic_refresh_free

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 82 · prototype

```
void vp9_cyclic_refresh_free(CYCLIC_REFRESH * cr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048464"></a>

## vp9_cyclic_refresh_estimate_bits_at_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 86 · prototype

```
int vp9_cyclic_refresh_estimate_bits_at_q(const struct VP9_COMP * cpi,double correction_factor)
```

Комментарий исходника

```
Estimate the bits, incorporating the delta-q from segment 1, after encoding
the frame.
```

<a id="sym-2048465"></a>

## vp9_cyclic_refresh_rc_bits_per_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 91 · prototype

```
int vp9_cyclic_refresh_rc_bits_per_mb(const struct VP9_COMP * cpi,int i,double correction_factor)
```

Комментарий исходника

```
Estimate the bits per mb, for a given q = i and a corresponding delta-q
(for segment 1), prior to encoding the frame.
```

<a id="sym-2048466"></a>

## vp9_cyclic_refresh_update_segment

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 97 · prototype

```
void vp9_cyclic_refresh_update_segment(struct VP9_COMP * const cpi,MODE_INFO * const mi,int mi_row,int mi_col,BLOCK_SIZE bsize,int64_t rate,int64_t dist,int skip,struct macroblock_plane * const p)
```

Комментарий исходника

```
Prior to coding a given prediction block, of size bsize at (mi_row, mi_col),
check if we should reset the segment_id, and update the cyclic_refresh map
and segmentation map.
```

<a id="sym-2048467"></a>

## vp9_cyclic_refresh_update_sb_postencode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 103 · prototype

```
void vp9_cyclic_refresh_update_sb_postencode(struct VP9_COMP * const cpi,const MODE_INFO * const mi,int mi_row,int mi_col,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048468"></a>

## vp9_cyclic_refresh_postencode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 112 · prototype

```
void vp9_cyclic_refresh_postencode(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
From the just encoded frame: update the actual number of blocks that were
applied the segment delta q, and the amount of low motion in the frame.
Also check conditions for forcing golden update, or preventing golden
update if the period is up.
```

<a id="sym-2048469"></a>

## vp9_cyclic_refresh_set_golden_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 115 · prototype

```
void vp9_cyclic_refresh_set_golden_update(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Set golden frame update interval, for non-svc 1 pass CBR mode.
```

<a id="sym-2048470"></a>

## vp9_cyclic_refresh_update_parameters

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 118 · prototype

```
void vp9_cyclic_refresh_update_parameters(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Set/update global/frame level refresh parameters.
```

<a id="sym-2048471"></a>

## vp9_cyclic_refresh_setup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 121 · prototype

```
void vp9_cyclic_refresh_setup(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Setup cyclic background refresh: set delta q and segmentation map.
```

<a id="sym-2048472"></a>

## vp9_cyclic_refresh_get_rdmult

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 123 · prototype

```
int vp9_cyclic_refresh_get_rdmult(const CYCLIC_REFRESH * cr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048473"></a>

## vp9_cyclic_refresh_reset_resize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 125 · prototype

```
void vp9_cyclic_refresh_reset_resize(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048474"></a>

## cyclic_refresh_segment_id_boosted

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 127 · function

```
INLINE int cyclic_refresh_segment_id_boosted(int segment_id)
```

AST · строки 127–130

```
128 Возвращает segment_id == CR_SEGMENT_ID_BOOST1 || segment_id == CR_SEGMENT_ID_BOOST2
```

<a id="sym-2048475"></a>

## cyclic_refresh_segment_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 132 · function

```
INLINE int cyclic_refresh_segment_id(int segment_id)
```

AST · строки 132–139

```
133 Если (segment_id == CR_SEGMENT_ID_BOOST1)
134   Возвращает CR_SEGMENT_ID_BOOST1
135 Иначе
135   Если (segment_id == CR_SEGMENT_ID_BOOST2)
136     Возвращает CR_SEGMENT_ID_BOOST2
137   Иначе
138     Возвращает CR_SEGMENT_ID_BASE
```

<a id="sym-2048476"></a>

## vp9_cyclic_refresh_limit_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_cyclicrefresh.h, строка 141 · prototype

```
void vp9_cyclic_refresh_limit_q(const struct VP9_COMP * cpi,int * q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048477"></a>

## vp9_vaq_segment_id

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_variance.h, строка 20 · prototype

```
unsigned int vp9_vaq_segment_id(int energy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048478"></a>

## vp9_vaq_frame_setup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_variance.h, строка 21 · prototype

```
void vp9_vaq_frame_setup(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048479"></a>

## vp9_get_sub_block_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_variance.h, строка 23 · prototype

```
void vp9_get_sub_block_energy(VP9_COMP * cpi,MACROBLOCK * mb,int mi_row,int mi_col,BLOCK_SIZE bsize,int * min_e,int * max_e)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048480"></a>

## vp9_block_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_variance.h, строка 26 · prototype

```
int vp9_block_energy(VP9_COMP * cpi,MACROBLOCK * x,BLOCK_SIZE bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048481"></a>

## vp9_log_block_var

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_aq_variance.h, строка 28 · prototype

```
double vp9_log_block_var(VP9_COMP * cpi,MACROBLOCK * x,BLOCK_SIZE bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048482"></a>

## vp9_get_refresh_mask

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_bitstream.h, строка 34 · prototype

```
int vp9_get_refresh_mask(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048483"></a>

## vp9_bitstream_encode_tiles_buffer_dealloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_bitstream.h, строка 36 · prototype

```
void vp9_bitstream_encode_tiles_buffer_dealloc(VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048484"></a>

## vp9_pack_bitstream

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_bitstream.h, строка 38 · prototype

```
void vp9_pack_bitstream(VP9_COMP * cpi,uint8_t * dest,size_t dest_size,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048485"></a>

## vp9_preserve_existing_gf

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_bitstream.h, строка 41 · function

```
INLINE int vp9_preserve_existing_gf(VP9_COMP * cpi)
```

AST · строки 41–44

```
42 Возвращает cpi->refresh_golden_frame && cpi->rc.is_src_frame_alt_ref && !cpi->use_svc
```

<a id="sym-2048486"></a>

## vp9_get_blockiness

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_blockiness.h, строка 18 · prototype

```
double vp9_get_blockiness(const uint8_t * img1,int img1_pitch,const uint8_t * img2,int img2_pitch,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048487"></a>

## vp9_setup_pc_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_context_tree.h, строка 99 · prototype

```
void vp9_setup_pc_tree(struct VP9Common * cm,struct ThreadData * td)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048488"></a>

## vp9_free_pc_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_context_tree.h, строка 100 · prototype

```
void vp9_free_pc_tree(struct ThreadData * td)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048489"></a>

## cost_branch256

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_cost.h, строка 32 · function

```
INLINE uint64_t cost_branch256(const unsigned int ct[2],vpx_prob p)
```

AST · строки 32–34

```
33 Возвращает (uint64_t)ct[0] * vp9_cost_zero(p) + (uint64_t)ct[1] * vp9_cost_one(p)
```

<a id="sym-2048490"></a>

## treed_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_cost.h, строка 36 · function

```
INLINE int treed_cost(vpx_tree tree,const vpx_prob * probs,int bits,int len)
```

AST · строки 36–48

```
38 Объявляет — int cost = 0;
39 Объявляет — vpx_tree_index i = 0;
41 Тело цикла — do
42   Объявляет — const int bit = (bits >> --len) & 1;
43   Обновляет cost операцией += с vp9_cost_bit(probs[i >> 1], bit)
44   Записывает в i значение tree[i + bit]
41 Условие продолжения — (len)
47 Возвращает cost
```

<a id="sym-2048491"></a>

## vp9_cost_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_cost.h, строка 50 · prototype

```
void vp9_cost_tokens(int * costs,const vpx_prob * probs,vpx_tree tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048492"></a>

## vp9_cost_tokens_skip

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_cost.h, строка 51 · prototype

```
void vp9_cost_tokens_skip(int * costs,const vpx_prob * probs,vpx_tree tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048493"></a>

## vp9_denoiser_update_frame_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 73 · prototype

```
void vp9_denoiser_update_frame_info(VP9_DENOISER * denoiser,YV12_BUFFER_CONFIG src,struct SVC * svc,FRAME_TYPE frame_type,int refresh_alt_ref_frame,int refresh_golden_frame,int refresh_last_frame,int alt_fb_idx,int gld_fb_idx,int lst_fb_idx,int resized,int svc_refresh_denoiser_buffers,int second_spatial_layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048494"></a>

## vp9_denoiser_denoise

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 79 · prototype

```
void vp9_denoiser_denoise(struct VP9_COMP * cpi,MACROBLOCK * mb,int mi_row,int mi_col,BLOCK_SIZE bs,PICK_MODE_CONTEXT * ctx,VP9_DENOISER_DECISION * denoiser_decision,int use_gf_temporal_ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048495"></a>

## vp9_denoiser_reset_frame_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 84 · prototype

```
void vp9_denoiser_reset_frame_stats(PICK_MODE_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048496"></a>

## vp9_denoiser_update_frame_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 86 · prototype

```
void vp9_denoiser_update_frame_stats(MODE_INFO * mi,unsigned int sse,PREDICTION_MODE mode,PICK_MODE_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048497"></a>

## vp9_denoiser_realloc_svc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 90 · prototype

```
int vp9_denoiser_realloc_svc(VP9_COMMON * cm,VP9_DENOISER * denoiser,struct SVC * svc,int svc_buf_shift,int refresh_alt,int refresh_gld,int refresh_lst,int alt_fb_idx,int gld_fb_idx,int lst_fb_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048498"></a>

## vp9_denoiser_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 95 · prototype

```
int vp9_denoiser_alloc(VP9_COMMON * cm,struct SVC * svc,VP9_DENOISER * denoiser,int use_svc,int noise_sen,int width,int height,int ssx,int ssy,int use_highbitdepth,int border)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048499"></a>

## total_adj_strong_thresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 107 · function

```
INLINE int total_adj_strong_thresh(BLOCK_SIZE bs,int increase_denoising)
```

AST · строки 107–110

```
109 Возвращает (1 << num_pels_log2_lookup[bs]) * (increase_denoising ? 3 : 2)
```

<a id="sym-2048500"></a>

## vp9_denoiser_free

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 113 · prototype

```
void vp9_denoiser_free(VP9_DENOISER * denoiser)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048501"></a>

## vp9_denoiser_set_noise_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 115 · prototype

```
void vp9_denoiser_set_noise_level(struct VP9_COMP * const cpi,int noise_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048502"></a>

## vp9_denoiser_reset_on_first_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 117 · prototype

```
void vp9_denoiser_reset_on_first_frame(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048503"></a>

## vp9_scale_part_thresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 119 · prototype

```
int64_t vp9_scale_part_thresh(int64_t threshold,VP9_DENOISER_LEVEL noise_level,int content_state,int temporal_layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048504"></a>

## vp9_scale_acskip_thresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 122 · prototype

```
int64_t vp9_scale_acskip_thresh(int64_t threshold,VP9_DENOISER_LEVEL noise_level,int abs_sumdiff,int temporal_layer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048505"></a>

## vp9_denoiser_update_ref_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_denoiser.h, строка 126 · prototype

```
void vp9_denoiser_update_ref_frame(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048506"></a>

## vp9_setup_src_planes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 32 · prototype

```
void vp9_setup_src_planes(struct macroblock * x,const struct yv12_buffer_config * src,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048507"></a>

## vp9_encode_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 36 · prototype

```
void vp9_encode_frame(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048508"></a>

## vp9_init_tile_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 38 · prototype

```
void vp9_init_tile_data(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048509"></a>

## vp9_encode_tile

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 39 · prototype

```
void vp9_encode_tile(struct VP9_COMP * cpi,struct ThreadData * td,int tile_row,int tile_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048510"></a>

## vp9_encode_sb_row

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 42 · prototype

```
void vp9_encode_sb_row(struct VP9_COMP * cpi,struct ThreadData * td,int tile_row,int tile_col,int mi_row)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048511"></a>

## vp9_set_variance_partition_thresholds

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 45 · prototype

```
void vp9_set_variance_partition_thresholds(struct VP9_COMP * cpi,int q,int content_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048512"></a>

## vp9_kmeans

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 49 · prototype

```
void vp9_kmeans(double * ctr_ls,double * boundary_ls,int * count_ls,int k,struct KMEANS_DATA * arr,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048513"></a>

## vp9_get_group_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodeframe.h, строка 51 · prototype

```
int vp9_get_group_idx(double value,double * boundary_ls,int k)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048514"></a>

## vp9_optimize_b

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 36 · prototype

```
int vp9_optimize_b(MACROBLOCK * mb,int plane,int block,TX_SIZE tx_size,int ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048515"></a>

## vp9_encode_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 38 · prototype

```
void vp9_encode_sb(MACROBLOCK * x,BLOCK_SIZE bsize,int mi_row,int mi_col,int output_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048516"></a>

## vp9_encode_sby_pass1

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 40 · prototype

```
void vp9_encode_sby_pass1(MACROBLOCK * x,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048517"></a>

## vp9_xform_quant_fp

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 41 · prototype

```
void vp9_xform_quant_fp(MACROBLOCK * x,int plane,int block,int row,int col,BLOCK_SIZE plane_bsize,TX_SIZE tx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048518"></a>

## vp9_xform_quant_dc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 43 · prototype

```
void vp9_xform_quant_dc(MACROBLOCK * x,int plane,int block,int row,int col,BLOCK_SIZE plane_bsize,TX_SIZE tx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048519"></a>

## vp9_xform_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 45 · prototype

```
void vp9_xform_quant(MACROBLOCK * x,int plane,int block,int row,int col,BLOCK_SIZE plane_bsize,TX_SIZE tx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048520"></a>

## vp9_subtract_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 48 · prototype

```
void vp9_subtract_plane(MACROBLOCK * x,BLOCK_SIZE bsize,int plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048521"></a>

## vp9_encode_block_intra

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 50 · prototype

```
void vp9_encode_block_intra(int plane,int block,int row,int col,BLOCK_SIZE plane_bsize,TX_SIZE tx_size,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048522"></a>

## vp9_encode_intra_block_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemb.h, строка 53 · prototype

```
void vp9_encode_intra_block_plane(MACROBLOCK * x,BLOCK_SIZE bsize,int plane,int enable_trellis_opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048523"></a>

## vp9_entropy_mv_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemv.h, строка 20 · prototype

```
void vp9_entropy_mv_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048524"></a>

## vp9_write_nmv_probs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemv.h, строка 22 · prototype

```
void vp9_write_nmv_probs(VP9_COMMON * cm,int usehp,vpx_writer * w,nmv_context_counts * const counts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048525"></a>

## vp9_encode_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemv.h, строка 25 · prototype

```
void vp9_encode_mv(VP9_COMP * cpi,vpx_writer * w,const MV * mv,const MV * ref,const nmv_context * mvctx,int usehp,unsigned int * const max_mv_magnitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048526"></a>

## vp9_build_nmv_cost_table

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemv.h, строка 29 · prototype

```
void vp9_build_nmv_cost_table(int * mvjoint,int * mvcost[2],const nmv_context * ctx,int usehp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048527"></a>

## vp9_update_mv_count

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encodemv.h, строка 32 · prototype

```
void vp9_update_mv_count(ThreadData * td)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048528"></a>

## is_lossless_requested

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 288 · function

```
INLINE int is_lossless_requested(const VP9EncoderConfig * cfg)
```

AST · строки 288–290

```
289 Возвращает cfg->best_allowed_q == 0 && cfg->worst_allowed_q == 0
```

<a id="sym-2048529"></a>

## gop_command_on

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 545 · function

```
INLINE void gop_command_on(GOP_COMMAND * gop_command,int show_frame_count,int use_alt_ref)
```

AST · строки 545–550

```
547 Записывает в gop_command->use значение 1
548 Записывает в gop_command->show_frame_count значение show_frame_count
549 Записывает в gop_command->use_alt_ref значение use_alt_ref
```

<a id="sym-2048530"></a>

## gop_command_off

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 552 · function

```
INLINE void gop_command_off(GOP_COMMAND * gop_command)
```

AST · строки 552–556

```
553 Записывает в gop_command->use значение 0
554 Записывает в gop_command->show_frame_count значение 0
555 Записывает в gop_command->use_alt_ref значение 0
```

<a id="sym-2048531"></a>

## gop_command_coding_frame_count

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 558 · function

```
INLINE int gop_command_coding_frame_count(const GOP_COMMAND * gop_command)
```

AST · строки 558–565

```
560 Если (gop_command->use == 0)
561   Вызывает assert(0)
562   Возвращает -1
564 Возвращает gop_command->show_frame_count + gop_command->use_alt_ref
```

<a id="sym-2048532"></a>

## get_encode_frame_type

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 580 · function

```
INLINE ENCODE_FRAME_TYPE get_encode_frame_type(FRAME_UPDATE_TYPE update_type)
```

AST · строки 580–592

```
581 Выбор ветви — switch (update_type)
582   Ветка KF_UPDATE
582     Возвращает ENCODE_FRAME_TYPE_KEY
583   Ветка ARF_UPDATE
583     Возвращает ENCODE_FRAME_TYPE_ALTREF
584   Ветка GF_UPDATE
584     Возвращает ENCODE_FRAME_TYPE_GOLDEN
585   Ветка OVERLAY_UPDATE
585     Возвращает ENCODE_FRAME_TYPE_OVERLAY
586   Ветка LF_UPDATE
586     Возвращает ENCODE_FRAME_TYPE_INTER
587   Ветка default
588     Вызывает fprintf(stderr, "Unsupported update_type %d\n", update_type)
589     Вызывает abort()
590     Возвращает ENCODE_FRAME_TYPE_INTER
```

<a id="sym-2048533"></a>

## encode_command_set_gop_command

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 613 · function

```
INLINE void encode_command_set_gop_command(ENCODE_COMMAND * encode_command,GOP_COMMAND gop_command)
```

Выполняет присваивание encode_command->gop_command из gop_command. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 613–616

```
615 Записывает в encode_command->gop_command значение gop_command
```

<a id="sym-2048534"></a>

## encode_command_set_external_quantize_index

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 618 · function

```
INLINE void encode_command_set_external_quantize_index(ENCODE_COMMAND * encode_command,int quantize_index)
```

AST · строки 618–622

```
620 Записывает в encode_command->use_external_quantize_index значение 1
621 Записывает в encode_command->external_quantize_index значение quantize_index
```

<a id="sym-2048535"></a>

## encode_command_reset_external_quantize_index

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 624 · function

```
INLINE void encode_command_reset_external_quantize_index(ENCODE_COMMAND * encode_command)
```

AST · строки 624–628

```
626 Записывает в encode_command->use_external_quantize_index значение 0
627 Записывает в encode_command->external_quantize_index значение -1
```

<a id="sym-2048536"></a>

## encode_command_set_target_frame_bits

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 630 · function

```
INLINE void encode_command_set_target_frame_bits(ENCODE_COMMAND * encode_command,int target_frame_bits,double target_frame_bits_error_percent)
```

AST · строки 630–637

```
633 Записывает в encode_command->use_external_target_frame_bits значение 1
634 Записывает в encode_command->target_frame_bits значение target_frame_bits
635 Записывает в encode_command->target_frame_bits_error_percent значение target_frame_bits_error_percent
```

<a id="sym-2048537"></a>

## encode_command_reset_target_frame_bits

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 639 · function

```
INLINE void encode_command_reset_target_frame_bits(ENCODE_COMMAND * encode_command)
```

AST · строки 639–644

```
641 Записывает в encode_command->use_external_target_frame_bits значение 0
642 Записывает в encode_command->target_frame_bits значение -1
643 Записывает в encode_command->target_frame_bits_error_percent значение 0
```

<a id="sym-2048538"></a>

## encode_command_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 646 · function

```
INLINE void encode_command_init(ENCODE_COMMAND * encode_command)
```

AST · строки 646–651

```
647 Вызывает vp9_zero(*encode_command)
648 Вызывает encode_command_reset_external_quantize_index(encode_command)
649 Вызывает encode_command_reset_target_frame_bits(encode_command)
650 Вызывает gop_command_off(&encode_command->gop_command)
```

<a id="sym-2048539"></a>

## get_num_unit_4x4

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 655 · function

```
INLINE int get_num_unit_4x4(int size)
```

AST · строки 655–655

```
655 Возвращает (size + 3) >> 2
```

<a id="sym-2048540"></a>

## get_num_unit_16x16

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 658 · function

```
INLINE int get_num_unit_16x16(int size)
```

AST · строки 658–658

```
658 Возвращает (size + 15) >> 4
```

<a id="sym-2048541"></a>

## get_component_name

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 692 · function

```
INLINE char const * get_component_name(int index)
```

AST · строки 692–724

```
693 Выбор ветви — switch (index)
694   Ветка vp9_get_compressed_data_time
694     Возвращает "vp9_get_compressed_data_time"
695   Ветка vp9_temporal_filter_time
695     Возвращает "vp9_temporal_filter_time"
696   Ветка vp9_rc_get_second_pass_params_time
697     Возвращает "vp9_rc_get_second_pass_params_time"
698   Ветка setup_tpl_stats_time
698     Возвращает "setup_tpl_stats_time"
699   Ветка Pass2Encode_time
699     Возвращает "Pass2Encode_time"
701   Ветка encode_with_recode_loop_time
701     Возвращает "encode_with_recode_loop_time"
702   Ветка loopfilter_frame_time
702     Возвращает "loopfilter_frame_time"
703   Ветка vp9_pack_bitstream_time
703     Возвращает "vp9_pack_bitstream_time"
705   Ветка encode_frame_internal_time
705     Возвращает "encode_frame_internal_time"
706   Ветка rd_pick_partition_time
706     Возвращает "rd_pick_partition_time"
707   Ветка rd_pick_sb_modes_time
707     Возвращает "rd_pick_sb_modes_time"
708   Ветка encode_sb_time
708     Возвращает "encode_sb_time"
710   Ветка vp9_rd_pick_inter_mode_sb_time
711     Возвращает "vp9_rd_pick_inter_mode_sb_time"
712   Ветка vp9_rd_pick_inter_mode_sub8x8_time
713     Возвращает "vp9_rd_pick_inter_mode_sub8x8_time"
715   Ветка intra_mode_search_time
715     Возвращает "intra_mode_search_time"
716   Ветка handle_inter_mode_time
716     Возвращает "handle_inter_mode_time"
717   Ветка single_motion_search_time
717     Возвращает "single_motion_search_time"
718   Ветка joint_motion_search_time
718     Возвращает "joint_motion_search_time"
719   Ветка interp_filter_time
719     Возвращает "interp_filter_time"
721   Ветка default
721     Вызывает assert(0)
723 Возвращает "error"
```

<a id="sym-2048542"></a>

## partition_info_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1075 · function

```
INLINE void partition_info_init(struct VP9_COMP * cpi)
```

AST · строки 1075–1084

```
1076 Объявляет — VP9_COMMON *const cm = &cpi->common;
1077 Объявляет — const int unit_width = get_num_unit_4x4(cpi->frame_info.frame_width);
1078 Объявляет — const int unit_height = get_num_unit_4x4(cpi->frame_info.frame_height);
1079 Вызывает CHECK_MEM_ERROR(&cm->error, cpi->partition_info, (PARTITION_INFO *)vpx_calloc(unit_width * unit_height, sizeof(PARTITION_INFO)))
1082 Вызывает memset(cpi->partition_info, 0, unit_width * unit_height * sizeof(PARTITION_INFO))
```

<a id="sym-2048543"></a>

## free_partition_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1088 · function

```
INLINE void free_partition_info(struct VP9_COMP * cpi)
```

AST · строки 1088–1091

```
1089 Вызывает vpx_free(cpi->partition_info)
1090 Записывает в cpi->partition_info значение NULL
```

<a id="sym-2048544"></a>

## reset_mv_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1093 · function

```
INLINE void reset_mv_info(MOTION_VECTOR_INFO * mv_info)
```

AST · строки 1093–1098

```
1094 Записывает в mv_info->ref_frame[0] значение NO_REF_FRAME
1095 Записывает в mv_info->ref_frame[1] значение NO_REF_FRAME
1096 Записывает в mv_info->mv[0].as_int значение INVALID_MV
1097 Записывает в mv_info->mv[1].as_int значение INVALID_MV
```

<a id="sym-2048545"></a>

## motion_vector_info_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1103 · function

```
INLINE void motion_vector_info_init(struct VP9_COMP * cpi)
```

AST · строки 1103–1112

```
1104 Объявляет — VP9_COMMON *const cm = &cpi->common;
1105 Объявляет — const int unit_width = get_num_unit_4x4(cpi->frame_info.frame_width);
1106 Объявляет — const int unit_height = get_num_unit_4x4(cpi->frame_info.frame_height);
1107 Вызывает CHECK_MEM_ERROR(&cm->error, cpi->motion_vector_info, (MOTION_VECTOR_INFO *)vpx_calloc(unit_width * unit_height, sizeof(MOTION_VECTOR_INFO)))
1110 Вызывает memset(cpi->motion_vector_info, 0, unit_width * unit_height * sizeof(MOTION_VECTOR_INFO))
```

<a id="sym-2048546"></a>

## free_motion_vector_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1116 · function

```
INLINE void free_motion_vector_info(struct VP9_COMP * cpi)
```

AST · строки 1116–1119

```
1117 Вызывает vpx_free(cpi->motion_vector_info)
1118 Записывает в cpi->motion_vector_info значение NULL
```

<a id="sym-2048547"></a>

## tpl_stats_info_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1123 · function

```
INLINE void tpl_stats_info_init(struct VP9_COMP * cpi)
```

AST · строки 1123–1129

```
1124 Объявляет — VP9_COMMON *const cm = &cpi->common;
1125 Вызывает CHECK_MEM_ERROR( &cm->error, cpi->tpl_stats_info, (TplDepStats *)vpx_calloc(MAX_LAG_BUFFERS, sizeof(TplDepStats)))
1128 Вызывает memset(cpi->tpl_stats_info, 0, MAX_LAG_BUFFERS * sizeof(TplDepStats))
```

<a id="sym-2048548"></a>

## free_tpl_stats_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1133 · function

```
INLINE void free_tpl_stats_info(struct VP9_COMP * cpi)
```

AST · строки 1133–1136

```
1134 Вызывает vpx_free(cpi->tpl_stats_info)
1135 Записывает в cpi->tpl_stats_info значение NULL
```

<a id="sym-2048549"></a>

## fp_motion_vector_info_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1141 · function

```
INLINE void fp_motion_vector_info_init(struct VP9_COMP * cpi)
```

AST · строки 1141–1148

```
1142 Объявляет — VP9_COMMON *const cm = &cpi->common;
1143 Объявляет — const int unit_width = get_num_unit_16x16(cpi->frame_info.frame_width);
1144 Объявляет — const int unit_height = get_num_unit_16x16(cpi->frame_info.frame_height);
1145 Вызывает CHECK_MEM_ERROR(&cm->error, cpi->fp_motion_vector_info, (MOTION_VECTOR_INFO *)vpx_calloc(unit_width * unit_height, sizeof(MOTION_VECTOR_INFO)))
```

<a id="sym-2048550"></a>

## fp_motion_vector_info_reset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1150 · function

```
INLINE void fp_motion_vector_info_reset(int frame_width,int frame_height,MOTION_VECTOR_INFO * fp_motion_vector_info)
```

AST · строки 1150–1159

```
1153 Объявляет — const int unit_width = get_num_unit_16x16(frame_width);
1154 Объявляет — const int unit_height = get_num_unit_16x16(frame_height);
1155 Объявляет — int i;
1156 Цикл — for (i = 0; i < unit_width * unit_height; ++i)
1157   Вызывает reset_mv_info(fp_motion_vector_info + i)
```

<a id="sym-2048551"></a>

## free_fp_motion_vector_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1163 · function

```
INLINE void free_fp_motion_vector_info(struct VP9_COMP * cpi)
```

AST · строки 1163–1166

```
1164 Вызывает vpx_free(cpi->fp_motion_vector_info)
1165 Записывает в cpi->fp_motion_vector_info значение NULL
```

<a id="sym-2048552"></a>

## vp9_init_encode_frame_result

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1207 · prototype

```
void vp9_init_encode_frame_result(ENCODE_FRAME_RESULT * encode_frame_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048553"></a>

## vp9_initialize_enc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1209 · prototype

```
void vp9_initialize_enc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048554"></a>

## vp9_update_compressor_with_img_fmt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1211 · prototype

```
void vp9_update_compressor_with_img_fmt(VP9_COMP * cpi,vpx_img_fmt_t img_fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048555"></a>

## vp9_create_compressor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1212 · prototype

```
struct:VP9_COMP * vp9_create_compressor(const VP9EncoderConfig * oxcf,BufferPool * const pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048556"></a>

## vp9_remove_compressor

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1214 · prototype

```
void vp9_remove_compressor(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048557"></a>

## vp9_change_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1216 · prototype

```
void vp9_change_config(VP9_COMP * cpi,const VP9EncoderConfig * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048558"></a>

## vp9_receive_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1220 · prototype

```
int vp9_receive_raw_frame(VP9_COMP * cpi,vpx_enc_frame_flags_t frame_flags,YV12_BUFFER_CONFIG * sd,int64_t time_stamp,int64_t end_time)
```

Комментарий исходника

```
receive a frames worth of data. caller can assume that a copy of this
frame is made and not just a copy of the pointer..
```

<a id="sym-2048559"></a>

## vp9_get_compressed_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1224 · prototype

```
int vp9_get_compressed_data(VP9_COMP * cpi,unsigned int * frame_flags,size_t * size,uint8_t * dest,size_t dest_size,int64_t * time_stamp,int64_t * time_end,int flush,ENCODE_FRAME_RESULT * encode_frame_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048560"></a>

## vp9_get_preview_raw_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1229 · prototype

```
int vp9_get_preview_raw_frame(VP9_COMP * cpi,YV12_BUFFER_CONFIG * dest,vp9_ppflags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048561"></a>

## vp9_use_as_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1232 · prototype

```
int vp9_use_as_reference(VP9_COMP * cpi,int ref_frame_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048562"></a>

## vp9_update_reference

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1234 · prototype

```
void vp9_update_reference(VP9_COMP * cpi,int ref_frame_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048563"></a>

## vp9_copy_reference_enc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1236 · prototype

```
int vp9_copy_reference_enc(VP9_COMP * cpi,VP9_REFFRAME ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048564"></a>

## vp9_set_reference_enc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1239 · prototype

```
int vp9_set_reference_enc(VP9_COMP * cpi,VP9_REFFRAME ref_frame_flag,YV12_BUFFER_CONFIG * sd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048565"></a>

## vp9_update_entropy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1242 · prototype

```
int vp9_update_entropy(VP9_COMP * cpi,int update)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048566"></a>

## vp9_set_active_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1244 · prototype

```
int vp9_set_active_map(VP9_COMP * cpi,unsigned char * new_map_16x16,int rows,int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048567"></a>

## vp9_get_active_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1247 · prototype

```
int vp9_get_active_map(VP9_COMP * cpi,unsigned char * new_map_16x16,int rows,int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048568"></a>

## vp9_set_internal_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1250 · prototype

```
int vp9_set_internal_size(VP9_COMP * cpi,VPX_SCALING_MODE horiz_mode,VPX_SCALING_MODE vert_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048569"></a>

## vp9_set_size_literal

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1253 · prototype

```
int vp9_set_size_literal(VP9_COMP * cpi,unsigned int width,unsigned int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048570"></a>

## vp9_set_svc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1256 · prototype

```
void vp9_set_svc(VP9_COMP * cpi,int use_svc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048571"></a>

## vp9_check_reset_rc_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1262 · prototype

```
void vp9_check_reset_rc_flag(VP9_COMP * cpi)
```

Комментарий исходника

```
Check for resetting the rc flags (rc_1_frame, rc_2_frame) if the
configuration change has a large change in avg_frame_bandwidth.
For SVC check for resetting based on spatial layer average bandwidth.
Also reset buffer level to optimal level.
```

<a id="sym-2048572"></a>

## vp9_set_rc_buffer_sizes

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1264 · prototype

```
void vp9_set_rc_buffer_sizes(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048573"></a>

## stack_pop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1266 · function

```
INLINE int stack_pop(int * stack,int stack_size)
```

AST · строки 1266–1272

```
1267 Объявляет — int idx;
1268 Объявляет — const int r = stack[0];
1269 Цикл — for (idx = 1; idx < stack_size; ++idx)
1269   Записывает в stack[idx - 1] значение stack[idx]
1271 Возвращает r
```

<a id="sym-2048574"></a>

## stack_top

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1274 · function

```
INLINE int stack_top(const int * stack)
```

Возвращает результат индексирования stack значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа stack.

AST · строки 1274–1274

```
1274 Возвращает stack[0]
```

<a id="sym-2048575"></a>

## stack_push

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1276 · function

```
INLINE void stack_push(int * stack,int new_item,int stack_size)
```

AST · строки 1276–1280

```
1277 Объявляет — int idx;
1278 Цикл — for (idx = stack_size; idx > 0; --idx)
1278   Записывает в stack[idx] значение stack[idx - 1]
1279 Записывает в stack[0] значение new_item
```

<a id="sym-2048576"></a>

## stack_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1282 · function

```
INLINE void stack_init(int * stack,int length)
```

AST · строки 1282–1285

```
1283 Объявляет — int idx;
1284 Цикл — for (idx = 0; idx < length; ++idx)
1284   Записывает в stack[idx] значение -1
```

<a id="sym-2048577"></a>

## vp9_get_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1287 · prototype

```
int vp9_get_quantizer(const VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048578"></a>

## frame_is_kf_gf_arf

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1289 · function

```
INLINE int frame_is_kf_gf_arf(const VP9_COMP * cpi)
```

AST · строки 1289–1292

```
1290 Возвращает frame_is_intra_only(&cpi->common) || cpi->refresh_alt_ref_frame || (cpi->refresh_golden_frame && !cpi->rc.is_src_frame_alt_ref)
```

<a id="sym-2048579"></a>

## ref_frame_to_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1294 · function

```
INLINE int ref_frame_to_flag(int8_t ref_frame)
```

AST · строки 1294–1299

```
1295 Объявляет — static const int kVp9RefFlagList[4] = { 0, VP9_LAST_FLAG, VP9_GOLD_FLAG, VP9_ALT_FLAG };
1297 Вызывает assert(ref_frame >= LAST_FRAME && ref_frame <= ALTREF_FRAME)
1298 Возвращает kVp9RefFlagList[ref_frame]
```

<a id="sym-2048580"></a>

## get_ref_frame_map_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1301 · function

```
INLINE int get_ref_frame_map_idx(const VP9_COMP * cpi,MV_REFERENCE_FRAME ref_frame)
```

AST · строки 1301–1310

```
1303 Если (ref_frame == LAST_FRAME)
1304   Возвращает cpi->lst_fb_idx
1305 Иначе
1305   Если (ref_frame == GOLDEN_FRAME)
1306     Возвращает cpi->gld_fb_idx
1307   Иначе
1308     Возвращает cpi->alt_fb_idx
```

<a id="sym-2048581"></a>

## get_ref_frame_buf_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1312 · function

```
INLINE int get_ref_frame_buf_idx(const VP9_COMP * const cpi,int ref_frame)
```

AST · строки 1312–1317

```
1314 Объявляет — const VP9_COMMON *const cm = &cpi->common;
1315 Объявляет — const int map_idx = get_ref_frame_map_idx(cpi, ref_frame);
1316 Возвращает (map_idx != INVALID_IDX) ? cm->ref_frame_map[map_idx] : INVALID_IDX
```

<a id="sym-2048582"></a>

## get_ref_cnt_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1319 · function

```
INLINE RefCntBuffer * get_ref_cnt_buffer(const VP9_COMMON * cm,int fb_idx)
```

Границы Ctags · строки 1319–1322

```
1321 Возвращает fb_idx != INVALID_IDX ? &cm->buffer_pool->frame_bufs[fb_idx] : NULL
```

<a id="sym-2048583"></a>

## get_ref_frame_bufs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1324 · function

```
INLINE void get_ref_frame_bufs(const VP9_COMP * cpi,RefCntBuffer * ref_frame_bufs[MAX_INTER_REF_FRAMES])
```

AST · строки 1324–1333

```
1326 Объявляет — const VP9_COMMON *const cm = &cpi->common;
1327 Объявляет — MV_REFERENCE_FRAME ref_frame;
1328 Цикл — for (ref_frame = LAST_FRAME; ref_frame < MAX_REF_FRAMES; ++ref_frame)
1329   Объявляет — int ref_frame_buf_idx = get_ref_frame_buf_idx(cpi, ref_frame);
1330   Объявляет — int inter_ref_idx = mv_ref_frame_to_inter_ref_idx(ref_frame);
1331   Записывает в ref_frame_bufs[inter_ref_idx] значение get_ref_cnt_buffer(cm, ref_frame_buf_idx)
```

<a id="sym-2048584"></a>

## get_ref_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1335 · function

```
INLINE YV12_BUFFER_CONFIG * get_ref_frame_buffer(const VP9_COMP * const cpi,MV_REFERENCE_FRAME ref_frame)
```

Границы Ctags · строки 1335–1341

```
1337 Объявляет — const VP9_COMMON *const cm = &cpi->common;
1338 Объявляет — const int buf_idx = get_ref_frame_buf_idx(cpi, ref_frame);
1339 Возвращает buf_idx != INVALID_IDX ? &cm->buffer_pool->frame_bufs[buf_idx].buf : NULL
```

<a id="sym-2048585"></a>

## get_token_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1343 · function

```
INLINE int get_token_alloc(int mb_rows,int mb_cols)
```

AST · строки 1343–1350

```
1349 Возвращает mb_rows * mb_cols * (16 * 16 * 3 + 4)
```

<a id="sym-2048586"></a>

## allocated_tokens

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1354 · function

```
INLINE int allocated_tokens(TileInfo tile)
```

AST · строки 1354–1359

```
1355 Объявляет — int tile_mb_rows = (tile.mi_row_end - tile.mi_row_start + 1) >> 1;
1356 Объявляет — int tile_mb_cols = (tile.mi_col_end - tile.mi_col_start + 1) >> 1;
1358 Возвращает get_token_alloc(tile_mb_rows, tile_mb_cols)
```

<a id="sym-2048587"></a>

## get_start_tok

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1361 · function

```
INLINE void get_start_tok(VP9_COMP * cpi,int tile_row,int tile_col,int mi_row,TOKENEXTRA ** tok)
```

AST · строки 1361–1373

```
1363 Объявляет — VP9_COMMON *const cm = &cpi->common;
1364 Объявляет — const int tile_cols = 1 << cm->log2_tile_cols;
1365 Объявляет — TileDataEnc *this_tile = &cpi->tile_data[tile_row * tile_cols + tile_col];
1366 Объявляет — const TileInfo *const tile_info = &this_tile->tile_info;
1368 Объявляет — int tile_mb_cols = (tile_info->mi_col_end - tile_info->mi_col_start + 1) >> 1;
1369 Объявляет — const int mb_row = (mi_row - tile_info->mi_row_start) >> 1;
1371 Записывает в *tok значение cpi->tile_tok[tile_row][tile_col] + get_token_alloc(mb_row, tile_mb_cols)
```

<a id="sym-2048588"></a>

## vp9_get_y_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1375 · prototype

```
int64_t vp9_get_y_sse(const YV12_BUFFER_CONFIG * a,const YV12_BUFFER_CONFIG * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048589"></a>

## vp9_highbd_get_y_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1377 · prototype

```
int64_t vp9_highbd_get_y_sse(const YV12_BUFFER_CONFIG * a,const YV12_BUFFER_CONFIG * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048590"></a>

## vp9_scale_references

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1381 · prototype

```
void vp9_scale_references(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048591"></a>

## vp9_update_reference_frames

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1383 · prototype

```
void vp9_update_reference_frames(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048592"></a>

## vp9_get_ref_frame_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1385 · prototype

```
void vp9_get_ref_frame_info(FRAME_UPDATE_TYPE update_type,int ref_frame_flags,RefCntBuffer * ref_frame_bufs[MAX_INTER_REF_FRAMES],int * ref_frame_coding_indexes,int * ref_frame_valid_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048593"></a>

## vp9_set_high_precision_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1390 · prototype

```
void vp9_set_high_precision_mv(VP9_COMP * cpi,int allow_high_precision_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048594"></a>

## vp9_scale_and_extend_frame_nonnormative

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1393 · prototype

```
void vp9_scale_and_extend_frame_nonnormative(const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048595"></a>

## vp9_scale_and_extend_frame_nonnormative

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1396 · prototype

```
void vp9_scale_and_extend_frame_nonnormative(const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048596"></a>

## vp9_svc_twostage_scale

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1400 · prototype

```
YV12_BUFFER_CONFIG * vp9_svc_twostage_scale(VP9_COMMON * cm,YV12_BUFFER_CONFIG * unscaled,YV12_BUFFER_CONFIG * scaled,YV12_BUFFER_CONFIG * scaled_temp,INTERP_FILTER filter_type,int phase_scaler,INTERP_FILTER filter_type2,int phase_scaler2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048597"></a>

## vp9_scale_if_required

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1405 · prototype

```
YV12_BUFFER_CONFIG * vp9_scale_if_required(VP9_COMMON * cm,YV12_BUFFER_CONFIG * unscaled,YV12_BUFFER_CONFIG * scaled,int use_normative_scaler,INTERP_FILTER filter_type,int phase_scaler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048598"></a>

## vp9_apply_encoding_flags

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1409 · prototype

```
void vp9_apply_encoding_flags(VP9_COMP * cpi,vpx_enc_frame_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048599"></a>

## is_one_pass_svc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1411 · function

```
INLINE int is_one_pass_svc(const struct VP9_COMP * const cpi)
```

AST · строки 1411–1413

```
1412 Возвращает (cpi->use_svc && cpi->oxcf.pass == 0)
```

<a id="sym-2048600"></a>

## denoise_svc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1416 · function

```
INLINE int denoise_svc(const struct VP9_COMP * const cpi)
```

AST · строки 1416–1419

```
1417 Возвращает (!cpi->use_svc || (cpi->use_svc && cpi->svc.spatial_layer_id >= cpi->svc.first_layer_denoise))
```

<a id="sym-2048601"></a>

## is_altref_enabled

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1423 · function

```
INLINE int is_altref_enabled(const VP9_COMP * const cpi)
```

AST · строки 1423–1427

```
1424 Возвращает !(cpi->oxcf.mode == REALTIME && cpi->oxcf.rc_mode == VPX_CBR) && cpi->oxcf.lag_in_frames >= MIN_LOOKAHEAD_FOR_ARFS && cpi->oxcf.enable_auto_arf
```

<a id="sym-2048602"></a>

## set_ref_ptrs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1429 · function

```
INLINE void set_ref_ptrs(const VP9_COMMON * const cm,MACROBLOCKD * xd,MV_REFERENCE_FRAME ref0,MV_REFERENCE_FRAME ref1)
```

AST · строки 1429–1436

```
1432 Записывает в xd->block_refs[0] значение &cm->frame_refs[ref0 >= LAST_FRAME ? ref0 - LAST_FRAME : 0]
1434 Записывает в xd->block_refs[1] значение &cm->frame_refs[ref1 >= LAST_FRAME ? ref1 - LAST_FRAME : 0]
```

<a id="sym-2048603"></a>

## get_chessboard_index

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1438 · function

```
INLINE int get_chessboard_index(const int frame_index)
```

AST · строки 1438–1440

```
1439 Возвращает frame_index & 0x1
```

<a id="sym-2048604"></a>

## cond_cost_list

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1442 · function

```
INLINE int * cond_cost_list(const struct VP9_COMP * cpi,int * cost_list)
```

AST · строки 1442–1444

```
1443 Возвращает cpi->sf.mv.subpel_search_method != SUBPEL_TREE ? cost_list : NULL
```

<a id="sym-2048605"></a>

## get_num_vert_units

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1446 · function

```
INLINE int get_num_vert_units(TileInfo tile,int shift)
```

AST · строки 1446–1450

```
1447 Объявляет — int num_vert_units = (tile.mi_row_end - tile.mi_row_start + (1 << shift) - 1) >> shift;
1449 Возвращает num_vert_units
```

<a id="sym-2048606"></a>

## get_num_cols

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1452 · function

```
INLINE int get_num_cols(TileInfo tile,int shift)
```

AST · строки 1452–1456

```
1453 Объявляет — int num_cols = (tile.mi_col_end - tile.mi_col_start + (1 << shift) - 1) >> shift;
1455 Возвращает num_cols
```

<a id="sym-2048607"></a>

## get_level_index

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1458 · function

```
INLINE int get_level_index(VP9_LEVEL level)
```

AST · строки 1458–1464

```
1459 Объявляет — int i;
1460 Цикл — for (i = 0; i < VP9_LEVELS; ++i)
1461   Если (level == vp9_level_defs[i].level)
1461     Возвращает i
1463 Возвращает -1
```

<a id="sym-2048608"></a>

## log_tile_cols_from_picsize_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1468 · function

```
INLINE int log_tile_cols_from_picsize_level(uint32_t width,uint32_t height)
```

AST · строки 1468–1480

```
1470 Объявляет — int i;
1471 Объявляет — const uint32_t pic_size = width * height;
1472 Объявляет — const uint32_t pic_breadth = VPXMAX(width, height);
1473 Цикл — for (i = LEVEL_1; i < LEVEL_MAX; ++i)
1474   Если (vp9_level_defs[i].max_luma_picture_size >= pic_size && vp9_level_defs[i].max_luma_picture_breadth >= pic_breadth)
1476     Возвращает get_msb(vp9_level_defs[i].max_col_tiles)
1479 Возвращает INT_MAX
```

<a id="sym-2048609"></a>

## vp9_get_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1482 · prototype

```
VP9_LEVEL vp9_get_level(const Vp9LevelSpec * const level_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048610"></a>

## vp9_set_roi_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1484 · prototype

```
vpx_codec_err_t vp9_set_roi_map(VP9_COMP * cpi,unsigned char * map,unsigned int rows,unsigned int cols,int delta_q[8],int delta_lf[8],int skip[8],int ref_frame[8])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048611"></a>

## vp9_new_framerate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1489 · prototype

```
void vp9_new_framerate(VP9_COMP * cpi,double framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048612"></a>

## vp9_set_row_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1491 · prototype

```
void vp9_set_row_mt(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048613"></a>

## vp9_get_psnr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1493 · prototype

```
int vp9_get_psnr(const VP9_COMP * cpi,PSNR_STATS * psnr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048614"></a>

## alloc_frame_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1497 · function

```
INLINE void alloc_frame_mvs(VP9_COMMON * const cm,int buffer_idx)
```

AST · строки 1497–1508

```
1498 Объявляет — RefCntBuffer *const new_fb_ptr = &cm->buffer_pool->frame_bufs[buffer_idx];
1499 Если (new_fb_ptr->mvs == NULL || new_fb_ptr->mi_rows < cm->mi_rows || new_fb_ptr->mi_cols < cm->mi_cols)
1501   Вызывает vpx_free(new_fb_ptr->mvs)
1502   Вызывает CHECK_MEM_ERROR(&cm->error, new_fb_ptr->mvs, (MV_REF *)vpx_calloc(cm->mi_rows * cm->mi_cols, sizeof(*new_fb_ptr->mvs)))
1505   Записывает в new_fb_ptr->mi_rows значение cm->mi_rows
1506   Записывает в new_fb_ptr->mi_cols значение cm->mi_cols
```

<a id="sym-2048615"></a>

## mv_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1510 · function

```
INLINE int mv_cost(const MV * mv,const int * joint_cost,int * const comp_cost[2])
```

AST · строки 1510–1516

```
1512 Вызывает assert(mv->row >= -MV_MAX && mv->row < MV_MAX)
1513 Вызывает assert(mv->col >= -MV_MAX && mv->col < MV_MAX)
1514 Возвращает joint_cost[vp9_get_mv_joint(mv)] + comp_cost[0][mv->row] + comp_cost[1][mv->col]
```

<a id="sym-2048616"></a>

## mvsad_err_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1518 · function

```
INLINE int mvsad_err_cost(const MACROBLOCK * x,const MV * mv,const MV * ref,int sad_per_bit)
```

AST · строки 1518–1526

```
1520 Объявляет — MV diff;
1521 Записывает в diff.row значение mv->row - ref->row
1522 Записывает в diff.col значение mv->col - ref->col
1523 Возвращает ROUND_POWER_OF_TWO( (unsigned)mv_cost(&diff, x->nmvjointsadcost, x->nmvsadcost) * sad_per_bit, VP9_PROB_COST_SHIFT)
```

<a id="sym-2048617"></a>

## get_start_mv_sad

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1528 · function

```
INLINE uint32_t get_start_mv_sad(const MACROBLOCK * x,const MV * mvp_full,const MV * ref_mv_full,vpx_sad_fn_t sad_fn_ptr,int sadpb)
```

AST · строки 1528–1542

```
1531 Объявляет — const int src_buf_stride = x->plane[0].src.stride;
1532 Объявляет — const uint8_t *const src_buf = x->plane[0].src.buf;
1533 Объявляет — const MACROBLOCKD *const xd = &x->e_mbd;
1534 Объявляет — const int pred_buf_stride = xd->plane[0].pre[0].stride;
1535 Объявляет — const uint8_t *const pred_buf = xd->plane[0].pre[0].buf + mvp_full->row * pred_buf_stride + mvp_full->col;
1537 Объявляет — uint32_t start_mv_sad = sad_fn_ptr(src_buf, src_buf_stride, pred_buf, pred_buf_stride);
1539 Обновляет start_mv_sad операцией += с mvsad_err_cost(x, mvp_full, ref_mv_full, sadpb)
1541 Возвращает start_mv_sad
```

<a id="sym-2048618"></a>

## num_4x4_to_edge

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1544 · function

```
INLINE int num_4x4_to_edge(int plane_4x4_dim,int mb_to_edge_dim,int subsampling_dim,int blk_dim)
```

AST · строки 1544–1547

```
1546 Возвращает plane_4x4_dim + (mb_to_edge_dim >> (5 + subsampling_dim)) - blk_dim
```

<a id="sym-2048619"></a>

## sum_squares_visible

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1550 · function

```
int64_t sum_squares_visible(const MACROBLOCKD * xd,const struct macroblockd_plane * const pd,const int16_t * diff,const int diff_stride,int blk_row,int blk_col,const BLOCK_SIZE plane_bsize,const BLOCK_SIZE tx_bsize,int * visible_width,int * visible_height)
```

AST · строки 1550–1589

```
1557 Объявляет — int64_t sse;
1558 Объявляет — const int plane_4x4_w = num_4x4_blocks_wide_lookup[plane_bsize];
1559 Объявляет — const int plane_4x4_h = num_4x4_blocks_high_lookup[plane_bsize];
1560 Объявляет — const int tx_4x4_w = num_4x4_blocks_wide_lookup[tx_bsize];
1561 Объявляет — const int tx_4x4_h = num_4x4_blocks_high_lookup[tx_bsize];
1562 Объявляет — const int b4x4s_to_right_edge = num_4x4_to_edge( plane_4x4_w, xd->mb_to_right_edge, pd->subsampling_x, blk_col);
1564 Объявляет — const int b4x4s_to_bottom_edge = num_4x4_to_edge( plane_4x4_h, xd->mb_to_bottom_edge, pd->subsampling_y, blk_row);
1566 Если (tx_bsize == BLOCK_4X4 || (b4x4s_to_right_edge >= tx_4x4_w && b4x4s_to_bottom_edge >= tx_4x4_h))
1568   Вызывает assert(tx_4x4_w == tx_4x4_h)
1569   Записывает в sse значение (int64_t)vpx_sum_squares_2d_i16(diff, diff_stride, tx_4x4_w << 2)
1570   Записывает в *visible_width значение tx_4x4_w << 2
1571   Записывает в *visible_height значение tx_4x4_h << 2
1572 Иначе
1573   Объявляет — int r, c;
1574   Объявляет — const int max_r = VPXMIN(b4x4s_to_bottom_edge, tx_4x4_h);
1575   Объявляет — const int max_c = VPXMIN(b4x4s_to_right_edge, tx_4x4_w);
1576   Записывает в sse значение 0
1578   Цикл — for (r = 0; r < max_r; ++r)
1580     Цикл — for (c = 0; c < max_c; ++c)
1581       Обновляет sse операцией += с (int64_t)vpx_sum_squares_2d_i16( diff + r * diff_stride * 4 + c * 4, diff_stride, 4)
1585   Записывает в *visible_width значение max_c << 2
1586   Записывает в *visible_height значение max_r << 2
1588 Возвращает sse
```

<a id="sym-2048620"></a>

## do_trellis_opt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1592 · function

```
INLINE int do_trellis_opt(const struct macroblockd_plane * pd,const int16_t * src_diff,int diff_stride,int blk_row,int blk_col,BLOCK_SIZE plane_bsize,TX_SIZE tx_size,void * arg)
```

AST · строки 1592–1641

```
1597 Объявляет — const struct encode_b_args *const args = (struct encode_b_args *)arg;
1598 Объявляет — const MACROBLOCK *const x = args->x;
1600 Выбор ветви — switch (args->enable_trellis_opt)
1601   Ветка DISABLE_TRELLIS_OPT
1601     Возвращает 0
1602   Ветка ENABLE_TRELLIS_OPT
1602     Возвращает 1
1603   Ветка ENABLE_TRELLIS_OPT_TX_RD_SRC_VAR
1604     Вызывает vpx_clear_system_state()
1606     Возвращает (args->trellis_opt_thresh > 0.0) ? (x->log_block_src_var <= args->trellis_opt_thresh) : 1
1610   Ветка ENABLE_TRELLIS_OPT_TX_RD_RESIDUAL_MSE
1611     Объявляет — const MACROBLOCKD *const xd = &x->e_mbd;
1612     Объявляет — const BLOCK_SIZE tx_bsize = txsize_to_bsize[tx_size];
1613     Ветка препроцессора — #if CONFIG_VP9_HIGHBITDEPTH
1614       Объявляет — const int dequant_shift = (xd->cur_buf->flags & YV12_FLAG_HIGHBITDEPTH) ? xd->bd - 5 : 3;
1616       Ветка препроцессора — #else
1617         Объявляет — const int dequant_shift = 3;
1619     Объявляет — const int qstep = pd->dequant[1] >> dequant_shift;
1620     Объявляет — int *sse_calc_done = args->sse_calc_done;
1621     Объявляет — int64_t *sse = args->sse;
1622     Объявляет — int visible_width = 0, visible_height = 0;
1625     Если ((xd->cur_buf->flags & YV12_FLAG_HIGHBITDEPTH) || !sse || !sse_calc_done)
1627       Возвращает 1
1629     Записывает в *sse значение sum_squares_visible(xd, pd, src_diff, diff_stride, blk_row, blk_col, plane_bsize, tx_bsize, &visible_width, &visible_height)
1632     Записывает в *sse_calc_done значение 1
1634     Вызывает vpx_clear_system_state()
1636     Возвращает (*(sse) <= (int64_t)visible_width * visible_height * qstep * qstep * args->trellis_opt_thresh)
1639   Ветка default
1639     Вызывает assert(0 && "Invalid trellis optimization method.")
1639     Возвращает 1
```

<a id="sym-2048621"></a>

## start_timing

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1644 · function

```
INLINE void start_timing(VP9_COMP * cpi,int component)
```

Передаёт управление vpx_usec_timer_start с аргументами &cpi->component_timer[component]. Сам вызов записан как отдельная инструкция.

AST · строки 1644–1646

```
1645 Вызывает vpx_usec_timer_start(&cpi->component_timer[component])
```

<a id="sym-2048622"></a>

## end_timing

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1647 · function

```
INLINE void end_timing(VP9_COMP * cpi,int component)
```

AST · строки 1647–1651

```
1648 Вызывает vpx_usec_timer_mark(&cpi->component_timer[component])
1649 Обновляет cpi->frame_component_time[component] операцией += с vpx_usec_timer_elapsed(&cpi->component_timer[component])
```

<a id="sym-2048623"></a>

## get_frame_type_enum

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_encoder.h, строка 1652 · function

```
INLINE char const * get_frame_type_enum(int type)
```

AST · строки 1652–1659

```
1653 Выбор ветви — switch (type)
1654   Ветка 0
1654     Возвращает "KEY_FRAME"
1655   Ветка 1
1655     Возвращает "INTER_FRAME"
1656   Ветка default
1656     Вызывает assert(0)
1658 Возвращает "error"
```

<a id="sym-2048624"></a>

## vp9_encode_free_mt_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 48 · prototype

```
void vp9_encode_free_mt_data(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Frees EncWorkerData related allocations made by vp9_encode_*_mt().
row_mt specific data is freed with vp9_row_mt_mem_dealloc() and is not
called by this function.
```

<a id="sym-2048625"></a>

## vp9_encode_tiles_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 50 · prototype

```
void vp9_encode_tiles_mt(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048626"></a>

## vp9_encode_tiles_row_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 52 · prototype

```
void vp9_encode_tiles_row_mt(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048627"></a>

## vp9_encode_fp_row_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 54 · prototype

```
void vp9_encode_fp_row_mt(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048628"></a>

## vp9_row_mt_sync_read

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 56 · prototype

```
void vp9_row_mt_sync_read(VP9RowMTSync * const row_mt_sync,int r,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048629"></a>

## vp9_row_mt_sync_write

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 57 · prototype

```
void vp9_row_mt_sync_write(VP9RowMTSync * const row_mt_sync,int r,int c,const int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048630"></a>

## vp9_row_mt_sync_read_dummy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 60 · prototype

```
void vp9_row_mt_sync_read_dummy(VP9RowMTSync * const row_mt_sync,int r,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048631"></a>

## vp9_row_mt_sync_write_dummy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 61 · prototype

```
void vp9_row_mt_sync_write_dummy(VP9RowMTSync * const row_mt_sync,int r,int c,const int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048632"></a>

## vp9_row_mt_sync_mem_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 65 · prototype

```
void vp9_row_mt_sync_mem_alloc(VP9RowMTSync * row_mt_sync,struct VP9Common * cm,int rows)
```

Комментарий исходника

```
Allocate memory for row based multi-threading synchronization.
```

<a id="sym-2048633"></a>

## vp9_row_mt_sync_mem_dealloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 69 · prototype

```
void vp9_row_mt_sync_mem_dealloc(VP9RowMTSync * row_mt_sync)
```

Комментарий исходника

```
Deallocate row based multi-threading synchronization related mutex and data.
```

<a id="sym-2048634"></a>

## vp9_temporal_filter_row_mt

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ethread.h, строка 71 · prototype

```
void vp9_temporal_filter_row_mt(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048635"></a>

## vp9_extrc_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 27 · prototype

```
vpx_codec_err_t vp9_extrc_init(EXT_RATECTRL * ext_ratectrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048636"></a>

## vp9_extrc_create

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 29 · prototype

```
vpx_codec_err_t vp9_extrc_create(vpx_rc_funcs_t funcs,vpx_rc_config_t ratectrl_config,EXT_RATECTRL * ext_ratectrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048637"></a>

## vp9_extrc_delete

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 33 · prototype

```
vpx_codec_err_t vp9_extrc_delete(EXT_RATECTRL * ext_ratectrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048638"></a>

## vp9_extrc_send_firstpass_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 35 · prototype

```
vpx_codec_err_t vp9_extrc_send_firstpass_stats(EXT_RATECTRL * ext_ratectrl,const FIRST_PASS_INFO * first_pass_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048639"></a>

## vp9_extrc_send_tpl_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 38 · prototype

```
vpx_codec_err_t vp9_extrc_send_tpl_stats(EXT_RATECTRL * ext_ratectrl,const VpxTplGopStats * tpl_gop_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048640"></a>

## vp9_extrc_get_encodeframe_decision

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 41 · prototype

```
vpx_codec_err_t vp9_extrc_get_encodeframe_decision(EXT_RATECTRL * ext_ratectrl,int show_index,int coding_index,int gop_index,FRAME_UPDATE_TYPE update_type,int gop_size,int use_alt_ref,RefCntBuffer * ref_frame_bufs[MAX_INTER_REF_FRAMES],int ref_frame_flags,vpx_rc_encodeframe_decision_t * encode_frame_decision)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048641"></a>

## vp9_extrc_update_encodeframe_result

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 47 · prototype

```
vpx_codec_err_t vp9_extrc_update_encodeframe_result(EXT_RATECTRL * ext_ratectrl,int64_t bit_count,const YV12_BUFFER_CONFIG * source_frame,const YV12_BUFFER_CONFIG * coded_frame,uint32_t bit_depth,uint32_t input_bit_depth,const int actual_encoding_qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048642"></a>

## vp9_extrc_get_gop_decision

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 53 · prototype

```
vpx_codec_err_t vp9_extrc_get_gop_decision(EXT_RATECTRL * ext_ratectrl,const vpx_rc_gop_info_t * const gop_info,vpx_rc_gop_decision_t * gop_decision)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048643"></a>

## vp9_extrc_get_frame_rdmult

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ext_ratectrl.h, строка 57 · prototype

```
vpx_codec_err_t vp9_extrc_get_frame_rdmult(EXT_RATECTRL * ext_ratectrl,int show_index,int coding_index,int gop_index,FRAME_UPDATE_TYPE update_type,int gop_size,int use_alt_ref,RefCntBuffer * ref_frame_bufs[MAX_INTER_REF_FRAMES],int ref_frame_flags,int * rdmult)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048644"></a>

## vp9_copy_and_extend_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_extend.h, строка 21 · prototype

```
void vp9_copy_and_extend_frame(const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048645"></a>

## vp9_copy_and_extend_frame_with_rect

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_extend.h, строка 24 · prototype

```
void vp9_copy_and_extend_frame_with_rect(const YV12_BUFFER_CONFIG * src,YV12_BUFFER_CONFIG * dst,int srcy,int srcx,int srch,int srcw)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048646"></a>

## fps_init_first_pass_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 107 · function

```
INLINE void fps_init_first_pass_info(FIRST_PASS_INFO * first_pass_info,const FIRSTPASS_STATS * stats,int num_frames)
```

AST · строки 107–112

```
110 Записывает в first_pass_info->stats значение stats
111 Записывает в first_pass_info->num_frames значение num_frames
```

<a id="sym-2048647"></a>

## fps_get_num_frames

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 114 · function

```
INLINE int fps_get_num_frames(const FIRST_PASS_INFO * first_pass_info)
```

AST · строки 114–116

```
115 Возвращает first_pass_info->num_frames
```

<a id="sym-2048648"></a>

## fps_get_frame_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 118 · function

```
INLINE const FIRSTPASS_STATS * fps_get_frame_stats(const FIRST_PASS_INFO * first_pass_info,int show_idx)
```

Границы Ctags · строки 118–124

```
120 Если (show_idx < 0 || show_idx >= first_pass_info->num_frames)
121   Возвращает NULL
123 Возвращает &first_pass_info->stats[show_idx]
```

<a id="sym-2048649"></a>

## vp9_init_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 194 · prototype

```
void vp9_init_first_pass(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048650"></a>

## vp9_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 195 · prototype

```
void vp9_first_pass(struct VP9_COMP * cpi,const struct lookahead_entry * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048651"></a>

## vp9_end_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 196 · prototype

```
void vp9_end_first_pass(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048652"></a>

## vp9_first_pass_encode_tile_mb_row

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 198 · prototype

```
void vp9_first_pass_encode_tile_mb_row(struct VP9_COMP * cpi,struct ThreadData * td,FIRSTPASS_DATA * fp_acc_data,struct TileDataEnc * tile_data,MV * best_ref_mv,int mb_row)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048653"></a>

## vp9_init_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 204 · prototype

```
void vp9_init_second_pass(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048654"></a>

## vp9_rc_get_second_pass_params

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 205 · prototype

```
void vp9_rc_get_second_pass_params(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048655"></a>

## vp9_init_vizier_params

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 206 · prototype

```
void vp9_init_vizier_params(TWO_PASS * const twopass,int screen_area)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048656"></a>

## vp9_twopass_postencode_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 209 · prototype

```
void vp9_twopass_postencode_update(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Post encode update of the rate control parameters for 2-pass
```

<a id="sym-2048657"></a>

## calculate_coded_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 211 · prototype

```
void calculate_coded_size(struct VP9_COMP * cpi,int * scaled_frame_width,int * scaled_frame_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048658"></a>

## vp9_get_frames_to_next_key

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 215 · prototype

```
int vp9_get_frames_to_next_key(const struct VP9EncoderConfig * oxcf,const TWO_PASS * const twopass,int kf_show_idx,int min_gf_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048659"></a>

## vp9_get_next_group_of_picture

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 224 · prototype

```
void vp9_get_next_group_of_picture(const struct VP9_COMP * cpi,int * first_is_key_frame,int * use_alt_ref,int * coding_frame_count,int * first_show_idx,int * last_gop_use_alt_ref)
```

Комментарий исходника

```
Call this function to get info about the next group of pictures.
This function should be called after vp9_create_compressor() when encoding
starts or after vp9_get_compressed_data() when the encoding process of
the last group of pictures is just finished.
```

<a id="sym-2048660"></a>

## vp9_get_gop_coding_frame_count

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 245 · prototype

```
int vp9_get_gop_coding_frame_count(const struct VP9EncoderConfig * oxcf,const TWO_PASS * const twopass,const FRAME_INFO * frame_info,const RATE_CONTROL * rc,int show_idx,int multi_layer_arf,int allow_alt_ref,int first_is_key_frame,int last_gop_use_alt_ref,int * use_alt_ref)
```

Комментарий исходника

```
!\brief Call this function before coding a new group of pictures to get
information about it.
\param[in] oxcf                 Encoder config
\param[in] twopass              Twopass info
\param[in] frame_info           Frame info
\param[in] rc                   Rate control state
\param[in] show_idx             Show index of the first frame in the group
\param[in] multi_layer_arf      Is multi-layer alternate reference used
\param[in] allow_alt_ref        Is alternate reference allowed
\param[in] first_is_key_frame   Is the first frame in the group a key frame
\param[in] last_gop_use_alt_ref Does the last group use alternate reference

\param[out] use_alt_ref         Does this group use alternate reference

\return Returns coding frame count
```

<a id="sym-2048661"></a>

## vp9_get_coding_frame_num

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 253 · prototype

```
int vp9_get_coding_frame_num(const struct VP9EncoderConfig * oxcf,const TWO_PASS * const twopass,const FRAME_INFO * frame_info,int multi_layer_arf,int allow_alt_ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048662"></a>

## vp9_get_key_frame_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 263 · prototype

```
void vp9_get_key_frame_map(const struct VP9EncoderConfig * oxcf,const TWO_PASS * const twopass,int * key_frame_map)
```

Комментарий исходника

```
!\brief Compute a key frame binary map indicates whether key frames appear
in the corresponding positions. The passed in key_frame_map must point to an
integer array with length equal to twopass->first_pass_info.num_frames,
which is the number of show frames in the video.
```

<a id="sym-2048663"></a>

## vp9_get_frame_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 267 · prototype

```
FIRSTPASS_STATS vp9_get_frame_stats(const TWO_PASS * twopass)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048664"></a>

## vp9_get_total_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_firstpass.h, строка 268 · prototype

```
FIRSTPASS_STATS vp9_get_total_stats(const TWO_PASS * twopass)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048665"></a>

## vp9_lookahead_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 50 · prototype

```
struct:lookahead_ctx * vp9_lookahead_init(unsigned int width,unsigned int height,unsigned int subsampling_x,unsigned int subsampling_y,int use_highbitdepth,unsigned int depth)
```

Комментарий исходника

```
\brief Initializes the lookahead stage

The lookahead stage is a queue of frame buffers on which some analysis
may be done when buffers are enqueued.
```

<a id="sym-2048666"></a>

## vp9_lookahead_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 61 · prototype

```
void vp9_lookahead_destroy(struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Destroys the lookahead stage
```

<a id="sym-2048667"></a>

## vp9_lookahead_full

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 69 · prototype

```
int vp9_lookahead_full(const struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Check if lookahead is full

\param[in] ctx         Pointer to the lookahead context

Return 1 if lookahead is full, otherwise return 0.
```

<a id="sym-2048668"></a>

## vp9_lookahead_next_show_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 78 · prototype

```
int vp9_lookahead_next_show_idx(const struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Return the next_show_idx

\param[in] ctx         Pointer to the lookahead context

Return the show_idx that will be assigned to the next
frame pushed by vp9_lookahead_push()
```

<a id="sym-2048669"></a>

## vp9_lookahead_push

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 91 · prototype

```
int vp9_lookahead_push(struct lookahead_ctx * ctx,YV12_BUFFER_CONFIG * src,int64_t ts_start,int64_t ts_end,int use_highbitdepth,vpx_enc_frame_flags_t flags)
```

Комментарий исходника

```
\brief Enqueue a source buffer

This function will copy the source image into a new framebuffer with
the expected stride/border.

\param[in] ctx         Pointer to the lookahead context
\param[in] src         Pointer to the image to enqueue
\param[in] ts_start    Timestamp for the start of this frame
\param[in] ts_end      Timestamp for the end of this frame
\param[in] flags       Flags set on this frame
```

<a id="sym-2048670"></a>

## vp9_lookahead_pop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 105 · prototype

```
struct:lookahead_entry * vp9_lookahead_pop(struct lookahead_ctx * ctx,int drain)
```

Комментарий исходника

```
\brief Get the next source buffer to encode


\param[in] ctx       Pointer to the lookahead context
\param[in] drain     Flag indicating the buffer should be drained
                     (return a buffer regardless of the current queue depth)

\retval NULL, if drain set and queue is empty
\retval NULL, if drain not set and queue not of the configured depth
```

<a id="sym-2048671"></a>

## vp9_lookahead_peek

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 114 · prototype

```
struct:lookahead_entry * vp9_lookahead_peek(struct lookahead_ctx * ctx,int index)
```

Комментарий исходника

```
\brief Get a future source buffer to encode

\param[in] ctx       Pointer to the lookahead context
\param[in] index     Index of the frame to be returned, 0 == next frame

\retval NULL, if no buffer exists at the specified index
```

<a id="sym-2048672"></a>

## vp9_lookahead_depth

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_lookahead.h, строка 121 · prototype

```
unsigned int vp9_lookahead_depth(struct lookahead_ctx * ctx)
```

Комментарий исходника

```
\brief Get the number of frames currently in the lookahead queue

\param[in] ctx       Pointer to the lookahead context
```

<a id="sym-2048673"></a>

## vp9_update_mbgraph_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mbgraph.h, строка 34 · prototype

```
void vp9_update_mbgraph_stats(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048674"></a>

## get_buf_from_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 49 · function

```
INLINE const uint8_t * get_buf_from_mv(const struct buf_2d * buf,const MV * mv)
```

AST · строки 49–52

```
51 Возвращает &buf->buf[mv->row * buf->stride + mv->col]
```

<a id="sym-2048675"></a>

## vp9_init_dsmotion_compensation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 54 · prototype

```
void vp9_init_dsmotion_compensation(search_site_config * cfg,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048676"></a>

## vp9_init3smotion_compensation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 55 · prototype

```
void vp9_init3smotion_compensation(search_site_config * cfg,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048677"></a>

## vp9_set_mv_search_range

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 57 · prototype

```
void vp9_set_mv_search_range(MvLimits * mv_limits,const MV * mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048678"></a>

## vp9_mv_bit_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 58 · prototype

```
int vp9_mv_bit_cost(const MV * mv,const MV * ref,const int * mvjcost,int * mvcost[2],int weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048679"></a>

## vp9_get_mvpred_var

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 62 · prototype

```
int vp9_get_mvpred_var(const MACROBLOCK * x,const MV * best_mv,const MV * center_mv,const vp9_variance_fn_ptr_t * vfp,int use_mvcost)
```

Комментарий исходника

```
Utility to compute variance + MV rate cost for a given MV
```

<a id="sym-2048680"></a>

## vp9_get_mvpred_av_var

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 65 · prototype

```
int vp9_get_mvpred_av_var(const MACROBLOCK * x,const MV * best_mv,const MV * center_mv,const uint8_t * second_pred,const vp9_variance_fn_ptr_t * vfp,int use_mvcost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048681"></a>

## vp9_init_search_range

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 73 · prototype

```
int vp9_init_search_range(int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048682"></a>

## vp9_refining_search_sad

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 75 · prototype

```
int vp9_refining_search_sad(const struct macroblock * x,struct mv * ref_mv,int error_per_bit,int search_range,const struct vp9_sad_table * sad_fn_ptr,const struct mv * center_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048683"></a>

## vp9_int_pro_motion_estimation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 81 · prototype

```
unsigned int vp9_int_pro_motion_estimation(const struct VP9_COMP * cpi,MACROBLOCK * x,BLOCK_SIZE bsize,int mi_row,int mi_col,const MV * ref_mv)
```

Комментарий исходника

```
Perform integral projection based motion estimation.
```

<a id="sym-2048684"></a>

## vp9_refining_search_8p_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 107 · prototype

```
int vp9_refining_search_8p_c(const MACROBLOCK * x,MV * ref_mv,int error_per_bit,int search_range,const vp9_variance_fn_ptr_t * fn_ptr,const MV * center_mv,const uint8_t * second_pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048685"></a>

## vp9_full_pixel_search

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 117 · prototype

```
int vp9_full_pixel_search(const struct VP9_COMP * const cpi,const MACROBLOCK * const x,BLOCK_SIZE bsize,MV * mvp_full,int step_param,int search_method,int error_per_bit,int * cost_list,const MV * ref_mv,MV * tmp_mv,int var_max,int rd)
```

Комментарий исходника

```
"mvp_full" is the MV search starting point;
"ref_mv" is the context reference MV;
"tmp_mv" is the searched best MV.
```

<a id="sym-2048686"></a>

## vp9_set_subpel_mv_search_range

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 123 · prototype

```
void vp9_set_subpel_mv_search_range(MvLimits * subpel_mv_limits,const MvLimits * umv_window_limits,const MV * ref_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048687"></a>

## vp9_refining_search_sad_new

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 129 · prototype

```
int64_t vp9_refining_search_sad_new(const MACROBLOCK * x,MV * best_full_mv,int lambda,int search_range,const vp9_variance_fn_ptr_t * fn_ptr,const int_mv * nb_full_mvs,int full_mv_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048688"></a>

## vp9_full_pixel_diamond_new

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 134 · prototype

```
int vp9_full_pixel_diamond_new(const struct VP9_COMP * cpi,MACROBLOCK * x,BLOCK_SIZE bsize,MV * mvp_full,int step_param,int lambda,int do_refine,const int_mv * nb_full_mvs,int full_mv_num,MV * best_mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048689"></a>

## get_full_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 140 · function

```
INLINE MV get_full_mv(const MV * mv)
```

AST · строки 140–145

```
141 Объявляет — MV out_mv;
142 Записывает в out_mv.row значение mv->row >> 3
143 Записывает в out_mv.col значение mv->col >> 3
144 Возвращает out_mv
```

<a id="sym-2048690"></a>

## vp9_prepare_nb_full_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 147 · prototype

```
int vp9_prepare_nb_full_mvs(const struct MotionField * motion_field,int mi_row,int mi_col,int_mv * nb_full_mvs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048691"></a>

## get_square_block_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_mcomp.h, строка 150 · function

```
INLINE BLOCK_SIZE get_square_block_size(BLOCK_SIZE bsize)
```

AST · строки 150–172

```
151 Объявляет — BLOCK_SIZE square_bsize;
152 Выбор ветви — switch (bsize)
153   Ветка BLOCK_4X4
154   Ветка BLOCK_4X8
155   Ветка BLOCK_8X4
155     Записывает в square_bsize значение BLOCK_4X4
155     Выходит из ближайшего цикла или switch — break;
156   Ветка BLOCK_8X8
157   Ветка BLOCK_8X16
158   Ветка BLOCK_16X8
158     Записывает в square_bsize значение BLOCK_8X8
158     Выходит из ближайшего цикла или switch — break;
159   Ветка BLOCK_16X16
160   Ветка BLOCK_16X32
161   Ветка BLOCK_32X16
161     Записывает в square_bsize значение BLOCK_16X16
161     Выходит из ближайшего цикла или switch — break;
162   Ветка BLOCK_32X32
163   Ветка BLOCK_32X64
164   Ветка BLOCK_64X32
165   Ветка BLOCK_64X64
165     Записывает в square_bsize значение BLOCK_32X32
165     Выходит из ближайшего цикла или switch — break;
166   Ветка default
167     Записывает в square_bsize значение BLOCK_INVALID
168     Вызывает assert(0 && "ERROR: invalid block size")
169     Выходит из ближайшего цикла или switch — break;
171 Возвращает square_bsize
```

<a id="sym-2048692"></a>

## vp9_enc_grp_get_next_job

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 17 · prototype

```
void * vp9_enc_grp_get_next_job(MultiThreadHandle * multi_thread_ctxt,int tile_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048693"></a>

## vp9_prepare_job_queue

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 20 · prototype

```
void vp9_prepare_job_queue(VP9_COMP * cpi,JOB_TYPE job_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048694"></a>

## vp9_get_job_queue_status

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 22 · prototype

```
int vp9_get_job_queue_status(MultiThreadHandle * multi_thread_ctxt,int cur_tile_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048695"></a>

## vp9_assign_tile_to_thread

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 25 · prototype

```
void vp9_assign_tile_to_thread(MultiThreadHandle * multi_thread_ctxt,int tile_cols,int num_workers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048696"></a>

## vp9_multi_thread_tile_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 28 · prototype

```
void vp9_multi_thread_tile_init(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048697"></a>

## vp9_row_mt_mem_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 30 · prototype

```
void vp9_row_mt_mem_alloc(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048698"></a>

## vp9_row_mt_alloc_rd_thresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 32 · prototype

```
void vp9_row_mt_alloc_rd_thresh(VP9_COMP * const cpi,TileDataEnc * const this_tile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048699"></a>

## vp9_row_mt_mem_dealloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 35 · prototype

```
void vp9_row_mt_mem_dealloc(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048700"></a>

## vp9_get_tiles_proc_status

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_multi_thread.h, строка 37 · prototype

```
int vp9_get_tiles_proc_status(MultiThreadHandle * multi_thread_ctxt,int * tile_completion_status,int * cur_tile_id,int tile_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048701"></a>

## vp9_noise_estimate_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_noise_estimate.h, строка 44 · prototype

```
void vp9_noise_estimate_init(NOISE_ESTIMATE * const ne,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048702"></a>

## vp9_noise_estimate_extract_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_noise_estimate.h, строка 46 · prototype

```
NOISE_LEVEL vp9_noise_estimate_extract_level(NOISE_ESTIMATE * const ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048703"></a>

## vp9_update_noise_estimate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_noise_estimate.h, строка 48 · prototype

```
void vp9_update_noise_estimate(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048704"></a>

## get_square_block_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 51 · function

```
INLINE int get_square_block_idx(BLOCK_SIZE bsize)
```

AST · строки 51–66

```
52 Если (bsize == BLOCK_4X4)
53   Возвращает 0
55 Если (bsize == BLOCK_8X8)
56   Возвращает 1
58 Если (bsize == BLOCK_16X16)
59   Возвращает 2
61 Если (bsize == BLOCK_32X32)
62   Возвращает 3
64 Вызывает assert(0 && "ERROR: non-square block size")
65 Возвращает -1
```

<a id="sym-2048705"></a>

## square_block_idx_to_bsize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 68 · function

```
INLINE BLOCK_SIZE square_block_idx_to_bsize(int square_block_idx)
```

AST · строки 68–83

```
69 Если (square_block_idx == 0)
70   Возвращает BLOCK_4X4
72 Если (square_block_idx == 1)
73   Возвращает BLOCK_8X8
75 Если (square_block_idx == 2)
76   Возвращает BLOCK_16X16
78 Если (square_block_idx == 3)
79   Возвращает BLOCK_32X32
81 Вызывает assert(0 && "ERROR: invalid square_block_idx")
82 Возвращает BLOCK_INVALID
```

<a id="sym-2048706"></a>

## vp9_alloc_motion_field_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 85 · prototype

```
Status vp9_alloc_motion_field_info(MotionFieldInfo * motion_field_info,int frame_num,int mi_rows,int mi_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048707"></a>

## vp9_alloc_motion_field

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 88 · prototype

```
Status vp9_alloc_motion_field(MotionField * motion_field,BLOCK_SIZE bsize,int block_rows,int block_cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048708"></a>

## vp9_free_motion_field

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 91 · prototype

```
void vp9_free_motion_field(MotionField * motion_field)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048709"></a>

## vp9_free_motion_field_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 93 · prototype

```
void vp9_free_motion_field_info(MotionFieldInfo * motion_field_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048710"></a>

## vp9_nb_mvs_inconsistency

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 95 · prototype

```
int64_t vp9_nb_mvs_inconsistency(const MV * mv,const int_mv * nb_full_mvs,int mv_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048711"></a>

## vp9_get_smooth_motion_field

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 98 · prototype

```
void vp9_get_smooth_motion_field(const MV * search_mf,const int (* M)[MF_LOCAL_STRUCTURE_SIZE],int rows,int cols,BLOCK_SIZE bize,float alpha,int num_iters,MV * smooth_mf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048712"></a>

## vp9_get_local_structure

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 103 · prototype

```
void vp9_get_local_structure(const YV12_BUFFER_CONFIG * cur_frame,const YV12_BUFFER_CONFIG * ref_frame,const MV * search_mf,const vp9_variance_fn_ptr_t * fn_ptr,int rows,int cols,BLOCK_SIZE bsize,int (* M)[MF_LOCAL_STRUCTURE_SIZE])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048713"></a>

## vp9_motion_field_info_get_motion_field

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 110 · prototype

```
MotionField * vp9_motion_field_info_get_motion_field(MotionFieldInfo * motion_field_info,int frame_idx,int rf_idx,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048714"></a>

## vp9_motion_field_mi_set_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 114 · prototype

```
void vp9_motion_field_mi_set_mv(MotionField * motion_field,int mi_row,int mi_col,int_mv mv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048715"></a>

## vp9_motion_field_reset_mvs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 117 · prototype

```
void vp9_motion_field_reset_mvs(MotionField * motion_field)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048716"></a>

## vp9_motion_field_get_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 119 · prototype

```
int_mv vp9_motion_field_get_mv(const MotionField * motion_field,int brow,int bcol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048717"></a>

## vp9_motion_field_mi_get_mv

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 121 · prototype

```
int_mv vp9_motion_field_mi_get_mv(const MotionField * motion_field,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048718"></a>

## vp9_motion_field_is_mv_set

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_non_greedy_mv.h, строка 123 · prototype

```
int vp9_motion_field_is_mv_set(const MotionField * motion_field,int brow,int bcol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048719"></a>

## vp9_pick_filter_level

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_picklpf.h, строка 23 · prototype

```
void vp9_pick_filter_level(const struct yv12_buffer_config * sd,struct VP9_COMP * cpi,LPF_PICK_METHOD method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048720"></a>

## vp9_pick_intra_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_pickmode.h, строка 20 · prototype

```
void vp9_pick_intra_mode(VP9_COMP * cpi,MACROBLOCK * x,RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048721"></a>

## vp9_pick_inter_mode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_pickmode.h, строка 23 · prototype

```
void vp9_pick_inter_mode(VP9_COMP * cpi,MACROBLOCK * x,TileDataEnc * tile_data,int mi_row,int mi_col,RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048722"></a>

## vp9_pick_inter_mode_sub8x8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_pickmode.h, строка 27 · prototype

```
void vp9_pick_inter_mode_sub8x8(VP9_COMP * cpi,MACROBLOCK * x,int mi_row,int mi_col,RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048723"></a>

## vp9_frame_init_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 43 · prototype

```
void vp9_frame_init_quantizer(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048724"></a>

## vp9_init_plane_quantizers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 45 · prototype

```
void vp9_init_plane_quantizers(struct VP9_COMP * cpi,MACROBLOCK * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048725"></a>

## vp9_init_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 47 · prototype

```
void vp9_init_quantizer(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048726"></a>

## vp9_set_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 49 · prototype

```
void vp9_set_quantizer(struct VP9_COMP * cm,int q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048727"></a>

## vp9_quantizer_to_qindex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 51 · prototype

```
int vp9_quantizer_to_qindex(int quantizer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048728"></a>

## vp9_qindex_to_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_quantize.h, строка 53 · prototype

```
int vp9_qindex_to_quantizer(int qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048729"></a>

## vp9_rc_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 223 · prototype

```
void vp9_rc_init(const struct VP9EncoderConfig * oxcf,int pass,RATE_CONTROL * rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048730"></a>

## vp9_estimate_bits_at_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 226 · prototype

```
int vp9_estimate_bits_at_q(FRAME_TYPE frame_type,int q,int mbs,double correction_factor,vpx_bit_depth_t bit_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048731"></a>

## vp9_convert_qindex_to_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 229 · prototype

```
double vp9_convert_qindex_to_q(int qindex,vpx_bit_depth_t bit_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048732"></a>

## vp9_convert_q_to_qindex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 231 · prototype

```
int vp9_convert_q_to_qindex(double q_val,vpx_bit_depth_t bit_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048733"></a>

## vp9_rc_init_minq_luts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 233 · prototype

```
void vp9_rc_init_minq_luts(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048734"></a>

## vp9_rc_get_default_min_gf_interval

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 235 · prototype

```
int vp9_rc_get_default_min_gf_interval(int width,int height,double framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048735"></a>

## vp9_rc_get_default_max_gf_interval

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 239 · prototype

```
int vp9_rc_get_default_max_gf_interval(double framerate,int min_gf_interval)
```

Комментарий исходника

```
Note vp9_rc_get_default_max_gf_interval() requires the min_gf_interval to
be passed in to ensure that the max_gf_interval returned is at least as big
as that.
```

<a id="sym-2048736"></a>

## vp9_rc_get_one_pass_vbr_params

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 265 · prototype

```
void vp9_rc_get_one_pass_vbr_params(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Functions to set parameters for encoding before the actual
encode_frame_to_data_rate() function.
```

<a id="sym-2048737"></a>

## vp9_rc_get_one_pass_cbr_params

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 266 · prototype

```
void vp9_rc_get_one_pass_cbr_params(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048738"></a>

## vp9_calc_pframe_target_size_one_pass_cbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 267 · prototype

```
int vp9_calc_pframe_target_size_one_pass_cbr(const struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048739"></a>

## vp9_calc_iframe_target_size_one_pass_cbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 268 · prototype

```
int vp9_calc_iframe_target_size_one_pass_cbr(const struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048740"></a>

## vp9_calc_pframe_target_size_one_pass_vbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 269 · prototype

```
int vp9_calc_pframe_target_size_one_pass_vbr(const struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048741"></a>

## vp9_calc_iframe_target_size_one_pass_vbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 270 · prototype

```
int vp9_calc_iframe_target_size_one_pass_vbr(const struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048742"></a>

## vp9_set_gf_update_one_pass_vbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 271 · prototype

```
void vp9_set_gf_update_one_pass_vbr(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048743"></a>

## vp9_update_buffer_level_preencode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 272 · prototype

```
void vp9_update_buffer_level_preencode(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048744"></a>

## vp9_rc_get_svc_params

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 273 · prototype

```
void vp9_rc_get_svc_params(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048745"></a>

## vp9_rc_postencode_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 277 · prototype

```
void vp9_rc_postencode_update(struct VP9_COMP * cpi,uint64_t bytes_used)
```

Комментарий исходника

```
Post encode update of the rate control parameters based
on bytes used
```

<a id="sym-2048746"></a>

## vp9_rc_postencode_update_drop_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 279 · prototype

```
void vp9_rc_postencode_update_drop_frame(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Post encode update of the rate control parameters for dropped frames
```

<a id="sym-2048747"></a>

## vp9_rc_update_rate_correction_factors

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 283 · prototype

```
void vp9_rc_update_rate_correction_factors(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Updates rate correction factors
Changes only the rate correction factors in the rate control structure.
```

<a id="sym-2048748"></a>

## post_encode_drop_cbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 286 · prototype

```
int post_encode_drop_cbr(struct VP9_COMP * cpi,size_t * size)
```

Комментарий исходника

```
Post encode drop for CBR mode.
```

<a id="sym-2048749"></a>

## vp9_test_drop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 288 · prototype

```
int vp9_test_drop(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048750"></a>

## vp9_rc_drop_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 292 · prototype

```
int vp9_rc_drop_frame(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Decide if we should drop this frame: For 1-pass CBR.
Changes only the decimation count in the rate control structure
```

<a id="sym-2048751"></a>

## vp9_rc_compute_frame_size_bounds

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 295 · prototype

```
void vp9_rc_compute_frame_size_bounds(const struct VP9_COMP * cpi,int frame_target,int * frame_under_shoot_limit,int * frame_over_shoot_limit)
```

Комментарий исходника

```
Computes frame size bounds.
```

<a id="sym-2048752"></a>

## vp9_rc_pick_q_and_bounds

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 301 · prototype

```
int vp9_rc_pick_q_and_bounds(const struct VP9_COMP * cpi,int * bottom_index,int * top_index)
```

Комментарий исходника

```
Picks q and q bounds given the target for bits
```

<a id="sym-2048753"></a>

## vp9_rc_regulate_q

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 305 · prototype

```
int vp9_rc_regulate_q(const struct VP9_COMP * cpi,int target_bits_per_frame,int active_best_quality,int active_worst_quality)
```

Комментарий исходника

```
Estimates q to achieve a target bits per frame
```

<a id="sym-2048754"></a>

## vp9_rc_bits_per_mb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 309 · prototype

```
int vp9_rc_bits_per_mb(FRAME_TYPE frame_type,int qindex,double correction_factor,vpx_bit_depth_t bit_depth)
```

Комментарий исходника

```
Estimates bits per mb for a given qindex and correction factor.
```

<a id="sym-2048755"></a>

## vp9_rc_clamp_iframe_target_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 313 · prototype

```
int vp9_rc_clamp_iframe_target_size(const struct VP9_COMP * const cpi,int target)
```

Комментарий исходника

```
Clamping utilities for bitrate targets for iframes and pframes.
```

<a id="sym-2048756"></a>

## vp9_rc_clamp_pframe_target_size

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 315 · prototype

```
int vp9_rc_clamp_pframe_target_size(const struct VP9_COMP * const cpi,int target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048757"></a>

## vp9_rc_set_frame_target

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 319 · prototype

```
void vp9_rc_set_frame_target(struct VP9_COMP * cpi,int target)
```

Комментарий исходника

```
Utility to set frame_target into the RATE_CONTROL structure
This function is called only from the vp9_rc_get_..._params() functions.
```

<a id="sym-2048758"></a>

## vp9_compute_qdelta

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 323 · prototype

```
int vp9_compute_qdelta(const RATE_CONTROL * rc,double qstart,double qtarget,vpx_bit_depth_t bit_depth)
```

Комментарий исходника

```
Computes a q delta (in "q index" terms) to get from a starting q value
to a target q value
```

<a id="sym-2048759"></a>

## vp9_compute_qdelta_by_rate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 328 · prototype

```
int vp9_compute_qdelta_by_rate(const RATE_CONTROL * rc,FRAME_TYPE frame_type,int qindex,double rate_target_ratio,vpx_bit_depth_t bit_depth)
```

Комментарий исходника

```
Computes a q delta (in "q index" terms) to get from a starting q value
to a value that should equate to the given rate ratio.
```

<a id="sym-2048760"></a>

## vp9_frame_type_qdelta

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 332 · prototype

```
int vp9_frame_type_qdelta(const struct VP9_COMP * cpi,int rf_level,int q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048761"></a>

## vp9_rc_update_framerate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 334 · prototype

```
void vp9_rc_update_framerate(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048762"></a>

## vp9_rc_set_gf_interval_range

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 336 · prototype

```
void vp9_rc_set_gf_interval_range(const struct VP9_COMP * const cpi,RATE_CONTROL * const rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048763"></a>

## vp9_set_target_rate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 339 · prototype

```
void vp9_set_target_rate(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048764"></a>

## vp9_resize_one_pass_cbr

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 341 · prototype

```
int vp9_resize_one_pass_cbr(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048765"></a>

## vp9_scene_detection_onepass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 343 · prototype

```
void vp9_scene_detection_onepass(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048766"></a>

## vp9_encodedframe_overshoot

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 345 · prototype

```
int vp9_encodedframe_overshoot(struct VP9_COMP * cpi,int frame_size,int * q)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048767"></a>

## vp9_configure_buffer_updates

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 347 · prototype

```
void vp9_configure_buffer_updates(struct VP9_COMP * cpi,int gf_group_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048768"></a>

## vp9_estimate_qp_gop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 349 · prototype

```
void vp9_estimate_qp_gop(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048769"></a>

## vp9_compute_frame_low_motion

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 351 · prototype

```
void vp9_compute_frame_low_motion(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048770"></a>

## vp9_update_buffer_level_svc_preencode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_ratectrl.h, строка 353 · prototype

```
void vp9_update_buffer_level_svc_preencode(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048771"></a>

## vp9_rd_cost_reset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 139 · prototype

```
void vp9_rd_cost_reset(RD_COST * rd_cost)
```

Комментарий исходника

```
Reset the rate distortion cost values to maximum (invalid) value.
```

<a id="sym-2048772"></a>

## vp9_rd_cost_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 141 · prototype

```
void vp9_rd_cost_init(RD_COST * rd_cost)
```

Комментарий исходника

```
Initialize the rate distortion cost values to zero.
```

<a id="sym-2048773"></a>

## vp9_calculate_rd_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 143 · prototype

```
int64_t vp9_calculate_rd_cost(int mult,int div,int rate,int64_t dist)
```

Комментарий исходника

```
It supports negative rate and dist, which is different from RDCOST().
```

<a id="sym-2048774"></a>

## vp9_rd_cost_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 145 · prototype

```
void vp9_rd_cost_update(int mult,int div,RD_COST * rd_cost)
```

Комментарий исходника

```
Update the cost value based on its rate and distortion.
```

<a id="sym-2048775"></a>

## vp9_init_rd_parameters

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 152 · prototype

```
void vp9_init_rd_parameters(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048776"></a>

## vp9_compute_rd_mult_based_on_qindex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 154 · prototype

```
int vp9_compute_rd_mult_based_on_qindex(const struct VP9_COMP * cpi,int qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048777"></a>

## vp9_compute_rd_mult

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 156 · prototype

```
int vp9_compute_rd_mult(const struct VP9_COMP * cpi,int qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048778"></a>

## vp9_get_adaptive_rdmult

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 158 · prototype

```
int vp9_get_adaptive_rdmult(const struct VP9_COMP * cpi,double beta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048779"></a>

## vp9_initialize_rd_consts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 160 · prototype

```
void vp9_initialize_rd_consts(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048780"></a>

## vp9_initialize_me_consts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 162 · prototype

```
void vp9_initialize_me_consts(struct VP9_COMP * cpi,MACROBLOCK * x,int qindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048781"></a>

## vp9_model_rd_from_var_lapndz

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 164 · prototype

```
void vp9_model_rd_from_var_lapndz(unsigned int var,unsigned int n_log2,unsigned int qstep,int * rate,int64_t * dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048782"></a>

## vp9_get_switchable_rate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 167 · prototype

```
int vp9_get_switchable_rate(const struct VP9_COMP * cpi,const MACROBLOCKD * const xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048783"></a>

## vp9_raster_block_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 170 · prototype

```
int vp9_raster_block_offset(BLOCK_SIZE plane_bsize,int raster_block,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048784"></a>

## vp9_raster_block_offset_int16

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 173 · prototype

```
int16_t * vp9_raster_block_offset_int16(BLOCK_SIZE plane_bsize,int raster_block,int16_t * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048785"></a>

## vp9_get_scaled_ref_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 176 · prototype

```
YV12_BUFFER_CONFIG * vp9_get_scaled_ref_frame(const struct VP9_COMP * cpi,int ref_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048786"></a>

## vp9_init_me_luts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 179 · prototype

```
void vp9_init_me_luts(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048787"></a>

## vp9_get_entropy_contexts

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 181 · prototype

```
void vp9_get_entropy_contexts(BLOCK_SIZE bsize,TX_SIZE tx_size,const struct macroblockd_plane * pd,ENTROPY_CONTEXT t_above[16],ENTROPY_CONTEXT t_left[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048788"></a>

## vp9_set_rd_speed_thresholds

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 186 · prototype

```
void vp9_set_rd_speed_thresholds(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048789"></a>

## vp9_set_rd_speed_thresholds_sub8x8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 188 · prototype

```
void vp9_set_rd_speed_thresholds_sub8x8(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048790"></a>

## vp9_update_rd_thresh_fact

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 190 · prototype

```
void vp9_update_rd_thresh_fact(int (* factor_buf)[MAX_MODES],int rd_thresh,int bsize,int best_mode_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048791"></a>

## rd_less_than_thresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 193 · function

```
INLINE int rd_less_than_thresh(int64_t best_rd,int thresh,const int * const thresh_fact)
```

AST · строки 193–196

```
195 Возвращает best_rd < ((int64_t)thresh * (*thresh_fact) >> 5) || thresh == INT_MAX
```

<a id="sym-2048792"></a>

## set_error_per_bit

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 198 · function

```
INLINE void set_error_per_bit(MACROBLOCK * x,int rdmult)
```

AST · строки 198–201

```
199 Записывает в x->errorperbit значение rdmult >> RD_EPB_SHIFT
200 Обновляет x->errorperbit операцией += с (x->errorperbit == 0)
```

<a id="sym-2048793"></a>

## vp9_mv_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 203 · prototype

```
void vp9_mv_pred(struct VP9_COMP * cpi,MACROBLOCK * x,uint8_t * ref_y_buffer,int ref_y_stride,int ref_frame,BLOCK_SIZE block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048794"></a>

## vp9_setup_pred_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 206 · prototype

```
void vp9_setup_pred_block(const MACROBLOCKD * xd,struct buf_2d dst[MAX_MB_PLANE],const YV12_BUFFER_CONFIG * src,int mi_row,int mi_col,const struct scale_factors * scale,const struct scale_factors * scale_uv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048795"></a>

## vp9_get_intra_cost_penalty

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 212 · prototype

```
int vp9_get_intra_cost_penalty(const struct VP9_COMP * const cpi,BLOCK_SIZE bsize,int qindex,int qdelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048796"></a>

## vp9_get_sby_variance

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 215 · prototype

```
unsigned int vp9_get_sby_variance(struct VP9_COMP * cpi,const struct buf_2d * ref,BLOCK_SIZE bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048797"></a>

## vp9_get_sby_perpixel_variance

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 217 · prototype

```
unsigned int vp9_get_sby_perpixel_variance(struct VP9_COMP * cpi,const struct buf_2d * ref,BLOCK_SIZE bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048798"></a>

## vp9_high_get_sby_variance

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 221 · prototype

```
unsigned int vp9_high_get_sby_variance(struct VP9_COMP * cpi,const struct buf_2d * ref,BLOCK_SIZE bs,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048799"></a>

## vp9_high_get_sby_perpixel_variance

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 224 · prototype

```
unsigned int vp9_high_get_sby_perpixel_variance(struct VP9_COMP * cpi,const struct buf_2d * ref,BLOCK_SIZE bs,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048800"></a>

## vp9_build_inter_mode_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rd.h, строка 229 · prototype

```
void vp9_build_inter_mode_cost(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048801"></a>

## vp9_rd_pick_intra_mode_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 28 · prototype

```
void vp9_rd_pick_intra_mode_sb(struct VP9_COMP * cpi,struct macroblock * x,struct RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx,int64_t best_rd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048802"></a>

## vp9_rd_pick_inter_mode_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 33 · prototype

```
void vp9_rd_pick_inter_mode_sb(struct VP9_COMP * cpi,struct TileDataEnc * tile_data,struct macroblock * x,int mi_row,int mi_col,struct RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx,int64_t best_rd_so_far)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048803"></a>

## vp9_rd_pick_inter_mode_sb_seg_skip

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 39 · prototype

```
void vp9_rd_pick_inter_mode_sb_seg_skip(struct VP9_COMP * cpi,struct TileDataEnc * tile_data,struct macroblock * x,struct RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx,int64_t best_rd_so_far)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048804"></a>

## vp9_internal_image_edge

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 45 · prototype

```
int vp9_internal_image_edge(struct VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048805"></a>

## vp9_active_h_edge

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 46 · prototype

```
int vp9_active_h_edge(struct VP9_COMP * cpi,int mi_row,int mi_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048806"></a>

## vp9_active_v_edge

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 47 · prototype

```
int vp9_active_v_edge(struct VP9_COMP * cpi,int mi_col,int mi_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048807"></a>

## vp9_active_edge_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 48 · prototype

```
int vp9_active_edge_sb(struct VP9_COMP * cpi,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048808"></a>

## vp9_rd_pick_inter_mode_sub8x8

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_rdopt.h, строка 51 · prototype

```
void vp9_rd_pick_inter_mode_sub8x8(struct VP9_COMP * cpi,struct TileDataEnc * tile_data,struct macroblock * x,int mi_row,int mi_col,struct RD_COST * rd_cost,BLOCK_SIZE bsize,PICK_MODE_CONTEXT * ctx,int64_t best_rd_so_far)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048809"></a>

## vp9_resize_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 21 · prototype

```
void vp9_resize_plane(const uint8_t * const input,int height,int width,int in_stride,uint8_t * output,int height2,int width2,int out_stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048810"></a>

## vp9_resize_frame420

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 24 · prototype

```
void vp9_resize_frame420(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048811"></a>

## vp9_resize_frame422

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 29 · prototype

```
void vp9_resize_frame422(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048812"></a>

## vp9_resize_frame444

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 34 · prototype

```
void vp9_resize_frame444(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048813"></a>

## vp9_highbd_resize_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 41 · prototype

```
void vp9_highbd_resize_plane(const uint8_t * const input,int height,int width,int in_stride,uint8_t * output,int height2,int width2,int out_stride,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048814"></a>

## vp9_highbd_resize_frame420

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 44 · prototype

```
void vp9_highbd_resize_frame420(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048815"></a>

## vp9_highbd_resize_frame422

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 50 · prototype

```
void vp9_highbd_resize_frame422(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048816"></a>

## vp9_highbd_resize_frame444

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_resize.h, строка 56 · prototype

```
void vp9_highbd_resize_frame444(const uint8_t * const y,int y_stride,const uint8_t * const u,const uint8_t * const v,int uv_stride,int height,int width,uint8_t * oy,int oy_stride,uint8_t * ou,uint8_t * ov,int ouv_stride,int oheight,int owidth,int bd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048817"></a>

## vp9_enable_segmentation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 21 · prototype

```
void vp9_enable_segmentation(struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048818"></a>

## vp9_disable_segmentation

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 22 · prototype

```
void vp9_disable_segmentation(struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048819"></a>

## vp9_disable_segfeature

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 24 · prototype

```
void vp9_disable_segfeature(struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048820"></a>

## vp9_clear_segdata

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 26 · prototype

```
void vp9_clear_segdata(struct segmentation * seg,int segment_id,SEG_LVL_FEATURES feature_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048821"></a>

## vp9_psnr_aq_mode_setup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 29 · prototype

```
void vp9_psnr_aq_mode_setup(struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048822"></a>

## vp9_perceptual_aq_mode_setup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 31 · prototype

```
void vp9_perceptual_aq_mode_setup(struct VP9_COMP * cpi,struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048823"></a>

## vp9_set_segment_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 44 · prototype

```
void vp9_set_segment_data(struct segmentation * seg,signed char * feature_data,unsigned char abs_delta)
```

Комментарий исходника

```
The values given for each segment can be either deltas (from the default
value chosen for the frame) or absolute values.

Valid range for abs values is (0-127 for MB_LVL_ALT_Q), (0-63 for
SEGMENT_ALT_LF)
Valid range for delta values are (+/-127 for MB_LVL_ALT_Q), (+/-63 for
SEGMENT_ALT_LF)

abs_delta = SEGMENT_DELTADATA (deltas) abs_delta = SEGMENT_ABSDATA (use
the absolute values given).
```

<a id="sym-2048824"></a>

## vp9_choose_segmap_coding_method

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 47 · prototype

```
void vp9_choose_segmap_coding_method(VP9_COMMON * cm,MACROBLOCKD * xd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048825"></a>

## vp9_reset_segment_features

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_segmentation.h, строка 49 · prototype

```
void vp9_reset_segment_features(struct segmentation * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048826"></a>

## vp9_compute_skin_block

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_skin_detection.h, строка 24 · prototype

```
int vp9_compute_skin_block(const uint8_t * y,const uint8_t * u,const uint8_t * v,int stride,int strideuv,int bsize,int consec_zeromv,int curr_motion_magn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048827"></a>

## vp9_compute_skin_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_skin_detection.h, строка 28 · prototype

```
void vp9_compute_skin_sb(struct VP9_COMP * const cpi,BLOCK_SIZE bsize,int mi_row,int mi_col)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048828"></a>

## vp9_output_skin_map

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_skin_detection.h, строка 33 · prototype

```
void vp9_output_skin_map(struct VP9_COMP * const cpi,FILE * yuv_skinmap_file)
```

Комментарий исходника

```
For viewing skin map on input source.
```

<a id="sym-2048829"></a>

## vp9_set_speed_features_framesize_independent

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_speed_features.h, строка 665 · prototype

```
void vp9_set_speed_features_framesize_independent(struct VP9_COMP * cpi,int speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048830"></a>

## vp9_set_speed_features_framesize_dependent

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_speed_features.h, строка 667 · prototype

```
void vp9_set_speed_features_framesize_dependent(struct VP9_COMP * cpi,int speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048831"></a>

## vp9_write_prob_diff_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_subexp.h, строка 22 · prototype

```
void vp9_write_prob_diff_update(struct vpx_writer * w,vpx_prob newp,vpx_prob oldp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048832"></a>

## vp9_cond_prob_diff_update

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_subexp.h, строка 25 · prototype

```
void vp9_cond_prob_diff_update(struct vpx_writer * w,vpx_prob * oldp,const unsigned int ct[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048833"></a>

## vp9_prob_diff_update_savings_search

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_subexp.h, строка 28 · prototype

```
int64_t vp9_prob_diff_update_savings_search(const unsigned int * ct,vpx_prob oldp,vpx_prob * bestp,vpx_prob upd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048834"></a>

## vp9_prob_diff_update_savings_search_model

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_subexp.h, строка 32 · prototype

```
int64_t vp9_prob_diff_update_savings_search_model(const unsigned int * ct,const vpx_prob oldp,vpx_prob * bestp,vpx_prob upd,int stepsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048835"></a>

## vp9_init_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 213 · prototype

```
void vp9_init_layer_context(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Initialize layer context data from init_config().
```

<a id="sym-2048836"></a>

## vp9_update_layer_context_change_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 216 · prototype

```
void vp9_update_layer_context_change_config(struct VP9_COMP * const cpi,const int target_bandwidth)
```

Комментарий исходника

```
Update the layer context from a change_config() call.
```

<a id="sym-2048837"></a>

## vp9_update_temporal_layer_framerate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 221 · prototype

```
void vp9_update_temporal_layer_framerate(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Prior to encoding the frame, update framerate-related quantities
for the current temporal layer.
```

<a id="sym-2048838"></a>

## vp9_update_spatial_layer_framerate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 224 · prototype

```
void vp9_update_spatial_layer_framerate(struct VP9_COMP * const cpi,double framerate)
```

Комментарий исходника

```
Update framerate-related quantities for the current spatial layer.
```

<a id="sym-2048839"></a>

## vp9_restore_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 229 · prototype

```
void vp9_restore_layer_context(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Prior to encoding the frame, set the layer context, for the current layer
to be encoded, to the cpi struct.
```

<a id="sym-2048840"></a>

## vp9_save_layer_context

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 232 · prototype

```
void vp9_save_layer_context(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Save the layer context after encoding the frame.
```

<a id="sym-2048841"></a>

## vp9_init_second_pass_spatial_svc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 235 · prototype

```
void vp9_init_second_pass_spatial_svc(struct VP9_COMP * cpi)
```

Комментарий исходника

```
Initialize second pass rc for spatial svc.
```

<a id="sym-2048842"></a>

## get_layer_resolution

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 237 · prototype

```
void get_layer_resolution(const int width_org,const int height_org,const int num,const int den,int * width_out,int * height_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048843"></a>

## vp9_inc_frame_in_layer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 242 · prototype

```
void vp9_inc_frame_in_layer(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Increment number of video frames in layer
```

<a id="sym-2048844"></a>

## vp9_is_upper_layer_key_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 245 · prototype

```
int vp9_is_upper_layer_key_frame(const struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Check if current layer is key frame in spatial upper layer
```

<a id="sym-2048845"></a>

## vp9_svc_lookahead_pop

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 248 · prototype

```
struct:lookahead_entry * vp9_svc_lookahead_pop(struct VP9_COMP * const cpi,struct lookahead_ctx * ctx,int drain)
```

Комментарий исходника

```
Get the next source buffer to encode
```

<a id="sym-2048846"></a>

## vp9_svc_start_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 253 · prototype

```
int vp9_svc_start_frame(struct VP9_COMP * const cpi)
```

Комментарий исходника

```
Start a frame and initialize svc parameters
```

<a id="sym-2048847"></a>

## vp9_denoise_svc_non_key

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 256 · prototype

```
int vp9_denoise_svc_non_key(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048848"></a>

## vp9_copy_flags_ref_update_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 259 · prototype

```
void vp9_copy_flags_ref_update_idx(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048849"></a>

## vp9_one_pass_svc_start_layer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 261 · prototype

```
int vp9_one_pass_svc_start_layer(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048850"></a>

## vp9_free_svc_cyclic_refresh

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 263 · prototype

```
void vp9_free_svc_cyclic_refresh(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048851"></a>

## vp9_svc_reset_temporal_layers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 265 · prototype

```
void vp9_svc_reset_temporal_layers(struct VP9_COMP * const cpi,int is_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048852"></a>

## vp9_svc_check_reset_layer_rc_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 267 · prototype

```
void vp9_svc_check_reset_layer_rc_flag(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048853"></a>

## vp9_svc_constrain_inter_layer_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 269 · prototype

```
void vp9_svc_constrain_inter_layer_pred(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048854"></a>

## vp9_svc_assert_constraints_pattern

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 271 · prototype

```
void vp9_svc_assert_constraints_pattern(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048855"></a>

## vp9_svc_check_spatial_layer_sync

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 273 · prototype

```
void vp9_svc_check_spatial_layer_sync(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048856"></a>

## vp9_svc_update_ref_frame_buffer_idx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 275 · prototype

```
void vp9_svc_update_ref_frame_buffer_idx(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048857"></a>

## vp9_svc_update_ref_frame_key_simulcast

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 277 · prototype

```
void vp9_svc_update_ref_frame_key_simulcast(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048858"></a>

## vp9_svc_update_ref_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 279 · prototype

```
void vp9_svc_update_ref_frame(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048859"></a>

## vp9_svc_adjust_frame_rate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 281 · prototype

```
void vp9_svc_adjust_frame_rate(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048860"></a>

## vp9_svc_adjust_avg_frame_qindex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 283 · prototype

```
void vp9_svc_adjust_avg_frame_qindex(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048861"></a>

## vp9_svc_check_skip_enhancement_layer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_svc_layercontext.h, строка 285 · prototype

```
int vp9_svc_check_skip_enhancement_layer(struct VP9_COMP * const cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048862"></a>

## vp9_temporal_filter_init

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_temporal_filter.h, строка 35 · prototype

```
void vp9_temporal_filter_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048863"></a>

## vp9_temporal_filter

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_temporal_filter.h, строка 36 · prototype

```
void vp9_temporal_filter(VP9_COMP * cpi,int distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048864"></a>

## vp9_temporal_filter_iterate_row_c

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_temporal_filter.h, строка 38 · prototype

```
void vp9_temporal_filter_iterate_row_c(VP9_COMP * cpi,ThreadData * td,int mb_row,int mb_col_start,int mb_col_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048865"></a>

## vp9_is_skippable_in_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 46 · prototype

```
int vp9_is_skippable_in_plane(MACROBLOCK * x,BLOCK_SIZE bsize,int plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048866"></a>

## vp9_has_high_freq_in_plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 47 · prototype

```
int vp9_has_high_freq_in_plane(MACROBLOCK * x,BLOCK_SIZE bsize,int plane)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048867"></a>

## vp9_tokenize_sb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 52 · prototype

```
void vp9_tokenize_sb(struct VP9_COMP * cpi,struct ThreadData * td,TOKENEXTRA ** t,int dry_run,int seg_skip,BLOCK_SIZE bsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048868"></a>

## vp9_get_high_cost_table

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 84 · function

```
INLINE const uint16_t * vp9_get_high_cost_table(int bit_depth)
```

AST · строки 84–88

```
85 Возвращает bit_depth == 8 ? vp9_cat6_high_cost : (bit_depth == 10 ? vp9_cat6_high10_high_cost : vp9_cat6_high12_high_cost)
```

<a id="sym-2048869"></a>

## vp9_get_high_cost_table

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 90 · function

```
INLINE const uint16_t * vp9_get_high_cost_table(int bit_depth)
```

AST · строки 90–93

```
91 Операция — (void)bit_depth
92 Возвращает vp9_cat6_high_cost
```

<a id="sym-2048870"></a>

## vp9_get_token_extra

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 96 · function

```
INLINE void vp9_get_token_extra(int v,int16_t * token,EXTRABIT * extra)
```

AST · строки 96–107

```
97 Если (v >= CAT6_MIN_VAL || v <= -CAT6_MIN_VAL)
98   Записывает в *token значение CATEGORY6_TOKEN
99   Если (v >= CAT6_MIN_VAL)
100     Записывает в *extra значение 2 * v - 2 * CAT6_MIN_VAL
101   Иначе
102     Записывает в *extra значение -2 * v - 2 * CAT6_MIN_VAL + 1
103   Завершает вызов без значения
105 Записывает в *token значение vp9_dct_cat_lt_10_value_tokens[v].token
106 Записывает в *extra значение vp9_dct_cat_lt_10_value_tokens[v].extra
```

<a id="sym-2048871"></a>

## vp9_get_token

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 108 · function

```
INLINE int16_t vp9_get_token(int v)
```

AST · строки 108–111

```
109 Если (v >= CAT6_MIN_VAL || v <= -CAT6_MIN_VAL)
109   Возвращает 10
110 Возвращает vp9_dct_cat_lt_10_value_tokens[v].token
```

<a id="sym-2048872"></a>

## vp9_get_token_cost

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tokenize.h, строка 113 · function

```
INLINE int vp9_get_token_cost(int v,int16_t * token,const uint16_t * cat6_high_table)
```

AST · строки 113–124

```
115 Если (v >= CAT6_MIN_VAL || v <= -CAT6_MIN_VAL)
116   Объявляет — EXTRABIT extrabits;
117   Записывает в *token значение CATEGORY6_TOKEN
118   Записывает в extrabits значение abs(v) - CAT6_MIN_VAL
119   Возвращает vp9_cat6_low_cost[extrabits & 0xff] + cat6_high_table[extrabits >> 8]
122 Записывает в *token значение vp9_dct_cat_lt_10_value_tokens[v].token
123 Возвращает vp9_dct_cat_lt_10_value_cost[v]
```

<a id="sym-2048873"></a>

## vp9_init_tpl_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tpl_model.h, строка 31 · prototype

```
void vp9_init_tpl_buffer(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048874"></a>

## vp9_setup_tpl_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tpl_model.h, строка 32 · prototype

```
void vp9_setup_tpl_stats(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048875"></a>

## vp9_free_tpl_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tpl_model.h, строка 33 · prototype

```
void vp9_free_tpl_buffer(VP9_COMP * cpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048876"></a>

## vp9_wht_fwd_txfm

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tpl_model.h, строка 35 · prototype

```
void vp9_wht_fwd_txfm(int16_t * src_diff,int bw,tran_low_t * coeff,TX_SIZE tx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048877"></a>

## vp9_highbd_wht_fwd_txfm

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_tpl_model.h, строка 38 · prototype

```
void vp9_highbd_wht_fwd_txfm(int16_t * src_diff,int bw,tran_low_t * coeff,TX_SIZE tx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048878"></a>

## vp9_tree_probs_from_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_treewriter.h, строка 20 · prototype

```
void vp9_tree_probs_from_distribution(vpx_tree tree,unsigned int branch_ct[][2],const unsigned int num_events[])
```

Реализация для этой записи пока не установлена.

<a id="sym-2048879"></a>

## vp9_tokens_from_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_treewriter.h, строка 29 · prototype

```
void vp9_tokens_from_tree(struct vp9_token *,const vpx_tree_index *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048880"></a>

## vp9_write_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_treewriter.h, строка 31 · function

```
INLINE void vp9_write_tree(vpx_writer * w,const vpx_tree_index * tree,const vpx_prob * probs,int bits,int len,vpx_tree_index i)
```

AST · строки 31–39

```
34 Тело цикла — do
35   Объявляет — const int bit = (bits >> --len) & 1;
36   Вызывает vpx_write(w, bit, probs[i >> 1])
37   Записывает в i значение tree[i + bit]
34 Условие продолжения — (len)
```

<a id="sym-2048881"></a>

## vp9_write_token

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/encoder/vp9_treewriter.h, строка 41 · function

```
INLINE void vp9_write_token(vpx_writer * w,const vpx_tree_index * tree,const vpx_prob * probs,const struct vp9_token * token)
```

Передаёт управление vp9_write_tree с аргументами w, tree, probs, token->value, token->len, 0. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает vp9_write_tree(w, tree, probs, token->value, token->len, 0)
```

<a id="sym-2048882"></a>

## libvpx::VP9RateControlRtcConfig::VP9RateControlRtcConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 29 · function

```
libvpx::VP9RateControlRtcConfig::VP9RateControlRtcConfig()
```

AST · строки 29–42

```
30 Записывает в ss_number_layers значение 1
31 Вызывает vp9_zero(max_quantizers)
32 Вызывает vp9_zero(min_quantizers)
33 Вызывает vp9_zero(scaling_factor_den)
34 Вызывает vp9_zero(scaling_factor_num)
35 Вызывает vp9_zero(layer_target_bitrate)
36 Вызывает vp9_zero(ts_rate_decimator)
37 Записывает в scaling_factor_num[0] значение 1
38 Записывает в scaling_factor_den[0] значение 1
39 Записывает в max_quantizers[0] значение max_quantizer
40 Записывает в min_quantizers[0] значение min_quantizer
41 Записывает в max_consec_drop значение INT_MAX
```

<a id="sym-2048883"></a>

## libvpx::VP9RateControlRTC::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 89 · prototype

```
std::unique_ptr<VP9RateControlRTC> libvpx::VP9RateControlRTC::Create(const VP9RateControlRtcConfig & cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048884"></a>

## libvpx::VP9RateControlRTC::~VP9RateControlRTC

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 91 · prototype

```
libvpx::VP9RateControlRTC::~VP9RateControlRTC()
```

Реализация для этой записи пока не установлена.

<a id="sym-2048885"></a>

## libvpx::VP9RateControlRTC::UpdateRateControl

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 93 · prototype

```
bool libvpx::VP9RateControlRTC::UpdateRateControl(const VP9RateControlRtcConfig & rc_cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048886"></a>

## libvpx::VP9RateControlRTC::GetQP

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 95 · prototype

```
int libvpx::VP9RateControlRTC::GetQP() const
```

Комментарий исходника

```
GetQP() needs to be called after ComputeQP() to get the latest QP
```

<a id="sym-2048887"></a>

## libvpx::VP9RateControlRTC::GetLoopfilterLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 96 · prototype

```
int libvpx::VP9RateControlRTC::GetLoopfilterLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2048888"></a>

## libvpx::VP9RateControlRTC::GetSegmentationData

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 97 · prototype

```
bool libvpx::VP9RateControlRTC::GetSegmentationData(VP9SegmentationData * segmentation_data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2048889"></a>

## libvpx::VP9RateControlRTC::ComputeQP

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 102 · prototype

```
FrameDropDecision libvpx::VP9RateControlRTC::ComputeQP(const VP9FrameParamsQpRTC & frame_params)
```

Комментарий исходника

```
ComputeQP computes the QP if the frame is not dropped (kOk return),
otherwise it returns kDrop and subsequent GetQP and PostEncodeUpdate
are not to be called (vp9_rc_postencode_update_drop_frame is already
called via ComputeQP if drop is decided).
```

<a id="sym-2048890"></a>

## libvpx::VP9RateControlRTC::PostEncodeUpdate

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 104 · prototype

```
void libvpx::VP9RateControlRTC::PostEncodeUpdate(uint64_t encoded_frame_size,const VP9FrameParamsQpRTC & frame_params)
```

Комментарий исходника

```
Feedback to rate control with the size of current encoded frame
```

<a id="sym-2048891"></a>

## libvpx::VP9RateControlRTC::VP9RateControlRTC

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 108 · function

```
libvpx::VP9RateControlRTC::VP9RateControlRTC()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-2048892"></a>

## libvpx::VP9RateControlRTC::InitRateControl

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/ratectrl_rtc.h, строка 109 · prototype

```
bool libvpx::VP9RateControlRTC::InitRateControl(const VP9RateControlRtcConfig & cfg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048893"></a>

## vp9::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 144 · prototype

```
bool vp9::operator ==(const RefFrameInfo & a,const RefFrameInfo & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048894"></a>

## vp9::output_image_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 254 · prototype

```
void vp9::output_image_buffer(const ImageBuffer & image_buffer,std::FILE * out_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048895"></a>

## vp9::SimpleEncode::SimpleEncode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 365 · prototype

```
vp9::SimpleEncode::SimpleEncode(int frame_width,int frame_height,int frame_rate_num,int frame_rate_den,int target_bitrate,int num_frames,int target_level,const char * infile_path,const char * outfile_path=nullptr)
```

Комментарий исходника

```
When outfile_path is set, the encoder will output the bitstream in ivf
format.
```

<a id="sym-2048896"></a>

## vp9::SimpleEncode::~SimpleEncode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 369 · prototype

```
vp9::SimpleEncode::~SimpleEncode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2048897"></a>

## vp9::SimpleEncode::SimpleEncode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 370 · prototype

```
vp9::SimpleEncode::SimpleEncode(SimpleEncode &)
```

Явное объявление · строки 370–370

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2048898"></a>

## vp9::SimpleEncode::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 371 · prototype

```
SimpleEncode & vp9::SimpleEncode::operator =(const SimpleEncode &)
```

Явное объявление · строки 371–371

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2048899"></a>

## vp9::SimpleEncode::SetEncodeSpeed

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 380 · prototype

```
void vp9::SimpleEncode::SetEncodeSpeed(int encode_speed)
```

Комментарий исходника

```
Adjusts the encoder's coding speed.
If this function is not called, the encoder will use default encode_speed
0. Call this function before ComputeFirstPassStats() if needed.
The encode_speed is equivalent to --cpu-used of the vpxenc command.
The encode_speed's range should be [0, 9].
Setting the encode_speed to a higher level will yield faster coding
at the cost of lower compression efficiency.
```

<a id="sym-2048900"></a>

## vp9::SimpleEncode::SetEncodeConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 412 · prototype

```
StatusCode vp9::SimpleEncode::SetEncodeConfig(const char * name,const char * value)
```

Комментарий исходника

```
Set encoder config
The following configs in VP9EncoderConfig are allowed to change in this
function. See https://ffmpeg.org/ffmpeg-codecs.html#libvpx for each
config's meaning.
Configs in VP9EncoderConfig:          Equivalent configs in ffmpeg:
1  key_freq                           -g
2  two_pass_vbrmin_section            -minrate * 100LL / bit_rate
3  two_pass_vbrmax_section            -maxrate * 100LL / bit_rate
4  under_shoot_pct                    -undershoot-pct
5  over_shoot_pct                     -overshoot-pct
6  max_threads                        -threads
7  frame_parallel_decoding_mode       -frame-parallel
8  tile_column                        -tile-columns
9  arnr_max_frames                    -arnr-maxframes
10 arnr_strength                      -arnr-strength
11 lag_in_frames                      -rc_lookahead
12 encode_breakout                    -static-thresh
13 enable_tpl_model                   -enable-tpl
14 enable_auto_arf                    -auto-alt-ref
15 rc_mode
Possible Settings:
0 - Variable Bit Rate (VPX_VBR)  -b:v <bit_rate>
1 - Constant Bit Rate (VPX_CBR)  -b:v <bit_rate> -minrate <bit_rate>
-maxrate <bit_rate>
two_pass_vbrmin_section == 100   i.e. bit_rate == minrate == maxrate
two_pass_vbrmax_section == 100
2 - Constrained Quality (VPX_CQ) -crf <cq_level> -b:v bit_rate
3 - Constant Quality (VPX_Q)     -crf <cq_level> -b:v 0
See https://trac.ffmpeg.org/wiki/Encode/VP9 for more details.
16 cq_level                          see rc_mode for details.
```

<a id="sym-2048901"></a>

## vp9::SimpleEncode::DumpEncodeConfigs

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 417 · prototype

```
StatusCode vp9::SimpleEncode::DumpEncodeConfigs(int pass,FILE * fp)
```

Комментарий исходника

```
A debug function that dumps configs from VP9EncoderConfig
pass = 1: first pass, pass = 2: second pass
fp: file pointer for dumping config
```

<a id="sym-2048902"></a>

## vp9::SimpleEncode::ComputeFirstPassStats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 422 · prototype

```
void vp9::SimpleEncode::ComputeFirstPassStats()
```

Комментарий исходника

```
Makes encoder compute the first pass stats and store it at
impl_ptr_->first_pass_stats. key_frame_map_ is also computed based on the
first pass stats.
```

<a id="sym-2048903"></a>

## vp9::SimpleEncode::ObserveFirstPassStats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 428 · prototype

```
std::vector<std::vector<double>> vp9::SimpleEncode::ObserveFirstPassStats()
```

Комментарий исходника

```
Outputs the first pass stats represented by a 2-D vector.
One can use the frame index at first dimension to retrieve the stats for
each video frame. The stats of each video frame is a vector of 25 double
values. For details, please check FIRSTPASS_STATS in vp9_firstpass.h
```

<a id="sym-2048904"></a>

## vp9::SimpleEncode::ObserveFirstPassMotionVectors

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 434 · prototype

```
std::vector<std::vector<MotionVectorInfo>> vp9::SimpleEncode::ObserveFirstPassMotionVectors()
```

Комментарий исходника

```
Outputs the first pass motion vectors represented by a 2-D vector.
One can use the frame index at first dimension to retrieve the mvs for
each video frame. The frame is divided into 16x16 blocks. The number of
elements is round_up(|num_rows_4x4| / 4) * round_up(|num_cols_4x4| / 4).
```

<a id="sym-2048905"></a>

## vp9::SimpleEncode::ObserveKeyFrameMap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 440 · prototype

```
std::vector<int> vp9::SimpleEncode::ObserveKeyFrameMap() const
```

Комментарий исходника

```
Ouputs a copy of key_frame_map_, a binary vector with size equal to the
number of show frames in the video. For each entry in the vector, 1
indicates the position is a key frame and 0 indicates it's not a key frame.
This function should be called after ComputeFirstPassStats()
```

<a id="sym-2048906"></a>

## vp9::SimpleEncode::SetExternalGroupOfPicturesMap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 456 · prototype

```
void vp9::SimpleEncode::SetExternalGroupOfPicturesMap(int * gop_map,int gop_map_size)
```

Комментарий исходника

```
Sets group of pictures map for coding the entire video.
Each entry in the gop_map corresponds to a show frame in the video.
Therefore, the size of gop_map should equal to the number of show frames in
the entire video.
If a given entry's kGopMapFlagStart is set, it means this is the start of a
gop. Once kGopMapFlagStart is set, one can set kGopMapFlagUseAltRef to
indicate whether this gop use altref.
If a given entry is zero, it means it's in the middle of a gop.
This function should be called only once after ComputeFirstPassStats(),
before StartEncode().
This API will check and modify the gop_map to satisfy the following
constraints.
1) Each key frame position should be at the start of a gop.
2) The last gop should not use an alt ref.
```

<a id="sym-2048907"></a>

## vp9::SimpleEncode::ObserveExternalGroupOfPicturesMap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 461 · prototype

```
std::vector<int> vp9::SimpleEncode::ObserveExternalGroupOfPicturesMap()
```

Комментарий исходника

```
Observe the group of pictures map set through
SetExternalGroupOfPicturesMap(). This function should be called after
SetExternalGroupOfPicturesMap().
```

<a id="sym-2048908"></a>

## vp9::SimpleEncode::StartEncode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 465 · prototype

```
void vp9::SimpleEncode::StartEncode()
```

Комментарий исходника

```
Initializes the encoder for actual encoding.
This function should be called after ComputeFirstPassStats().
```

<a id="sym-2048909"></a>

## vp9::SimpleEncode::EndEncode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 469 · prototype

```
void vp9::SimpleEncode::EndEncode()
```

Комментарий исходника

```
Frees the encoder.
This function should be called after StartEncode() or EncodeFrame().
```

<a id="sym-2048910"></a>

## vp9::SimpleEncode::GetKeyFrameGroupSize

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 475 · prototype

```
int vp9::SimpleEncode::GetKeyFrameGroupSize() const
```

Комментарий исходника

```
The key frame group size includes one key frame plus the number of
following inter frames. Note that the key frame group size only counts the
show frames. The number of no show frames like alternate refereces are not
counted.
```

<a id="sym-2048911"></a>

## vp9::SimpleEncode::ObserveGroupOfPicture

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 479 · prototype

```
GroupOfPicture vp9::SimpleEncode::ObserveGroupOfPicture() const
```

Комментарий исходника

```
Provides the group of pictures that the next coding frame is in.
Only call this function between StartEncode() and EndEncode()
```

<a id="sym-2048912"></a>

## vp9::SimpleEncode::GetNextEncodeFrameInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 483 · prototype

```
EncodeFrameInfo vp9::SimpleEncode::GetNextEncodeFrameInfo() const
```

Комментарий исходника

```
Gets encode_frame_info for the next coding frame.
Only call this function between StartEncode() and EndEncode()
```

<a id="sym-2048913"></a>

## vp9::SimpleEncode::EncodeFrame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 487 · prototype

```
void vp9::SimpleEncode::EncodeFrame(EncodeFrameResult * encode_frame_result)
```

Комментарий исходника

```
Encodes a frame
This function should be called after StartEncode() and before EndEncode().
```

<a id="sym-2048914"></a>

## vp9::SimpleEncode::EncodeFrameWithQuantizeIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 491 · prototype

```
void vp9::SimpleEncode::EncodeFrameWithQuantizeIndex(EncodeFrameResult * encode_frame_result,int quantize_index)
```

Комментарий исходника

```
Encodes a frame with a specific quantize index.
This function should be called after StartEncode() and before EndEncode().
```

<a id="sym-2048915"></a>

## vp9::SimpleEncode::EncodeFrameWithTargetFrameBits

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 501 · prototype

```
void vp9::SimpleEncode::EncodeFrameWithTargetFrameBits(EncodeFrameResult * encode_frame_result,int target_frame_bits,double percent_diff)
```

Комментарий исходника

```
Encode a frame with target frame bits usage.
The encoder will find a quantize index to make the actual frame bits usage
match the target. EncodeFrameWithTargetFrameBits() will recode the frame
up to 7 times to find a q_index to make the actual_frame_bits satisfy the
following inequality. |actual_frame_bits - target_frame_bits| * 100 /
target_frame_bits
<= percent_diff.
```

<a id="sym-2048916"></a>

## vp9::SimpleEncode::GetCodingFrameNum

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 508 · prototype

```
int vp9::SimpleEncode::GetCodingFrameNum() const
```

Комментарий исходника

```
Gets the number of coding frames for the video. The coding frames include
show frame and no show frame.
This function should be called after ComputeFirstPassStats().
```

<a id="sym-2048917"></a>

## vp9::SimpleEncode::GetFramePixelCount

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 511 · prototype

```
uint64_t vp9::SimpleEncode::GetFramePixelCount() const
```

Комментарий исходника

```
Gets the total number of pixels of YUV planes per frame.
```

<a id="sym-2048918"></a>

## vp9::SimpleEncode::ComputeKeyFrameMap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 518 · prototype

```
std::vector<int> vp9::SimpleEncode::ComputeKeyFrameMap() const
```

Комментарий исходника

```
Compute the key frame locations of the video based on first pass stats.
The results are returned as a binary vector with 1s indicating keyframes
and 0s indicating non keyframes.
It has to be called after impl_ptr_->first_pass_stats is computed.
```

<a id="sym-2048919"></a>

## vp9::SimpleEncode::UpdateKeyFrameGroup

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 522 · prototype

```
void vp9::SimpleEncode::UpdateKeyFrameGroup(int key_frame_show_index)
```

Комментарий исходника

```
Updates key_frame_group_size_, reset key_frame_group_index_ and init
ref_frame_info_.
```

<a id="sym-2048920"></a>

## vp9::SimpleEncode::PostUpdateKeyFrameGroupIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 525 · prototype

```
void vp9::SimpleEncode::PostUpdateKeyFrameGroupIndex(FrameType frame_type)
```

Комментарий исходника

```
Update key_frame_group_index_.
```

<a id="sym-2048921"></a>

## vp9::SimpleEncode::PostUpdateState

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/simple_encode.h, строка 527 · prototype

```
void vp9::SimpleEncode::PostUpdateState(const EncodeFrameResult & encode_frame_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048922"></a>

## vp9_get_encoder_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 20 · prototype

```
VP9EncoderConfig vp9_get_encoder_config(int frame_width,int frame_height,vpx_rational_t frame_rate,int target_bitrate,int encode_speed,int target_level,vpx_enc_pass enc_pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048923"></a>

## vp9_dump_encoder_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 26 · prototype

```
void vp9_dump_encoder_config(const VP9EncoderConfig * oxcf,FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048924"></a>

## vp9_get_frame_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 28 · prototype

```
FRAME_INFO vp9_get_frame_info(const VP9EncoderConfig * oxcf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048925"></a>

## timebase_units_to_ticks

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 31 · function

```
INLINE int64_t timebase_units_to_ticks(const vpx_rational64_t * timestamp_ratio,int64_t n)
```

AST · строки 31–33

```
32 Возвращает n * timestamp_ratio->num / timestamp_ratio->den
```

<a id="sym-2048926"></a>

## ticks_to_timebase_units

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 36 · function

```
INLINE int64_t ticks_to_timebase_units(const vpx_rational64_t * timestamp_ratio,int64_t n)
```

AST · строки 36–40

```
37 Объявляет — int64_t round = timestamp_ratio->num / 2;
38 Если (round > 0)
38   Операция — --round
39 Возвращает (n * timestamp_ratio->den + round) / timestamp_ratio->num
```

<a id="sym-2048927"></a>

## vp9_set_first_pass_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_cx_iface.h, строка 42 · prototype

```
void vp9_set_first_pass_stats(VP9EncoderConfig * oxcf,const vpx_fixed_buf_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048928"></a>

## yuvconfig2image

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_iface_common.h, строка 23 · prototype

```
void yuvconfig2image(vpx_image_t * img,const YV12_BUFFER_CONFIG * yv12,void * user_priv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048929"></a>

## image2yuvconfig

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_iface_common.h, строка 26 · prototype

```
vpx_codec_err_t image2yuvconfig(const vpx_image_t * img,YV12_BUFFER_CONFIG * yv12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048930"></a>

## ref_frame_to_vp9_reframe

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vp9/vp9_iface_common.h, строка 30 · function

```
INLINE VP9_REFFRAME ref_frame_to_vp9_reframe(vpx_ref_frame_type_t frame)
```

AST · строки 30–38

```
31 Выбор ветви — switch (frame)
32   Ветка VP8_LAST_FRAME
32     Возвращает VP9_LAST_FLAG
33   Ветка VP8_GOLD_FRAME
33     Возвращает VP9_GOLD_FLAG
34   Ветка VP8_ALTR_FRAME
34     Возвращает VP9_ALT_FLAG
36 Вызывает assert(0 && "Invalid Reference Frame")
37 Возвращает VP9_LAST_FLAG
```

<a id="sym-2048931"></a>

## vpx_codec_pkt_list_add

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/internal/vpx_codec_internal.h, строка 415 · prototype

```
int vpx_codec_pkt_list_add(struct vpx_codec_pkt_list *,const struct vpx_codec_cx_pkt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048932"></a>

## vpx_codec_pkt_list_get

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/internal/vpx_codec_internal.h, строка 418 · prototype

```
const vpx_codec_cx_pkt_t * vpx_codec_pkt_list_get(struct vpx_codec_pkt_list * list,vpx_codec_iter_t * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2048933"></a>

## vpx_internal_error

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/internal/vpx_codec_internal.h, строка 473 · prototype

```
void vpx_internal_error(struct vpx_internal_error_info * info,vpx_codec_err_t error,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-2049.md#sym-2048092)

<a id="sym-2048934"></a>

## libvpx::VpxRateControlRtcConfig::VpxRateControlRtcConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/internal/vpx_ratectrl_rtc.h, строка 27 · function

```
libvpx::VpxRateControlRtcConfig::VpxRateControlRtcConfig()
```

AST · строки 27–47

```
28 Записывает в width значение 1280
29 Записывает в height значение 720
30 Записывает в max_quantizer значение 63
31 Записывает в min_quantizer значение 2
32 Записывает в target_bandwidth значение 1000
33 Записывает в buf_initial_sz значение 600
34 Записывает в buf_optimal_sz значение 600
35 Записывает в buf_sz значение 1000
36 Записывает в undershoot_pct значение overshoot_pct = 50
37 Записывает в max_intra_bitrate_pct значение 50
38 Записывает в max_inter_bitrate_pct значение 0
39 Записывает в framerate значение 30.0
40 Записывает в ts_number_layers значение 1
41 Записывает в rc_mode значение VPX_CBR
42 Записывает в aq_mode значение 0
43 Записывает в layer_target_bitrate[0] значение static_cast<int>(target_bandwidth)
44 Записывает в ts_rate_decimator[0] значение 1
45 Записывает в frame_drop_thresh значение 0
46 Записывает в is_screen значение false
```

<a id="sym-2048935"></a>

## vpx_codec_vp8_cx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vp8cx.h, строка 45 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 encoder.
```

<a id="sym-2048936"></a>

## vpx_codec_vp9_cx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vp8cx.h, строка 62 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 encoder.
```

<a id="sym-2048937"></a>

## vpx_codec_vp8_dx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vp8dx.h, строка 44 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 decoder.
```

<a id="sym-2048938"></a>

## vpx_codec_vp9_dx

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vp8dx.h, строка 61 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 decoder.
```

<a id="sym-2048939"></a>

## vpx_codec_version

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 245 · prototype

```
int vpx_codec_version(void)
```

Комментарий исходника

```
!\brief Return the version information (as an integer)

Returns a packed encoding of the library version number. This will only
include
the major.minor.patch component of the version number. Note that this encoded
value should be accessed through the macros provided, as the encoding may
change
in the future.
```

<a id="sym-2048940"></a>

## vpx_codec_version_str

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 271 · prototype

```
const char * vpx_codec_version_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable string containing the full library version number. This
may
contain additional text following the three digit version number, as to
indicate
release candidates, prerelease versions, etc.
```

<a id="sym-2048941"></a>

## vpx_codec_version_extra_str

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 280 · prototype

```
const char * vpx_codec_version_extra_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable "extra string". This is the component of the string
returned
by vpx_codec_version_str() following the three digit version number.
```

<a id="sym-2048942"></a>

## vpx_codec_build_config

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 288 · prototype

```
const char * vpx_codec_build_config(void)
```

Комментарий исходника

```
!\brief Return the build configuration

Returns a printable string containing an encoded version of the build
configuration. This may be useful to vpx support.
```

<a id="sym-2048943"></a>

## vpx_codec_iface_name

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 297 · prototype

```
const char * vpx_codec_iface_name(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Return the name for a given interface

Returns a human readable string for name of the given codec interface.

\param[in]    iface     Interface pointer
```

<a id="sym-2048944"></a>

## vpx_codec_err_to_string

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 309 · prototype

```
const char * vpx_codec_err_to_string(vpx_codec_err_t err)
```

Комментарий исходника

```
!\brief Convert error number to printable string

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    err     Error number.
```

<a id="sym-2048945"></a>

## vpx_codec_error

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 321 · prototype

```
const char * vpx_codec_error(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve error synopsis for codec context

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    ctx     Pointer to this instance's context.
```

<a id="sym-2048946"></a>

## vpx_codec_error_detail

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 335 · prototype

```
const char * vpx_codec_error_detail(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve detailed error information for codec context

Returns a human readable string providing detailed information about
the last error. The returned string is only valid until the next
vpx_codec_* function call (except vpx_codec_error and
vpx_codec_error_detail) on the codec context.

\param[in]    ctx     Pointer to this instance's context.

\retval NULL
    No detailed information is available.
```

<a id="sym-2048947"></a>

## vpx_codec_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 356 · prototype

```
vpx_codec_err_t vpx_codec_destroy(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Destroy a codec instance

Destroys a codec context, freeing any associated memory buffers.

\param[in] ctx   Pointer to this instance's context

\retval #VPX_CODEC_OK
    The codec instance has been destroyed.
\retval #VPX_CODEC_INVALID_PARAM
    ctx is a null pointer.
\retval #VPX_CODEC_ERROR
    Codec context not initialized.
```

<a id="sym-2048948"></a>

## vpx_codec_get_caps

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 365 · prototype

```
vpx_codec_caps_t vpx_codec_get_caps(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Get the capabilities of an algorithm.

Retrieves the capabilities bitfield from the algorithm's interface.

\param[in] iface   Pointer to the algorithm interface
```

<a id="sym-2048949"></a>

## vpx_codec_control_

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_codec.h, строка 391 · prototype

```
vpx_codec_err_t vpx_codec_control_(vpx_codec_ctx_t * ctx,int ctrl_id,...)
```

Комментарий исходника

```
!\brief Control algorithm

This function is used to exchange algorithm specific data with the codec
instance. This can be used to implement features specific to a particular
algorithm.

This wrapper function dispatches the request to the helper function
associated with the given ctrl_id. It tries to call this function
transparently, but will return #VPX_CODEC_ERROR if the request could not
be dispatched.

Note that this function should not be used directly. Call the
#vpx_codec_control wrapper macro instead.

\param[in]     ctx              Pointer to this instance's context
\param[in]     ctrl_id          Algorithm specific control identifier

\retval #VPX_CODEC_OK
    The control request was processed.
\retval #VPX_CODEC_ERROR
    The control request was not processed.
\retval #VPX_CODEC_INVALID_PARAM
    The data was not valid.
```

<a id="sym-2048950"></a>

## vpx_codec_dec_init_ver

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 134 · prototype

```
vpx_codec_err_t vpx_codec_dec_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_dec_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize a decoder instance

Initializes a decoder context using the given interface. Applications
should call the vpx_codec_dec_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_DECODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2048951"></a>

## vpx_codec_peek_stream_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 163 · prototype

```
vpx_codec_err_t vpx_codec_peek_stream_info(vpx_codec_iface_t * iface,const uint8_t * data,unsigned int data_sz,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Parse stream info from a buffer

Performs high level parsing of the bitstream. Construction of a decoder
context is not necessary. Can be used to determine if the bitstream is
of the proper format, and to extract information from the stream.

\param[in]      iface   Pointer to the algorithm interface
\param[in]      data    Pointer to a block of data to parse
\param[in]      data_sz Size of the data buffer
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2048952"></a>

## vpx_codec_get_stream_info

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 181 · prototype

```
vpx_codec_err_t vpx_codec_get_stream_info(vpx_codec_ctx_t * ctx,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Return information about the current stream.

Returns information about the stream that has been parsed during decoding.

\param[in]      ctx     Pointer to this instance's context
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2048953"></a>

## vpx_codec_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 214 · prototype

```
vpx_codec_err_t vpx_codec_decode(vpx_codec_ctx_t * ctx,const uint8_t * data,unsigned int data_sz,void * user_priv,long deadline)
```

Комментарий исходника

```
!\brief Decode data

Processes a buffer of coded data. If the processing results in a new
decoded frame becoming available, put_slice and put_frame callbacks may be
invoked, as appropriate. Encoded data \ref MUST be passed in DTS (decode
time stamp) order. Frames produced will always be in PTS (presentation
time stamp) order.
If the decoder is configured with VPX_CODEC_USE_INPUT_FRAGMENTS enabled,
data and data_sz can contain a fragment of the encoded frame. Fragment
\#n must contain at least partition \#n, but can also contain subsequent
partitions (\#n+1 - \#n+i), and if so, fragments \#n+1, .., \#n+i must
be empty. When no more data is available, this function should be called
with NULL as data and 0 as data_sz. The memory passed to this function
must be available until the frame has been decoded.

\param[in] ctx          Pointer to this instance's context
\param[in] data         Pointer to this block of new coded data. If
                        NULL, the put_frame callback is invoked for
                        the previously decoded frame.
\param[in] data_sz      Size of the coded data, in bytes.
\param[in] user_priv    Application specific data to associate with
                        this frame.
\param[in] deadline     Soft deadline the decoder should attempt to meet,
                        in us. Set to zero for unlimited.

\return Returns #VPX_CODEC_OK if the coded data was processed completely
        and future pictures can be decoded without error. Otherwise,
        see the descriptions of the other error codes in ::vpx_codec_err_t
        for recoverability capabilities.
```

<a id="sym-2048954"></a>

## vpx_codec_get_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 234 · prototype

```
vpx_image_t * vpx_codec_get_frame(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Decoded frames iterator

Iterates over a list of the frames available for display. The iterator
storage should be initialized to NULL to start the iteration. Iteration is
complete when this function returns NULL.

The list of available frames becomes valid upon completion of the
vpx_codec_decode call, and remains valid until the next call to
vpx_codec_decode.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an image, if one is ready for display. Frames
        produced will always be in PTS (presentation time stamp) order.
```

<a id="sym-2048955"></a>

## vpx_codec_register_put_frame_cb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 269 · prototype

```
vpx_codec_err_t vpx_codec_register_put_frame_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_frame_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of frame completion.

Registers a given function to be called when a decoded frame is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting frame completion.
```

<a id="sym-2048956"></a>

## vpx_codec_register_put_slice_cb

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 310 · prototype

```
vpx_codec_err_t vpx_codec_register_put_slice_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_slice_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of slice completion.

Registers a given function to be called when a decoded slice is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting slice completion.
```

<a id="sym-2048957"></a>

## vpx_codec_set_frame_buffer_functions

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_decoder.h, строка 355 · prototype

```
vpx_codec_err_t vpx_codec_set_frame_buffer_functions(vpx_codec_ctx_t * ctx,vpx_get_frame_buffer_cb_fn_t cb_get,vpx_release_frame_buffer_cb_fn_t cb_release,void * cb_priv)
```

Комментарий исходника

```
!\brief Pass in external frame buffers for the decoder to use.

Registers functions to be called when libvpx needs a frame buffer
to decode the current frame and a function to be called when libvpx does
not internally reference the frame buffer. This set function must
be called before the first call to decode or libvpx will assume the
default behavior of allocating frame buffers internally.

\param[in] ctx          Pointer to this instance's context
\param[in] cb_get       Pointer to the get callback function
\param[in] cb_release   Pointer to the release callback function
\param[in] cb_priv      Callback's private data

\retval #VPX_CODEC_OK
    External frame buffers will be used by libvpx.
\retval #VPX_CODEC_INVALID_PARAM
    One or more of the callbacks were NULL.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of using external frame buffers.

\note
When decoding VP9, the application may be required to pass in at least
#VP9_MAXIMUM_REF_BUFFERS + #VPX_MAXIMUM_WORK_BUFFERS external frame
buffers.
```

<a id="sym-2048958"></a>

## vpx_codec_enc_init_ver

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 885 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_enc_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize an encoder instance

Initializes an encoder context using the given interface. Applications
should call the vpx_codec_enc_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

If vpx_codec_enc_init_ver() fails, it is not necessary to call
vpx_codec_destroy() on the encoder context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2048959"></a>

## vpx_codec_enc_init_multi_ver

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 917 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_multi_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,int num_enc,vpx_codec_flags_t flags,vpx_rational_t * dsf,int ver)
```

Комментарий исходника

```
!\brief Initialize multi-encoder instance

Initializes multi-encoder context using the given interface.
Applications should call the vpx_codec_enc_init_multi convenience macro
instead of this function directly, to ensure that the ABI version number
parameter is properly initialized.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    num_enc Total number of encoders.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    dsf     Pointer to down-sampling factors.
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The encoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2048960"></a>

## vpx_codec_enc_config_default

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 948 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_default(vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,unsigned int usage)
```

Комментарий исходника

```
!\brief Get a default configuration

Initializes a encoder configuration structure with default values. Supports
the notion of "usages" so that an algorithm may offer different default
settings depending on the user's intended goal. This function \ref SHOULD
be called by all applications to initialize the configuration structure
before specializing the configuration with application specific values.

\param[in]    iface     Pointer to the algorithm interface to use.
\param[out]   cfg       Configuration buffer to populate.
\param[in]    usage     Must be set to 0.

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2048961"></a>

## vpx_codec_enc_config_set

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 966 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_set(vpx_codec_ctx_t * ctx,const vpx_codec_enc_cfg_t * cfg)
```

Комментарий исходника

```
!\brief Set or change configuration

Reconfigures an encoder instance according to the given configuration.

\param[in]    ctx     Pointer to this instance's context
\param[in]    cfg     Configuration buffer to use

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2048962"></a>

## vpx_codec_get_global_headers

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 989 · prototype

```
vpx_fixed_buf_t * vpx_codec_get_global_headers(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get global stream headers

Retrieves a stream level global header packet, if supported by the codec.

\li VP8: Unsupported
\li VP9: Returns a buffer of <tt>ID (1 byte)|Length (1 byte)|Length
bytes</tt> values. The function should be called after encoding to retrieve
the most accurate information.

\param[in]    ctx     Pointer to this instance's context

\retval NULL
    Encoder does not support global header
\retval Non-NULL
    Pointer to buffer containing global header packet. The buffer pointer
    and its contents are only valid for the lifetime of \a ctx. The contents
    may change in subsequent calls to the function.
\sa
https://www.webmproject.org/docs/container/#vp9-codec-feature-metadata-codecprivate
```

<a id="sym-2048963"></a>

## vpx_codec_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 1033 · prototype

```
vpx_codec_err_t vpx_codec_encode(vpx_codec_ctx_t * ctx,const vpx_image_t * img,vpx_codec_pts_t pts,unsigned long duration,vpx_enc_frame_flags_t flags,unsigned long deadline)
```

Комментарий исходника

```
!\brief Encode a frame

Encodes a video frame at the given "presentation time." The presentation
time stamp (PTS) \ref MUST be strictly increasing.

The encoder supports the notion of a soft real-time deadline. Given a
non-zero value to the deadline parameter, the encoder will make a "best
effort" guarantee to  return before the given time slice expires. It is
implicit that limiting the available time to encode will degrade the
output quality. The encoder can be given an unlimited time to produce the
best possible frame by specifying a deadline of '0'. This deadline
supersedes the VPx notion of "best quality, good quality, realtime".
Applications that wish to map these former settings to the new deadline
based system can use the symbols #VPX_DL_REALTIME, #VPX_DL_GOOD_QUALITY,
and #VPX_DL_BEST_QUALITY.

When the last frame has been passed to the encoder, this function should
continue to be called, with the img parameter set to NULL. This will
signal the end-of-stream condition to the encoder and allow it to encode
any held buffers. Encoding is complete when vpx_codec_encode() is called
and vpx_codec_get_cx_data() returns no data.

\param[in]    ctx       Pointer to this instance's context
\param[in]    img       Image data to encode, NULL to flush.
\param[in]    pts       Presentation time stamp, in timebase units.
\param[in]    duration  Duration to show frame, in timebase units.
\param[in]    flags     Flags to use for encoding this frame.
\param[in]    deadline  Time to spend encoding, in microseconds. (0=infinite)

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2048964"></a>

## vpx_codec_set_cx_data_buf

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 1081 · prototype

```
vpx_codec_err_t vpx_codec_set_cx_data_buf(vpx_codec_ctx_t * ctx,const vpx_fixed_buf_t * buf,unsigned int pad_before,unsigned int pad_after)
```

Комментарий исходника

```
!\brief Set compressed data output buffer

Sets the buffer that the codec should output the compressed data
into. This call effectively sets the buffer pointer returned in the
next VPX_CODEC_CX_FRAME_PKT packet. Subsequent packets will be
appended into this buffer. The buffer is preserved across frames,
so applications must periodically call this function after flushing
the accumulated compressed data to disk or to the network to reset
the pointer to the buffer's head.

`pad_before` bytes will be skipped before writing the compressed
data, and `pad_after` bytes will be appended to the packet. The size
of the packet will be the sum of the size of the actual compressed
data, pad_before, and pad_after. The padding bytes will be preserved
(not overwritten).

Note that calling this function does not guarantee that the returned
compressed data will be placed into the specified buffer. In the
event that the encoded data will not fit into the buffer provided,
the returned packet \ref MAY point to an internal buffer, as it would
if this call were never used. In this event, the output packet will
NOT have any padding, and the application must free space and copy it
to the proper place. This is of particular note in configurations
that may output multiple packets for a single encoded frame (e.g., lagged
encoding) or if the application does not reset the buffer periodically.

Applications may restore the default behavior of the codec providing
the compressed data buffer by calling this function with a NULL
buffer.

Applications \ref MUSTNOT call this function during iteration of
vpx_codec_get_cx_data().

\param[in]    ctx         Pointer to this instance's context
\param[in]    buf         Buffer to store compressed data into
\param[in]    pad_before  Bytes to skip before writing compressed data
\param[in]    pad_after   Bytes to skip after writing compressed data

\retval #VPX_CODEC_OK
    The buffer was set successfully.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2048965"></a>

## vpx_codec_get_cx_data

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 1109 · prototype

```
const vpx_codec_cx_pkt_t * vpx_codec_get_cx_data(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Encoded data iterator

Iterates over a list of data packets to be passed from the encoder to the
application. The different kinds of packets available are enumerated in
#vpx_codec_cx_pkt_kind.

#VPX_CODEC_CX_FRAME_PKT packets should be passed to the application's
muxer. Multiple compressed frames may be in the list.
#VPX_CODEC_STATS_PKT packets should be appended to a global buffer.

The application \ref MUST silently ignore any packet kinds that it does
not recognize or support.

The data buffers returned from this function are only guaranteed to be
valid until the application makes another call to any vpx_codec_* function.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an output data packet (compressed frame data,
        two-pass statistics, etc.) or NULL to signal end-of-list.
```

<a id="sym-2048966"></a>

## vpx_codec_get_preview_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_encoder.h, строка 1124 · prototype

```
const vpx_image_t * vpx_codec_get_preview_frame(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get Preview Frame

Returns an image that can be used as a preview. Shows the image as it would
exist at the decompressor. The application \ref MUST NOT write into this
image buffer.

\param[in]     ctx      Pointer to this instance's context

\return Returns a pointer to a preview image, or NULL if no image is
        available.
```

<a id="sym-2048967"></a>

## vpx_img_alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_image.h, строка 147 · prototype

```
vpx_image_t * vpx_img_alloc(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int align)
```

Комментарий исходника

```
!\brief Open a descriptor, allocating storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for the descriptor is allocated on the heap.

\param[in]    img       Pointer to storage for descriptor. If this parameter
                        is NULL, the storage for the descriptor will be
                        allocated on the heap.
\param[in]    fmt       Format for the image
\param[in]    d_w       Width of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    d_h       Height of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    align     Alignment, in bytes, of the image buffer and
                        each row in the image (stride). Must not exceed
                        65536.

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2048968"></a>

## vpx_img_wrap

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_image.h, строка 173 · prototype

```
vpx_image_t * vpx_img_wrap(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int stride_align,unsigned char * img_data)
```

Комментарий исходника

```
!\brief Open a descriptor, using existing storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for descriptor has been allocated elsewhere, and a descriptor is
desired to "wrap" that storage.

\param[in]    img           Pointer to storage for descriptor. If this
                            parameter is NULL, the storage for the descriptor
                            will be allocated on the heap.
\param[in]    fmt           Format for the image
\param[in]    d_w           Width of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    d_h           Height of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    stride_align  Alignment, in bytes, of each row in the image
                            (stride). Must not exceed 65536.
\param[in]    img_data      Storage to use for the image

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2048969"></a>

## vpx_img_set_rect

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_image.h, строка 191 · prototype

```
int vpx_img_set_rect(vpx_image_t * img,unsigned int x,unsigned int y,unsigned int w,unsigned int h)
```

Комментарий исходника

```
!\brief Set the rectangle identifying the displayed portion of the image

Updates the displayed rectangle (aka viewport) on the image surface to
match the specified coordinates and size. Specifically, sets img->d_w,
img->d_h, and elements of the img->planes[] array.

\param[in]    img       Image descriptor
\param[in]    x         leftmost column
\param[in]    y         topmost row
\param[in]    w         width
\param[in]    h         height

\return 0 if the requested rectangle is valid, nonzero (-1) otherwise.
```

<a id="sym-2048970"></a>

## vpx_img_flip

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_image.h, строка 201 · prototype

```
void vpx_img_flip(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Flip the image vertically (top for bottom)

Adjusts the image descriptor's pointers and strides to make the image
be referenced upside-down.

\param[in]    img       Image descriptor
```

<a id="sym-2048971"></a>

## vpx_img_free

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_image.h, строка 209 · prototype

```
void vpx_img_free(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Close an image descriptor

Frees all allocated storage associated with an image descriptor.

\param[in]    img       Image descriptor
```

<a id="sym-2048972"></a>

## vpx_write_tpl_gop_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_tpl.h, строка 74 · prototype

```
vpx_codec_err_t vpx_write_tpl_gop_stats(FILE * tpl_file,const VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Write VpxTplGopStats to file

Accepts an opened file handle and writes \p tpl_gop_stats.

\param[in]    tpl_file       A FILE pointer that's already been opened.
\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully written.
```

<a id="sym-2048973"></a>

## vpx_read_tpl_gop_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_tpl.h, строка 88 · prototype

```
vpx_codec_err_t vpx_read_tpl_gop_stats(FILE * tpl_file,VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Read VpxTplGopStats from file

Accepts an opened file handle and reads TPL stats and stores them into
\p tpl_gop_stats. Allocates memory for TPL stats.

\param[in]     tpl_file       A FILE pointer that's already been opened.
\param[out]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                              whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully read from file.
```

<a id="sym-2048974"></a>

## vpx_free_tpl_gop_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx/vpx_tpl.h, строка 96 · prototype

```
void vpx_free_tpl_gop_stats(VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Free the memory allocated for VpxTplGopStats

\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.
```

<a id="sym-2048975"></a>

## load

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 18 · function

```
INLINE void load(const int16_t * a,int stride,int16x8_t * b)
```

AST · строки 18–50

```
19 Записывает в b[0] значение vld1q_s16(a)
20 Обновляет a операцией += с stride
21 Записывает в b[1] значение vld1q_s16(a)
22 Обновляет a операцией += с stride
23 Записывает в b[2] значение vld1q_s16(a)
24 Обновляет a операцией += с stride
25 Записывает в b[3] значение vld1q_s16(a)
26 Обновляет a операцией += с stride
27 Записывает в b[4] значение vld1q_s16(a)
28 Обновляет a операцией += с stride
29 Записывает в b[5] значение vld1q_s16(a)
30 Обновляет a операцией += с stride
31 Записывает в b[6] значение vld1q_s16(a)
32 Обновляет a операцией += с stride
33 Записывает в b[7] значение vld1q_s16(a)
34 Обновляет a операцией += с stride
35 Записывает в b[8] значение vld1q_s16(a)
36 Обновляет a операцией += с stride
37 Записывает в b[9] значение vld1q_s16(a)
38 Обновляет a операцией += с stride
39 Записывает в b[10] значение vld1q_s16(a)
40 Обновляет a операцией += с stride
41 Записывает в b[11] значение vld1q_s16(a)
42 Обновляет a операцией += с stride
43 Записывает в b[12] значение vld1q_s16(a)
44 Обновляет a операцией += с stride
45 Записывает в b[13] значение vld1q_s16(a)
46 Обновляет a операцией += с stride
47 Записывает в b[14] значение vld1q_s16(a)
48 Обновляет a операцией += с stride
49 Записывает в b[15] значение vld1q_s16(a)
```

<a id="sym-2048976"></a>

## store

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 53 · function

```
INLINE void store(tran_low_t * a,const int16x8_t * b)
```

AST · строки 53–69

```
54 Вызывает store_s16q_to_tran_low(a, b[0])
55 Обновляет a операцией += с 16
56 Вызывает store_s16q_to_tran_low(a, b[1])
57 Обновляет a операцией += с 16
58 Вызывает store_s16q_to_tran_low(a, b[2])
59 Обновляет a операцией += с 16
60 Вызывает store_s16q_to_tran_low(a, b[3])
61 Обновляет a операцией += с 16
62 Вызывает store_s16q_to_tran_low(a, b[4])
63 Обновляет a операцией += с 16
64 Вызывает store_s16q_to_tran_low(a, b[5])
65 Обновляет a операцией += с 16
66 Вызывает store_s16q_to_tran_low(a, b[6])
67 Обновляет a операцией += с 16
68 Вызывает store_s16q_to_tran_low(a, b[7])
```

<a id="sym-2048977"></a>

## scale_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 77 · function

```
INLINE void scale_input(const int16x8_t * a,int16x8_t * b)
```

AST · строки 77–96

```
79 Записывает в b[0] значение vshlq_n_s16(a[0], 2)
80 Записывает в b[1] значение vshlq_n_s16(a[1], 2)
81 Записывает в b[2] значение vshlq_n_s16(a[2], 2)
82 Записывает в b[3] значение vshlq_n_s16(a[3], 2)
83 Записывает в b[4] значение vshlq_n_s16(a[4], 2)
84 Записывает в b[5] значение vshlq_n_s16(a[5], 2)
85 Записывает в b[6] значение vshlq_n_s16(a[6], 2)
86 Записывает в b[7] значение vshlq_n_s16(a[7], 2)
88 Записывает в b[8] значение vshlq_n_s16(a[8], 2)
89 Записывает в b[9] значение vshlq_n_s16(a[9], 2)
90 Записывает в b[10] значение vshlq_n_s16(a[10], 2)
91 Записывает в b[11] значение vshlq_n_s16(a[11], 2)
92 Записывает в b[12] значение vshlq_n_s16(a[12], 2)
93 Записывает в b[13] значение vshlq_n_s16(a[13], 2)
94 Записывает в b[14] значение vshlq_n_s16(a[14], 2)
95 Записывает в b[15] значение vshlq_n_s16(a[15], 2)
```

<a id="sym-2048978"></a>

## cross_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 98 · function

```
INLINE void cross_input(const int16x8_t * a,int16x8_t * b)
```

AST · строки 98–117

```
100 Записывает в b[0] значение vaddq_s16(a[0], a[15])
101 Записывает в b[1] значение vaddq_s16(a[1], a[14])
102 Записывает в b[2] значение vaddq_s16(a[2], a[13])
103 Записывает в b[3] значение vaddq_s16(a[3], a[12])
104 Записывает в b[4] значение vaddq_s16(a[4], a[11])
105 Записывает в b[5] значение vaddq_s16(a[5], a[10])
106 Записывает в b[6] значение vaddq_s16(a[6], a[9])
107 Записывает в b[7] значение vaddq_s16(a[7], a[8])
109 Записывает в b[8] значение vsubq_s16(a[7], a[8])
110 Записывает в b[9] значение vsubq_s16(a[6], a[9])
111 Записывает в b[10] значение vsubq_s16(a[5], a[10])
112 Записывает в b[11] значение vsubq_s16(a[4], a[11])
113 Записывает в b[12] значение vsubq_s16(a[3], a[12])
114 Записывает в b[13] значение vsubq_s16(a[2], a[13])
115 Записывает в b[14] значение vsubq_s16(a[1], a[14])
116 Записывает в b[15] значение vsubq_s16(a[0], a[15])
```

<a id="sym-2048979"></a>

## load_cross

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 119 · function

```
INLINE void load_cross(const int16_t * a,int stride,int16x8_t * b)
```

AST · строки 119–138

```
121 Записывает в b[0] значение vaddq_s16(vld1q_s16(a + 0 * stride), vld1q_s16(a + 15 * stride))
122 Записывает в b[1] значение vaddq_s16(vld1q_s16(a + 1 * stride), vld1q_s16(a + 14 * stride))
123 Записывает в b[2] значение vaddq_s16(vld1q_s16(a + 2 * stride), vld1q_s16(a + 13 * stride))
124 Записывает в b[3] значение vaddq_s16(vld1q_s16(a + 3 * stride), vld1q_s16(a + 12 * stride))
125 Записывает в b[4] значение vaddq_s16(vld1q_s16(a + 4 * stride), vld1q_s16(a + 11 * stride))
126 Записывает в b[5] значение vaddq_s16(vld1q_s16(a + 5 * stride), vld1q_s16(a + 10 * stride))
127 Записывает в b[6] значение vaddq_s16(vld1q_s16(a + 6 * stride), vld1q_s16(a + 9 * stride))
128 Записывает в b[7] значение vaddq_s16(vld1q_s16(a + 7 * stride), vld1q_s16(a + 8 * stride))
130 Записывает в b[8] значение vsubq_s16(vld1q_s16(a + 7 * stride), vld1q_s16(a + 8 * stride))
131 Записывает в b[9] значение vsubq_s16(vld1q_s16(a + 6 * stride), vld1q_s16(a + 9 * stride))
132 Записывает в b[10] значение vsubq_s16(vld1q_s16(a + 5 * stride), vld1q_s16(a + 10 * stride))
133 Записывает в b[11] значение vsubq_s16(vld1q_s16(a + 4 * stride), vld1q_s16(a + 11 * stride))
134 Записывает в b[12] значение vsubq_s16(vld1q_s16(a + 3 * stride), vld1q_s16(a + 12 * stride))
135 Записывает в b[13] значение vsubq_s16(vld1q_s16(a + 2 * stride), vld1q_s16(a + 13 * stride))
136 Записывает в b[14] значение vsubq_s16(vld1q_s16(a + 1 * stride), vld1q_s16(a + 14 * stride))
137 Записывает в b[15] значение vsubq_s16(vld1q_s16(a + 0 * stride), vld1q_s16(a + 15 * stride))
```

<a id="sym-2048980"></a>

## partial_round_shift

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 142 · function

```
INLINE void partial_round_shift(int16x8_t * a)
```

AST · строки 142–160

```
143 Объявляет — const int16x8_t one = vdupq_n_s16(1);
144 Записывает в a[0] значение vshrq_n_s16(vaddq_s16(a[0], one), 2)
145 Записывает в a[1] значение vshrq_n_s16(vaddq_s16(a[1], one), 2)
146 Записывает в a[2] значение vshrq_n_s16(vaddq_s16(a[2], one), 2)
147 Записывает в a[3] значение vshrq_n_s16(vaddq_s16(a[3], one), 2)
148 Записывает в a[4] значение vshrq_n_s16(vaddq_s16(a[4], one), 2)
149 Записывает в a[5] значение vshrq_n_s16(vaddq_s16(a[5], one), 2)
150 Записывает в a[6] значение vshrq_n_s16(vaddq_s16(a[6], one), 2)
151 Записывает в a[7] значение vshrq_n_s16(vaddq_s16(a[7], one), 2)
152 Записывает в a[8] значение vshrq_n_s16(vaddq_s16(a[8], one), 2)
153 Записывает в a[9] значение vshrq_n_s16(vaddq_s16(a[9], one), 2)
154 Записывает в a[10] значение vshrq_n_s16(vaddq_s16(a[10], one), 2)
155 Записывает в a[11] значение vshrq_n_s16(vaddq_s16(a[11], one), 2)
156 Записывает в a[12] значение vshrq_n_s16(vaddq_s16(a[12], one), 2)
157 Записывает в a[13] значение vshrq_n_s16(vaddq_s16(a[13], one), 2)
158 Записывает в a[14] значение vshrq_n_s16(vaddq_s16(a[14], one), 2)
159 Записывает в a[15] значение vshrq_n_s16(vaddq_s16(a[15], one), 2)
```

<a id="sym-2048981"></a>

## highbd_scale_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 164 · function

```
INLINE void highbd_scale_input(const int16x8_t * a,int32x4_t * left,int32x4_t * right)
```

AST · строки 164–200

```
167 Записывает в left[0] значение vshll_n_s16(vget_low_s16(a[0]), 2)
168 Записывает в left[1] значение vshll_n_s16(vget_low_s16(a[1]), 2)
169 Записывает в left[2] значение vshll_n_s16(vget_low_s16(a[2]), 2)
170 Записывает в left[3] значение vshll_n_s16(vget_low_s16(a[3]), 2)
171 Записывает в left[4] значение vshll_n_s16(vget_low_s16(a[4]), 2)
172 Записывает в left[5] значение vshll_n_s16(vget_low_s16(a[5]), 2)
173 Записывает в left[6] значение vshll_n_s16(vget_low_s16(a[6]), 2)
174 Записывает в left[7] значение vshll_n_s16(vget_low_s16(a[7]), 2)
175 Записывает в left[8] значение vshll_n_s16(vget_low_s16(a[8]), 2)
176 Записывает в left[9] значение vshll_n_s16(vget_low_s16(a[9]), 2)
177 Записывает в left[10] значение vshll_n_s16(vget_low_s16(a[10]), 2)
178 Записывает в left[11] значение vshll_n_s16(vget_low_s16(a[11]), 2)
179 Записывает в left[12] значение vshll_n_s16(vget_low_s16(a[12]), 2)
180 Записывает в left[13] значение vshll_n_s16(vget_low_s16(a[13]), 2)
181 Записывает в left[14] значение vshll_n_s16(vget_low_s16(a[14]), 2)
182 Записывает в left[15] значение vshll_n_s16(vget_low_s16(a[15]), 2)
184 Записывает в right[0] значение vshll_n_s16(vget_high_s16(a[0]), 2)
185 Записывает в right[1] значение vshll_n_s16(vget_high_s16(a[1]), 2)
186 Записывает в right[2] значение vshll_n_s16(vget_high_s16(a[2]), 2)
187 Записывает в right[3] значение vshll_n_s16(vget_high_s16(a[3]), 2)
188 Записывает в right[4] значение vshll_n_s16(vget_high_s16(a[4]), 2)
189 Записывает в right[5] значение vshll_n_s16(vget_high_s16(a[5]), 2)
190 Записывает в right[6] значение vshll_n_s16(vget_high_s16(a[6]), 2)
191 Записывает в right[7] значение vshll_n_s16(vget_high_s16(a[7]), 2)
192 Записывает в right[8] значение vshll_n_s16(vget_high_s16(a[8]), 2)
193 Записывает в right[9] значение vshll_n_s16(vget_high_s16(a[9]), 2)
194 Записывает в right[10] значение vshll_n_s16(vget_high_s16(a[10]), 2)
195 Записывает в right[11] значение vshll_n_s16(vget_high_s16(a[11]), 2)
196 Записывает в right[12] значение vshll_n_s16(vget_high_s16(a[12]), 2)
197 Записывает в right[13] значение vshll_n_s16(vget_high_s16(a[13]), 2)
198 Записывает в right[14] значение vshll_n_s16(vget_high_s16(a[14]), 2)
199 Записывает в right[15] значение vshll_n_s16(vget_high_s16(a[15]), 2)
```

<a id="sym-2048982"></a>

## highbd_cross_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 202 · function

```
INLINE void highbd_cross_input(const int32x4_t * a_left,int32x4_t * a_right,int32x4_t * b_left,int32x4_t * b_right)
```

AST · строки 202–241

```
206 Записывает в b_left[0] значение vaddq_s32(a_left[0], a_left[15])
207 Записывает в b_left[1] значение vaddq_s32(a_left[1], a_left[14])
208 Записывает в b_left[2] значение vaddq_s32(a_left[2], a_left[13])
209 Записывает в b_left[3] значение vaddq_s32(a_left[3], a_left[12])
210 Записывает в b_left[4] значение vaddq_s32(a_left[4], a_left[11])
211 Записывает в b_left[5] значение vaddq_s32(a_left[5], a_left[10])
212 Записывает в b_left[6] значение vaddq_s32(a_left[6], a_left[9])
213 Записывает в b_left[7] значение vaddq_s32(a_left[7], a_left[8])
215 Записывает в b_right[0] значение vaddq_s32(a_right[0], a_right[15])
216 Записывает в b_right[1] значение vaddq_s32(a_right[1], a_right[14])
217 Записывает в b_right[2] значение vaddq_s32(a_right[2], a_right[13])
218 Записывает в b_right[3] значение vaddq_s32(a_right[3], a_right[12])
219 Записывает в b_right[4] значение vaddq_s32(a_right[4], a_right[11])
220 Записывает в b_right[5] значение vaddq_s32(a_right[5], a_right[10])
221 Записывает в b_right[6] значение vaddq_s32(a_right[6], a_right[9])
222 Записывает в b_right[7] значение vaddq_s32(a_right[7], a_right[8])
224 Записывает в b_left[8] значение vsubq_s32(a_left[7], a_left[8])
225 Записывает в b_left[9] значение vsubq_s32(a_left[6], a_left[9])
226 Записывает в b_left[10] значение vsubq_s32(a_left[5], a_left[10])
227 Записывает в b_left[11] значение vsubq_s32(a_left[4], a_left[11])
228 Записывает в b_left[12] значение vsubq_s32(a_left[3], a_left[12])
229 Записывает в b_left[13] значение vsubq_s32(a_left[2], a_left[13])
230 Записывает в b_left[14] значение vsubq_s32(a_left[1], a_left[14])
231 Записывает в b_left[15] значение vsubq_s32(a_left[0], a_left[15])
233 Записывает в b_right[8] значение vsubq_s32(a_right[7], a_right[8])
234 Записывает в b_right[9] значение vsubq_s32(a_right[6], a_right[9])
235 Записывает в b_right[10] значение vsubq_s32(a_right[5], a_right[10])
236 Записывает в b_right[11] значение vsubq_s32(a_right[4], a_right[11])
237 Записывает в b_right[12] значение vsubq_s32(a_right[3], a_right[12])
238 Записывает в b_right[13] значение vsubq_s32(a_right[2], a_right[13])
239 Записывает в b_right[14] значение vsubq_s32(a_right[1], a_right[14])
240 Записывает в b_right[15] значение vsubq_s32(a_right[0], a_right[15])
```

<a id="sym-2048983"></a>

## highbd_partial_round_shift

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 243 · function

```
INLINE void highbd_partial_round_shift(int32x4_t * left,int32x4_t * right)
```

AST · строки 243–279

```
245 Объявляет — const int32x4_t one = vdupq_n_s32(1);
246 Записывает в left[0] значение vshrq_n_s32(vaddq_s32(left[0], one), 2)
247 Записывает в left[1] значение vshrq_n_s32(vaddq_s32(left[1], one), 2)
248 Записывает в left[2] значение vshrq_n_s32(vaddq_s32(left[2], one), 2)
249 Записывает в left[3] значение vshrq_n_s32(vaddq_s32(left[3], one), 2)
250 Записывает в left[4] значение vshrq_n_s32(vaddq_s32(left[4], one), 2)
251 Записывает в left[5] значение vshrq_n_s32(vaddq_s32(left[5], one), 2)
252 Записывает в left[6] значение vshrq_n_s32(vaddq_s32(left[6], one), 2)
253 Записывает в left[7] значение vshrq_n_s32(vaddq_s32(left[7], one), 2)
254 Записывает в left[8] значение vshrq_n_s32(vaddq_s32(left[8], one), 2)
255 Записывает в left[9] значение vshrq_n_s32(vaddq_s32(left[9], one), 2)
256 Записывает в left[10] значение vshrq_n_s32(vaddq_s32(left[10], one), 2)
257 Записывает в left[11] значение vshrq_n_s32(vaddq_s32(left[11], one), 2)
258 Записывает в left[12] значение vshrq_n_s32(vaddq_s32(left[12], one), 2)
259 Записывает в left[13] значение vshrq_n_s32(vaddq_s32(left[13], one), 2)
260 Записывает в left[14] значение vshrq_n_s32(vaddq_s32(left[14], one), 2)
261 Записывает в left[15] значение vshrq_n_s32(vaddq_s32(left[15], one), 2)
263 Записывает в right[0] значение vshrq_n_s32(vaddq_s32(right[0], one), 2)
264 Записывает в right[1] значение vshrq_n_s32(vaddq_s32(right[1], one), 2)
265 Записывает в right[2] значение vshrq_n_s32(vaddq_s32(right[2], one), 2)
266 Записывает в right[3] значение vshrq_n_s32(vaddq_s32(right[3], one), 2)
267 Записывает в right[4] значение vshrq_n_s32(vaddq_s32(right[4], one), 2)
268 Записывает в right[5] значение vshrq_n_s32(vaddq_s32(right[5], one), 2)
269 Записывает в right[6] значение vshrq_n_s32(vaddq_s32(right[6], one), 2)
270 Записывает в right[7] значение vshrq_n_s32(vaddq_s32(right[7], one), 2)
271 Записывает в right[8] значение vshrq_n_s32(vaddq_s32(right[8], one), 2)
272 Записывает в right[9] значение vshrq_n_s32(vaddq_s32(right[9], one), 2)
273 Записывает в right[10] значение vshrq_n_s32(vaddq_s32(right[10], one), 2)
274 Записывает в right[11] значение vshrq_n_s32(vaddq_s32(right[11], one), 2)
275 Записывает в right[12] значение vshrq_n_s32(vaddq_s32(right[12], one), 2)
276 Записывает в right[13] значение vshrq_n_s32(vaddq_s32(right[13], one), 2)
277 Записывает в right[14] значение vshrq_n_s32(vaddq_s32(right[14], one), 2)
278 Записывает в right[15] значение vshrq_n_s32(vaddq_s32(right[15], one), 2)
```

<a id="sym-2048984"></a>

## store16_s32

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct16x16_neon.h, строка 282 · function

```
INLINE void store16_s32(tran_low_t * a,const int32x4_t * b)
```

AST · строки 282–314

```
283 Вызывает vst1q_s32(a, b[0])
284 Обновляет a операцией += с 16
285 Вызывает vst1q_s32(a, b[1])
286 Обновляет a операцией += с 16
287 Вызывает vst1q_s32(a, b[2])
288 Обновляет a операцией += с 16
289 Вызывает vst1q_s32(a, b[3])
290 Обновляет a операцией += с 16
291 Вызывает vst1q_s32(a, b[4])
292 Обновляет a операцией += с 16
293 Вызывает vst1q_s32(a, b[5])
294 Обновляет a операцией += с 16
295 Вызывает vst1q_s32(a, b[6])
296 Обновляет a операцией += с 16
297 Вызывает vst1q_s32(a, b[7])
298 Обновляет a операцией += с 16
299 Вызывает vst1q_s32(a, b[8])
300 Обновляет a операцией += с 16
301 Вызывает vst1q_s32(a, b[9])
302 Обновляет a операцией += с 16
303 Вызывает vst1q_s32(a, b[10])
304 Обновляет a операцией += с 16
305 Вызывает vst1q_s32(a, b[11])
306 Обновляет a операцией += с 16
307 Вызывает vst1q_s32(a, b[12])
308 Обновляет a операцией += с 16
309 Вызывает vst1q_s32(a, b[13])
310 Обновляет a операцией += с 16
311 Вызывает vst1q_s32(a, b[14])
312 Обновляет a операцией += с 16
313 Вызывает vst1q_s32(a, b[15])
```

<a id="sym-2048985"></a>

## load_cross

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 24 · function

```
INLINE void load_cross(const int16_t * a,int stride,int16x8_t * b)
```

AST · строки 24–60

```
25 Записывает в b[0] значение vaddq_s16(vld1q_s16(a + 0 * stride), vld1q_s16(a + 31 * stride))
26 Записывает в b[1] значение vaddq_s16(vld1q_s16(a + 1 * stride), vld1q_s16(a + 30 * stride))
27 Записывает в b[2] значение vaddq_s16(vld1q_s16(a + 2 * stride), vld1q_s16(a + 29 * stride))
28 Записывает в b[3] значение vaddq_s16(vld1q_s16(a + 3 * stride), vld1q_s16(a + 28 * stride))
29 Записывает в b[4] значение vaddq_s16(vld1q_s16(a + 4 * stride), vld1q_s16(a + 27 * stride))
30 Записывает в b[5] значение vaddq_s16(vld1q_s16(a + 5 * stride), vld1q_s16(a + 26 * stride))
31 Записывает в b[6] значение vaddq_s16(vld1q_s16(a + 6 * stride), vld1q_s16(a + 25 * stride))
32 Записывает в b[7] значение vaddq_s16(vld1q_s16(a + 7 * stride), vld1q_s16(a + 24 * stride))
34 Записывает в b[24] значение vsubq_s16(vld1q_s16(a + 7 * stride), vld1q_s16(a + 24 * stride))
35 Записывает в b[25] значение vsubq_s16(vld1q_s16(a + 6 * stride), vld1q_s16(a + 25 * stride))
36 Записывает в b[26] значение vsubq_s16(vld1q_s16(a + 5 * stride), vld1q_s16(a + 26 * stride))
37 Записывает в b[27] значение vsubq_s16(vld1q_s16(a + 4 * stride), vld1q_s16(a + 27 * stride))
38 Записывает в b[28] значение vsubq_s16(vld1q_s16(a + 3 * stride), vld1q_s16(a + 28 * stride))
39 Записывает в b[29] значение vsubq_s16(vld1q_s16(a + 2 * stride), vld1q_s16(a + 29 * stride))
40 Записывает в b[30] значение vsubq_s16(vld1q_s16(a + 1 * stride), vld1q_s16(a + 30 * stride))
41 Записывает в b[31] значение vsubq_s16(vld1q_s16(a + 0 * stride), vld1q_s16(a + 31 * stride))
43 Записывает в b[8] значение vaddq_s16(vld1q_s16(a + 8 * stride), vld1q_s16(a + 23 * stride))
44 Записывает в b[9] значение vaddq_s16(vld1q_s16(a + 9 * stride), vld1q_s16(a + 22 * stride))
45 Записывает в b[10] значение vaddq_s16(vld1q_s16(a + 10 * stride), vld1q_s16(a + 21 * stride))
46 Записывает в b[11] значение vaddq_s16(vld1q_s16(a + 11 * stride), vld1q_s16(a + 20 * stride))
47 Записывает в b[12] значение vaddq_s16(vld1q_s16(a + 12 * stride), vld1q_s16(a + 19 * stride))
48 Записывает в b[13] значение vaddq_s16(vld1q_s16(a + 13 * stride), vld1q_s16(a + 18 * stride))
49 Записывает в b[14] значение vaddq_s16(vld1q_s16(a + 14 * stride), vld1q_s16(a + 17 * stride))
50 Записывает в b[15] значение vaddq_s16(vld1q_s16(a + 15 * stride), vld1q_s16(a + 16 * stride))
52 Записывает в b[16] значение vsubq_s16(vld1q_s16(a + 15 * stride), vld1q_s16(a + 16 * stride))
53 Записывает в b[17] значение vsubq_s16(vld1q_s16(a + 14 * stride), vld1q_s16(a + 17 * stride))
54 Записывает в b[18] значение vsubq_s16(vld1q_s16(a + 13 * stride), vld1q_s16(a + 18 * stride))
55 Записывает в b[19] значение vsubq_s16(vld1q_s16(a + 12 * stride), vld1q_s16(a + 19 * stride))
56 Записывает в b[20] значение vsubq_s16(vld1q_s16(a + 11 * stride), vld1q_s16(a + 20 * stride))
57 Записывает в b[21] значение vsubq_s16(vld1q_s16(a + 10 * stride), vld1q_s16(a + 21 * stride))
58 Записывает в b[22] значение vsubq_s16(vld1q_s16(a + 9 * stride), vld1q_s16(a + 22 * stride))
59 Записывает в b[23] значение vsubq_s16(vld1q_s16(a + 8 * stride), vld1q_s16(a + 23 * stride))
```

<a id="sym-2048986"></a>

## store

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 70 · function

```
INLINE void store(tran_low_t * a,const int16x8_t * b)
```

AST · строки 70–103

```
71 Вызывает STORE_S16(b, 0, a)
72 Вызывает STORE_S16(b, 8, a)
73 Вызывает STORE_S16(b, 16, a)
74 Вызывает STORE_S16(b, 24, a)
75 Вызывает STORE_S16(b, 1, a)
76 Вызывает STORE_S16(b, 9, a)
77 Вызывает STORE_S16(b, 17, a)
78 Вызывает STORE_S16(b, 25, a)
79 Вызывает STORE_S16(b, 2, a)
80 Вызывает STORE_S16(b, 10, a)
81 Вызывает STORE_S16(b, 18, a)
82 Вызывает STORE_S16(b, 26, a)
83 Вызывает STORE_S16(b, 3, a)
84 Вызывает STORE_S16(b, 11, a)
85 Вызывает STORE_S16(b, 19, a)
86 Вызывает STORE_S16(b, 27, a)
87 Вызывает STORE_S16(b, 4, a)
88 Вызывает STORE_S16(b, 12, a)
89 Вызывает STORE_S16(b, 20, a)
90 Вызывает STORE_S16(b, 28, a)
91 Вызывает STORE_S16(b, 5, a)
92 Вызывает STORE_S16(b, 13, a)
93 Вызывает STORE_S16(b, 21, a)
94 Вызывает STORE_S16(b, 29, a)
95 Вызывает STORE_S16(b, 6, a)
96 Вызывает STORE_S16(b, 14, a)
97 Вызывает STORE_S16(b, 22, a)
98 Вызывает STORE_S16(b, 30, a)
99 Вызывает STORE_S16(b, 7, a)
100 Вызывает STORE_S16(b, 15, a)
101 Вызывает STORE_S16(b, 23, a)
102 Вызывает STORE_S16(b, 31, a)
```

<a id="sym-2048987"></a>

## scale_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 107 · function

```
INLINE void scale_input(const int16x8_t * in,int16x8_t * out)
```

AST · строки 107–144

```
109 Записывает в out[0] значение vshlq_n_s16(in[0], 2)
110 Записывает в out[1] значение vshlq_n_s16(in[1], 2)
111 Записывает в out[2] значение vshlq_n_s16(in[2], 2)
112 Записывает в out[3] значение vshlq_n_s16(in[3], 2)
113 Записывает в out[4] значение vshlq_n_s16(in[4], 2)
114 Записывает в out[5] значение vshlq_n_s16(in[5], 2)
115 Записывает в out[6] значение vshlq_n_s16(in[6], 2)
116 Записывает в out[7] значение vshlq_n_s16(in[7], 2)
118 Записывает в out[8] значение vshlq_n_s16(in[8], 2)
119 Записывает в out[9] значение vshlq_n_s16(in[9], 2)
120 Записывает в out[10] значение vshlq_n_s16(in[10], 2)
121 Записывает в out[11] значение vshlq_n_s16(in[11], 2)
122 Записывает в out[12] значение vshlq_n_s16(in[12], 2)
123 Записывает в out[13] значение vshlq_n_s16(in[13], 2)
124 Записывает в out[14] значение vshlq_n_s16(in[14], 2)
125 Записывает в out[15] значение vshlq_n_s16(in[15], 2)
127 Записывает в out[16] значение vshlq_n_s16(in[16], 2)
128 Записывает в out[17] значение vshlq_n_s16(in[17], 2)
129 Записывает в out[18] значение vshlq_n_s16(in[18], 2)
130 Записывает в out[19] значение vshlq_n_s16(in[19], 2)
131 Записывает в out[20] значение vshlq_n_s16(in[20], 2)
132 Записывает в out[21] значение vshlq_n_s16(in[21], 2)
133 Записывает в out[22] значение vshlq_n_s16(in[22], 2)
134 Записывает в out[23] значение vshlq_n_s16(in[23], 2)
136 Записывает в out[24] значение vshlq_n_s16(in[24], 2)
137 Записывает в out[25] значение vshlq_n_s16(in[25], 2)
138 Записывает в out[26] значение vshlq_n_s16(in[26], 2)
139 Записывает в out[27] значение vshlq_n_s16(in[27], 2)
140 Записывает в out[28] значение vshlq_n_s16(in[28], 2)
141 Записывает в out[29] значение vshlq_n_s16(in[29], 2)
142 Записывает в out[30] значение vshlq_n_s16(in[30], 2)
143 Записывает в out[31] значение vshlq_n_s16(in[31], 2)
```

<a id="sym-2048988"></a>

## dct_body_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 146 · function

```
INLINE void dct_body_first_pass(const int16x8_t * in,int16x8_t * out)
```

AST · строки 146–420

```
147 Объявляет — int16x8_t a[32];
148 Объявляет — int16x8_t b[32];
154 Записывает в a[0] значение vaddq_s16(in[0], in[15])
155 Записывает в a[1] значение vaddq_s16(in[1], in[14])
156 Записывает в a[2] значение vaddq_s16(in[2], in[13])
157 Записывает в a[3] значение vaddq_s16(in[3], in[12])
158 Записывает в a[4] значение vaddq_s16(in[4], in[11])
159 Записывает в a[5] значение vaddq_s16(in[5], in[10])
160 Записывает в a[6] значение vaddq_s16(in[6], in[9])
161 Записывает в a[7] значение vaddq_s16(in[7], in[8])
163 Записывает в a[8] значение vsubq_s16(in[7], in[8])
164 Записывает в a[9] значение vsubq_s16(in[6], in[9])
165 Записывает в a[10] значение vsubq_s16(in[5], in[10])
166 Записывает в a[11] значение vsubq_s16(in[4], in[11])
167 Записывает в a[12] значение vsubq_s16(in[3], in[12])
168 Записывает в a[13] значение vsubq_s16(in[2], in[13])
169 Записывает в a[14] значение vsubq_s16(in[1], in[14])
170 Записывает в a[15] значение vsubq_s16(in[0], in[15])
172 Записывает в a[16] значение in[16]
173 Записывает в a[17] значение in[17]
174 Записывает в a[18] значение in[18]
175 Записывает в a[19] значение in[19]
177 Вызывает butterfly_one_coeff_s16_s32_narrow(in[27], in[20], cospi_16_64, &a[27], &a[20])
179 Вызывает butterfly_one_coeff_s16_s32_narrow(in[26], in[21], cospi_16_64, &a[26], &a[21])
181 Вызывает butterfly_one_coeff_s16_s32_narrow(in[25], in[22], cospi_16_64, &a[25], &a[22])
183 Вызывает butterfly_one_coeff_s16_s32_narrow(in[24], in[23], cospi_16_64, &a[24], &a[23])
186 Записывает в a[28] значение in[28]
187 Записывает в a[29] значение in[29]
188 Записывает в a[30] значение in[30]
189 Записывает в a[31] значение in[31]
192 Записывает в b[0] значение vaddq_s16(a[0], a[7])
193 Записывает в b[1] значение vaddq_s16(a[1], a[6])
194 Записывает в b[2] значение vaddq_s16(a[2], a[5])
195 Записывает в b[3] значение vaddq_s16(a[3], a[4])
197 Записывает в b[4] значение vsubq_s16(a[3], a[4])
198 Записывает в b[5] значение vsubq_s16(a[2], a[5])
199 Записывает в b[6] значение vsubq_s16(a[1], a[6])
200 Записывает в b[7] значение vsubq_s16(a[0], a[7])
202 Записывает в b[8] значение a[8]
203 Записывает в b[9] значение a[9]
205 Вызывает butterfly_one_coeff_s16_s32_narrow(a[13], a[10], cospi_16_64, &b[13], &b[10])
206 Вызывает butterfly_one_coeff_s16_s32_narrow(a[12], a[11], cospi_16_64, &b[12], &b[11])
208 Записывает в b[14] значение a[14]
209 Записывает в b[15] значение a[15]
211 Записывает в b[16] значение vaddq_s16(in[16], a[23])
212 Записывает в b[17] значение vaddq_s16(in[17], a[22])
213 Записывает в b[18] значение vaddq_s16(in[18], a[21])
214 Записывает в b[19] значение vaddq_s16(in[19], a[20])
216 Записывает в b[20] значение vsubq_s16(in[19], a[20])
217 Записывает в b[21] значение vsubq_s16(in[18], a[21])
218 Записывает в b[22] значение vsubq_s16(in[17], a[22])
219 Записывает в b[23] значение vsubq_s16(in[16], a[23])
221 Записывает в b[24] значение vsubq_s16(in[31], a[24])
222 Записывает в b[25] значение vsubq_s16(in[30], a[25])
223 Записывает в b[26] значение vsubq_s16(in[29], a[26])
224 Записывает в b[27] значение vsubq_s16(in[28], a[27])
226 Записывает в b[28] значение vaddq_s16(in[28], a[27])
227 Записывает в b[29] значение vaddq_s16(in[29], a[26])
228 Записывает в b[30] значение vaddq_s16(in[30], a[25])
229 Записывает в b[31] значение vaddq_s16(in[31], a[24])
232 Записывает в a[0] значение vaddq_s16(b[0], b[3])
233 Записывает в a[1] значение vaddq_s16(b[1], b[2])
234 Записывает в a[2] значение vsubq_s16(b[1], b[2])
235 Записывает в a[3] значение vsubq_s16(b[0], b[3])
237 Записывает в a[4] значение b[4]
239 Вызывает butterfly_one_coeff_s16_s32_narrow(b[6], b[5], cospi_16_64, &a[6], &a[5])
241 Записывает в a[7] значение b[7]
243 Записывает в a[8] значение vaddq_s16(b[8], b[11])
244 Записывает в a[9] значение vaddq_s16(b[9], b[10])
245 Записывает в a[10] значение vsubq_s16(b[9], b[10])
246 Записывает в a[11] значение vsubq_s16(b[8], b[11])
247 Записывает в a[12] значение vsubq_s16(b[15], b[12])
248 Записывает в a[13] значение vsubq_s16(b[14], b[13])
249 Записывает в a[14] значение vaddq_s16(b[14], b[13])
250 Записывает в a[15] значение vaddq_s16(b[15], b[12])
252 Записывает в a[16] значение b[16]
253 Записывает в a[17] значение b[17]
255 Вызывает butterfly_two_coeff(b[29], b[18], cospi_8_64, cospi_24_64, &a[29], &a[18])
256 Вызывает butterfly_two_coeff(b[28], b[19], cospi_8_64, cospi_24_64, &a[28], &a[19])
257 Вызывает butterfly_two_coeff(b[27], b[20], cospi_24_64, -cospi_8_64, &a[27], &a[20])
258 Вызывает butterfly_two_coeff(b[26], b[21], cospi_24_64, -cospi_8_64, &a[26], &a[21])
260 Записывает в a[22] значение b[22]
261 Записывает в a[23] значение b[23]
262 Записывает в a[24] значение b[24]
263 Записывает в a[25] значение b[25]
265 Записывает в a[30] значение b[30]
266 Записывает в a[31] значение b[31]
269 Вызывает butterfly_one_coeff_s16_fast(a[0], a[1], cospi_16_64, &b[0], &b[1])
270 Вызывает butterfly_two_coeff(a[3], a[2], cospi_8_64, cospi_24_64, &b[2], &b[3])
272 Записывает в b[4] значение vaddq_s16(a[4], a[5])
273 Записывает в b[5] значение vsubq_s16(a[4], a[5])
274 Записывает в b[6] значение vsubq_s16(a[7], a[6])
275 Записывает в b[7] значение vaddq_s16(a[7], a[6])
277 Записывает в b[8] значение a[8]
279 Вызывает butterfly_two_coeff(a[14], a[9], cospi_8_64, cospi_24_64, &b[14], &b[9])
280 Вызывает butterfly_two_coeff(a[13], a[10], cospi_24_64, -cospi_8_64, &b[13], &b[10])
282 Записывает в b[11] значение a[11]
283 Записывает в b[12] значение a[12]
285 Записывает в b[15] значение a[15]
287 Записывает в b[16] значение vaddq_s16(a[19], a[16])
288 Записывает в b[17] значение vaddq_s16(a[18], a[17])
289 Записывает в b[18] значение vsubq_s16(a[17], a[18])
290 Записывает в b[19] значение vsubq_s16(a[16], a[19])
291 Записывает в b[20] значение vsubq_s16(a[23], a[20])
292 Записывает в b[21] значение vsubq_s16(a[22], a[21])
293 Записывает в b[22] значение vaddq_s16(a[21], a[22])
294 Записывает в b[23] значение vaddq_s16(a[20], a[23])
295 Записывает в b[24] значение vaddq_s16(a[27], a[24])
296 Записывает в b[25] значение vaddq_s16(a[26], a[25])
297 Записывает в b[26] значение vsubq_s16(a[25], a[26])
298 Записывает в b[27] значение vsubq_s16(a[24], a[27])
299 Записывает в b[28] значение vsubq_s16(a[31], a[28])
300 Записывает в b[29] значение vsubq_s16(a[30], a[29])
301 Записывает в b[30] значение vaddq_s16(a[29], a[30])
302 Записывает в b[31] значение vaddq_s16(a[28], a[31])
305 Записывает в a[0] значение b[0]
306 Записывает в a[1] значение b[1]
307 Записывает в a[2] значение b[2]
308 Записывает в a[3] значение b[3]
310 Вызывает butterfly_two_coeff(b[7], b[4], cospi_4_64, cospi_28_64, &a[4], &a[7])
311 Вызывает butterfly_two_coeff(b[6], b[5], cospi_20_64, cospi_12_64, &a[5], &a[6])
313 Записывает в a[8] значение vaddq_s16(b[8], b[9])
314 Записывает в a[9] значение vsubq_s16(b[8], b[9])
315 Записывает в a[10] значение vsubq_s16(b[11], b[10])
316 Записывает в a[11] значение vaddq_s16(b[11], b[10])
317 Записывает в a[12] значение vaddq_s16(b[12], b[13])
318 Записывает в a[13] значение vsubq_s16(b[12], b[13])
319 Записывает в a[14] значение vsubq_s16(b[15], b[14])
320 Записывает в a[15] значение vaddq_s16(b[15], b[14])
322 Записывает в a[16] значение b[16]
323 Записывает в a[19] значение b[19]
324 Записывает в a[20] значение b[20]
325 Записывает в a[23] значение b[23]
326 Записывает в a[24] значение b[24]
327 Записывает в a[27] значение b[27]
328 Записывает в a[28] значение b[28]
329 Записывает в a[31] значение b[31]
331 Вызывает butterfly_two_coeff(b[30], b[17], cospi_4_64, cospi_28_64, &a[30], &a[17])
332 Вызывает butterfly_two_coeff(b[29], b[18], cospi_28_64, -cospi_4_64, &a[29], &a[18])
334 Вызывает butterfly_two_coeff(b[26], b[21], cospi_20_64, cospi_12_64, &a[26], &a[21])
335 Вызывает butterfly_two_coeff(b[25], b[22], cospi_12_64, -cospi_20_64, &a[25], &a[22])
338 Записывает в b[0] значение a[0]
339 Записывает в b[1] значение a[1]
340 Записывает в b[2] значение a[2]
341 Записывает в b[3] значение a[3]
342 Записывает в b[4] значение a[4]
343 Записывает в b[5] значение a[5]
344 Записывает в b[6] значение a[6]
345 Записывает в b[7] значение a[7]
347 Вызывает butterfly_two_coeff(a[15], a[8], cospi_2_64, cospi_30_64, &b[8], &b[15])
348 Вызывает butterfly_two_coeff(a[14], a[9], cospi_18_64, cospi_14_64, &b[9], &b[14])
349 Вызывает butterfly_two_coeff(a[13], a[10], cospi_10_64, cospi_22_64, &b[10], &b[13])
350 Вызывает butterfly_two_coeff(a[12], a[11], cospi_26_64, cospi_6_64, &b[11], &b[12])
352 Записывает в b[16] значение vaddq_s16(a[16], a[17])
353 Записывает в b[17] значение vsubq_s16(a[16], a[17])
354 Записывает в b[18] значение vsubq_s16(a[19], a[18])
355 Записывает в b[19] значение vaddq_s16(a[19], a[18])
356 Записывает в b[20] значение vaddq_s16(a[20], a[21])
357 Записывает в b[21] значение vsubq_s16(a[20], a[21])
358 Записывает в b[22] значение vsubq_s16(a[23], a[22])
359 Записывает в b[23] значение vaddq_s16(a[23], a[22])
360 Записывает в b[24] значение vaddq_s16(a[24], a[25])
361 Записывает в b[25] значение vsubq_s16(a[24], a[25])
362 Записывает в b[26] значение vsubq_s16(a[27], a[26])
363 Записывает в b[27] значение vaddq_s16(a[27], a[26])
364 Записывает в b[28] значение vaddq_s16(a[28], a[29])
365 Записывает в b[29] значение vsubq_s16(a[28], a[29])
366 Записывает в b[30] значение vsubq_s16(a[31], a[30])
367 Записывает в b[31] значение vaddq_s16(a[31], a[30])
372 Записывает в out[0] значение sub_round_shift_s16(b[0])
373 Записывает в out[16] значение sub_round_shift_s16(b[1])
374 Записывает в out[8] значение sub_round_shift_s16(b[2])
375 Записывает в out[24] значение sub_round_shift_s16(b[3])
376 Записывает в out[4] значение sub_round_shift_s16(b[4])
377 Записывает в out[20] значение sub_round_shift_s16(b[5])
378 Записывает в out[12] значение sub_round_shift_s16(b[6])
379 Записывает в out[28] значение sub_round_shift_s16(b[7])
380 Записывает в out[2] значение sub_round_shift_s16(b[8])
381 Записывает в out[18] значение sub_round_shift_s16(b[9])
382 Записывает в out[10] значение sub_round_shift_s16(b[10])
383 Записывает в out[26] значение sub_round_shift_s16(b[11])
384 Записывает в out[6] значение sub_round_shift_s16(b[12])
385 Записывает в out[22] значение sub_round_shift_s16(b[13])
386 Записывает в out[14] значение sub_round_shift_s16(b[14])
387 Записывает в out[30] значение sub_round_shift_s16(b[15])
389 Вызывает butterfly_two_coeff(b[31], b[16], cospi_1_64, cospi_31_64, &a[1], &a[31])
390 Записывает в out[1] значение sub_round_shift_s16(a[1])
391 Записывает в out[31] значение sub_round_shift_s16(a[31])
393 Вызывает butterfly_two_coeff(b[30], b[17], cospi_17_64, cospi_15_64, &a[17], &a[15])
394 Записывает в out[17] значение sub_round_shift_s16(a[17])
395 Записывает в out[15] значение sub_round_shift_s16(a[15])
397 Вызывает butterfly_two_coeff(b[29], b[18], cospi_9_64, cospi_23_64, &a[9], &a[23])
398 Записывает в out[9] значение sub_round_shift_s16(a[9])
399 Записывает в out[23] значение sub_round_shift_s16(a[23])
401 Вызывает butterfly_two_coeff(b[28], b[19], cospi_25_64, cospi_7_64, &a[25], &a[7])
402 Записывает в out[25] значение sub_round_shift_s16(a[25])
403 Записывает в out[7] значение sub_round_shift_s16(a[7])
405 Вызывает butterfly_two_coeff(b[27], b[20], cospi_5_64, cospi_27_64, &a[5], &a[27])
406 Записывает в out[5] значение sub_round_shift_s16(a[5])
407 Записывает в out[27] значение sub_round_shift_s16(a[27])
409 Вызывает butterfly_two_coeff(b[26], b[21], cospi_21_64, cospi_11_64, &a[21], &a[11])
410 Записывает в out[21] значение sub_round_shift_s16(a[21])
411 Записывает в out[11] значение sub_round_shift_s16(a[11])
413 Вызывает butterfly_two_coeff(b[25], b[22], cospi_13_64, cospi_19_64, &a[13], &a[19])
414 Записывает в out[13] значение sub_round_shift_s16(a[13])
415 Записывает в out[19] значение sub_round_shift_s16(a[19])
417 Вызывает butterfly_two_coeff(b[24], b[23], cospi_29_64, cospi_3_64, &a[29], &a[3])
418 Записывает в out[29] значение sub_round_shift_s16(a[29])
419 Записывает в out[3] значение sub_round_shift_s16(a[3])
```

<a id="sym-2048989"></a>

## dct_body_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 497 · function

```
INLINE void dct_body_second_pass(const int16x8_t * in,int16x8_t * out)
```

AST · строки 497–801

```
498 Объявляет — int16x8_t a[32];
499 Объявляет — int16x8_t b[32];
500 Объявляет — int32x4_t c_lo[32];
501 Объявляет — int32x4_t c_hi[32];
502 Объявляет — int32x4_t d_lo[32];
503 Объявляет — int32x4_t d_hi[32];
506 Записывает в a[0] значение vaddq_s16(in[0], in[31])
507 Записывает в a[1] значение vaddq_s16(in[1], in[30])
508 Записывает в a[2] значение vaddq_s16(in[2], in[29])
509 Записывает в a[3] значение vaddq_s16(in[3], in[28])
510 Записывает в a[4] значение vaddq_s16(in[4], in[27])
511 Записывает в a[5] значение vaddq_s16(in[5], in[26])
512 Записывает в a[6] значение vaddq_s16(in[6], in[25])
513 Записывает в a[7] значение vaddq_s16(in[7], in[24])
514 Записывает в a[8] значение vaddq_s16(in[8], in[23])
515 Записывает в a[9] значение vaddq_s16(in[9], in[22])
516 Записывает в a[10] значение vaddq_s16(in[10], in[21])
517 Записывает в a[11] значение vaddq_s16(in[11], in[20])
518 Записывает в a[12] значение vaddq_s16(in[12], in[19])
519 Записывает в a[13] значение vaddq_s16(in[13], in[18])
520 Записывает в a[14] значение vaddq_s16(in[14], in[17])
521 Записывает в a[15] значение vaddq_s16(in[15], in[16])
522 Записывает в a[16] значение vsubq_s16(in[15], in[16])
523 Записывает в a[17] значение vsubq_s16(in[14], in[17])
524 Записывает в a[18] значение vsubq_s16(in[13], in[18])
525 Записывает в a[19] значение vsubq_s16(in[12], in[19])
526 Записывает в a[20] значение vsubq_s16(in[11], in[20])
527 Записывает в a[21] значение vsubq_s16(in[10], in[21])
528 Записывает в a[22] значение vsubq_s16(in[9], in[22])
529 Записывает в a[23] значение vsubq_s16(in[8], in[23])
530 Записывает в a[24] значение vsubq_s16(in[7], in[24])
531 Записывает в a[25] значение vsubq_s16(in[6], in[25])
532 Записывает в a[26] значение vsubq_s16(in[5], in[26])
533 Записывает в a[27] значение vsubq_s16(in[4], in[27])
534 Записывает в a[28] значение vsubq_s16(in[3], in[28])
535 Записывает в a[29] значение vsubq_s16(in[2], in[29])
536 Записывает в a[30] значение vsubq_s16(in[1], in[30])
537 Записывает в a[31] значение vsubq_s16(in[0], in[31])
540 Записывает в b[0] значение vaddq_s16(a[0], a[15])
541 Записывает в b[1] значение vaddq_s16(a[1], a[14])
542 Записывает в b[2] значение vaddq_s16(a[2], a[13])
543 Записывает в b[3] значение vaddq_s16(a[3], a[12])
544 Записывает в b[4] значение vaddq_s16(a[4], a[11])
545 Записывает в b[5] значение vaddq_s16(a[5], a[10])
546 Записывает в b[6] значение vaddq_s16(a[6], a[9])
547 Записывает в b[7] значение vaddq_s16(a[7], a[8])
549 Записывает в b[8] значение vsubq_s16(a[7], a[8])
550 Записывает в b[9] значение vsubq_s16(a[6], a[9])
551 Записывает в b[10] значение vsubq_s16(a[5], a[10])
552 Записывает в b[11] значение vsubq_s16(a[4], a[11])
553 Записывает в b[12] значение vsubq_s16(a[3], a[12])
554 Записывает в b[13] значение vsubq_s16(a[2], a[13])
555 Записывает в b[14] значение vsubq_s16(a[1], a[14])
556 Записывает в b[15] значение vsubq_s16(a[0], a[15])
558 Записывает в b[16] значение a[16]
559 Записывает в b[17] значение a[17]
560 Записывает в b[18] значение a[18]
561 Записывает в b[19] значение a[19]
563 Вызывает butterfly_one_coeff_s16_s32_narrow(a[27], a[20], cospi_16_64, &b[27], &b[20])
564 Вызывает butterfly_one_coeff_s16_s32_narrow(a[26], a[21], cospi_16_64, &b[26], &b[21])
565 Вызывает butterfly_one_coeff_s16_s32_narrow(a[25], a[22], cospi_16_64, &b[25], &b[22])
566 Вызывает butterfly_one_coeff_s16_s32_narrow(a[24], a[23], cospi_16_64, &b[24], &b[23])
568 Записывает в b[28] значение a[28]
569 Записывает в b[29] значение a[29]
570 Записывает в b[30] значение a[30]
571 Записывает в b[31] значение a[31]
576 Вызывает ADD_S16_S32(b, 0, 7, c, 0)
577 Вызывает ADD_S16_S32(b, 1, 6, c, 1)
578 Вызывает ADD_S16_S32(b, 2, 5, c, 2)
579 Вызывает ADD_S16_S32(b, 3, 4, c, 3)
580 Вызывает SUB_S16_S32(b, 3, 4, c, 4)
581 Вызывает SUB_S16_S32(b, 2, 5, c, 5)
582 Вызывает SUB_S16_S32(b, 1, 6, c, 6)
583 Вызывает SUB_S16_S32(b, 0, 7, c, 7)
585 Записывает в a[8] значение b[8]
586 Записывает в a[9] значение b[9]
588 Вызывает BUTTERFLY_ONE_S16_S32(b, 13, 10, cospi_16_64, c, 13, 10)
589 Вызывает BUTTERFLY_ONE_S16_S32(b, 12, 11, cospi_16_64, c, 12, 11)
591 Записывает в a[14] значение b[14]
592 Записывает в a[15] значение b[15]
594 Вызывает ADD_S16_S32(b, 16, 23, c, 16)
595 Вызывает ADD_S16_S32(b, 17, 22, c, 17)
596 Вызывает ADD_S16_S32(b, 18, 21, c, 18)
597 Вызывает ADD_S16_S32(b, 19, 20, c, 19)
598 Вызывает SUB_S16_S32(b, 19, 20, c, 20)
599 Вызывает SUB_S16_S32(b, 18, 21, c, 21)
600 Вызывает SUB_S16_S32(b, 17, 22, c, 22)
601 Вызывает SUB_S16_S32(b, 16, 23, c, 23)
602 Вызывает SUB_S16_S32(b, 31, 24, c, 24)
603 Вызывает SUB_S16_S32(b, 30, 25, c, 25)
604 Вызывает SUB_S16_S32(b, 29, 26, c, 26)
605 Вызывает SUB_S16_S32(b, 28, 27, c, 27)
606 Вызывает ADD_S16_S32(b, 28, 27, c, 28)
607 Вызывает ADD_S16_S32(b, 29, 26, c, 29)
608 Вызывает ADD_S16_S32(b, 30, 25, c, 30)
609 Вызывает ADD_S16_S32(b, 31, 24, c, 31)
612 Вызывает ADD_S32(c, 0, 3, d, 0)
613 Вызывает ADD_S32(c, 1, 2, d, 1)
614 Вызывает SUB_S32(c, 1, 2, d, 2)
615 Вызывает SUB_S32(c, 0, 3, d, 3)
617 Вызывает PASS_THROUGH(c, d, 4)
619 Вызывает BUTTERFLY_ONE_S32(c, 6, 5, cospi_16_64, d, 6, 5)
621 Вызывает PASS_THROUGH(c, d, 7)
623 Вызывает ADDW_S16_S32(c, 11, a, 8, d, 8)
624 Вызывает ADDW_S16_S32(c, 10, a, 9, d, 9)
625 Вызывает SUBW_S16_S32(a, 9, c, 10, c, 9, d, 10)
626 Вызывает SUBW_S16_S32(a, 8, c, 11, c, 8, d, 11)
627 Вызывает SUBW_S16_S32(a, 15, c, 12, c, 15, d, 12)
628 Вызывает SUBW_S16_S32(a, 14, c, 13, c, 14, d, 13)
629 Вызывает ADDW_S16_S32(c, 13, b, 14, d, 14)
630 Вызывает ADDW_S16_S32(c, 12, b, 15, d, 15)
632 Вызывает PASS_THROUGH(c, d, 16)
633 Вызывает PASS_THROUGH(c, d, 17)
635 Вызывает BUTTERFLY_TWO_S32(c, 29, 18, cospi_8_64, cospi_24_64, d, 29, 18)
636 Вызывает BUTTERFLY_TWO_S32(c, 28, 19, cospi_8_64, cospi_24_64, d, 28, 19)
637 Вызывает BUTTERFLY_TWO_S32(c, 27, 20, cospi_24_64, -cospi_8_64, d, 27, 20)
638 Вызывает BUTTERFLY_TWO_S32(c, 26, 21, cospi_24_64, -cospi_8_64, d, 26, 21)
640 Вызывает PASS_THROUGH(c, d, 22)
641 Вызывает PASS_THROUGH(c, d, 23)
642 Вызывает PASS_THROUGH(c, d, 24)
643 Вызывает PASS_THROUGH(c, d, 25)
645 Вызывает PASS_THROUGH(c, d, 30)
646 Вызывает PASS_THROUGH(c, d, 31)
649 Вызывает BUTTERFLY_ONE_S32(d, 0, 1, cospi_16_64, c, 0, 1)
650 Вызывает BUTTERFLY_TWO_S32(d, 3, 2, cospi_8_64, cospi_24_64, c, 2, 3)
652 Вызывает ADD_S32(d, 4, 5, c, 4)
653 Вызывает SUB_S32(d, 4, 5, c, 5)
654 Вызывает SUB_S32(d, 7, 6, c, 6)
655 Вызывает ADD_S32(d, 7, 6, c, 7)
657 Вызывает PASS_THROUGH(d, c, 8)
659 Вызывает BUTTERFLY_TWO_S32(d, 14, 9, cospi_8_64, cospi_24_64, c, 14, 9)
660 Вызывает BUTTERFLY_TWO_S32(d, 13, 10, cospi_24_64, -cospi_8_64, c, 13, 10)
662 Вызывает PASS_THROUGH(d, c, 11)
663 Вызывает PASS_THROUGH(d, c, 12)
664 Вызывает PASS_THROUGH(d, c, 15)
666 Вызывает ADD_S32(d, 16, 19, c, 16)
667 Вызывает ADD_S32(d, 17, 18, c, 17)
668 Вызывает SUB_S32(d, 17, 18, c, 18)
669 Вызывает SUB_S32(d, 16, 19, c, 19)
670 Вызывает SUB_S32(d, 23, 20, c, 20)
671 Вызывает SUB_S32(d, 22, 21, c, 21)
672 Вызывает ADD_S32(d, 22, 21, c, 22)
673 Вызывает ADD_S32(d, 23, 20, c, 23)
674 Вызывает ADD_S32(d, 24, 27, c, 24)
675 Вызывает ADD_S32(d, 25, 26, c, 25)
676 Вызывает SUB_S32(d, 25, 26, c, 26)
677 Вызывает SUB_S32(d, 24, 27, c, 27)
678 Вызывает SUB_S32(d, 31, 28, c, 28)
679 Вызывает SUB_S32(d, 30, 29, c, 29)
680 Вызывает ADD_S32(d, 30, 29, c, 30)
681 Вызывает ADD_S32(d, 31, 28, c, 31)
684 Вызывает PASS_THROUGH(c, d, 0)
685 Вызывает PASS_THROUGH(c, d, 1)
686 Вызывает PASS_THROUGH(c, d, 2)
687 Вызывает PASS_THROUGH(c, d, 3)
689 Вызывает BUTTERFLY_TWO_S32(c, 7, 4, cospi_4_64, cospi_28_64, d, 4, 7)
690 Вызывает BUTTERFLY_TWO_S32(c, 6, 5, cospi_20_64, cospi_12_64, d, 5, 6)
692 Вызывает ADD_S32(c, 8, 9, d, 8)
693 Вызывает SUB_S32(c, 8, 9, d, 9)
694 Вызывает SUB_S32(c, 11, 10, d, 10)
695 Вызывает ADD_S32(c, 11, 10, d, 11)
696 Вызывает ADD_S32(c, 12, 13, d, 12)
697 Вызывает SUB_S32(c, 12, 13, d, 13)
698 Вызывает SUB_S32(c, 15, 14, d, 14)
699 Вызывает ADD_S32(c, 15, 14, d, 15)
701 Вызывает PASS_THROUGH(c, d, 16)
702 Вызывает PASS_THROUGH(c, d, 19)
703 Вызывает PASS_THROUGH(c, d, 20)
704 Вызывает PASS_THROUGH(c, d, 23)
705 Вызывает PASS_THROUGH(c, d, 24)
706 Вызывает PASS_THROUGH(c, d, 27)
707 Вызывает PASS_THROUGH(c, d, 28)
708 Вызывает PASS_THROUGH(c, d, 31)
710 Вызывает BUTTERFLY_TWO_S32(c, 30, 17, cospi_4_64, cospi_28_64, d, 30, 17)
711 Вызывает BUTTERFLY_TWO_S32(c, 29, 18, cospi_28_64, -cospi_4_64, d, 29, 18)
712 Вызывает BUTTERFLY_TWO_S32(c, 26, 21, cospi_20_64, cospi_12_64, d, 26, 21)
713 Вызывает BUTTERFLY_TWO_S32(c, 25, 22, cospi_12_64, -cospi_20_64, d, 25, 22)
716 Вызывает PASS_THROUGH(d, c, 0)
717 Вызывает PASS_THROUGH(d, c, 1)
718 Вызывает PASS_THROUGH(d, c, 2)
719 Вызывает PASS_THROUGH(d, c, 3)
720 Вызывает PASS_THROUGH(d, c, 4)
721 Вызывает PASS_THROUGH(d, c, 5)
722 Вызывает PASS_THROUGH(d, c, 6)
723 Вызывает PASS_THROUGH(d, c, 7)
725 Вызывает BUTTERFLY_TWO_S32(d, 15, 8, cospi_2_64, cospi_30_64, c, 8, 15)
726 Вызывает BUTTERFLY_TWO_S32(d, 14, 9, cospi_18_64, cospi_14_64, c, 9, 14)
727 Вызывает BUTTERFLY_TWO_S32(d, 13, 10, cospi_10_64, cospi_22_64, c, 10, 13)
728 Вызывает BUTTERFLY_TWO_S32(d, 12, 11, cospi_26_64, cospi_6_64, c, 11, 12)
730 Вызывает ADD_S32(d, 16, 17, c, 16)
731 Вызывает SUB_S32(d, 16, 17, c, 17)
732 Вызывает SUB_S32(d, 19, 18, c, 18)
733 Вызывает ADD_S32(d, 19, 18, c, 19)
734 Вызывает ADD_S32(d, 20, 21, c, 20)
735 Вызывает SUB_S32(d, 20, 21, c, 21)
736 Вызывает SUB_S32(d, 23, 22, c, 22)
737 Вызывает ADD_S32(d, 23, 22, c, 23)
738 Вызывает ADD_S32(d, 24, 25, c, 24)
739 Вызывает SUB_S32(d, 24, 25, c, 25)
740 Вызывает SUB_S32(d, 27, 26, c, 26)
741 Вызывает ADD_S32(d, 27, 26, c, 27)
742 Вызывает ADD_S32(d, 28, 29, c, 28)
743 Вызывает SUB_S32(d, 28, 29, c, 29)
744 Вызывает SUB_S32(d, 31, 30, c, 30)
745 Вызывает ADD_S32(d, 31, 30, c, 31)
750 Записывает в out[0] значение add_round_shift_s32_narrow(c_lo[0], c_hi[0])
751 Записывает в out[16] значение add_round_shift_s32_narrow(c_lo[1], c_hi[1])
753 Записывает в out[8] значение add_round_shift_s32_narrow(c_lo[2], c_hi[2])
754 Записывает в out[24] значение add_round_shift_s32_narrow(c_lo[3], c_hi[3])
755 Записывает в out[4] значение add_round_shift_s32_narrow(c_lo[4], c_hi[4])
756 Записывает в out[20] значение add_round_shift_s32_narrow(c_lo[5], c_hi[5])
757 Записывает в out[12] значение add_round_shift_s32_narrow(c_lo[6], c_hi[6])
759 Записывает в out[28] значение add_round_shift_s32_narrow(c_lo[7], c_hi[7])
760 Записывает в out[2] значение add_round_shift_s32_narrow(c_lo[8], c_hi[8])
761 Записывает в out[18] значение add_round_shift_s32_narrow(c_lo[9], c_hi[9])
762 Записывает в out[10] значение add_round_shift_s32_narrow(c_lo[10], c_hi[10])
764 Записывает в out[26] значение add_round_shift_s32_narrow(c_lo[11], c_hi[11])
765 Записывает в out[6] значение add_round_shift_s32_narrow(c_lo[12], c_hi[12])
766 Записывает в out[22] значение add_round_shift_s32_narrow(c_lo[13], c_hi[13])
767 Записывает в out[14] значение add_round_shift_s32_narrow(c_lo[14], c_hi[14])
768 Записывает в out[30] значение add_round_shift_s32_narrow(c_lo[15], c_hi[15])
770 Вызывает BUTTERFLY_TWO_S32(c, 31, 16, cospi_1_64, cospi_31_64, d, 1, 31)
771 Записывает в out[1] значение add_round_shift_s32_narrow(d_lo[1], d_hi[1])
772 Записывает в out[31] значение add_round_shift_s32_narrow(d_lo[31], d_hi[31])
774 Вызывает BUTTERFLY_TWO_S32(c, 30, 17, cospi_17_64, cospi_15_64, d, 17, 15)
775 Записывает в out[17] значение add_round_shift_s32_narrow(d_lo[17], d_hi[17])
776 Записывает в out[15] значение add_round_shift_s32_narrow(d_lo[15], d_hi[15])
778 Вызывает BUTTERFLY_TWO_S32(c, 29, 18, cospi_9_64, cospi_23_64, d, 9, 23)
779 Записывает в out[9] значение add_round_shift_s32_narrow(d_lo[9], d_hi[9])
780 Записывает в out[23] значение add_round_shift_s32_narrow(d_lo[23], d_hi[23])
782 Вызывает BUTTERFLY_TWO_S32(c, 28, 19, cospi_25_64, cospi_7_64, d, 25, 7)
783 Записывает в out[25] значение add_round_shift_s32_narrow(d_lo[25], d_hi[25])
784 Записывает в out[7] значение add_round_shift_s32_narrow(d_lo[7], d_hi[7])
786 Вызывает BUTTERFLY_TWO_S32(c, 27, 20, cospi_5_64, cospi_27_64, d, 5, 27)
787 Записывает в out[5] значение add_round_shift_s32_narrow(d_lo[5], d_hi[5])
788 Записывает в out[27] значение add_round_shift_s32_narrow(d_lo[27], d_hi[27])
790 Вызывает BUTTERFLY_TWO_S32(c, 26, 21, cospi_21_64, cospi_11_64, d, 21, 11)
791 Записывает в out[21] значение add_round_shift_s32_narrow(d_lo[21], d_hi[21])
792 Записывает в out[11] значение add_round_shift_s32_narrow(d_lo[11], d_hi[11])
794 Вызывает BUTTERFLY_TWO_S32(c, 25, 22, cospi_13_64, cospi_19_64, d, 13, 19)
795 Записывает в out[13] значение add_round_shift_s32_narrow(d_lo[13], d_hi[13])
796 Записывает в out[19] значение add_round_shift_s32_narrow(d_lo[19], d_hi[19])
798 Вызывает BUTTERFLY_TWO_S32(c, 24, 23, cospi_29_64, cospi_3_64, d, 29, 3)
799 Записывает в out[29] значение add_round_shift_s32_narrow(d_lo[29], d_hi[29])
800 Записывает в out[3] значение add_round_shift_s32_narrow(d_lo[3], d_hi[3])
```

<a id="sym-2048990"></a>

## dct_body_second_pass_rd

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 803 · function

```
INLINE void dct_body_second_pass_rd(const int16x8_t * in,int16x8_t * out)
```

AST · строки 803–1093

```
805 Объявляет — int16x8_t a[32];
806 Объявляет — int16x8_t b[32];
809 Записывает в a[0] значение vaddq_s16(in[0], in[31])
810 Записывает в a[1] значение vaddq_s16(in[1], in[30])
811 Записывает в a[2] значение vaddq_s16(in[2], in[29])
812 Записывает в a[3] значение vaddq_s16(in[3], in[28])
813 Записывает в a[4] значение vaddq_s16(in[4], in[27])
814 Записывает в a[5] значение vaddq_s16(in[5], in[26])
815 Записывает в a[6] значение vaddq_s16(in[6], in[25])
816 Записывает в a[7] значение vaddq_s16(in[7], in[24])
817 Записывает в a[8] значение vaddq_s16(in[8], in[23])
818 Записывает в a[9] значение vaddq_s16(in[9], in[22])
819 Записывает в a[10] значение vaddq_s16(in[10], in[21])
820 Записывает в a[11] значение vaddq_s16(in[11], in[20])
821 Записывает в a[12] значение vaddq_s16(in[12], in[19])
822 Записывает в a[13] значение vaddq_s16(in[13], in[18])
823 Записывает в a[14] значение vaddq_s16(in[14], in[17])
824 Записывает в a[15] значение vaddq_s16(in[15], in[16])
825 Записывает в a[16] значение vsubq_s16(in[15], in[16])
826 Записывает в a[17] значение vsubq_s16(in[14], in[17])
827 Записывает в a[18] значение vsubq_s16(in[13], in[18])
828 Записывает в a[19] значение vsubq_s16(in[12], in[19])
829 Записывает в a[20] значение vsubq_s16(in[11], in[20])
830 Записывает в a[21] значение vsubq_s16(in[10], in[21])
831 Записывает в a[22] значение vsubq_s16(in[9], in[22])
832 Записывает в a[23] значение vsubq_s16(in[8], in[23])
833 Записывает в a[24] значение vsubq_s16(in[7], in[24])
834 Записывает в a[25] значение vsubq_s16(in[6], in[25])
835 Записывает в a[26] значение vsubq_s16(in[5], in[26])
836 Записывает в a[27] значение vsubq_s16(in[4], in[27])
837 Записывает в a[28] значение vsubq_s16(in[3], in[28])
838 Записывает в a[29] значение vsubq_s16(in[2], in[29])
839 Записывает в a[30] значение vsubq_s16(in[1], in[30])
840 Записывает в a[31] значение vsubq_s16(in[0], in[31])
845 Записывает в b[0] значение add_round_shift_s16(vaddq_s16(a[0], a[15]))
846 Записывает в b[1] значение add_round_shift_s16(vaddq_s16(a[1], a[14]))
847 Записывает в b[2] значение add_round_shift_s16(vaddq_s16(a[2], a[13]))
848 Записывает в b[3] значение add_round_shift_s16(vaddq_s16(a[3], a[12]))
849 Записывает в b[4] значение add_round_shift_s16(vaddq_s16(a[4], a[11]))
850 Записывает в b[5] значение add_round_shift_s16(vaddq_s16(a[5], a[10]))
851 Записывает в b[6] значение add_round_shift_s16(vaddq_s16(a[6], a[9]))
852 Записывает в b[7] значение add_round_shift_s16(vaddq_s16(a[7], a[8]))
854 Записывает в b[8] значение add_round_shift_s16(vsubq_s16(a[7], a[8]))
855 Записывает в b[9] значение add_round_shift_s16(vsubq_s16(a[6], a[9]))
856 Записывает в b[10] значение add_round_shift_s16(vsubq_s16(a[5], a[10]))
857 Записывает в b[11] значение add_round_shift_s16(vsubq_s16(a[4], a[11]))
858 Записывает в b[12] значение add_round_shift_s16(vsubq_s16(a[3], a[12]))
859 Записывает в b[13] значение add_round_shift_s16(vsubq_s16(a[2], a[13]))
860 Записывает в b[14] значение add_round_shift_s16(vsubq_s16(a[1], a[14]))
861 Записывает в b[15] значение add_round_shift_s16(vsubq_s16(a[0], a[15]))
863 Записывает в b[16] значение add_round_shift_s16(a[16])
864 Записывает в b[17] значение add_round_shift_s16(a[17])
865 Записывает в b[18] значение add_round_shift_s16(a[18])
866 Записывает в b[19] значение add_round_shift_s16(a[19])
868 Вызывает butterfly_one_coeff_s16_s32_narrow(a[27], a[20], cospi_16_64, &b[27], &b[20])
869 Вызывает butterfly_one_coeff_s16_s32_narrow(a[26], a[21], cospi_16_64, &b[26], &b[21])
870 Вызывает butterfly_one_coeff_s16_s32_narrow(a[25], a[22], cospi_16_64, &b[25], &b[22])
871 Вызывает butterfly_one_coeff_s16_s32_narrow(a[24], a[23], cospi_16_64, &b[24], &b[23])
872 Записывает в b[20] значение add_round_shift_s16(b[20])
873 Записывает в b[21] значение add_round_shift_s16(b[21])
874 Записывает в b[22] значение add_round_shift_s16(b[22])
875 Записывает в b[23] значение add_round_shift_s16(b[23])
876 Записывает в b[24] значение add_round_shift_s16(b[24])
877 Записывает в b[25] значение add_round_shift_s16(b[25])
878 Записывает в b[26] значение add_round_shift_s16(b[26])
879 Записывает в b[27] значение add_round_shift_s16(b[27])
881 Записывает в b[28] значение add_round_shift_s16(a[28])
882 Записывает в b[29] значение add_round_shift_s16(a[29])
883 Записывает в b[30] значение add_round_shift_s16(a[30])
884 Записывает в b[31] значение add_round_shift_s16(a[31])
887 Записывает в a[0] значение vaddq_s16(b[0], b[7])
888 Записывает в a[1] значение vaddq_s16(b[1], b[6])
889 Записывает в a[2] значение vaddq_s16(b[2], b[5])
890 Записывает в a[3] значение vaddq_s16(b[3], b[4])
892 Записывает в a[4] значение vsubq_s16(b[3], b[4])
893 Записывает в a[5] значение vsubq_s16(b[2], b[5])
894 Записывает в a[6] значение vsubq_s16(b[1], b[6])
895 Записывает в a[7] значение vsubq_s16(b[0], b[7])
897 Записывает в a[8] значение b[8]
898 Записывает в a[9] значение b[9]
900 Вызывает butterfly_one_coeff_s16_s32_narrow(b[13], b[10], cospi_16_64, &a[13], &a[10])
901 Вызывает butterfly_one_coeff_s16_s32_narrow(b[12], b[11], cospi_16_64, &a[12], &a[11])
903 Записывает в a[14] значение b[14]
904 Записывает в a[15] значение b[15]
906 Записывает в a[16] значение vaddq_s16(b[16], b[23])
907 Записывает в a[17] значение vaddq_s16(b[17], b[22])
908 Записывает в a[18] значение vaddq_s16(b[18], b[21])
909 Записывает в a[19] значение vaddq_s16(b[19], b[20])
911 Записывает в a[20] значение vsubq_s16(b[19], b[20])
912 Записывает в a[21] значение vsubq_s16(b[18], b[21])
913 Записывает в a[22] значение vsubq_s16(b[17], b[22])
914 Записывает в a[23] значение vsubq_s16(b[16], b[23])
916 Записывает в a[24] значение vsubq_s16(b[31], b[24])
917 Записывает в a[25] значение vsubq_s16(b[30], b[25])
918 Записывает в a[26] значение vsubq_s16(b[29], b[26])
919 Записывает в a[27] значение vsubq_s16(b[28], b[27])
921 Записывает в a[28] значение vaddq_s16(b[28], b[27])
922 Записывает в a[29] значение vaddq_s16(b[29], b[26])
923 Записывает в a[30] значение vaddq_s16(b[30], b[25])
924 Записывает в a[31] значение vaddq_s16(b[31], b[24])
927 Записывает в b[0] значение vaddq_s16(a[0], a[3])
928 Записывает в b[1] значение vaddq_s16(a[1], a[2])
929 Записывает в b[2] значение vsubq_s16(a[1], a[2])
930 Записывает в b[3] значение vsubq_s16(a[0], a[3])
932 Записывает в b[4] значение a[4]
934 Вызывает butterfly_one_coeff_s16_s32_narrow(a[6], a[5], cospi_16_64, &b[6], &b[5])
936 Записывает в b[7] значение a[7]
938 Записывает в b[8] значение vaddq_s16(a[8], a[11])
939 Записывает в b[9] значение vaddq_s16(a[9], a[10])
940 Записывает в b[10] значение vsubq_s16(a[9], a[10])
941 Записывает в b[11] значение vsubq_s16(a[8], a[11])
942 Записывает в b[12] значение vsubq_s16(a[15], a[12])
943 Записывает в b[13] значение vsubq_s16(a[14], a[13])
944 Записывает в b[14] значение vaddq_s16(a[14], a[13])
945 Записывает в b[15] значение vaddq_s16(a[15], a[12])
947 Записывает в b[16] значение a[16]
948 Записывает в b[17] значение a[17]
950 Вызывает butterfly_two_coeff(a[29], a[18], cospi_8_64, cospi_24_64, &b[29], &b[18])
951 Вызывает butterfly_two_coeff(a[28], a[19], cospi_8_64, cospi_24_64, &b[28], &b[19])
952 Вызывает butterfly_two_coeff(a[27], a[20], cospi_24_64, -cospi_8_64, &b[27], &b[20])
953 Вызывает butterfly_two_coeff(a[26], a[21], cospi_24_64, -cospi_8_64, &b[26], &b[21])
955 Записывает в b[22] значение a[22]
956 Записывает в b[23] значение a[23]
957 Записывает в b[24] значение a[24]
958 Записывает в b[25] значение a[25]
960 Записывает в b[30] значение a[30]
961 Записывает в b[31] значение a[31]
964 Вызывает butterfly_one_coeff_s16_s32_narrow(b[0], b[1], cospi_16_64, &a[0], &a[1])
965 Вызывает butterfly_two_coeff(b[3], b[2], cospi_8_64, cospi_24_64, &a[2], &a[3])
967 Записывает в a[4] значение vaddq_s16(b[4], b[5])
968 Записывает в a[5] значение vsubq_s16(b[4], b[5])
969 Записывает в a[6] значение vsubq_s16(b[7], b[6])
970 Записывает в a[7] значение vaddq_s16(b[7], b[6])
972 Записывает в a[8] значение b[8]
974 Вызывает butterfly_two_coeff(b[14], b[9], cospi_8_64, cospi_24_64, &a[14], &a[9])
975 Вызывает butterfly_two_coeff(b[13], b[10], cospi_24_64, -cospi_8_64, &a[13], &a[10])
977 Записывает в a[11] значение b[11]
978 Записывает в a[12] значение b[12]
980 Записывает в a[15] значение b[15]
982 Записывает в a[16] значение vaddq_s16(b[19], b[16])
983 Записывает в a[17] значение vaddq_s16(b[18], b[17])
984 Записывает в a[18] значение vsubq_s16(b[17], b[18])
985 Записывает в a[19] значение vsubq_s16(b[16], b[19])
986 Записывает в a[20] значение vsubq_s16(b[23], b[20])
987 Записывает в a[21] значение vsubq_s16(b[22], b[21])
988 Записывает в a[22] значение vaddq_s16(b[21], b[22])
989 Записывает в a[23] значение vaddq_s16(b[20], b[23])
990 Записывает в a[24] значение vaddq_s16(b[27], b[24])
991 Записывает в a[25] значение vaddq_s16(b[26], b[25])
992 Записывает в a[26] значение vsubq_s16(b[25], b[26])
993 Записывает в a[27] значение vsubq_s16(b[24], b[27])
994 Записывает в a[28] значение vsubq_s16(b[31], b[28])
995 Записывает в a[29] значение vsubq_s16(b[30], b[29])
996 Записывает в a[30] значение vaddq_s16(b[29], b[30])
997 Записывает в a[31] значение vaddq_s16(b[28], b[31])
1000 Записывает в b[0] значение a[0]
1001 Записывает в b[1] значение a[1]
1002 Записывает в b[2] значение a[2]
1003 Записывает в b[3] значение a[3]
1005 Вызывает butterfly_two_coeff(a[7], a[4], cospi_4_64, cospi_28_64, &b[4], &b[7])
1006 Вызывает butterfly_two_coeff(a[6], a[5], cospi_20_64, cospi_12_64, &b[5], &b[6])
1008 Записывает в b[8] значение vaddq_s16(a[8], a[9])
1009 Записывает в b[9] значение vsubq_s16(a[8], a[9])
1010 Записывает в b[10] значение vsubq_s16(a[11], a[10])
1011 Записывает в b[11] значение vaddq_s16(a[11], a[10])
1012 Записывает в b[12] значение vaddq_s16(a[12], a[13])
1013 Записывает в b[13] значение vsubq_s16(a[12], a[13])
1014 Записывает в b[14] значение vsubq_s16(a[15], a[14])
1015 Записывает в b[15] значение vaddq_s16(a[15], a[14])
1017 Записывает в b[16] значение a[16]
1018 Записывает в b[19] значение a[19]
1019 Записывает в b[20] значение a[20]
1020 Записывает в b[23] значение a[23]
1021 Записывает в b[24] значение a[24]
1022 Записывает в b[27] значение a[27]
1023 Записывает в b[28] значение a[28]
1024 Записывает в b[31] значение a[31]
1026 Вызывает butterfly_two_coeff(a[30], a[17], cospi_4_64, cospi_28_64, &b[30], &b[17])
1027 Вызывает butterfly_two_coeff(a[29], a[18], cospi_28_64, -cospi_4_64, &b[29], &b[18])
1029 Вызывает butterfly_two_coeff(a[26], a[21], cospi_20_64, cospi_12_64, &b[26], &b[21])
1030 Вызывает butterfly_two_coeff(a[25], a[22], cospi_12_64, -cospi_20_64, &b[25], &b[22])
1033 Записывает в a[0] значение b[0]
1034 Записывает в a[1] значение b[1]
1035 Записывает в a[2] значение b[2]
1036 Записывает в a[3] значение b[3]
1037 Записывает в a[4] значение b[4]
1038 Записывает в a[5] значение b[5]
1039 Записывает в a[6] значение b[6]
1040 Записывает в a[7] значение b[7]
1042 Вызывает butterfly_two_coeff(b[15], b[8], cospi_2_64, cospi_30_64, &a[8], &a[15])
1043 Вызывает butterfly_two_coeff(b[14], b[9], cospi_18_64, cospi_14_64, &a[9], &a[14])
1044 Вызывает butterfly_two_coeff(b[13], b[10], cospi_10_64, cospi_22_64, &a[10], &a[13])
1045 Вызывает butterfly_two_coeff(b[12], b[11], cospi_26_64, cospi_6_64, &a[11], &a[12])
1047 Записывает в a[16] значение vaddq_s16(b[16], b[17])
1048 Записывает в a[17] значение vsubq_s16(b[16], b[17])
1049 Записывает в a[18] значение vsubq_s16(b[19], b[18])
1050 Записывает в a[19] значение vaddq_s16(b[19], b[18])
1051 Записывает в a[20] значение vaddq_s16(b[20], b[21])
1052 Записывает в a[21] значение vsubq_s16(b[20], b[21])
1053 Записывает в a[22] значение vsubq_s16(b[23], b[22])
1054 Записывает в a[23] значение vaddq_s16(b[23], b[22])
1055 Записывает в a[24] значение vaddq_s16(b[24], b[25])
1056 Записывает в a[25] значение vsubq_s16(b[24], b[25])
1057 Записывает в a[26] значение vsubq_s16(b[27], b[26])
1058 Записывает в a[27] значение vaddq_s16(b[27], b[26])
1059 Записывает в a[28] значение vaddq_s16(b[28], b[29])
1060 Записывает в a[29] значение vsubq_s16(b[28], b[29])
1061 Записывает в a[30] значение vsubq_s16(b[31], b[30])
1062 Записывает в a[31] значение vaddq_s16(b[31], b[30])
1065 Записывает в out[0] значение a[0]
1066 Записывает в out[16] значение a[1]
1067 Записывает в out[8] значение a[2]
1068 Записывает в out[24] значение a[3]
1069 Записывает в out[4] значение a[4]
1070 Записывает в out[20] значение a[5]
1071 Записывает в out[12] значение a[6]
1072 Записывает в out[28] значение a[7]
1073 Записывает в out[2] значение a[8]
1074 Записывает в out[18] значение a[9]
1075 Записывает в out[10] значение a[10]
1076 Записывает в out[26] значение a[11]
1077 Записывает в out[6] значение a[12]
1078 Записывает в out[22] значение a[13]
1079 Записывает в out[14] значение a[14]
1080 Записывает в out[30] значение a[15]
1082 Вызывает butterfly_two_coeff(a[31], a[16], cospi_1_64, cospi_31_64, &out[1], &out[31])
1083 Вызывает butterfly_two_coeff(a[30], a[17], cospi_17_64, cospi_15_64, &out[17], &out[15])
1085 Вызывает butterfly_two_coeff(a[29], a[18], cospi_9_64, cospi_23_64, &out[9], &out[23])
1086 Вызывает butterfly_two_coeff(a[28], a[19], cospi_25_64, cospi_7_64, &out[25], &out[7])
1087 Вызывает butterfly_two_coeff(a[27], a[20], cospi_5_64, cospi_27_64, &out[5], &out[27])
1088 Вызывает butterfly_two_coeff(a[26], a[21], cospi_21_64, cospi_11_64, &out[21], &out[11])
1090 Вызывает butterfly_two_coeff(a[25], a[22], cospi_13_64, cospi_19_64, &out[13], &out[19])
1092 Вызывает butterfly_two_coeff(a[24], a[23], cospi_29_64, cospi_3_64, &out[29], &out[3])
```

<a id="sym-2048991"></a>

## store32x32_s32

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1109 · function

```
INLINE void store32x32_s32(tran_low_t * a,const int32x4_t * l1,const int32x4_t * r1,const int32x4_t * l2,const int32x4_t * r2,const int32x4_t * l3,const int32x4_t * r3,const int32x4_t * l4,const int32x4_t * r4)
```

AST · строки 1109–1126

```
1114 Объявляет — int i;
1115 Цикл — for (i = 0; i < 32; i++)
1116   Вызывает vst1q_s32(a, l1[i])
1117   Вызывает vst1q_s32(a + 4, r1[i])
1118   Вызывает vst1q_s32(a + 8, l2[i])
1119   Вызывает vst1q_s32(a + 12, r2[i])
1120   Вызывает vst1q_s32(a + 16, l3[i])
1121   Вызывает vst1q_s32(a + 20, r3[i])
1122   Вызывает vst1q_s32(a + 24, l4[i])
1123   Вызывает vst1q_s32(a + 28, r4[i])
1124   Обновляет a операцией += с 32
```

<a id="sym-2048992"></a>

## highbd_scale_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1128 · function

```
INLINE void highbd_scale_input(const int16x8_t * a,int32x4_t * left,int32x4_t * right)
```

AST · строки 1128–1196

```
1131 Записывает в left[0] значение vshll_n_s16(vget_low_s16(a[0]), 2)
1132 Записывает в left[1] значение vshll_n_s16(vget_low_s16(a[1]), 2)
1133 Записывает в left[2] значение vshll_n_s16(vget_low_s16(a[2]), 2)
1134 Записывает в left[3] значение vshll_n_s16(vget_low_s16(a[3]), 2)
1135 Записывает в left[4] значение vshll_n_s16(vget_low_s16(a[4]), 2)
1136 Записывает в left[5] значение vshll_n_s16(vget_low_s16(a[5]), 2)
1137 Записывает в left[6] значение vshll_n_s16(vget_low_s16(a[6]), 2)
1138 Записывает в left[7] значение vshll_n_s16(vget_low_s16(a[7]), 2)
1139 Записывает в left[8] значение vshll_n_s16(vget_low_s16(a[8]), 2)
1140 Записывает в left[9] значение vshll_n_s16(vget_low_s16(a[9]), 2)
1141 Записывает в left[10] значение vshll_n_s16(vget_low_s16(a[10]), 2)
1142 Записывает в left[11] значение vshll_n_s16(vget_low_s16(a[11]), 2)
1143 Записывает в left[12] значение vshll_n_s16(vget_low_s16(a[12]), 2)
1144 Записывает в left[13] значение vshll_n_s16(vget_low_s16(a[13]), 2)
1145 Записывает в left[14] значение vshll_n_s16(vget_low_s16(a[14]), 2)
1146 Записывает в left[15] значение vshll_n_s16(vget_low_s16(a[15]), 2)
1147 Записывает в left[16] значение vshll_n_s16(vget_low_s16(a[16]), 2)
1148 Записывает в left[17] значение vshll_n_s16(vget_low_s16(a[17]), 2)
1149 Записывает в left[18] значение vshll_n_s16(vget_low_s16(a[18]), 2)
1150 Записывает в left[19] значение vshll_n_s16(vget_low_s16(a[19]), 2)
1151 Записывает в left[20] значение vshll_n_s16(vget_low_s16(a[20]), 2)
1152 Записывает в left[21] значение vshll_n_s16(vget_low_s16(a[21]), 2)
1153 Записывает в left[22] значение vshll_n_s16(vget_low_s16(a[22]), 2)
1154 Записывает в left[23] значение vshll_n_s16(vget_low_s16(a[23]), 2)
1155 Записывает в left[24] значение vshll_n_s16(vget_low_s16(a[24]), 2)
1156 Записывает в left[25] значение vshll_n_s16(vget_low_s16(a[25]), 2)
1157 Записывает в left[26] значение vshll_n_s16(vget_low_s16(a[26]), 2)
1158 Записывает в left[27] значение vshll_n_s16(vget_low_s16(a[27]), 2)
1159 Записывает в left[28] значение vshll_n_s16(vget_low_s16(a[28]), 2)
1160 Записывает в left[29] значение vshll_n_s16(vget_low_s16(a[29]), 2)
1161 Записывает в left[30] значение vshll_n_s16(vget_low_s16(a[30]), 2)
1162 Записывает в left[31] значение vshll_n_s16(vget_low_s16(a[31]), 2)
1164 Записывает в right[0] значение vshll_n_s16(vget_high_s16(a[0]), 2)
1165 Записывает в right[1] значение vshll_n_s16(vget_high_s16(a[1]), 2)
1166 Записывает в right[2] значение vshll_n_s16(vget_high_s16(a[2]), 2)
1167 Записывает в right[3] значение vshll_n_s16(vget_high_s16(a[3]), 2)
1168 Записывает в right[4] значение vshll_n_s16(vget_high_s16(a[4]), 2)
1169 Записывает в right[5] значение vshll_n_s16(vget_high_s16(a[5]), 2)
1170 Записывает в right[6] значение vshll_n_s16(vget_high_s16(a[6]), 2)
1171 Записывает в right[7] значение vshll_n_s16(vget_high_s16(a[7]), 2)
1172 Записывает в right[8] значение vshll_n_s16(vget_high_s16(a[8]), 2)
1173 Записывает в right[9] значение vshll_n_s16(vget_high_s16(a[9]), 2)
1174 Записывает в right[10] значение vshll_n_s16(vget_high_s16(a[10]), 2)
1175 Записывает в right[11] значение vshll_n_s16(vget_high_s16(a[11]), 2)
1176 Записывает в right[12] значение vshll_n_s16(vget_high_s16(a[12]), 2)
1177 Записывает в right[13] значение vshll_n_s16(vget_high_s16(a[13]), 2)
1178 Записывает в right[14] значение vshll_n_s16(vget_high_s16(a[14]), 2)
1179 Записывает в right[15] значение vshll_n_s16(vget_high_s16(a[15]), 2)
1180 Записывает в right[16] значение vshll_n_s16(vget_high_s16(a[16]), 2)
1181 Записывает в right[17] значение vshll_n_s16(vget_high_s16(a[17]), 2)
1182 Записывает в right[18] значение vshll_n_s16(vget_high_s16(a[18]), 2)
1183 Записывает в right[19] значение vshll_n_s16(vget_high_s16(a[19]), 2)
1184 Записывает в right[20] значение vshll_n_s16(vget_high_s16(a[20]), 2)
1185 Записывает в right[21] значение vshll_n_s16(vget_high_s16(a[21]), 2)
1186 Записывает в right[22] значение vshll_n_s16(vget_high_s16(a[22]), 2)
1187 Записывает в right[23] значение vshll_n_s16(vget_high_s16(a[23]), 2)
1188 Записывает в right[24] значение vshll_n_s16(vget_high_s16(a[24]), 2)
1189 Записывает в right[25] значение vshll_n_s16(vget_high_s16(a[25]), 2)
1190 Записывает в right[26] значение vshll_n_s16(vget_high_s16(a[26]), 2)
1191 Записывает в right[27] значение vshll_n_s16(vget_high_s16(a[27]), 2)
1192 Записывает в right[28] значение vshll_n_s16(vget_high_s16(a[28]), 2)
1193 Записывает в right[29] значение vshll_n_s16(vget_high_s16(a[29]), 2)
1194 Записывает в right[30] значение vshll_n_s16(vget_high_s16(a[30]), 2)
1195 Записывает в right[31] значение vshll_n_s16(vget_high_s16(a[31]), 2)
```

<a id="sym-2048993"></a>

## highbd_cross_input

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1198 · function

```
INLINE void highbd_cross_input(const int32x4_t * a_left,int32x4_t * a_right,int32x4_t * b_left,int32x4_t * b_right)
```

AST · строки 1198–1270

```
1203 Записывает в b_left[0] значение vaddq_s32(a_left[0], a_left[31])
1204 Записывает в b_left[1] значение vaddq_s32(a_left[1], a_left[30])
1205 Записывает в b_left[2] значение vaddq_s32(a_left[2], a_left[29])
1206 Записывает в b_left[3] значение vaddq_s32(a_left[3], a_left[28])
1207 Записывает в b_left[4] значение vaddq_s32(a_left[4], a_left[27])
1208 Записывает в b_left[5] значение vaddq_s32(a_left[5], a_left[26])
1209 Записывает в b_left[6] значение vaddq_s32(a_left[6], a_left[25])
1210 Записывает в b_left[7] значение vaddq_s32(a_left[7], a_left[24])
1211 Записывает в b_left[8] значение vaddq_s32(a_left[8], a_left[23])
1212 Записывает в b_left[9] значение vaddq_s32(a_left[9], a_left[22])
1213 Записывает в b_left[10] значение vaddq_s32(a_left[10], a_left[21])
1214 Записывает в b_left[11] значение vaddq_s32(a_left[11], a_left[20])
1215 Записывает в b_left[12] значение vaddq_s32(a_left[12], a_left[19])
1216 Записывает в b_left[13] значение vaddq_s32(a_left[13], a_left[18])
1217 Записывает в b_left[14] значение vaddq_s32(a_left[14], a_left[17])
1218 Записывает в b_left[15] значение vaddq_s32(a_left[15], a_left[16])
1220 Записывает в b_right[0] значение vaddq_s32(a_right[0], a_right[31])
1221 Записывает в b_right[1] значение vaddq_s32(a_right[1], a_right[30])
1222 Записывает в b_right[2] значение vaddq_s32(a_right[2], a_right[29])
1223 Записывает в b_right[3] значение vaddq_s32(a_right[3], a_right[28])
1224 Записывает в b_right[4] значение vaddq_s32(a_right[4], a_right[27])
1225 Записывает в b_right[5] значение vaddq_s32(a_right[5], a_right[26])
1226 Записывает в b_right[6] значение vaddq_s32(a_right[6], a_right[25])
1227 Записывает в b_right[7] значение vaddq_s32(a_right[7], a_right[24])
1228 Записывает в b_right[8] значение vaddq_s32(a_right[8], a_right[23])
1229 Записывает в b_right[9] значение vaddq_s32(a_right[9], a_right[22])
1230 Записывает в b_right[10] значение vaddq_s32(a_right[10], a_right[21])
1231 Записывает в b_right[11] значение vaddq_s32(a_right[11], a_right[20])
1232 Записывает в b_right[12] значение vaddq_s32(a_right[12], a_right[19])
1233 Записывает в b_right[13] значение vaddq_s32(a_right[13], a_right[18])
1234 Записывает в b_right[14] значение vaddq_s32(a_right[14], a_right[17])
1235 Записывает в b_right[15] значение vaddq_s32(a_right[15], a_right[16])
1237 Записывает в b_left[16] значение vsubq_s32(a_left[15], a_left[16])
1238 Записывает в b_left[17] значение vsubq_s32(a_left[14], a_left[17])
1239 Записывает в b_left[18] значение vsubq_s32(a_left[13], a_left[18])
1240 Записывает в b_left[19] значение vsubq_s32(a_left[12], a_left[19])
1241 Записывает в b_left[20] значение vsubq_s32(a_left[11], a_left[20])
1242 Записывает в b_left[21] значение vsubq_s32(a_left[10], a_left[21])
1243 Записывает в b_left[22] значение vsubq_s32(a_left[9], a_left[22])
1244 Записывает в b_left[23] значение vsubq_s32(a_left[8], a_left[23])
1245 Записывает в b_left[24] значение vsubq_s32(a_left[7], a_left[24])
1246 Записывает в b_left[25] значение vsubq_s32(a_left[6], a_left[25])
1247 Записывает в b_left[26] значение vsubq_s32(a_left[5], a_left[26])
1248 Записывает в b_left[27] значение vsubq_s32(a_left[4], a_left[27])
1249 Записывает в b_left[28] значение vsubq_s32(a_left[3], a_left[28])
1250 Записывает в b_left[29] значение vsubq_s32(a_left[2], a_left[29])
1251 Записывает в b_left[30] значение vsubq_s32(a_left[1], a_left[30])
1252 Записывает в b_left[31] значение vsubq_s32(a_left[0], a_left[31])
1254 Записывает в b_right[16] значение vsubq_s32(a_right[15], a_right[16])
1255 Записывает в b_right[17] значение vsubq_s32(a_right[14], a_right[17])
1256 Записывает в b_right[18] значение vsubq_s32(a_right[13], a_right[18])
1257 Записывает в b_right[19] значение vsubq_s32(a_right[12], a_right[19])
1258 Записывает в b_right[20] значение vsubq_s32(a_right[11], a_right[20])
1259 Записывает в b_right[21] значение vsubq_s32(a_right[10], a_right[21])
1260 Записывает в b_right[22] значение vsubq_s32(a_right[9], a_right[22])
1261 Записывает в b_right[23] значение vsubq_s32(a_right[8], a_right[23])
1262 Записывает в b_right[24] значение vsubq_s32(a_right[7], a_right[24])
1263 Записывает в b_right[25] значение vsubq_s32(a_right[6], a_right[25])
1264 Записывает в b_right[26] значение vsubq_s32(a_right[5], a_right[26])
1265 Записывает в b_right[27] значение vsubq_s32(a_right[4], a_right[27])
1266 Записывает в b_right[28] значение vsubq_s32(a_right[3], a_right[28])
1267 Записывает в b_right[29] значение vsubq_s32(a_right[2], a_right[29])
1268 Записывает в b_right[30] значение vsubq_s32(a_right[1], a_right[30])
1269 Записывает в b_right[31] значение vsubq_s32(a_right[0], a_right[31])
```

<a id="sym-2048994"></a>

## highbd_partial_add_round_shift

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1272 · function

```
INLINE void highbd_partial_add_round_shift(int32x4_t * left,int32x4_t * right)
```

AST · строки 1272–1342

```
1277 Записывает в left[0] значение add_round_shift_s32(left[0])
1278 Записывает в left[1] значение add_round_shift_s32(left[1])
1279 Записывает в left[2] значение add_round_shift_s32(left[2])
1280 Записывает в left[3] значение add_round_shift_s32(left[3])
1281 Записывает в left[4] значение add_round_shift_s32(left[4])
1282 Записывает в left[5] значение add_round_shift_s32(left[5])
1283 Записывает в left[6] значение add_round_shift_s32(left[6])
1284 Записывает в left[7] значение add_round_shift_s32(left[7])
1285 Записывает в left[8] значение add_round_shift_s32(left[8])
1286 Записывает в left[9] значение add_round_shift_s32(left[9])
1287 Записывает в left[10] значение add_round_shift_s32(left[10])
1288 Записывает в left[11] значение add_round_shift_s32(left[11])
1289 Записывает в left[12] значение add_round_shift_s32(left[12])
1290 Записывает в left[13] значение add_round_shift_s32(left[13])
1291 Записывает в left[14] значение add_round_shift_s32(left[14])
1292 Записывает в left[15] значение add_round_shift_s32(left[15])
1293 Записывает в left[16] значение add_round_shift_s32(left[16])
1294 Записывает в left[17] значение add_round_shift_s32(left[17])
1295 Записывает в left[18] значение add_round_shift_s32(left[18])
1296 Записывает в left[19] значение add_round_shift_s32(left[19])
1297 Записывает в left[20] значение add_round_shift_s32(left[20])
1298 Записывает в left[21] значение add_round_shift_s32(left[21])
1299 Записывает в left[22] значение add_round_shift_s32(left[22])
1300 Записывает в left[23] значение add_round_shift_s32(left[23])
1301 Записывает в left[24] значение add_round_shift_s32(left[24])
1302 Записывает в left[25] значение add_round_shift_s32(left[25])
1303 Записывает в left[26] значение add_round_shift_s32(left[26])
1304 Записывает в left[27] значение add_round_shift_s32(left[27])
1305 Записывает в left[28] значение add_round_shift_s32(left[28])
1306 Записывает в left[29] значение add_round_shift_s32(left[29])
1307 Записывает в left[30] значение add_round_shift_s32(left[30])
1308 Записывает в left[31] значение add_round_shift_s32(left[31])
1310 Записывает в right[0] значение add_round_shift_s32(right[0])
1311 Записывает в right[1] значение add_round_shift_s32(right[1])
1312 Записывает в right[2] значение add_round_shift_s32(right[2])
1313 Записывает в right[3] значение add_round_shift_s32(right[3])
1314 Записывает в right[4] значение add_round_shift_s32(right[4])
1315 Записывает в right[5] значение add_round_shift_s32(right[5])
1316 Записывает в right[6] значение add_round_shift_s32(right[6])
1317 Записывает в right[7] значение add_round_shift_s32(right[7])
1318 Записывает в right[8] значение add_round_shift_s32(right[8])
1319 Записывает в right[9] значение add_round_shift_s32(right[9])
1320 Записывает в right[10] значение add_round_shift_s32(right[10])
1321 Записывает в right[11] значение add_round_shift_s32(right[11])
1322 Записывает в right[12] значение add_round_shift_s32(right[12])
1323 Записывает в right[13] значение add_round_shift_s32(right[13])
1324 Записывает в right[14] значение add_round_shift_s32(right[14])
1325 Записывает в right[15] значение add_round_shift_s32(right[15])
1326 Записывает в right[16] значение add_round_shift_s32(right[16])
1327 Записывает в right[17] значение add_round_shift_s32(right[17])
1328 Записывает в right[18] значение add_round_shift_s32(right[18])
1329 Записывает в right[19] значение add_round_shift_s32(right[19])
1330 Записывает в right[20] значение add_round_shift_s32(right[20])
1331 Записывает в right[21] значение add_round_shift_s32(right[21])
1332 Записывает в right[22] значение add_round_shift_s32(right[22])
1333 Записывает в right[23] значение add_round_shift_s32(right[23])
1334 Записывает в right[24] значение add_round_shift_s32(right[24])
1335 Записывает в right[25] значение add_round_shift_s32(right[25])
1336 Записывает в right[26] значение add_round_shift_s32(right[26])
1337 Записывает в right[27] значение add_round_shift_s32(right[27])
1338 Записывает в right[28] значение add_round_shift_s32(right[28])
1339 Записывает в right[29] значение add_round_shift_s32(right[29])
1340 Записывает в right[30] значение add_round_shift_s32(right[30])
1341 Записывает в right[31] значение add_round_shift_s32(right[31])
```

<a id="sym-2048995"></a>

## highbd_partial_sub_round_shift

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1344 · function

```
INLINE void highbd_partial_sub_round_shift(int32x4_t * left,int32x4_t * right)
```

AST · строки 1344–1414

```
1349 Записывает в left[0] значение sub_round_shift_s32(left[0])
1350 Записывает в left[1] значение sub_round_shift_s32(left[1])
1351 Записывает в left[2] значение sub_round_shift_s32(left[2])
1352 Записывает в left[3] значение sub_round_shift_s32(left[3])
1353 Записывает в left[4] значение sub_round_shift_s32(left[4])
1354 Записывает в left[5] значение sub_round_shift_s32(left[5])
1355 Записывает в left[6] значение sub_round_shift_s32(left[6])
1356 Записывает в left[7] значение sub_round_shift_s32(left[7])
1357 Записывает в left[8] значение sub_round_shift_s32(left[8])
1358 Записывает в left[9] значение sub_round_shift_s32(left[9])
1359 Записывает в left[10] значение sub_round_shift_s32(left[10])
1360 Записывает в left[11] значение sub_round_shift_s32(left[11])
1361 Записывает в left[12] значение sub_round_shift_s32(left[12])
1362 Записывает в left[13] значение sub_round_shift_s32(left[13])
1363 Записывает в left[14] значение sub_round_shift_s32(left[14])
1364 Записывает в left[15] значение sub_round_shift_s32(left[15])
1365 Записывает в left[16] значение sub_round_shift_s32(left[16])
1366 Записывает в left[17] значение sub_round_shift_s32(left[17])
1367 Записывает в left[18] значение sub_round_shift_s32(left[18])
1368 Записывает в left[19] значение sub_round_shift_s32(left[19])
1369 Записывает в left[20] значение sub_round_shift_s32(left[20])
1370 Записывает в left[21] значение sub_round_shift_s32(left[21])
1371 Записывает в left[22] значение sub_round_shift_s32(left[22])
1372 Записывает в left[23] значение sub_round_shift_s32(left[23])
1373 Записывает в left[24] значение sub_round_shift_s32(left[24])
1374 Записывает в left[25] значение sub_round_shift_s32(left[25])
1375 Записывает в left[26] значение sub_round_shift_s32(left[26])
1376 Записывает в left[27] значение sub_round_shift_s32(left[27])
1377 Записывает в left[28] значение sub_round_shift_s32(left[28])
1378 Записывает в left[29] значение sub_round_shift_s32(left[29])
1379 Записывает в left[30] значение sub_round_shift_s32(left[30])
1380 Записывает в left[31] значение sub_round_shift_s32(left[31])
1382 Записывает в right[0] значение sub_round_shift_s32(right[0])
1383 Записывает в right[1] значение sub_round_shift_s32(right[1])
1384 Записывает в right[2] значение sub_round_shift_s32(right[2])
1385 Записывает в right[3] значение sub_round_shift_s32(right[3])
1386 Записывает в right[4] значение sub_round_shift_s32(right[4])
1387 Записывает в right[5] значение sub_round_shift_s32(right[5])
1388 Записывает в right[6] значение sub_round_shift_s32(right[6])
1389 Записывает в right[7] значение sub_round_shift_s32(right[7])
1390 Записывает в right[8] значение sub_round_shift_s32(right[8])
1391 Записывает в right[9] значение sub_round_shift_s32(right[9])
1392 Записывает в right[10] значение sub_round_shift_s32(right[10])
1393 Записывает в right[11] значение sub_round_shift_s32(right[11])
1394 Записывает в right[12] значение sub_round_shift_s32(right[12])
1395 Записывает в right[13] значение sub_round_shift_s32(right[13])
1396 Записывает в right[14] значение sub_round_shift_s32(right[14])
1397 Записывает в right[15] значение sub_round_shift_s32(right[15])
1398 Записывает в right[16] значение sub_round_shift_s32(right[16])
1399 Записывает в right[17] значение sub_round_shift_s32(right[17])
1400 Записывает в right[18] значение sub_round_shift_s32(right[18])
1401 Записывает в right[19] значение sub_round_shift_s32(right[19])
1402 Записывает в right[20] значение sub_round_shift_s32(right[20])
1403 Записывает в right[21] значение sub_round_shift_s32(right[21])
1404 Записывает в right[22] значение sub_round_shift_s32(right[22])
1405 Записывает в right[23] значение sub_round_shift_s32(right[23])
1406 Записывает в right[24] значение sub_round_shift_s32(right[24])
1407 Записывает в right[25] значение sub_round_shift_s32(right[25])
1408 Записывает в right[26] значение sub_round_shift_s32(right[26])
1409 Записывает в right[27] значение sub_round_shift_s32(right[27])
1410 Записывает в right[28] значение sub_round_shift_s32(right[28])
1411 Записывает в right[29] значение sub_round_shift_s32(right[29])
1412 Записывает в right[30] значение sub_round_shift_s32(right[30])
1413 Записывает в right[31] значение sub_round_shift_s32(right[31])
```

<a id="sym-2048996"></a>

## highbd_dct8x32_body_first_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1416 · function

```
INLINE void highbd_dct8x32_body_first_pass(int32x4_t * left,int32x4_t * right)
```

AST · строки 1416–1917

```
1418 Объявляет — int32x4_t al[32], ar[32];
1419 Объявляет — int32x4_t bl[32], br[32];
1425 Записывает в al[0] значение vaddq_s32(left[0], left[15])
1426 Записывает в ar[0] значение vaddq_s32(right[0], right[15])
1427 Записывает в al[1] значение vaddq_s32(left[1], left[14])
1428 Записывает в ar[1] значение vaddq_s32(right[1], right[14])
1429 Записывает в al[2] значение vaddq_s32(left[2], left[13])
1430 Записывает в ar[2] значение vaddq_s32(right[2], right[13])
1431 Записывает в al[3] значение vaddq_s32(left[3], left[12])
1432 Записывает в ar[3] значение vaddq_s32(right[3], right[12])
1433 Записывает в al[4] значение vaddq_s32(left[4], left[11])
1434 Записывает в ar[4] значение vaddq_s32(right[4], right[11])
1435 Записывает в al[5] значение vaddq_s32(left[5], left[10])
1436 Записывает в ar[5] значение vaddq_s32(right[5], right[10])
1437 Записывает в al[6] значение vaddq_s32(left[6], left[9])
1438 Записывает в ar[6] значение vaddq_s32(right[6], right[9])
1439 Записывает в al[7] значение vaddq_s32(left[7], left[8])
1440 Записывает в ar[7] значение vaddq_s32(right[7], right[8])
1442 Записывает в al[8] значение vsubq_s32(left[7], left[8])
1443 Записывает в ar[8] значение vsubq_s32(right[7], right[8])
1444 Записывает в al[9] значение vsubq_s32(left[6], left[9])
1445 Записывает в ar[9] значение vsubq_s32(right[6], right[9])
1446 Записывает в al[10] значение vsubq_s32(left[5], left[10])
1447 Записывает в ar[10] значение vsubq_s32(right[5], right[10])
1448 Записывает в al[11] значение vsubq_s32(left[4], left[11])
1449 Записывает в ar[11] значение vsubq_s32(right[4], right[11])
1450 Записывает в al[12] значение vsubq_s32(left[3], left[12])
1451 Записывает в ar[12] значение vsubq_s32(right[3], right[12])
1452 Записывает в al[13] значение vsubq_s32(left[2], left[13])
1453 Записывает в ar[13] значение vsubq_s32(right[2], right[13])
1454 Записывает в al[14] значение vsubq_s32(left[1], left[14])
1455 Записывает в ar[14] значение vsubq_s32(right[1], right[14])
1456 Записывает в al[15] значение vsubq_s32(left[0], left[15])
1457 Записывает в ar[15] значение vsubq_s32(right[0], right[15])
1459 Записывает в al[16] значение left[16]
1460 Записывает в ar[16] значение right[16]
1461 Записывает в al[17] значение left[17]
1462 Записывает в ar[17] значение right[17]
1463 Записывает в al[18] значение left[18]
1464 Записывает в ar[18] значение right[18]
1465 Записывает в al[19] значение left[19]
1466 Записывает в ar[19] значение right[19]
1468 Вызывает butterfly_one_coeff_s32_fast(left[27], right[27], left[20], right[20], cospi_16_64, &al[27], &ar[27], &al[20], &ar[20])
1470 Вызывает butterfly_one_coeff_s32_fast(left[26], right[26], left[21], right[21], cospi_16_64, &al[26], &ar[26], &al[21], &ar[21])
1472 Вызывает butterfly_one_coeff_s32_fast(left[25], right[25], left[22], right[22], cospi_16_64, &al[25], &ar[25], &al[22], &ar[22])
1474 Вызывает butterfly_one_coeff_s32_fast(left[24], right[24], left[23], right[23], cospi_16_64, &al[24], &ar[24], &al[23], &ar[23])
1477 Записывает в al[28] значение left[28]
1478 Записывает в ar[28] значение right[28]
1479 Записывает в al[29] значение left[29]
1480 Записывает в ar[29] значение right[29]
1481 Записывает в al[30] значение left[30]
1482 Записывает в ar[30] значение right[30]
1483 Записывает в al[31] значение left[31]
1484 Записывает в ar[31] значение right[31]
1487 Записывает в bl[0] значение vaddq_s32(al[0], al[7])
1488 Записывает в br[0] значение vaddq_s32(ar[0], ar[7])
1489 Записывает в bl[1] значение vaddq_s32(al[1], al[6])
1490 Записывает в br[1] значение vaddq_s32(ar[1], ar[6])
1491 Записывает в bl[2] значение vaddq_s32(al[2], al[5])
1492 Записывает в br[2] значение vaddq_s32(ar[2], ar[5])
1493 Записывает в bl[3] значение vaddq_s32(al[3], al[4])
1494 Записывает в br[3] значение vaddq_s32(ar[3], ar[4])
1496 Записывает в bl[4] значение vsubq_s32(al[3], al[4])
1497 Записывает в br[4] значение vsubq_s32(ar[3], ar[4])
1498 Записывает в bl[5] значение vsubq_s32(al[2], al[5])
1499 Записывает в br[5] значение vsubq_s32(ar[2], ar[5])
1500 Записывает в bl[6] значение vsubq_s32(al[1], al[6])
1501 Записывает в br[6] значение vsubq_s32(ar[1], ar[6])
1502 Записывает в bl[7] значение vsubq_s32(al[0], al[7])
1503 Записывает в br[7] значение vsubq_s32(ar[0], ar[7])
1505 Записывает в bl[8] значение al[8]
1506 Записывает в br[8] значение ar[8]
1507 Записывает в bl[9] значение al[9]
1508 Записывает в br[9] значение ar[9]
1510 Вызывает butterfly_one_coeff_s32_fast(al[13], ar[13], al[10], ar[10], cospi_16_64, &bl[13], &br[13], &bl[10], &br[10])
1512 Вызывает butterfly_one_coeff_s32_fast(al[12], ar[12], al[11], ar[11], cospi_16_64, &bl[12], &br[12], &bl[11], &br[11])
1515 Записывает в bl[14] значение al[14]
1516 Записывает в br[14] значение ar[14]
1517 Записывает в bl[15] значение al[15]
1518 Записывает в br[15] значение ar[15]
1520 Записывает в bl[16] значение vaddq_s32(left[16], al[23])
1521 Записывает в br[16] значение vaddq_s32(right[16], ar[23])
1522 Записывает в bl[17] значение vaddq_s32(left[17], al[22])
1523 Записывает в br[17] значение vaddq_s32(right[17], ar[22])
1524 Записывает в bl[18] значение vaddq_s32(left[18], al[21])
1525 Записывает в br[18] значение vaddq_s32(right[18], ar[21])
1526 Записывает в bl[19] значение vaddq_s32(left[19], al[20])
1527 Записывает в br[19] значение vaddq_s32(right[19], ar[20])
1529 Записывает в bl[20] значение vsubq_s32(left[19], al[20])
1530 Записывает в br[20] значение vsubq_s32(right[19], ar[20])
1531 Записывает в bl[21] значение vsubq_s32(left[18], al[21])
1532 Записывает в br[21] значение vsubq_s32(right[18], ar[21])
1533 Записывает в bl[22] значение vsubq_s32(left[17], al[22])
1534 Записывает в br[22] значение vsubq_s32(right[17], ar[22])
1535 Записывает в bl[23] значение vsubq_s32(left[16], al[23])
1536 Записывает в br[23] значение vsubq_s32(right[16], ar[23])
1538 Записывает в bl[24] значение vsubq_s32(left[31], al[24])
1539 Записывает в br[24] значение vsubq_s32(right[31], ar[24])
1540 Записывает в bl[25] значение vsubq_s32(left[30], al[25])
1541 Записывает в br[25] значение vsubq_s32(right[30], ar[25])
1542 Записывает в bl[26] значение vsubq_s32(left[29], al[26])
1543 Записывает в br[26] значение vsubq_s32(right[29], ar[26])
1544 Записывает в bl[27] значение vsubq_s32(left[28], al[27])
1545 Записывает в br[27] значение vsubq_s32(right[28], ar[27])
1547 Записывает в bl[28] значение vaddq_s32(left[28], al[27])
1548 Записывает в br[28] значение vaddq_s32(right[28], ar[27])
1549 Записывает в bl[29] значение vaddq_s32(left[29], al[26])
1550 Записывает в br[29] значение vaddq_s32(right[29], ar[26])
1551 Записывает в bl[30] значение vaddq_s32(left[30], al[25])
1552 Записывает в br[30] значение vaddq_s32(right[30], ar[25])
1553 Записывает в bl[31] значение vaddq_s32(left[31], al[24])
1554 Записывает в br[31] значение vaddq_s32(right[31], ar[24])
1557 Записывает в al[0] значение vaddq_s32(bl[0], bl[3])
1558 Записывает в ar[0] значение vaddq_s32(br[0], br[3])
1559 Записывает в al[1] значение vaddq_s32(bl[1], bl[2])
1560 Записывает в ar[1] значение vaddq_s32(br[1], br[2])
1561 Записывает в al[2] значение vsubq_s32(bl[1], bl[2])
1562 Записывает в ar[2] значение vsubq_s32(br[1], br[2])
1563 Записывает в al[3] значение vsubq_s32(bl[0], bl[3])
1564 Записывает в ar[3] значение vsubq_s32(br[0], br[3])
1566 Записывает в al[4] значение bl[4]
1567 Записывает в ar[4] значение br[4]
1569 Вызывает butterfly_one_coeff_s32_fast(bl[6], br[6], bl[5], br[5], cospi_16_64, &al[6], &ar[6], &al[5], &ar[5])
1572 Записывает в al[7] значение bl[7]
1573 Записывает в ar[7] значение br[7]
1575 Записывает в al[8] значение vaddq_s32(bl[8], bl[11])
1576 Записывает в ar[8] значение vaddq_s32(br[8], br[11])
1577 Записывает в al[9] значение vaddq_s32(bl[9], bl[10])
1578 Записывает в ar[9] значение vaddq_s32(br[9], br[10])
1579 Записывает в al[10] значение vsubq_s32(bl[9], bl[10])
1580 Записывает в ar[10] значение vsubq_s32(br[9], br[10])
1581 Записывает в al[11] значение vsubq_s32(bl[8], bl[11])
1582 Записывает в ar[11] значение vsubq_s32(br[8], br[11])
1583 Записывает в al[12] значение vsubq_s32(bl[15], bl[12])
1584 Записывает в ar[12] значение vsubq_s32(br[15], br[12])
1585 Записывает в al[13] значение vsubq_s32(bl[14], bl[13])
1586 Записывает в ar[13] значение vsubq_s32(br[14], br[13])
1587 Записывает в al[14] значение vaddq_s32(bl[14], bl[13])
1588 Записывает в ar[14] значение vaddq_s32(br[14], br[13])
1589 Записывает в al[15] значение vaddq_s32(bl[15], bl[12])
1590 Записывает в ar[15] значение vaddq_s32(br[15], br[12])
1592 Записывает в al[16] значение bl[16]
1593 Записывает в ar[16] значение br[16]
1594 Записывает в al[17] значение bl[17]
1595 Записывает в ar[17] значение br[17]
1597 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_8_64, cospi_24_64, &al[29], &ar[29], &al[18], &ar[18])
1600 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[28], br[28], bl[19], br[19], cospi_8_64, cospi_24_64, &al[28], &ar[28], &al[19], &ar[19])
1603 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[27], br[27], bl[20], br[20], cospi_24_64, -cospi_8_64, &al[27], &ar[27], &al[20], &ar[20])
1606 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_24_64, -cospi_8_64, &al[26], &ar[26], &al[21], &ar[21])
1610 Записывает в al[22] значение bl[22]
1611 Записывает в ar[22] значение br[22]
1612 Записывает в al[23] значение bl[23]
1613 Записывает в ar[23] значение br[23]
1614 Записывает в al[24] значение bl[24]
1615 Записывает в ar[24] значение br[24]
1616 Записывает в al[25] значение bl[25]
1617 Записывает в ar[25] значение br[25]
1619 Записывает в al[30] значение bl[30]
1620 Записывает в ar[30] значение br[30]
1621 Записывает в al[31] значение bl[31]
1622 Записывает в ar[31] значение br[31]
1625 Вызывает butterfly_one_coeff_s32_fast(al[0], ar[0], al[1], ar[1], cospi_16_64, &bl[0], &br[0], &bl[1], &br[1])
1627 Вызывает butterfly_two_coeff_s32_s64_narrow(al[3], ar[3], al[2], ar[2], cospi_8_64, cospi_24_64, &bl[2], &br[2], &bl[3], &br[3])
1631 Записывает в bl[4] значение vaddq_s32(al[4], al[5])
1632 Записывает в br[4] значение vaddq_s32(ar[4], ar[5])
1633 Записывает в bl[5] значение vsubq_s32(al[4], al[5])
1634 Записывает в br[5] значение vsubq_s32(ar[4], ar[5])
1635 Записывает в bl[6] значение vsubq_s32(al[7], al[6])
1636 Записывает в br[6] значение vsubq_s32(ar[7], ar[6])
1637 Записывает в bl[7] значение vaddq_s32(al[7], al[6])
1638 Записывает в br[7] значение vaddq_s32(ar[7], ar[6])
1640 Записывает в bl[8] значение al[8]
1641 Записывает в br[8] значение ar[8]
1643 Вызывает butterfly_two_coeff_s32_s64_narrow(al[14], ar[14], al[9], ar[9], cospi_8_64, cospi_24_64, &bl[14], &br[14], &bl[9], &br[9])
1646 Вызывает butterfly_two_coeff_s32_s64_narrow(al[13], ar[13], al[10], ar[10], cospi_24_64, -cospi_8_64, &bl[13], &br[13], &bl[10], &br[10])
1650 Записывает в bl[11] значение al[11]
1651 Записывает в br[11] значение ar[11]
1652 Записывает в bl[12] значение al[12]
1653 Записывает в br[12] значение ar[12]
1655 Записывает в bl[15] значение al[15]
1656 Записывает в br[15] значение ar[15]
1658 Записывает в bl[16] значение vaddq_s32(al[19], al[16])
1659 Записывает в br[16] значение vaddq_s32(ar[19], ar[16])
1660 Записывает в bl[17] значение vaddq_s32(al[18], al[17])
1661 Записывает в br[17] значение vaddq_s32(ar[18], ar[17])
1662 Записывает в bl[18] значение vsubq_s32(al[17], al[18])
1663 Записывает в br[18] значение vsubq_s32(ar[17], ar[18])
1664 Записывает в bl[19] значение vsubq_s32(al[16], al[19])
1665 Записывает в br[19] значение vsubq_s32(ar[16], ar[19])
1666 Записывает в bl[20] значение vsubq_s32(al[23], al[20])
1667 Записывает в br[20] значение vsubq_s32(ar[23], ar[20])
1668 Записывает в bl[21] значение vsubq_s32(al[22], al[21])
1669 Записывает в br[21] значение vsubq_s32(ar[22], ar[21])
1670 Записывает в bl[22] значение vaddq_s32(al[21], al[22])
1671 Записывает в br[22] значение vaddq_s32(ar[21], ar[22])
1672 Записывает в bl[23] значение vaddq_s32(al[20], al[23])
1673 Записывает в br[23] значение vaddq_s32(ar[20], ar[23])
1674 Записывает в bl[24] значение vaddq_s32(al[27], al[24])
1675 Записывает в br[24] значение vaddq_s32(ar[27], ar[24])
1676 Записывает в bl[25] значение vaddq_s32(al[26], al[25])
1677 Записывает в br[25] значение vaddq_s32(ar[26], ar[25])
1678 Записывает в bl[26] значение vsubq_s32(al[25], al[26])
1679 Записывает в br[26] значение vsubq_s32(ar[25], ar[26])
1680 Записывает в bl[27] значение vsubq_s32(al[24], al[27])
1681 Записывает в br[27] значение vsubq_s32(ar[24], ar[27])
1682 Записывает в bl[28] значение vsubq_s32(al[31], al[28])
1683 Записывает в br[28] значение vsubq_s32(ar[31], ar[28])
1684 Записывает в bl[29] значение vsubq_s32(al[30], al[29])
1685 Записывает в br[29] значение vsubq_s32(ar[30], ar[29])
1686 Записывает в bl[30] значение vaddq_s32(al[29], al[30])
1687 Записывает в br[30] значение vaddq_s32(ar[29], ar[30])
1688 Записывает в bl[31] значение vaddq_s32(al[28], al[31])
1689 Записывает в br[31] значение vaddq_s32(ar[28], ar[31])
1692 Записывает в al[0] значение bl[0]
1693 Записывает в ar[0] значение br[0]
1694 Записывает в al[1] значение bl[1]
1695 Записывает в ar[1] значение br[1]
1696 Записывает в al[2] значение bl[2]
1697 Записывает в ar[2] значение br[2]
1698 Записывает в al[3] значение bl[3]
1699 Записывает в ar[3] значение br[3]
1701 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[7], br[7], bl[4], br[4], cospi_4_64, cospi_28_64, &al[4], &ar[4], &al[7], &ar[7])
1704 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[6], br[6], bl[5], br[5], cospi_20_64, cospi_12_64, &al[5], &ar[5], &al[6], &ar[6])
1708 Записывает в al[8] значение vaddq_s32(bl[8], bl[9])
1709 Записывает в ar[8] значение vaddq_s32(br[8], br[9])
1710 Записывает в al[9] значение vsubq_s32(bl[8], bl[9])
1711 Записывает в ar[9] значение vsubq_s32(br[8], br[9])
1712 Записывает в al[10] значение vsubq_s32(bl[11], bl[10])
1713 Записывает в ar[10] значение vsubq_s32(br[11], br[10])
1714 Записывает в al[11] значение vaddq_s32(bl[11], bl[10])
1715 Записывает в ar[11] значение vaddq_s32(br[11], br[10])
1716 Записывает в al[12] значение vaddq_s32(bl[12], bl[13])
1717 Записывает в ar[12] значение vaddq_s32(br[12], br[13])
1718 Записывает в al[13] значение vsubq_s32(bl[12], bl[13])
1719 Записывает в ar[13] значение vsubq_s32(br[12], br[13])
1720 Записывает в al[14] значение vsubq_s32(bl[15], bl[14])
1721 Записывает в ar[14] значение vsubq_s32(br[15], br[14])
1722 Записывает в al[15] значение vaddq_s32(bl[15], bl[14])
1723 Записывает в ar[15] значение vaddq_s32(br[15], br[14])
1725 Записывает в al[16] значение bl[16]
1726 Записывает в ar[16] значение br[16]
1727 Записывает в al[19] значение bl[19]
1728 Записывает в ar[19] значение br[19]
1729 Записывает в al[20] значение bl[20]
1730 Записывает в ar[20] значение br[20]
1731 Записывает в al[23] значение bl[23]
1732 Записывает в ar[23] значение br[23]
1733 Записывает в al[24] значение bl[24]
1734 Записывает в ar[24] значение br[24]
1735 Записывает в al[27] значение bl[27]
1736 Записывает в ar[27] значение br[27]
1737 Записывает в al[28] значение bl[28]
1738 Записывает в ar[28] значение br[28]
1739 Записывает в al[31] значение bl[31]
1740 Записывает в ar[31] значение br[31]
1742 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[30], br[30], bl[17], br[17], cospi_4_64, cospi_28_64, &al[30], &ar[30], &al[17], &ar[17])
1745 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_28_64, -cospi_4_64, &al[29], &ar[29], &al[18], &ar[18])
1748 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_20_64, cospi_12_64, &al[26], &ar[26], &al[21], &ar[21])
1751 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[25], br[25], bl[22], br[22], cospi_12_64, -cospi_20_64, &al[25], &ar[25], &al[22], &ar[22])
1756 Записывает в bl[0] значение al[0]
1757 Записывает в br[0] значение ar[0]
1758 Записывает в bl[1] значение al[1]
1759 Записывает в br[1] значение ar[1]
1760 Записывает в bl[2] значение al[2]
1761 Записывает в br[2] значение ar[2]
1762 Записывает в bl[3] значение al[3]
1763 Записывает в br[3] значение ar[3]
1764 Записывает в bl[4] значение al[4]
1765 Записывает в br[4] значение ar[4]
1766 Записывает в bl[5] значение al[5]
1767 Записывает в br[5] значение ar[5]
1768 Записывает в bl[6] значение al[6]
1769 Записывает в br[6] значение ar[6]
1770 Записывает в bl[7] значение al[7]
1771 Записывает в br[7] значение ar[7]
1773 Вызывает butterfly_two_coeff_s32_s64_narrow(al[15], ar[15], al[8], ar[8], cospi_2_64, cospi_30_64, &bl[8], &br[8], &bl[15], &br[15])
1776 Вызывает butterfly_two_coeff_s32_s64_narrow(al[14], ar[14], al[9], ar[9], cospi_18_64, cospi_14_64, &bl[9], &br[9], &bl[14], &br[14])
1779 Вызывает butterfly_two_coeff_s32_s64_narrow(al[13], ar[13], al[10], ar[10], cospi_10_64, cospi_22_64, &bl[10], &br[10], &bl[13], &br[13])
1782 Вызывает butterfly_two_coeff_s32_s64_narrow(al[12], ar[12], al[11], ar[11], cospi_26_64, cospi_6_64, &bl[11], &br[11], &bl[12], &br[12])
1786 Записывает в bl[16] значение vaddq_s32(al[16], al[17])
1787 Записывает в br[16] значение vaddq_s32(ar[16], ar[17])
1788 Записывает в bl[17] значение vsubq_s32(al[16], al[17])
1789 Записывает в br[17] значение vsubq_s32(ar[16], ar[17])
1790 Записывает в bl[18] значение vsubq_s32(al[19], al[18])
1791 Записывает в br[18] значение vsubq_s32(ar[19], ar[18])
1792 Записывает в bl[19] значение vaddq_s32(al[19], al[18])
1793 Записывает в br[19] значение vaddq_s32(ar[19], ar[18])
1794 Записывает в bl[20] значение vaddq_s32(al[20], al[21])
1795 Записывает в br[20] значение vaddq_s32(ar[20], ar[21])
1796 Записывает в bl[21] значение vsubq_s32(al[20], al[21])
1797 Записывает в br[21] значение vsubq_s32(ar[20], ar[21])
1798 Записывает в bl[22] значение vsubq_s32(al[23], al[22])
1799 Записывает в br[22] значение vsubq_s32(ar[23], ar[22])
1800 Записывает в bl[23] значение vaddq_s32(al[23], al[22])
1801 Записывает в br[23] значение vaddq_s32(ar[23], ar[22])
1802 Записывает в bl[24] значение vaddq_s32(al[24], al[25])
1803 Записывает в br[24] значение vaddq_s32(ar[24], ar[25])
1804 Записывает в bl[25] значение vsubq_s32(al[24], al[25])
1805 Записывает в br[25] значение vsubq_s32(ar[24], ar[25])
1806 Записывает в bl[26] значение vsubq_s32(al[27], al[26])
1807 Записывает в br[26] значение vsubq_s32(ar[27], ar[26])
1808 Записывает в bl[27] значение vaddq_s32(al[27], al[26])
1809 Записывает в br[27] значение vaddq_s32(ar[27], ar[26])
1810 Записывает в bl[28] значение vaddq_s32(al[28], al[29])
1811 Записывает в br[28] значение vaddq_s32(ar[28], ar[29])
1812 Записывает в bl[29] значение vsubq_s32(al[28], al[29])
1813 Записывает в br[29] значение vsubq_s32(ar[28], ar[29])
1814 Записывает в bl[30] значение vsubq_s32(al[31], al[30])
1815 Записывает в br[30] значение vsubq_s32(ar[31], ar[30])
1816 Записывает в bl[31] значение vaddq_s32(al[31], al[30])
1817 Записывает в br[31] значение vaddq_s32(ar[31], ar[30])
1821 Записывает в left[0] значение bl[0]
1822 Записывает в right[0] значение br[0]
1823 Записывает в left[16] значение bl[1]
1824 Записывает в right[16] значение br[1]
1825 Записывает в left[8] значение bl[2]
1826 Записывает в right[8] значение br[2]
1827 Записывает в left[24] значение bl[3]
1828 Записывает в right[24] значение br[3]
1829 Записывает в left[4] значение bl[4]
1830 Записывает в right[4] значение br[4]
1831 Записывает в left[20] значение bl[5]
1832 Записывает в right[20] значение br[5]
1833 Записывает в left[12] значение bl[6]
1834 Записывает в right[12] значение br[6]
1835 Записывает в left[28] значение bl[7]
1836 Записывает в right[28] значение br[7]
1837 Записывает в left[2] значение bl[8]
1838 Записывает в right[2] значение br[8]
1839 Записывает в left[18] значение bl[9]
1840 Записывает в right[18] значение br[9]
1841 Записывает в left[10] значение bl[10]
1842 Записывает в right[10] значение br[10]
1843 Записывает в left[26] значение bl[11]
1844 Записывает в right[26] значение br[11]
1845 Записывает в left[6] значение bl[12]
1846 Записывает в right[6] значение br[12]
1847 Записывает в left[22] значение bl[13]
1848 Записывает в right[22] значение br[13]
1849 Записывает в left[14] значение bl[14]
1850 Записывает в right[14] значение br[14]
1851 Записывает в left[30] значение bl[15]
1852 Записывает в right[30] значение br[15]
1854 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[31], br[31], bl[16], br[16], cospi_1_64, cospi_31_64, &al[1], &ar[1], &al[31], &ar[31])
1857 Записывает в left[1] значение al[1]
1858 Записывает в right[1] значение ar[1]
1859 Записывает в left[31] значение al[31]
1860 Записывает в right[31] значение ar[31]
1862 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[30], br[30], bl[17], br[17], cospi_17_64, cospi_15_64, &al[17], &ar[17], &al[15], &ar[15])
1865 Записывает в left[17] значение al[17]
1866 Записывает в right[17] значение ar[17]
1867 Записывает в left[15] значение al[15]
1868 Записывает в right[15] значение ar[15]
1870 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_9_64, cospi_23_64, &al[9], &ar[9], &al[23], &ar[23])
1873 Записывает в left[9] значение al[9]
1874 Записывает в right[9] значение ar[9]
1875 Записывает в left[23] значение al[23]
1876 Записывает в right[23] значение ar[23]
1878 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[28], br[28], bl[19], br[19], cospi_25_64, cospi_7_64, &al[25], &ar[25], &al[7], &ar[7])
1881 Записывает в left[25] значение al[25]
1882 Записывает в right[25] значение ar[25]
1883 Записывает в left[7] значение al[7]
1884 Записывает в right[7] значение ar[7]
1886 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[27], br[27], bl[20], br[20], cospi_5_64, cospi_27_64, &al[5], &ar[5], &al[27], &ar[27])
1889 Записывает в left[5] значение al[5]
1890 Записывает в right[5] значение ar[5]
1891 Записывает в left[27] значение al[27]
1892 Записывает в right[27] значение ar[27]
1894 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_21_64, cospi_11_64, &al[21], &ar[21], &al[11], &ar[11])
1897 Записывает в left[21] значение al[21]
1898 Записывает в right[21] значение ar[21]
1899 Записывает в left[11] значение al[11]
1900 Записывает в right[11] значение ar[11]
1902 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[25], br[25], bl[22], br[22], cospi_13_64, cospi_19_64, &al[13], &ar[13], &al[19], &ar[19])
1905 Записывает в left[13] значение al[13]
1906 Записывает в right[13] значение ar[13]
1907 Записывает в left[19] значение al[19]
1908 Записывает в right[19] значение ar[19]
1910 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[24], br[24], bl[23], br[23], cospi_29_64, cospi_3_64, &al[29], &ar[29], &al[3], &ar[3])
1913 Записывает в left[29] значение al[29]
1914 Записывает в right[29] значение ar[29]
1915 Записывает в left[3] значение al[3]
1916 Записывает в right[3] значение ar[3]
```

<a id="sym-2048997"></a>

## highbd_dct8x32_body_second_pass

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 1919 · function

```
INLINE void highbd_dct8x32_body_second_pass(int32x4_t * left,int32x4_t * right)
```

AST · строки 1919–2420

```
1921 Объявляет — int32x4_t al[32], ar[32];
1922 Объявляет — int32x4_t bl[32], br[32];
1928 Записывает в al[0] значение vaddq_s32(left[0], left[15])
1929 Записывает в ar[0] значение vaddq_s32(right[0], right[15])
1930 Записывает в al[1] значение vaddq_s32(left[1], left[14])
1931 Записывает в ar[1] значение vaddq_s32(right[1], right[14])
1932 Записывает в al[2] значение vaddq_s32(left[2], left[13])
1933 Записывает в ar[2] значение vaddq_s32(right[2], right[13])
1934 Записывает в al[3] значение vaddq_s32(left[3], left[12])
1935 Записывает в ar[3] значение vaddq_s32(right[3], right[12])
1936 Записывает в al[4] значение vaddq_s32(left[4], left[11])
1937 Записывает в ar[4] значение vaddq_s32(right[4], right[11])
1938 Записывает в al[5] значение vaddq_s32(left[5], left[10])
1939 Записывает в ar[5] значение vaddq_s32(right[5], right[10])
1940 Записывает в al[6] значение vaddq_s32(left[6], left[9])
1941 Записывает в ar[6] значение vaddq_s32(right[6], right[9])
1942 Записывает в al[7] значение vaddq_s32(left[7], left[8])
1943 Записывает в ar[7] значение vaddq_s32(right[7], right[8])
1945 Записывает в al[8] значение vsubq_s32(left[7], left[8])
1946 Записывает в ar[8] значение vsubq_s32(right[7], right[8])
1947 Записывает в al[9] значение vsubq_s32(left[6], left[9])
1948 Записывает в ar[9] значение vsubq_s32(right[6], right[9])
1949 Записывает в al[10] значение vsubq_s32(left[5], left[10])
1950 Записывает в ar[10] значение vsubq_s32(right[5], right[10])
1951 Записывает в al[11] значение vsubq_s32(left[4], left[11])
1952 Записывает в ar[11] значение vsubq_s32(right[4], right[11])
1953 Записывает в al[12] значение vsubq_s32(left[3], left[12])
1954 Записывает в ar[12] значение vsubq_s32(right[3], right[12])
1955 Записывает в al[13] значение vsubq_s32(left[2], left[13])
1956 Записывает в ar[13] значение vsubq_s32(right[2], right[13])
1957 Записывает в al[14] значение vsubq_s32(left[1], left[14])
1958 Записывает в ar[14] значение vsubq_s32(right[1], right[14])
1959 Записывает в al[15] значение vsubq_s32(left[0], left[15])
1960 Записывает в ar[15] значение vsubq_s32(right[0], right[15])
1962 Записывает в al[16] значение left[16]
1963 Записывает в ar[16] значение right[16]
1964 Записывает в al[17] значение left[17]
1965 Записывает в ar[17] значение right[17]
1966 Записывает в al[18] значение left[18]
1967 Записывает в ar[18] значение right[18]
1968 Записывает в al[19] значение left[19]
1969 Записывает в ar[19] значение right[19]
1971 Вызывает butterfly_one_coeff_s32_fast(left[27], right[27], left[20], right[20], cospi_16_64, &al[27], &ar[27], &al[20], &ar[20])
1973 Вызывает butterfly_one_coeff_s32_fast(left[26], right[26], left[21], right[21], cospi_16_64, &al[26], &ar[26], &al[21], &ar[21])
1975 Вызывает butterfly_one_coeff_s32_fast(left[25], right[25], left[22], right[22], cospi_16_64, &al[25], &ar[25], &al[22], &ar[22])
1977 Вызывает butterfly_one_coeff_s32_fast(left[24], right[24], left[23], right[23], cospi_16_64, &al[24], &ar[24], &al[23], &ar[23])
1980 Записывает в al[28] значение left[28]
1981 Записывает в ar[28] значение right[28]
1982 Записывает в al[29] значение left[29]
1983 Записывает в ar[29] значение right[29]
1984 Записывает в al[30] значение left[30]
1985 Записывает в ar[30] значение right[30]
1986 Записывает в al[31] значение left[31]
1987 Записывает в ar[31] значение right[31]
1990 Записывает в bl[0] значение vaddq_s32(al[0], al[7])
1991 Записывает в br[0] значение vaddq_s32(ar[0], ar[7])
1992 Записывает в bl[1] значение vaddq_s32(al[1], al[6])
1993 Записывает в br[1] значение vaddq_s32(ar[1], ar[6])
1994 Записывает в bl[2] значение vaddq_s32(al[2], al[5])
1995 Записывает в br[2] значение vaddq_s32(ar[2], ar[5])
1996 Записывает в bl[3] значение vaddq_s32(al[3], al[4])
1997 Записывает в br[3] значение vaddq_s32(ar[3], ar[4])
1999 Записывает в bl[4] значение vsubq_s32(al[3], al[4])
2000 Записывает в br[4] значение vsubq_s32(ar[3], ar[4])
2001 Записывает в bl[5] значение vsubq_s32(al[2], al[5])
2002 Записывает в br[5] значение vsubq_s32(ar[2], ar[5])
2003 Записывает в bl[6] значение vsubq_s32(al[1], al[6])
2004 Записывает в br[6] значение vsubq_s32(ar[1], ar[6])
2005 Записывает в bl[7] значение vsubq_s32(al[0], al[7])
2006 Записывает в br[7] значение vsubq_s32(ar[0], ar[7])
2008 Записывает в bl[8] значение al[8]
2009 Записывает в br[8] значение ar[8]
2010 Записывает в bl[9] значение al[9]
2011 Записывает в br[9] значение ar[9]
2013 Вызывает butterfly_one_coeff_s32_fast(al[13], ar[13], al[10], ar[10], cospi_16_64, &bl[13], &br[13], &bl[10], &br[10])
2015 Вызывает butterfly_one_coeff_s32_fast(al[12], ar[12], al[11], ar[11], cospi_16_64, &bl[12], &br[12], &bl[11], &br[11])
2018 Записывает в bl[14] значение al[14]
2019 Записывает в br[14] значение ar[14]
2020 Записывает в bl[15] значение al[15]
2021 Записывает в br[15] значение ar[15]
2023 Записывает в bl[16] значение vaddq_s32(left[16], al[23])
2024 Записывает в br[16] значение vaddq_s32(right[16], ar[23])
2025 Записывает в bl[17] значение vaddq_s32(left[17], al[22])
2026 Записывает в br[17] значение vaddq_s32(right[17], ar[22])
2027 Записывает в bl[18] значение vaddq_s32(left[18], al[21])
2028 Записывает в br[18] значение vaddq_s32(right[18], ar[21])
2029 Записывает в bl[19] значение vaddq_s32(left[19], al[20])
2030 Записывает в br[19] значение vaddq_s32(right[19], ar[20])
2032 Записывает в bl[20] значение vsubq_s32(left[19], al[20])
2033 Записывает в br[20] значение vsubq_s32(right[19], ar[20])
2034 Записывает в bl[21] значение vsubq_s32(left[18], al[21])
2035 Записывает в br[21] значение vsubq_s32(right[18], ar[21])
2036 Записывает в bl[22] значение vsubq_s32(left[17], al[22])
2037 Записывает в br[22] значение vsubq_s32(right[17], ar[22])
2038 Записывает в bl[23] значение vsubq_s32(left[16], al[23])
2039 Записывает в br[23] значение vsubq_s32(right[16], ar[23])
2041 Записывает в bl[24] значение vsubq_s32(left[31], al[24])
2042 Записывает в br[24] значение vsubq_s32(right[31], ar[24])
2043 Записывает в bl[25] значение vsubq_s32(left[30], al[25])
2044 Записывает в br[25] значение vsubq_s32(right[30], ar[25])
2045 Записывает в bl[26] значение vsubq_s32(left[29], al[26])
2046 Записывает в br[26] значение vsubq_s32(right[29], ar[26])
2047 Записывает в bl[27] значение vsubq_s32(left[28], al[27])
2048 Записывает в br[27] значение vsubq_s32(right[28], ar[27])
2050 Записывает в bl[28] значение vaddq_s32(left[28], al[27])
2051 Записывает в br[28] значение vaddq_s32(right[28], ar[27])
2052 Записывает в bl[29] значение vaddq_s32(left[29], al[26])
2053 Записывает в br[29] значение vaddq_s32(right[29], ar[26])
2054 Записывает в bl[30] значение vaddq_s32(left[30], al[25])
2055 Записывает в br[30] значение vaddq_s32(right[30], ar[25])
2056 Записывает в bl[31] значение vaddq_s32(left[31], al[24])
2057 Записывает в br[31] значение vaddq_s32(right[31], ar[24])
2060 Записывает в al[0] значение vaddq_s32(bl[0], bl[3])
2061 Записывает в ar[0] значение vaddq_s32(br[0], br[3])
2062 Записывает в al[1] значение vaddq_s32(bl[1], bl[2])
2063 Записывает в ar[1] значение vaddq_s32(br[1], br[2])
2064 Записывает в al[2] значение vsubq_s32(bl[1], bl[2])
2065 Записывает в ar[2] значение vsubq_s32(br[1], br[2])
2066 Записывает в al[3] значение vsubq_s32(bl[0], bl[3])
2067 Записывает в ar[3] значение vsubq_s32(br[0], br[3])
2069 Записывает в al[4] значение bl[4]
2070 Записывает в ar[4] значение br[4]
2072 Вызывает butterfly_one_coeff_s32_fast(bl[6], br[6], bl[5], br[5], cospi_16_64, &al[6], &ar[6], &al[5], &ar[5])
2075 Записывает в al[7] значение bl[7]
2076 Записывает в ar[7] значение br[7]
2078 Записывает в al[8] значение vaddq_s32(bl[8], bl[11])
2079 Записывает в ar[8] значение vaddq_s32(br[8], br[11])
2080 Записывает в al[9] значение vaddq_s32(bl[9], bl[10])
2081 Записывает в ar[9] значение vaddq_s32(br[9], br[10])
2082 Записывает в al[10] значение vsubq_s32(bl[9], bl[10])
2083 Записывает в ar[10] значение vsubq_s32(br[9], br[10])
2084 Записывает в al[11] значение vsubq_s32(bl[8], bl[11])
2085 Записывает в ar[11] значение vsubq_s32(br[8], br[11])
2086 Записывает в al[12] значение vsubq_s32(bl[15], bl[12])
2087 Записывает в ar[12] значение vsubq_s32(br[15], br[12])
2088 Записывает в al[13] значение vsubq_s32(bl[14], bl[13])
2089 Записывает в ar[13] значение vsubq_s32(br[14], br[13])
2090 Записывает в al[14] значение vaddq_s32(bl[14], bl[13])
2091 Записывает в ar[14] значение vaddq_s32(br[14], br[13])
2092 Записывает в al[15] значение vaddq_s32(bl[15], bl[12])
2093 Записывает в ar[15] значение vaddq_s32(br[15], br[12])
2095 Записывает в al[16] значение bl[16]
2096 Записывает в ar[16] значение br[16]
2097 Записывает в al[17] значение bl[17]
2098 Записывает в ar[17] значение br[17]
2100 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_8_64, cospi_24_64, &al[29], &ar[29], &al[18], &ar[18])
2103 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[28], br[28], bl[19], br[19], cospi_8_64, cospi_24_64, &al[28], &ar[28], &al[19], &ar[19])
2106 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[27], br[27], bl[20], br[20], cospi_24_64, -cospi_8_64, &al[27], &ar[27], &al[20], &ar[20])
2109 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_24_64, -cospi_8_64, &al[26], &ar[26], &al[21], &ar[21])
2113 Записывает в al[22] значение bl[22]
2114 Записывает в ar[22] значение br[22]
2115 Записывает в al[23] значение bl[23]
2116 Записывает в ar[23] значение br[23]
2117 Записывает в al[24] значение bl[24]
2118 Записывает в ar[24] значение br[24]
2119 Записывает в al[25] значение bl[25]
2120 Записывает в ar[25] значение br[25]
2122 Записывает в al[30] значение bl[30]
2123 Записывает в ar[30] значение br[30]
2124 Записывает в al[31] значение bl[31]
2125 Записывает в ar[31] значение br[31]
2128 Вызывает butterfly_one_coeff_s32_fast(al[0], ar[0], al[1], ar[1], cospi_16_64, &bl[0], &br[0], &bl[1], &br[1])
2130 Вызывает butterfly_two_coeff_s32_s64_narrow(al[3], ar[3], al[2], ar[2], cospi_8_64, cospi_24_64, &bl[2], &br[2], &bl[3], &br[3])
2134 Записывает в bl[4] значение vaddq_s32(al[4], al[5])
2135 Записывает в br[4] значение vaddq_s32(ar[4], ar[5])
2136 Записывает в bl[5] значение vsubq_s32(al[4], al[5])
2137 Записывает в br[5] значение vsubq_s32(ar[4], ar[5])
2138 Записывает в bl[6] значение vsubq_s32(al[7], al[6])
2139 Записывает в br[6] значение vsubq_s32(ar[7], ar[6])
2140 Записывает в bl[7] значение vaddq_s32(al[7], al[6])
2141 Записывает в br[7] значение vaddq_s32(ar[7], ar[6])
2143 Записывает в bl[8] значение al[8]
2144 Записывает в br[8] значение ar[8]
2146 Вызывает butterfly_two_coeff_s32_s64_narrow(al[14], ar[14], al[9], ar[9], cospi_8_64, cospi_24_64, &bl[14], &br[14], &bl[9], &br[9])
2149 Вызывает butterfly_two_coeff_s32_s64_narrow(al[13], ar[13], al[10], ar[10], cospi_24_64, -cospi_8_64, &bl[13], &br[13], &bl[10], &br[10])
2153 Записывает в bl[11] значение al[11]
2154 Записывает в br[11] значение ar[11]
2155 Записывает в bl[12] значение al[12]
2156 Записывает в br[12] значение ar[12]
2158 Записывает в bl[15] значение al[15]
2159 Записывает в br[15] значение ar[15]
2161 Записывает в bl[16] значение vaddq_s32(al[19], al[16])
2162 Записывает в br[16] значение vaddq_s32(ar[19], ar[16])
2163 Записывает в bl[17] значение vaddq_s32(al[18], al[17])
2164 Записывает в br[17] значение vaddq_s32(ar[18], ar[17])
2165 Записывает в bl[18] значение vsubq_s32(al[17], al[18])
2166 Записывает в br[18] значение vsubq_s32(ar[17], ar[18])
2167 Записывает в bl[19] значение vsubq_s32(al[16], al[19])
2168 Записывает в br[19] значение vsubq_s32(ar[16], ar[19])
2169 Записывает в bl[20] значение vsubq_s32(al[23], al[20])
2170 Записывает в br[20] значение vsubq_s32(ar[23], ar[20])
2171 Записывает в bl[21] значение vsubq_s32(al[22], al[21])
2172 Записывает в br[21] значение vsubq_s32(ar[22], ar[21])
2173 Записывает в bl[22] значение vaddq_s32(al[21], al[22])
2174 Записывает в br[22] значение vaddq_s32(ar[21], ar[22])
2175 Записывает в bl[23] значение vaddq_s32(al[20], al[23])
2176 Записывает в br[23] значение vaddq_s32(ar[20], ar[23])
2177 Записывает в bl[24] значение vaddq_s32(al[27], al[24])
2178 Записывает в br[24] значение vaddq_s32(ar[27], ar[24])
2179 Записывает в bl[25] значение vaddq_s32(al[26], al[25])
2180 Записывает в br[25] значение vaddq_s32(ar[26], ar[25])
2181 Записывает в bl[26] значение vsubq_s32(al[25], al[26])
2182 Записывает в br[26] значение vsubq_s32(ar[25], ar[26])
2183 Записывает в bl[27] значение vsubq_s32(al[24], al[27])
2184 Записывает в br[27] значение vsubq_s32(ar[24], ar[27])
2185 Записывает в bl[28] значение vsubq_s32(al[31], al[28])
2186 Записывает в br[28] значение vsubq_s32(ar[31], ar[28])
2187 Записывает в bl[29] значение vsubq_s32(al[30], al[29])
2188 Записывает в br[29] значение vsubq_s32(ar[30], ar[29])
2189 Записывает в bl[30] значение vaddq_s32(al[29], al[30])
2190 Записывает в br[30] значение vaddq_s32(ar[29], ar[30])
2191 Записывает в bl[31] значение vaddq_s32(al[28], al[31])
2192 Записывает в br[31] значение vaddq_s32(ar[28], ar[31])
2195 Записывает в al[0] значение bl[0]
2196 Записывает в ar[0] значение br[0]
2197 Записывает в al[1] значение bl[1]
2198 Записывает в ar[1] значение br[1]
2199 Записывает в al[2] значение bl[2]
2200 Записывает в ar[2] значение br[2]
2201 Записывает в al[3] значение bl[3]
2202 Записывает в ar[3] значение br[3]
2204 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[7], br[7], bl[4], br[4], cospi_4_64, cospi_28_64, &al[4], &ar[4], &al[7], &ar[7])
2207 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[6], br[6], bl[5], br[5], cospi_20_64, cospi_12_64, &al[5], &ar[5], &al[6], &ar[6])
2211 Записывает в al[8] значение vaddq_s32(bl[8], bl[9])
2212 Записывает в ar[8] значение vaddq_s32(br[8], br[9])
2213 Записывает в al[9] значение vsubq_s32(bl[8], bl[9])
2214 Записывает в ar[9] значение vsubq_s32(br[8], br[9])
2215 Записывает в al[10] значение vsubq_s32(bl[11], bl[10])
2216 Записывает в ar[10] значение vsubq_s32(br[11], br[10])
2217 Записывает в al[11] значение vaddq_s32(bl[11], bl[10])
2218 Записывает в ar[11] значение vaddq_s32(br[11], br[10])
2219 Записывает в al[12] значение vaddq_s32(bl[12], bl[13])
2220 Записывает в ar[12] значение vaddq_s32(br[12], br[13])
2221 Записывает в al[13] значение vsubq_s32(bl[12], bl[13])
2222 Записывает в ar[13] значение vsubq_s32(br[12], br[13])
2223 Записывает в al[14] значение vsubq_s32(bl[15], bl[14])
2224 Записывает в ar[14] значение vsubq_s32(br[15], br[14])
2225 Записывает в al[15] значение vaddq_s32(bl[15], bl[14])
2226 Записывает в ar[15] значение vaddq_s32(br[15], br[14])
2228 Записывает в al[16] значение bl[16]
2229 Записывает в ar[16] значение br[16]
2230 Записывает в al[19] значение bl[19]
2231 Записывает в ar[19] значение br[19]
2232 Записывает в al[20] значение bl[20]
2233 Записывает в ar[20] значение br[20]
2234 Записывает в al[23] значение bl[23]
2235 Записывает в ar[23] значение br[23]
2236 Записывает в al[24] значение bl[24]
2237 Записывает в ar[24] значение br[24]
2238 Записывает в al[27] значение bl[27]
2239 Записывает в ar[27] значение br[27]
2240 Записывает в al[28] значение bl[28]
2241 Записывает в ar[28] значение br[28]
2242 Записывает в al[31] значение bl[31]
2243 Записывает в ar[31] значение br[31]
2245 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[30], br[30], bl[17], br[17], cospi_4_64, cospi_28_64, &al[30], &ar[30], &al[17], &ar[17])
2248 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_28_64, -cospi_4_64, &al[29], &ar[29], &al[18], &ar[18])
2251 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_20_64, cospi_12_64, &al[26], &ar[26], &al[21], &ar[21])
2254 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[25], br[25], bl[22], br[22], cospi_12_64, -cospi_20_64, &al[25], &ar[25], &al[22], &ar[22])
2259 Записывает в bl[0] значение al[0]
2260 Записывает в br[0] значение ar[0]
2261 Записывает в bl[1] значение al[1]
2262 Записывает в br[1] значение ar[1]
2263 Записывает в bl[2] значение al[2]
2264 Записывает в br[2] значение ar[2]
2265 Записывает в bl[3] значение al[3]
2266 Записывает в br[3] значение ar[3]
2267 Записывает в bl[4] значение al[4]
2268 Записывает в br[4] значение ar[4]
2269 Записывает в bl[5] значение al[5]
2270 Записывает в br[5] значение ar[5]
2271 Записывает в bl[6] значение al[6]
2272 Записывает в br[6] значение ar[6]
2273 Записывает в bl[7] значение al[7]
2274 Записывает в br[7] значение ar[7]
2276 Вызывает butterfly_two_coeff_s32_s64_narrow(al[15], ar[15], al[8], ar[8], cospi_2_64, cospi_30_64, &bl[8], &br[8], &bl[15], &br[15])
2279 Вызывает butterfly_two_coeff_s32_s64_narrow(al[14], ar[14], al[9], ar[9], cospi_18_64, cospi_14_64, &bl[9], &br[9], &bl[14], &br[14])
2282 Вызывает butterfly_two_coeff_s32_s64_narrow(al[13], ar[13], al[10], ar[10], cospi_10_64, cospi_22_64, &bl[10], &br[10], &bl[13], &br[13])
2285 Вызывает butterfly_two_coeff_s32_s64_narrow(al[12], ar[12], al[11], ar[11], cospi_26_64, cospi_6_64, &bl[11], &br[11], &bl[12], &br[12])
2289 Записывает в bl[16] значение vaddq_s32(al[16], al[17])
2290 Записывает в br[16] значение vaddq_s32(ar[16], ar[17])
2291 Записывает в bl[17] значение vsubq_s32(al[16], al[17])
2292 Записывает в br[17] значение vsubq_s32(ar[16], ar[17])
2293 Записывает в bl[18] значение vsubq_s32(al[19], al[18])
2294 Записывает в br[18] значение vsubq_s32(ar[19], ar[18])
2295 Записывает в bl[19] значение vaddq_s32(al[19], al[18])
2296 Записывает в br[19] значение vaddq_s32(ar[19], ar[18])
2297 Записывает в bl[20] значение vaddq_s32(al[20], al[21])
2298 Записывает в br[20] значение vaddq_s32(ar[20], ar[21])
2299 Записывает в bl[21] значение vsubq_s32(al[20], al[21])
2300 Записывает в br[21] значение vsubq_s32(ar[20], ar[21])
2301 Записывает в bl[22] значение vsubq_s32(al[23], al[22])
2302 Записывает в br[22] значение vsubq_s32(ar[23], ar[22])
2303 Записывает в bl[23] значение vaddq_s32(al[23], al[22])
2304 Записывает в br[23] значение vaddq_s32(ar[23], ar[22])
2305 Записывает в bl[24] значение vaddq_s32(al[24], al[25])
2306 Записывает в br[24] значение vaddq_s32(ar[24], ar[25])
2307 Записывает в bl[25] значение vsubq_s32(al[24], al[25])
2308 Записывает в br[25] значение vsubq_s32(ar[24], ar[25])
2309 Записывает в bl[26] значение vsubq_s32(al[27], al[26])
2310 Записывает в br[26] значение vsubq_s32(ar[27], ar[26])
2311 Записывает в bl[27] значение vaddq_s32(al[27], al[26])
2312 Записывает в br[27] значение vaddq_s32(ar[27], ar[26])
2313 Записывает в bl[28] значение vaddq_s32(al[28], al[29])
2314 Записывает в br[28] значение vaddq_s32(ar[28], ar[29])
2315 Записывает в bl[29] значение vsubq_s32(al[28], al[29])
2316 Записывает в br[29] значение vsubq_s32(ar[28], ar[29])
2317 Записывает в bl[30] значение vsubq_s32(al[31], al[30])
2318 Записывает в br[30] значение vsubq_s32(ar[31], ar[30])
2319 Записывает в bl[31] значение vaddq_s32(al[31], al[30])
2320 Записывает в br[31] значение vaddq_s32(ar[31], ar[30])
2324 Записывает в left[0] значение bl[0]
2325 Записывает в right[0] значение br[0]
2326 Записывает в left[16] значение bl[1]
2327 Записывает в right[16] значение br[1]
2328 Записывает в left[8] значение bl[2]
2329 Записывает в right[8] значение br[2]
2330 Записывает в left[24] значение bl[3]
2331 Записывает в right[24] значение br[3]
2332 Записывает в left[4] значение bl[4]
2333 Записывает в right[4] значение br[4]
2334 Записывает в left[20] значение bl[5]
2335 Записывает в right[20] значение br[5]
2336 Записывает в left[12] значение bl[6]
2337 Записывает в right[12] значение br[6]
2338 Записывает в left[28] значение bl[7]
2339 Записывает в right[28] значение br[7]
2340 Записывает в left[2] значение bl[8]
2341 Записывает в right[2] значение br[8]
2342 Записывает в left[18] значение bl[9]
2343 Записывает в right[18] значение br[9]
2344 Записывает в left[10] значение bl[10]
2345 Записывает в right[10] значение br[10]
2346 Записывает в left[26] значение bl[11]
2347 Записывает в right[26] значение br[11]
2348 Записывает в left[6] значение bl[12]
2349 Записывает в right[6] значение br[12]
2350 Записывает в left[22] значение bl[13]
2351 Записывает в right[22] значение br[13]
2352 Записывает в left[14] значение bl[14]
2353 Записывает в right[14] значение br[14]
2354 Записывает в left[30] значение bl[15]
2355 Записывает в right[30] значение br[15]
2357 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[31], br[31], bl[16], br[16], cospi_1_64, cospi_31_64, &al[1], &ar[1], &al[31], &ar[31])
2360 Записывает в left[1] значение al[1]
2361 Записывает в right[1] значение ar[1]
2362 Записывает в left[31] значение al[31]
2363 Записывает в right[31] значение ar[31]
2365 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[30], br[30], bl[17], br[17], cospi_17_64, cospi_15_64, &al[17], &ar[17], &al[15], &ar[15])
2368 Записывает в left[17] значение al[17]
2369 Записывает в right[17] значение ar[17]
2370 Записывает в left[15] значение al[15]
2371 Записывает в right[15] значение ar[15]
2373 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[29], br[29], bl[18], br[18], cospi_9_64, cospi_23_64, &al[9], &ar[9], &al[23], &ar[23])
2376 Записывает в left[9] значение al[9]
2377 Записывает в right[9] значение ar[9]
2378 Записывает в left[23] значение al[23]
2379 Записывает в right[23] значение ar[23]
2381 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[28], br[28], bl[19], br[19], cospi_25_64, cospi_7_64, &al[25], &ar[25], &al[7], &ar[7])
2384 Записывает в left[25] значение al[25]
2385 Записывает в right[25] значение ar[25]
2386 Записывает в left[7] значение al[7]
2387 Записывает в right[7] значение ar[7]
2389 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[27], br[27], bl[20], br[20], cospi_5_64, cospi_27_64, &al[5], &ar[5], &al[27], &ar[27])
2392 Записывает в left[5] значение al[5]
2393 Записывает в right[5] значение ar[5]
2394 Записывает в left[27] значение al[27]
2395 Записывает в right[27] значение ar[27]
2397 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[26], br[26], bl[21], br[21], cospi_21_64, cospi_11_64, &al[21], &ar[21], &al[11], &ar[11])
2400 Записывает в left[21] значение al[21]
2401 Записывает в right[21] значение ar[21]
2402 Записывает в left[11] значение al[11]
2403 Записывает в right[11] значение ar[11]
2405 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[25], br[25], bl[22], br[22], cospi_13_64, cospi_19_64, &al[13], &ar[13], &al[19], &ar[19])
2408 Записывает в left[13] значение al[13]
2409 Записывает в right[13] значение ar[13]
2410 Записывает в left[19] значение al[19]
2411 Записывает в right[19] значение ar[19]
2413 Вызывает butterfly_two_coeff_s32_s64_narrow(bl[24], br[24], bl[23], br[23], cospi_29_64, cospi_3_64, &al[29], &ar[29], &al[3], &ar[3])
2416 Записывает в left[29] значение al[29]
2417 Записывает в right[29] значение ar[29]
2418 Записывает в left[3] значение al[3]
2419 Записывает в right[3] значение ar[3]
```

<a id="sym-2048998"></a>

## highbd_dct8x32_body_second_pass_rd

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct32x32_neon.h, строка 2422 · function

```
INLINE void highbd_dct8x32_body_second_pass_rd(int32x4_t * left,int32x4_t * right)
```

AST · строки 2422–2915

```
2424 Объявляет — int32x4_t al[32], ar[32];
2425 Объявляет — int32x4_t bl[32], br[32];
2432 Записывает в al[0] значение add_round_shift_s32(vaddq_s32(left[0], left[15]))
2433 Записывает в ar[0] значение add_round_shift_s32(vaddq_s32(right[0], right[15]))
2434 Записывает в al[1] значение add_round_shift_s32(vaddq_s32(left[1], left[14]))
2435 Записывает в ar[1] значение add_round_shift_s32(vaddq_s32(right[1], right[14]))
2436 Записывает в al[2] значение add_round_shift_s32(vaddq_s32(left[2], left[13]))
2437 Записывает в ar[2] значение add_round_shift_s32(vaddq_s32(right[2], right[13]))
2438 Записывает в al[3] значение add_round_shift_s32(vaddq_s32(left[3], left[12]))
2439 Записывает в ar[3] значение add_round_shift_s32(vaddq_s32(right[3], right[12]))
2440 Записывает в al[4] значение add_round_shift_s32(vaddq_s32(left[4], left[11]))
2441 Записывает в ar[4] значение add_round_shift_s32(vaddq_s32(right[4], right[11]))
2442 Записывает в al[5] значение add_round_shift_s32(vaddq_s32(left[5], left[10]))
2443 Записывает в ar[5] значение add_round_shift_s32(vaddq_s32(right[5], right[10]))
2444 Записывает в al[6] значение add_round_shift_s32(vaddq_s32(left[6], left[9]))
2445 Записывает в ar[6] значение add_round_shift_s32(vaddq_s32(right[6], right[9]))
2446 Записывает в al[7] значение add_round_shift_s32(vaddq_s32(left[7], left[8]))
2447 Записывает в ar[7] значение add_round_shift_s32(vaddq_s32(right[7], right[8]))
2449 Записывает в al[8] значение add_round_shift_s32(vsubq_s32(left[7], left[8]))
2450 Записывает в ar[8] значение add_round_shift_s32(vsubq_s32(right[7], right[8]))
2451 Записывает в al[9] значение add_round_shift_s32(vsubq_s32(left[6], left[9]))
2452 Записывает в ar[9] значение add_round_shift_s32(vsubq_s32(right[6], right[9]))
2453 Записывает в al[10] значение add_round_shift_s32(vsubq_s32(left[5], left[10]))
2454 Записывает в ar[10] значение add_round_shift_s32(vsubq_s32(right[5], right[10]))
2455 Записывает в al[11] значение add_round_shift_s32(vsubq_s32(left[4], left[11]))
2456 Записывает в ar[11] значение add_round_shift_s32(vsubq_s32(right[4], right[11]))
2457 Записывает в al[12] значение add_round_shift_s32(vsubq_s32(left[3], left[12]))
2458 Записывает в ar[12] значение add_round_shift_s32(vsubq_s32(right[3], right[12]))
2459 Записывает в al[13] значение add_round_shift_s32(vsubq_s32(left[2], left[13]))
2460 Записывает в ar[13] значение add_round_shift_s32(vsubq_s32(right[2], right[13]))
2461 Записывает в al[14] значение add_round_shift_s32(vsubq_s32(left[1], left[14]))
2462 Записывает в ar[14] значение add_round_shift_s32(vsubq_s32(right[1], right[14]))
2463 Записывает в al[15] значение add_round_shift_s32(vsubq_s32(left[0], left[15]))
2464 Записывает в ar[15] значение add_round_shift_s32(vsubq_s32(right[0], right[15]))
2466 Записывает в al[16] значение add_round_shift_s32(left[16])
2467 Записывает в ar[16] значение add_round_shift_s32(right[16])
2468 Записывает в al[17] значение add_round_shift_s32(left[17])
2469 Записывает в ar[17] значение add_round_shift_s32(right[17])
2470 Записывает в al[18] значение add_round_shift_s32(left[18])
2471 Записывает в ar[18] значение add_round_shift_s32(right[18])
2472 Записывает в al[19] значение add_round_shift_s32(left[19])
2473 Записывает в ar[19] значение add_round_shift_s32(right[19])
2475 Вызывает butterfly_one_coeff_s32_fast(left[27], right[27], left[20], right[20], cospi_16_64, &al[27], &ar[27], &al[20], &ar[20])
2477 Вызывает butterfly_one_coeff_s32_fast(left[26], right[26], left[21], right[21], cospi_16_64, &al[26], &ar[26], &al[21], &ar[21])
2479 Вызывает butterfly_one_coeff_s32_fast(left[25], right[25], left[22], right[22], cospi_16_64, &al[25], &ar[25], &al[22], &ar[22])
2481 Вызывает butterfly_one_coeff_s32_fast(left[24], right[24], left[23], right[23], cospi_16_64, &al[24], &ar[24], &al[23], &ar[23])
2484 Записывает в al[20] значение add_round_shift_s32(al[20])
2485 Записывает в ar[20] значение add_round_shift_s32(ar[20])
2486 Записывает в al[21] значение add_round_shift_s32(al[21])
2487 Записывает в ar[21] значение add_round_shift_s32(ar[21])
2488 Записывает в al[22] значение add_round_shift_s32(al[22])
2489 Записывает в ar[22] значение add_round_shift_s32(ar[22])
2490 Записывает в al[23] значение add_round_shift_s32(al[23])
2491 Записывает в ar[23] значение add_round_shift_s32(ar[23])
2492 Записывает в al[24] значение add_round_shift_s32(al[24])
2493 Записывает в ar[24] значение add_round_shift_s32(ar[24])
2494 Записывает в al[25] значение add_round_shift_s32(al[25])
2495 Записывает в ar[25] значение add_round_shift_s32(ar[25])
2496 Записывает в al[26] значение add_round_shift_s32(al[26])
2497 Записывает в ar[26] значение add_round_shift_s32(ar[26])
2498 Записывает в al[27] значение add_round_shift_s32(al[27])
2499 Записывает в ar[27] значение add_round_shift_s32(ar[27])
2501 Записывает в al[28] значение add_round_shift_s32(left[28])
2502 Записывает в ar[28] значение add_round_shift_s32(right[28])
2503 Записывает в al[29] значение add_round_shift_s32(left[29])
2504 Записывает в ar[29] значение add_round_shift_s32(right[29])
2505 Записывает в al[30] значение add_round_shift_s32(left[30])
2506 Записывает в ar[30] значение add_round_shift_s32(right[30])
2507 Записывает в al[31] значение add_round_shift_s32(left[31])
2508 Записывает в ar[31] значение add_round_shift_s32(right[31])
2511 Записывает в bl[0] значение vaddq_s32(al[0], al[7])
2512 Записывает в br[0] значение vaddq_s32(ar[0], ar[7])
2513 Записывает в bl[1] значение vaddq_s32(al[1], al[6])
2514 Записывает в br[1] значение vaddq_s32(ar[1], ar[6])
2515 Записывает в bl[2] значение vaddq_s32(al[2], al[5])
2516 Записывает в br[2] значение vaddq_s32(ar[2], ar[5])
2517 Записывает в bl[3] значение vaddq_s32(al[3], al[4])
2518 Записывает в br[3] значение vaddq_s32(ar[3], ar[4])
2520 Записывает в bl[4] значение vsubq_s32(al[3], al[4])
2521 Записывает в br[4] значение vsubq_s32(ar[3], ar[4])
2522 Записывает в bl[5] значение vsubq_s32(al[2], al[5])
2523 Записывает в br[5] значение vsubq_s32(ar[2], ar[5])
2524 Записывает в bl[6] значение vsubq_s32(al[1], al[6])
2525 Записывает в br[6] значение vsubq_s32(ar[1], ar[6])
2526 Записывает в bl[7] значение vsubq_s32(al[0], al[7])
2527 Записывает в br[7] значение vsubq_s32(ar[0], ar[7])
2529 Записывает в bl[8] значение al[8]
2530 Записывает в br[8] значение ar[8]
2531 Записывает в bl[9] значение al[9]
2532 Записывает в br[9] значение ar[9]
2534 Вызывает butterfly_one_coeff_s32_fast(al[13], ar[13], al[10], ar[10], cospi_16_64, &bl[13], &br[13], &bl[10], &br[10])
2536 Вызывает butterfly_one_coeff_s32_fast(al[12], ar[12], al[11], ar[11], cospi_16_64, &bl[12], &br[12], &bl[11], &br[11])
2539 Записывает в bl[14] значение al[14]
2540 Записывает в br[14] значение ar[14]
2541 Записывает в bl[15] значение al[15]
2542 Записывает в br[15] значение ar[15]
2544 Записывает в bl[16] значение vaddq_s32(al[16], al[23])
2545 Записывает в br[16] значение vaddq_s32(ar[16], ar[23])
2546 Записывает в bl[17] значение vaddq_s32(al[17], al[22])
2547 Записывает в br[17] значение vaddq_s32(ar[17], ar[22])
2548 Записывает в bl[18] значение vaddq_s32(al[18], al[21])
2549 Записывает в br[18] значение vaddq_s32(ar[18], ar[21])
2550 Записывает в bl[19] значение vaddq_s32(al[19], al[20])
2551 Записывает в br[19] значение vaddq_s32(ar[19], ar[20])
2553 Записывает в bl[20] значение vsubq_s32(al[19], al[20])
2554 Записывает в br[20] значение vsubq_s32(ar[19], ar[20])
2555 Записывает в bl[21] значение vsubq_s32(al[18], al[21])
2556 Записывает в br[21] значение vsubq_s32(ar[18], ar[21])
2557 Записывает в bl[22] значение vsubq_s32(al[17], al[22])
2558 Записывает в br[22] значение vsubq_s32(ar[17], ar[22])
2559 Записывает в bl[23] значение vsubq_s32(al[16], al[23])
2560 Записывает в br[23] значение vsubq_s32(ar[16], ar[23])
2562 Записывает в bl[24] значение vsubq_s32(al[31], al[24])
2563 Записывает в br[24] значение vsubq_s32(ar[31], ar[24])
2564 Записывает в bl[25] значение vsubq_s32(al[30], al[25])
2565 Записывает в br[25] значение vsubq_s32(ar[30], ar[25])
2566 Записывает в bl[26] значение vsubq_s32(al[29], al[26])
2567 Записывает в br[26] значение vsubq_s32(ar[29], ar[26])
2568 Записывает в bl[27] значение vsubq_s32(al[28], al[27])
2569 Записывает в br[27] значение vsubq_s32(ar[28], ar[27])
2571 Записывает в bl[28] значение vaddq_s32(al[28], al[27])
2572 Записывает в br[28] значение vaddq_s32(ar[28], ar[27])
2573 Записывает в bl[29] значение vaddq_s32(al[29], al[26])
2574 Записывает в br[29] значение vaddq_s32(ar[29], ar[26])
2575 Записывает в bl[30] значение vaddq_s32(al[30], al[25])
2576 Записывает в br[30] значение vaddq_s32(ar[30], ar[25])
2577 Записывает в bl[31] значение vaddq_s32(al[31], al[24])
2578 Записывает в br[31] значение vaddq_s32(ar[31], ar[24])
2581 Записывает в al[0] значение vaddq_s32(bl[0], bl[3])
2582 Записывает в ar[0] значение vaddq_s32(br[0], br[3])
2583 Записывает в al[1] значение vaddq_s32(bl[1], bl[2])
2584 Записывает в ar[1] значение vaddq_s32(br[1], br[2])
2585 Записывает в al[2] значение vsubq_s32(bl[1], bl[2])
2586 Записывает в ar[2] значение vsubq_s32(br[1], br[2])
2587 Записывает в al[3] значение vsubq_s32(bl[0], bl[3])
2588 Записывает в ar[3] значение vsubq_s32(br[0], br[3])
2590 Записывает в al[4] значение bl[4]
2591 Записывает в ar[4] значение br[4]
2593 Вызывает butterfly_one_coeff_s32_fast(bl[6], br[6], bl[5], br[5], cospi_16_64, &al[6], &ar[6], &al[5], &ar[5])
2596 Записывает в al[7] значение bl[7]
2597 Записывает в ar[7] значение br[7]
2599 Записывает в al[8] значение vaddq_s32(bl[8], bl[11])
2600 Записывает в ar[8] значение vaddq_s32(br[8], br[11])
2601 Записывает в al[9] значение vaddq_s32(bl[9], bl[10])
2602 Записывает в ar[9] значение vaddq_s32(br[9], br[10])
2603 Записывает в al[10] значение vsubq_s32(bl[9], bl[10])
2604 Записывает в ar[10] значение vsubq_s32(br[9], br[10])
2605 Записывает в al[11] значение vsubq_s32(bl[8], bl[11])
2606 Записывает в ar[11] значение vsubq_s32(br[8], br[11])
2607 Записывает в al[12] значение vsubq_s32(bl[15], bl[12])
2608 Записывает в ar[12] значение vsubq_s32(br[15], br[12])
2609 Записывает в al[13] значение vsubq_s32(bl[14], bl[13])
2610 Записывает в ar[13] значение vsubq_s32(br[14], br[13])
2611 Записывает в al[14] значение vaddq_s32(bl[14], bl[13])
2612 Записывает в ar[14] значение vaddq_s32(br[14], br[13])
2613 Записывает в al[15] значение vaddq_s32(bl[15], bl[12])
2614 Записывает в ar[15] значение vaddq_s32(br[15], br[12])
2616 Записывает в al[16] значение bl[16]
2617 Записывает в ar[16] значение br[16]
2618 Записывает в al[17] значение bl[17]
2619 Записывает в ar[17] значение br[17]
2621 Вызывает butterfly_two_coeff_s32(bl[29], br[29], bl[18], br[18], cospi_8_64, cospi_24_64, &al[29], &ar[29], &al[18], &ar[18])
2623 Вызывает butterfly_two_coeff_s32(bl[28], br[28], bl[19], br[19], cospi_8_64, cospi_24_64, &al[28], &ar[28], &al[19], &ar[19])
2625 Вызывает butterfly_two_coeff_s32(bl[27], br[27], bl[20], br[20], cospi_24_64, -cospi_8_64, &al[27], &ar[27], &al[20], &ar[20])
2627 Вызывает butterfly_two_coeff_s32(bl[26], br[26], bl[21], br[21], cospi_24_64, -cospi_8_64, &al[26], &ar[26], &al[21], &ar[21])
2630 Записывает в al[22] значение bl[22]
2631 Записывает в ar[22] значение br[22]
2632 Записывает в al[23] значение bl[23]
2633 Записывает в ar[23] значение br[23]
2634 Записывает в al[24] значение bl[24]
2635 Записывает в ar[24] значение br[24]
2636 Записывает в al[25] значение bl[25]
2637 Записывает в ar[25] значение br[25]
2639 Записывает в al[30] значение bl[30]
2640 Записывает в ar[30] значение br[30]
2641 Записывает в al[31] значение bl[31]
2642 Записывает в ar[31] значение br[31]
2645 Вызывает butterfly_one_coeff_s32_fast(al[0], ar[0], al[1], ar[1], cospi_16_64, &bl[0], &br[0], &bl[1], &br[1])
2647 Вызывает butterfly_two_coeff_s32(al[3], ar[3], al[2], ar[2], cospi_8_64, cospi_24_64, &bl[2], &br[2], &bl[3], &br[3])
2650 Записывает в bl[4] значение vaddq_s32(al[4], al[5])
2651 Записывает в br[4] значение vaddq_s32(ar[4], ar[5])
2652 Записывает в bl[5] значение vsubq_s32(al[4], al[5])
2653 Записывает в br[5] значение vsubq_s32(ar[4], ar[5])
2654 Записывает в bl[6] значение vsubq_s32(al[7], al[6])
2655 Записывает в br[6] значение vsubq_s32(ar[7], ar[6])
2656 Записывает в bl[7] значение vaddq_s32(al[7], al[6])
2657 Записывает в br[7] значение vaddq_s32(ar[7], ar[6])
2659 Записывает в bl[8] значение al[8]
2660 Записывает в br[8] значение ar[8]
2662 Вызывает butterfly_two_coeff_s32(al[14], ar[14], al[9], ar[9], cospi_8_64, cospi_24_64, &bl[14], &br[14], &bl[9], &br[9])
2664 Вызывает butterfly_two_coeff_s32(al[13], ar[13], al[10], ar[10], cospi_24_64, -cospi_8_64, &bl[13], &br[13], &bl[10], &br[10])
2667 Записывает в bl[11] значение al[11]
2668 Записывает в br[11] значение ar[11]
2669 Записывает в bl[12] значение al[12]
2670 Записывает в br[12] значение ar[12]
2672 Записывает в bl[15] значение al[15]
2673 Записывает в br[15] значение ar[15]
2675 Записывает в bl[16] значение vaddq_s32(al[19], al[16])
2676 Записывает в br[16] значение vaddq_s32(ar[19], ar[16])
2677 Записывает в bl[17] значение vaddq_s32(al[18], al[17])
2678 Записывает в br[17] значение vaddq_s32(ar[18], ar[17])
2679 Записывает в bl[18] значение vsubq_s32(al[17], al[18])
2680 Записывает в br[18] значение vsubq_s32(ar[17], ar[18])
2681 Записывает в bl[19] значение vsubq_s32(al[16], al[19])
2682 Записывает в br[19] значение vsubq_s32(ar[16], ar[19])
2683 Записывает в bl[20] значение vsubq_s32(al[23], al[20])
2684 Записывает в br[20] значение vsubq_s32(ar[23], ar[20])
2685 Записывает в bl[21] значение vsubq_s32(al[22], al[21])
2686 Записывает в br[21] значение vsubq_s32(ar[22], ar[21])
2687 Записывает в bl[22] значение vaddq_s32(al[21], al[22])
2688 Записывает в br[22] значение vaddq_s32(ar[21], ar[22])
2689 Записывает в bl[23] значение vaddq_s32(al[20], al[23])
2690 Записывает в br[23] значение vaddq_s32(ar[20], ar[23])
2691 Записывает в bl[24] значение vaddq_s32(al[27], al[24])
2692 Записывает в br[24] значение vaddq_s32(ar[27], ar[24])
2693 Записывает в bl[25] значение vaddq_s32(al[26], al[25])
2694 Записывает в br[25] значение vaddq_s32(ar[26], ar[25])
2695 Записывает в bl[26] значение vsubq_s32(al[25], al[26])
2696 Записывает в br[26] значение vsubq_s32(ar[25], ar[26])
2697 Записывает в bl[27] значение vsubq_s32(al[24], al[27])
2698 Записывает в br[27] значение vsubq_s32(ar[24], ar[27])
2699 Записывает в bl[28] значение vsubq_s32(al[31], al[28])
2700 Записывает в br[28] значение vsubq_s32(ar[31], ar[28])
2701 Записывает в bl[29] значение vsubq_s32(al[30], al[29])
2702 Записывает в br[29] значение vsubq_s32(ar[30], ar[29])
2703 Записывает в bl[30] значение vaddq_s32(al[29], al[30])
2704 Записывает в br[30] значение vaddq_s32(ar[29], ar[30])
2705 Записывает в bl[31] значение vaddq_s32(al[28], al[31])
2706 Записывает в br[31] значение vaddq_s32(ar[28], ar[31])
2709 Записывает в al[0] значение bl[0]
2710 Записывает в ar[0] значение br[0]
2711 Записывает в al[1] значение bl[1]
2712 Записывает в ar[1] значение br[1]
2713 Записывает в al[2] значение bl[2]
2714 Записывает в ar[2] значение br[2]
2715 Записывает в al[3] значение bl[3]
2716 Записывает в ar[3] значение br[3]
2718 Вызывает butterfly_two_coeff_s32(bl[7], br[7], bl[4], br[4], cospi_4_64, cospi_28_64, &al[4], &ar[4], &al[7], &ar[7])
2720 Вызывает butterfly_two_coeff_s32(bl[6], br[6], bl[5], br[5], cospi_20_64, cospi_12_64, &al[5], &ar[5], &al[6], &ar[6])
2723 Записывает в al[8] значение vaddq_s32(bl[8], bl[9])
2724 Записывает в ar[8] значение vaddq_s32(br[8], br[9])
2725 Записывает в al[9] значение vsubq_s32(bl[8], bl[9])
2726 Записывает в ar[9] значение vsubq_s32(br[8], br[9])
2727 Записывает в al[10] значение vsubq_s32(bl[11], bl[10])
2728 Записывает в ar[10] значение vsubq_s32(br[11], br[10])
2729 Записывает в al[11] значение vaddq_s32(bl[11], bl[10])
2730 Записывает в ar[11] значение vaddq_s32(br[11], br[10])
2731 Записывает в al[12] значение vaddq_s32(bl[12], bl[13])
2732 Записывает в ar[12] значение vaddq_s32(br[12], br[13])
2733 Записывает в al[13] значение vsubq_s32(bl[12], bl[13])
2734 Записывает в ar[13] значение vsubq_s32(br[12], br[13])
2735 Записывает в al[14] значение vsubq_s32(bl[15], bl[14])
2736 Записывает в ar[14] значение vsubq_s32(br[15], br[14])
2737 Записывает в al[15] значение vaddq_s32(bl[15], bl[14])
2738 Записывает в ar[15] значение vaddq_s32(br[15], br[14])
2740 Записывает в al[16] значение bl[16]
2741 Записывает в ar[16] значение br[16]
2742 Записывает в al[19] значение bl[19]
2743 Записывает в ar[19] значение br[19]
2744 Записывает в al[20] значение bl[20]
2745 Записывает в ar[20] значение br[20]
2746 Записывает в al[23] значение bl[23]
2747 Записывает в ar[23] значение br[23]
2748 Записывает в al[24] значение bl[24]
2749 Записывает в ar[24] значение br[24]
2750 Записывает в al[27] значение bl[27]
2751 Записывает в ar[27] значение br[27]
2752 Записывает в al[28] значение bl[28]
2753 Записывает в ar[28] значение br[28]
2754 Записывает в al[31] значение bl[31]
2755 Записывает в ar[31] значение br[31]
2757 Вызывает butterfly_two_coeff_s32(bl[30], br[30], bl[17], br[17], cospi_4_64, cospi_28_64, &al[30], &ar[30], &al[17], &ar[17])
2759 Вызывает butterfly_two_coeff_s32(bl[29], br[29], bl[18], br[18], cospi_28_64, -cospi_4_64, &al[29], &ar[29], &al[18], &ar[18])
2761 Вызывает butterfly_two_coeff_s32(bl[26], br[26], bl[21], br[21], cospi_20_64, cospi_12_64, &al[26], &ar[26], &al[21], &ar[21])
2763 Вызывает butterfly_two_coeff_s32(bl[25], br[25], bl[22], br[22], cospi_12_64, -cospi_20_64, &al[25], &ar[25], &al[22], &ar[22])
2767 Записывает в bl[0] значение al[0]
2768 Записывает в br[0] значение ar[0]
2769 Записывает в bl[1] значение al[1]
2770 Записывает в br[1] значение ar[1]
2771 Записывает в bl[2] значение al[2]
2772 Записывает в br[2] значение ar[2]
2773 Записывает в bl[3] значение al[3]
2774 Записывает в br[3] значение ar[3]
2775 Записывает в bl[4] значение al[4]
2776 Записывает в br[4] значение ar[4]
2777 Записывает в bl[5] значение al[5]
2778 Записывает в br[5] значение ar[5]
2779 Записывает в bl[6] значение al[6]
2780 Записывает в br[6] значение ar[6]
2781 Записывает в bl[7] значение al[7]
2782 Записывает в br[7] значение ar[7]
2784 Вызывает butterfly_two_coeff_s32(al[15], ar[15], al[8], ar[8], cospi_2_64, cospi_30_64, &bl[8], &br[8], &bl[15], &br[15])
2786 Вызывает butterfly_two_coeff_s32(al[14], ar[14], al[9], ar[9], cospi_18_64, cospi_14_64, &bl[9], &br[9], &bl[14], &br[14])
2788 Вызывает butterfly_two_coeff_s32(al[13], ar[13], al[10], ar[10], cospi_10_64, cospi_22_64, &bl[10], &br[10], &bl[13], &br[13])
2790 Вызывает butterfly_two_coeff_s32(al[12], ar[12], al[11], ar[11], cospi_26_64, cospi_6_64, &bl[11], &br[11], &bl[12], &br[12])
2793 Записывает в bl[16] значение vaddq_s32(al[16], al[17])
2794 Записывает в br[16] значение vaddq_s32(ar[16], ar[17])
2795 Записывает в bl[17] значение vsubq_s32(al[16], al[17])
2796 Записывает в br[17] значение vsubq_s32(ar[16], ar[17])
2797 Записывает в bl[18] значение vsubq_s32(al[19], al[18])
2798 Записывает в br[18] значение vsubq_s32(ar[19], ar[18])
2799 Записывает в bl[19] значение vaddq_s32(al[19], al[18])
2800 Записывает в br[19] значение vaddq_s32(ar[19], ar[18])
2801 Записывает в bl[20] значение vaddq_s32(al[20], al[21])
2802 Записывает в br[20] значение vaddq_s32(ar[20], ar[21])
2803 Записывает в bl[21] значение vsubq_s32(al[20], al[21])
2804 Записывает в br[21] значение vsubq_s32(ar[20], ar[21])
2805 Записывает в bl[22] значение vsubq_s32(al[23], al[22])
2806 Записывает в br[22] значение vsubq_s32(ar[23], ar[22])
2807 Записывает в bl[23] значение vaddq_s32(al[23], al[22])
2808 Записывает в br[23] значение vaddq_s32(ar[23], ar[22])
2809 Записывает в bl[24] значение vaddq_s32(al[24], al[25])
2810 Записывает в br[24] значение vaddq_s32(ar[24], ar[25])
2811 Записывает в bl[25] значение vsubq_s32(al[24], al[25])
2812 Записывает в br[25] значение vsubq_s32(ar[24], ar[25])
2813 Записывает в bl[26] значение vsubq_s32(al[27], al[26])
2814 Записывает в br[26] значение vsubq_s32(ar[27], ar[26])
2815 Записывает в bl[27] значение vaddq_s32(al[27], al[26])
2816 Записывает в br[27] значение vaddq_s32(ar[27], ar[26])
2817 Записывает в bl[28] значение vaddq_s32(al[28], al[29])
2818 Записывает в br[28] значение vaddq_s32(ar[28], ar[29])
2819 Записывает в bl[29] значение vsubq_s32(al[28], al[29])
2820 Записывает в br[29] значение vsubq_s32(ar[28], ar[29])
2821 Записывает в bl[30] значение vsubq_s32(al[31], al[30])
2822 Записывает в br[30] значение vsubq_s32(ar[31], ar[30])
2823 Записывает в bl[31] значение vaddq_s32(al[31], al[30])
2824 Записывает в br[31] значение vaddq_s32(ar[31], ar[30])
2827 Записывает в left[0] значение bl[0]
2828 Записывает в right[0] значение br[0]
2829 Записывает в left[16] значение bl[1]
2830 Записывает в right[16] значение br[1]
2831 Записывает в left[8] значение bl[2]
2832 Записывает в right[8] значение br[2]
2833 Записывает в left[24] значение bl[3]
2834 Записывает в right[24] значение br[3]
2835 Записывает в left[4] значение bl[4]
2836 Записывает в right[4] значение br[4]
2837 Записывает в left[20] значение bl[5]
2838 Записывает в right[20] значение br[5]
2839 Записывает в left[12] значение bl[6]
2840 Записывает в right[12] значение br[6]
2841 Записывает в left[28] значение bl[7]
2842 Записывает в right[28] значение br[7]
2843 Записывает в left[2] значение bl[8]
2844 Записывает в right[2] значение br[8]
2845 Записывает в left[18] значение bl[9]
2846 Записывает в right[18] значение br[9]
2847 Записывает в left[10] значение bl[10]
2848 Записывает в right[10] значение br[10]
2849 Записывает в left[26] значение bl[11]
2850 Записывает в right[26] значение br[11]
2851 Записывает в left[6] значение bl[12]
2852 Записывает в right[6] значение br[12]
2853 Записывает в left[22] значение bl[13]
2854 Записывает в right[22] значение br[13]
2855 Записывает в left[14] значение bl[14]
2856 Записывает в right[14] значение br[14]
2857 Записывает в left[30] значение bl[15]
2858 Записывает в right[30] значение br[15]
2860 Вызывает butterfly_two_coeff_s32(bl[31], br[31], bl[16], br[16], cospi_1_64, cospi_31_64, &al[1], &ar[1], &al[31], &ar[31])
2862 Записывает в left[1] значение al[1]
2863 Записывает в right[1] значение ar[1]
2864 Записывает в left[31] значение al[31]
2865 Записывает в right[31] значение ar[31]
2867 Вызывает butterfly_two_coeff_s32(bl[30], br[30], bl[17], br[17], cospi_17_64, cospi_15_64, &al[17], &ar[17], &al[15], &ar[15])
2869 Записывает в left[17] значение al[17]
2870 Записывает в right[17] значение ar[17]
2871 Записывает в left[15] значение al[15]
2872 Записывает в right[15] значение ar[15]
2874 Вызывает butterfly_two_coeff_s32(bl[29], br[29], bl[18], br[18], cospi_9_64, cospi_23_64, &al[9], &ar[9], &al[23], &ar[23])
2876 Записывает в left[9] значение al[9]
2877 Записывает в right[9] значение ar[9]
2878 Записывает в left[23] значение al[23]
2879 Записывает в right[23] значение ar[23]
2881 Вызывает butterfly_two_coeff_s32(bl[28], br[28], bl[19], br[19], cospi_25_64, cospi_7_64, &al[25], &ar[25], &al[7], &ar[7])
2883 Записывает в left[25] значение al[25]
2884 Записывает в right[25] значение ar[25]
2885 Записывает в left[7] значение al[7]
2886 Записывает в right[7] значение ar[7]
2888 Вызывает butterfly_two_coeff_s32(bl[27], br[27], bl[20], br[20], cospi_5_64, cospi_27_64, &al[5], &ar[5], &al[27], &ar[27])
2890 Записывает в left[5] значение al[5]
2891 Записывает в right[5] значение ar[5]
2892 Записывает в left[27] значение al[27]
2893 Записывает в right[27] значение ar[27]
2895 Вызывает butterfly_two_coeff_s32(bl[26], br[26], bl[21], br[21], cospi_21_64, cospi_11_64, &al[21], &ar[21], &al[11], &ar[11])
2897 Записывает в left[21] значение al[21]
2898 Записывает в right[21] значение ar[21]
2899 Записывает в left[11] значение al[11]
2900 Записывает в right[11] значение ar[11]
2902 Вызывает butterfly_two_coeff_s32(bl[25], br[25], bl[22], br[22], cospi_13_64, cospi_19_64, &al[13], &ar[13], &al[19], &ar[19])
2904 Записывает в left[13] значение al[13]
2905 Записывает в right[13] значение ar[13]
2906 Записывает в left[19] значение al[19]
2907 Записывает в right[19] значение ar[19]
2909 Вызывает butterfly_two_coeff_s32(bl[24], br[24], bl[23], br[23], cospi_29_64, cospi_3_64, &al[29], &ar[29], &al[3], &ar[3])
2911 Записывает в left[29] значение al[29]
2912 Записывает в right[29] значение ar[29]
2913 Записывает в left[3] значение al[3]
2914 Записывает в right[3] значение ar[3]
```

<a id="sym-2048999"></a>

## vpx_fdct4x4_pass1_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct4x4_neon.h, строка 16 · function

```
INLINE void vpx_fdct4x4_pass1_neon(int16x4_t * in)
```

AST · строки 16–45

```
17 Объявляет — int16x4_t out[4];
19 Объявляет — const int16x8_t input_01 = vcombine_s16(in[0], in[1]);
20 Объявляет — const int16x8_t input_32 = vcombine_s16(in[3], in[2]);
23 Объявляет — const int16x8_t s_01 = vaddq_s16(input_01, input_32);
24 Объявляет — const int16x8_t s_32 = vsubq_s16(input_01, input_32);
27 Объявляет — const int16x4_t s_0 = vget_low_s16(s_01);
28 Объявляет — const int16x4_t s_1 = vget_high_s16(s_01);
29 Объявляет — const int16x4_t s_2 = vget_high_s16(s_32);
30 Объявляет — const int16x4_t s_3 = vget_low_s16(s_32);
33 Вызывает butterfly_one_coeff_s16_fast_half(s_0, s_1, cospi_16_64, &out[0], &out[2])
37 Вызывает butterfly_two_coeff_half(s_3, s_2, cospi_8_64, cospi_24_64, &out[1], &out[3])
39 Вызывает transpose_s16_4x4d(&out[0], &out[1], &out[2], &out[3])
41 Записывает в in[0] значение out[0]
42 Записывает в in[1] значение out[1]
43 Записывает в in[2] значение out[2]
44 Записывает в in[3] значение out[3]
```

<a id="sym-2049000"></a>

## vpx_fdct4x4_pass2_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/libvpx/source/libvpx/vpx_dsp/arm/fdct4x4_neon.h, строка 47 · function

```
INLINE void vpx_fdct4x4_pass2_neon(int16x4_t * in)
```

AST · строки 47–77

```
48 Объявляет — int16x4_t out[4];
50 Объявляет — const int16x8_t input_01 = vcombine_s16(in[0], in[1]);
51 Объявляет — const int16x8_t input_32 = vcombine_s16(in[3], in[2]);
54 Объявляет — const int16x8_t s_01 = vaddq_s16(input_01, input_32);
55 Объявляет — const int16x8_t s_32 = vsubq_s16(input_01, input_32);
58 Объявляет — const int16x4_t s_0 = vget_low_s16(s_01);
59 Объявляет — const int16x4_t s_1 = vget_high_s16(s_01);
60 Объявляет — const int16x4_t s_2 = vget_high_s16(s_32);
61 Объявляет — const int16x4_t s_3 = vget_low_s16(s_32);
64 Вызывает butterfly_one_coeff_s16_s32_fast_narrow_half(s_0, s_1, cospi_16_64, &out[0], &out[2])
69 Вызывает butterfly_two_coeff_half(s_3, s_2, cospi_8_64, cospi_24_64, &out[1], &out[3])
71 Вызывает transpose_s16_4x4d(&out[0], &out[1], &out[2], &out[3])
73 Записывает в in[0] значение out[0]
74 Записывает в in[1] значение out[1]
75 Записывает в in[2] значение out[2]
76 Записывает в in[3] значение out[3]
```

