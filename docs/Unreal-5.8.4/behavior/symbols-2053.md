# Записи 2052001–2053000

[По модулям](README.md) · [Предыдущий том](symbols-2052.md) · [Следующий том](symbols-2054.md)

<a id="sym-2052001"></a>

## pitch_downsample

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 53 · prototype

```
void pitch_downsample(celt_sig * OPUS_RESTRICT x[],opus_val16 * OPUS_RESTRICT x_lp,int len,int C,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052002"></a>

## pitch_search

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 56 · prototype

```
void pitch_search(const opus_val16 * OPUS_RESTRICT x_lp,opus_val16 * OPUS_RESTRICT y,int len,int max_pitch,int * pitch,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052003"></a>

## remove_doubling

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 59 · prototype

```
opus_val16 remove_doubling(opus_val16 * x,int maxperiod,int minperiod,int N,int * T0,int prev_period,opus_val16 prev_gain,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052004"></a>

## xcorr_kernel_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 65 · function

```
OPUS_INLINE void xcorr_kernel_c(const opus_val16 * x,const opus_val16 * y,opus_val32 sum[4],int len)
```

AST · строки 65–129

```
67 Объявляет — int j;
68 Объявляет — opus_val16 y_0, y_1, y_2, y_3;
69 Вызывает celt_assert(len>=3)
70 Записывает в y_3 значение 0
71 Записывает в y_0 значение *y++
72 Записывает в y_1 значение *y++
73 Записывает в y_2 значение *y++
74 Цикл — for (j=0;j<len-3;j+=4)
76   Объявляет — opus_val16 tmp;
77   Записывает в tmp значение *x++
78   Записывает в y_3 значение *y++
79   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_0)
80   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_1)
81   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_2)
82   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_3)
83   Записывает в tmp значение *x++
84   Записывает в y_0 значение *y++
85   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_1)
86   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_2)
87   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_3)
88   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_0)
89   Записывает в tmp значение *x++
90   Записывает в y_1 значение *y++
91   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_2)
92   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_3)
93   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_0)
94   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_1)
95   Записывает в tmp значение *x++
96   Записывает в y_2 значение *y++
97   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_3)
98   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_0)
99   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_1)
100   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_2)
102 Если (j++<len)
104   Объявляет — opus_val16 tmp = *x++;
105   Записывает в y_3 значение *y++
106   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_0)
107   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_1)
108   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_2)
109   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_3)
111 Если (j++<len)
113   Объявляет — opus_val16 tmp=*x++;
114   Записывает в y_0 значение *y++
115   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_1)
116   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_2)
117   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_3)
118   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_0)
120 Если (j<len)
122   Объявляет — opus_val16 tmp=*x++;
123   Записывает в y_1 значение *y++
124   Записывает в sum[0] значение MAC16_16(sum[0],tmp,y_2)
125   Записывает в sum[1] значение MAC16_16(sum[1],tmp,y_3)
126   Записывает в sum[2] значение MAC16_16(sum[2],tmp,y_0)
127   Записывает в sum[3] значение MAC16_16(sum[3],tmp,y_1)
```

<a id="sym-2052005"></a>

## dual_inner_prod_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 137 · function

```
OPUS_INLINE void dual_inner_prod_c(const opus_val16 * x,const opus_val16 * y01,const opus_val16 * y02,int N,opus_val32 * xy1,opus_val32 * xy2)
```

AST · строки 137–150

```
140 Объявляет — int i;
141 Объявляет — opus_val32 xy01=0;
142 Объявляет — opus_val32 xy02=0;
143 Цикл — for (i=0;i<N;i++)
145   Записывает в xy01 значение MAC16_16(xy01, x[i], y01[i])
146   Записывает в xy02 значение MAC16_16(xy02, x[i], y02[i])
148 Записывает в *xy1 значение xy01
149 Записывает в *xy2 значение xy02
```

<a id="sym-2052006"></a>

## celt_inner_prod_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 159 · function

```
OPUS_INLINE opus_val32 celt_inner_prod_c(const opus_val16 * x,const opus_val16 * y,int N)
```

AST · строки 159–167

```
162 Объявляет — int i;
163 Объявляет — opus_val32 xy=0;
164 Цикл — for (i=0;i<N;i++)
165   Записывает в xy значение MAC16_16(xy, x[i], y[i])
166 Возвращает xy
```

<a id="sym-2052007"></a>

## comb_filter_const_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 175 · prototype

```
void comb_filter_const_c(opus_val32 * y,opus_val32 * x,int T,int N,opus_val16 g10,opus_val16 g11,opus_val16 g12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052008"></a>

## celt_pitch_xcorr_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/pitch.h, строка 185 · prototype

```
opus_val32 celt_pitch_xcorr_c(const opus_val16 * _x,const opus_val16 * _y,opus_val32 * xcorr,int len,int max_pitch,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052009"></a>

## amp2Log2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 44 · prototype

```
void amp2Log2(const CELTMode * m,int effEnd,int end,celt_ener * bandE,opus_val16 * bandLogE,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052010"></a>

## log2Amp

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 47 · prototype

```
void log2Amp(const CELTMode * m,int start,int end,celt_ener * eBands,const opus_val16 * oldEBands,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052011"></a>

## quant_coarse_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 50 · prototype

```
void quant_coarse_energy(const CELTMode * m,int start,int end,int effEnd,const opus_val16 * eBands,opus_val16 * oldEBands,opus_uint32 budget,opus_val16 * error,ec_enc * enc,int C,int LM,int nbAvailableBytes,int force_intra,opus_val32 * delayedIntra,int two_pass,int loss_rate,int lfe)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052012"></a>

## quant_fine_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 56 · prototype

```
void quant_fine_energy(const CELTMode * m,int start,int end,opus_val16 * oldEBands,opus_val16 * error,int * fine_quant,ec_enc * enc,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052013"></a>

## quant_energy_finalise

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 58 · prototype

```
void quant_energy_finalise(const CELTMode * m,int start,int end,opus_val16 * oldEBands,opus_val16 * error,int * fine_quant,int * fine_priority,int bits_left,ec_enc * enc,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052014"></a>

## unquant_coarse_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 60 · prototype

```
void unquant_coarse_energy(const CELTMode * m,int start,int end,opus_val16 * oldEBands,int intra,ec_dec * dec,int C,int LM)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052015"></a>

## unquant_fine_energy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 62 · prototype

```
void unquant_fine_energy(const CELTMode * m,int start,int end,opus_val16 * oldEBands,int * fine_quant,ec_dec * dec,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052016"></a>

## unquant_energy_finalise

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/quant_bands.h, строка 64 · prototype

```
void unquant_energy_finalise(const CELTMode * m,int start,int end,opus_val16 * oldEBands,int * fine_quant,int * fine_priority,int bits_left,ec_dec * dec,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052017"></a>

## compute_pulse_cache

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/rate.h, строка 46 · prototype

```
void compute_pulse_cache(CELTMode * m,int LM)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052018"></a>

## get_pulses

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/rate.h, строка 48 · function

```
OPUS_INLINE int get_pulses(int i)
```

AST · строки 48–51

```
50 Возвращает i<8 ? i : (8 + (i&7)) << ((i>>3)-1)
```

<a id="sym-2052019"></a>

## bits2pulses

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/rate.h, строка 53 · function

```
OPUS_INLINE int bits2pulses(const CELTMode * m,int band,int LM,int bits)
```

AST · строки 53–78

```
55 Объявляет — int i;
56 Объявляет — int lo, hi;
57 Объявляет — const unsigned char *cache;
59 Операция — LM++
60 Записывает в cache значение m->cache.bits + m->cache.index[LM*m->nbEBands+band]
62 Записывает в lo значение 0
63 Записывает в hi значение cache[0]
64 Операция — bits--
65 Цикл — for (i=0;i<LOG_MAX_PSEUDO;i++)
67   Объявляет — int mid = (lo+hi+1)>>1;
69   Если ((int)cache[mid] >= bits)
70     Записывает в hi значение mid
71   Иначе
72     Записывает в lo значение mid
74 Если (bits- (lo == 0 ? -1 : (int)cache[lo]) <= (int)cache[hi]-bits)
75   Возвращает lo
76 Иначе
77   Возвращает hi
```

<a id="sym-2052020"></a>

## pulses2bits

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/rate.h, строка 80 · function

```
OPUS_INLINE int pulses2bits(const CELTMode * m,int band,int LM,int pulses)
```

AST · строки 80–87

```
82 Объявляет — const unsigned char *cache;
84 Операция — LM++
85 Записывает в cache значение m->cache.bits + m->cache.index[LM*m->nbEBands+band]
86 Возвращает pulses == 0 ? 0 : cache[pulses]+1
```

<a id="sym-2052021"></a>

## clt_compute_allocation

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/rate.h, строка 98 · prototype

```
int clt_compute_allocation(const CELTMode * m,int start,int end,const int * offsets,const int * cap,int alloc_trim,int * intensity,int * dual_stereo,opus_int32 total,opus_int32 * balance,int * pulses,int * ebits,int * fine_priority,int C,int LM,ec_ctx * ec,int encode,int prev,int signalBandwidth)
```

Комментарий исходника

```
Compute the pulse allocation, i.e. how many pulses will go in each
band.
@param m mode
@param offsets Requested increase or decrease in the number of bits for
each band
@param total Number of bands
@param pulses Number of pulses per band (returned)
@return Total number of bits allocated
```

<a id="sym-2052022"></a>

## _opus_false

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/stack_alloc.h, строка 175 · function

```
OPUS_INLINE int _opus_false(void)
```

AST · строки 175–175

```
175 Возвращает 0
```

<a id="sym-2052023"></a>

## exp_rotation

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 44 · prototype

```
void exp_rotation(celt_norm * X,int len,int dir,int stride,int K,int spread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052024"></a>

## op_pvq_search_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 46 · prototype

```
opus_val16 op_pvq_search_c(celt_norm * X,int * iy,int K,int N,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052025"></a>

## alg_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 62 · prototype

```
unsigned alg_quant(celt_norm * X,int N,int K,int spread,int B,ec_enc * enc,opus_val16 gain,int resynth,int arch)
```

Комментарий исходника

```
Algebraic pulse-vector quantiser. The signal x is replaced by the sum of
the pitch and a combination of pulses such that its norm is still equal
to 1. This is the function that will typically require the most CPU.
@param X Residual signal to quantise/encode (returns quantised version)
@param N Number of samples to encode
@param K Number of pulses to use
@param enc Entropy encoder state
@ret A mask indicating which blocks in the band received pulses
```

<a id="sym-2052026"></a>

## alg_unquant

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 72 · prototype

```
unsigned alg_unquant(celt_norm * X,int N,int K,int spread,int B,ec_dec * dec,opus_val16 gain)
```

Комментарий исходника

```
Algebraic pulse decoder
@param X Decoded normalised spectrum (returned)
@param N Number of samples to decode
@param K Number of pulses to use
@param dec Entropy decoder state
@ret A mask indicating which blocks in the band received pulses
```

<a id="sym-2052027"></a>

## renormalise_vector

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 75 · prototype

```
void renormalise_vector(celt_norm * X,int N,opus_val16 gain,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052028"></a>

## stereo_itheta

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/vq.h, строка 77 · prototype

```
int stereo_itheta(const celt_norm * X,const celt_norm * Y,int stereo,int N,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052029"></a>

## celt_fir_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/celt_lpc_sse.h, строка 37 · prototype

```
void celt_fir_sse4_1(const opus_val16 * x,const opus_val16 * num,opus_val16 * y,int N,int ord,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052030"></a>

## xcorr_kernel_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 41 · prototype

```
void xcorr_kernel_sse4_1(const opus_int16 * x,const opus_int16 * y,opus_val32 sum[4],int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052031"></a>

## xcorr_kernel_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 49 · prototype

```
void xcorr_kernel_sse(const opus_val16 * x,const opus_val16 * y,opus_val32 sum[4],int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052032"></a>

## celt_inner_prod_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 81 · prototype

```
opus_val32 celt_inner_prod_sse4_1(const opus_int16 * x,const opus_int16 * y,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052033"></a>

## celt_inner_prod_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 88 · prototype

```
opus_val32 celt_inner_prod_sse2(const opus_int16 * x,const opus_int16 * y,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052034"></a>

## celt_inner_prod_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 95 · prototype

```
opus_val32 celt_inner_prod_sse(const opus_val16 * x,const opus_val16 * y,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052035"></a>

## dual_inner_prod_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 140 · prototype

```
void dual_inner_prod_sse(const opus_val16 * x,const opus_val16 * y01,const opus_val16 * y02,int N,opus_val32 * xy1,opus_val32 * xy2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052036"></a>

## comb_filter_const_sse

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/pitch_sse.h, строка 147 · prototype

```
void comb_filter_const_sse(opus_val32 * y,opus_val32 * x,int T,int N,opus_val16 g10,opus_val16 g11,opus_val16 g12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052037"></a>

## op_pvq_search_sse2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/vq_sse.h, строка 33 · prototype

```
opus_val16 op_pvq_search_sse2(celt_norm * _X,int * iy,int K,int N,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052038"></a>

## opus_select_arch

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/celt/x86/x86cpu.h, строка 56 · prototype

```
int opus_select_arch(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052039"></a>

## opus_encoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 171 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_encoder_get_size(int channels)
```

Комментарий исходника

```
Gets the size of an <code>OpusEncoder</code> structure.
@param[in] channels <tt>int</tt>: Number of channels.
                                  This must be 1 or 2.
@returns The size in bytes.
```

<a id="sym-2052040"></a>

## opus_encoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 208 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusEncoder * opus_encoder_create(opus_int32 Fs,int channels,int application,int * error)
```

Комментарий исходника

```
Allocates and initializes an encoder state.
There are three coding modes:

@ref OPUS_APPLICATION_VOIP gives best quality at a given bitrate for voice
   signals. It enhances the  input signal by high-pass filtering and
   emphasizing formants and harmonics. Optionally  it includes in-band
   forward error correction to protect against packet loss. Use this
   mode for typical VoIP applications. Because of the enhancement,
   even at high bitrates the output may sound different from the input.

@ref OPUS_APPLICATION_AUDIO gives best quality at a given bitrate for most
   non-voice signals like music. Use this mode for music and mixed
   (music/voice) content, broadcast, and applications requiring less
   than 15 ms of coding delay.

@ref OPUS_APPLICATION_RESTRICTED_LOWDELAY configures low-delay mode that
   disables the speech-optimized mode in exchange for slightly reduced delay.
   This mode can only be set on an newly initialized or freshly reset encoder
   because it changes the codec delay.

This is useful when the caller knows that the speech-optimized modes will not be needed (use with caution).
@param [in] Fs <tt>opus_int32</tt>: Sampling rate of input signal (Hz)
                                    This must be one of 8000, 12000, 16000,
                                    24000, or 48000.
@param [in] channels <tt>int</tt>: Number of channels (1 or 2) in input signal
@param [in] application <tt>int</tt>: Coding mode (one of @ref OPUS_APPLICATION_VOIP, @ref OPUS_APPLICATION_AUDIO, or @ref OPUS_APPLICATION_RESTRICTED_LOWDELAY)
@param [out] error <tt>int*</tt>: @ref opus_errorcodes
@note Regardless of the sampling rate and number channels selected, the Opus encoder
can switch to a lower audio bandwidth or number of channels if the bitrate
selected is too low. This also means that it is safe to always use 48 kHz stereo input
and let the encoder optimize the encoding.
```

<a id="sym-2052041"></a>

## opus_encoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 228 · prototype

```
OPUS_EXPORT int opus_encoder_init(OpusEncoder * st,opus_int32 Fs,int channels,int application)
```

Комментарий исходника

```
Initializes a previously allocated encoder state
The memory pointed to by st must be at least the size returned by opus_encoder_get_size().
This is intended for applications which use their own allocator instead of malloc.
@see opus_encoder_create(),opus_encoder_get_size()
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@param [in] st <tt>OpusEncoder*</tt>: Encoder state
@param [in] Fs <tt>opus_int32</tt>: Sampling rate of input signal (Hz)
                                     This must be one of 8000, 12000, 16000,
                                     24000, or 48000.
@param [in] channels <tt>int</tt>: Number of channels (1 or 2) in input signal
@param [in] application <tt>int</tt>: Coding mode (one of OPUS_APPLICATION_VOIP, OPUS_APPLICATION_AUDIO, or OPUS_APPLICATION_RESTRICTED_LOWDELAY)
@retval #OPUS_OK Success or @ref opus_errorcodes
```

<a id="sym-2052042"></a>

## opus_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 263 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_encode(OpusEncoder * st,const opus_int16 * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes an Opus frame.
@param [in] st <tt>OpusEncoder*</tt>: Encoder state
@param [in] pcm <tt>opus_int16*</tt>: Input signal (interleaved if 2 channels). length is frame_size*channels*sizeof(opus_int16)
@param [in] frame_size <tt>int</tt>: Number of samples per channel in the
                                     input signal.
                                     This must be an Opus frame size for
                                     the encoder's sampling rate.
                                     For example, at 48 kHz the permitted
                                     values are 120, 240, 480, 960, 1920,
                                     and 2880.
                                     Passing in a duration of less than
                                     10 ms (480 samples at 48 kHz) will
                                     prevent the encoder from using the LPC
                                     or hybrid modes.
@param [out] data <tt>unsigned char*</tt>: Output payload.
                                           This must contain storage for at
                                           least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052043"></a>

## opus_encode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 304 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_encode_float(OpusEncoder * st,const float * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes an Opus frame from floating point input.
@param [in] st <tt>OpusEncoder*</tt>: Encoder state
@param [in] pcm <tt>float*</tt>: Input in float format (interleaved if 2 channels), with a normal range of +/-1.0.
         Samples with a range beyond +/-1.0 are supported but will
         be clipped by decoders using the integer API and should
         only be used if it is known that the far end supports
         extended dynamic range.
         length is frame_size*channels*sizeof(float)
@param [in] frame_size <tt>int</tt>: Number of samples per channel in the
                                     input signal.
                                     This must be an Opus frame size for
                                     the encoder's sampling rate.
                                     For example, at 48 kHz the permitted
                                     values are 120, 240, 480, 960, 1920,
                                     and 2880.
                                     Passing in a duration of less than
                                     10 ms (480 samples at 48 kHz) will
                                     prevent the encoder from using the LPC
                                     or hybrid modes.
@param [out] data <tt>unsigned char*</tt>: Output payload.
                                           This must contain storage for at
                                           least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052044"></a>

## opus_encoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 315 · prototype

```
OPUS_EXPORT void opus_encoder_destroy(OpusEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusEncoder</code> allocated by opus_encoder_create().
@param[in] st <tt>OpusEncoder*</tt>: State to be freed.
```

<a id="sym-2052045"></a>

## opus_encoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 328 · prototype

```
OPUS_EXPORT int opus_encoder_ctl(OpusEncoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on an Opus encoder.

Generally the request and subsequent arguments are generated
by a convenience macro.
@param st <tt>OpusEncoder*</tt>: Encoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls or
               @ref opus_encoderctls.
@see opus_genericctls
@see opus_encoderctls
```

<a id="sym-2052046"></a>

## opus_decoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 406 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_decoder_get_size(int channels)
```

Комментарий исходника

```
Gets the size of an <code>OpusDecoder</code> structure.
@param [in] channels <tt>int</tt>: Number of channels.
                                   This must be 1 or 2.
@returns The size in bytes.
```

<a id="sym-2052047"></a>

## opus_decoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 423 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusDecoder * opus_decoder_create(opus_int32 Fs,int channels,int * error)
```

Комментарий исходника

```
Allocates and initializes a decoder state.
@param [in] Fs <tt>opus_int32</tt>: Sample rate to decode at (Hz).
                                    This must be one of 8000, 12000, 16000,
                                    24000, or 48000.
@param [in] channels <tt>int</tt>: Number of channels (1 or 2) to decode
@param [out] error <tt>int*</tt>: #OPUS_OK Success or @ref opus_errorcodes

Internally Opus stores data at 48000 Hz, so that should be the default
value for Fs. However, the decoder can efficiently decode to buffers
at 8, 12, 16, and 24 kHz so if for some reason the caller cannot use
data at the full sample rate, or knows the compressed data doesn't
use the full frequency range, it can request decoding at a reduced
rate. Likewise, the decoder is capable of filling in either mono or
interleaved stereo pcm buffers, at the caller's request.
```

<a id="sym-2052048"></a>

## opus_decoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 440 · prototype

```
OPUS_EXPORT int opus_decoder_init(OpusDecoder * st,opus_int32 Fs,int channels)
```

Комментарий исходника

```
Initializes a previously allocated decoder state.
The state must be at least the size returned by opus_decoder_get_size().
This is intended for applications which use their own allocator instead of malloc. @see opus_decoder_create,opus_decoder_get_size
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@param [in] st <tt>OpusDecoder*</tt>: Decoder state.
@param [in] Fs <tt>opus_int32</tt>: Sampling rate to decode to (Hz).
                                    This must be one of 8000, 12000, 16000,
                                    24000, or 48000.
@param [in] channels <tt>int</tt>: Number of channels (1 or 2) to decode
@retval #OPUS_OK Success or @ref opus_errorcodes
```

<a id="sym-2052049"></a>

## opus_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 462 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_decode(OpusDecoder * st,const unsigned char * data,opus_int32 len,opus_int16 * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode an Opus packet.
@param [in] st <tt>OpusDecoder*</tt>: Decoder state
@param [in] data <tt>char*</tt>: Input payload. Use a NULL pointer to indicate packet loss
@param [in] len <tt>opus_int32</tt>: Number of bytes in payload*
@param [out] pcm <tt>opus_int16*</tt>: Output signal (interleaved if 2 channels). length
 is frame_size*channels*sizeof(opus_int16)
@param [in] frame_size Number of samples per channel of available space in \a pcm.
 If this is less than the maximum packet duration (120ms; 5760 for 48kHz), this function will
 not be capable of decoding some packets. In the case of PLC (data==NULL) or FEC (decode_fec=1),
 then frame_size needs to be exactly the duration of audio that is missing, otherwise the
 decoder will not be in the optimal state to decode the next incoming packet. For the PLC and
 FEC cases, frame_size <b>must</b> be a multiple of 2.5 ms.
@param [in] decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band forward error correction data be
 decoded. If no such data is available, the frame is decoded as if it were lost.
@returns Number of decoded samples or @ref opus_errorcodes
```

<a id="sym-2052050"></a>

## opus_decode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 487 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_decode_float(OpusDecoder * st,const unsigned char * data,opus_int32 len,float * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode an Opus packet with floating point output.
@param [in] st <tt>OpusDecoder*</tt>: Decoder state
@param [in] data <tt>char*</tt>: Input payload. Use a NULL pointer to indicate packet loss
@param [in] len <tt>opus_int32</tt>: Number of bytes in payload
@param [out] pcm <tt>float*</tt>: Output signal (interleaved if 2 channels). length
 is frame_size*channels*sizeof(float)
@param [in] frame_size Number of samples per channel of available space in \a pcm.
 If this is less than the maximum packet duration (120ms; 5760 for 48kHz), this function will
 not be capable of decoding some packets. In the case of PLC (data==NULL) or FEC (decode_fec=1),
 then frame_size needs to be exactly the duration of audio that is missing, otherwise the
 decoder will not be in the optimal state to decode the next incoming packet. For the PLC and
 FEC cases, frame_size <b>must</b> be a multiple of 2.5 ms.
@param [in] decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band forward error correction data be
 decoded. If no such data is available the frame is decoded as if it were lost.
@returns Number of decoded samples or @ref opus_errorcodes
```

<a id="sym-2052051"></a>

## opus_decoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 507 · prototype

```
OPUS_EXPORT int opus_decoder_ctl(OpusDecoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on an Opus decoder.

Generally the request and subsequent arguments are generated
by a convenience macro.
@param st <tt>OpusDecoder*</tt>: Decoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls or
               @ref opus_decoderctls.
@see opus_genericctls
@see opus_decoderctls
```

<a id="sym-2052052"></a>

## opus_decoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 512 · prototype

```
OPUS_EXPORT void opus_decoder_destroy(OpusDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusDecoder</code> allocated by opus_decoder_create().
@param[in] st <tt>OpusDecoder*</tt>: State to be freed.
```

<a id="sym-2052053"></a>

## opus_packet_parse

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 527 · prototype

```
OPUS_EXPORT int opus_packet_parse(const unsigned char * data,opus_int32 len,unsigned char * out_toc,const unsigned char * frames[48],opus_int16 size[48],int * payload_offset)
```

Комментарий исходника

```
Parse an opus packet into one or more frames.
Opus_decode will perform this operation internally so most applications do
not need to use this function.
This function does not copy the frames, the returned pointers are pointers into
the input packet.
@param [in] data <tt>char*</tt>: Opus packet to be parsed
@param [in] len <tt>opus_int32</tt>: size of data
@param [out] out_toc <tt>char*</tt>: TOC pointer
@param [out] frames <tt>char*[48]</tt> encapsulated frames
@param [out] size <tt>opus_int16[48]</tt> sizes of the encapsulated frames
@param [out] payload_offset <tt>int*</tt>: returns the position of the payload within the packet (in bytes)
@returns number of frames
```

<a id="sym-2052054"></a>

## opus_packet_get_bandwidth

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 545 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_packet_get_bandwidth(const unsigned char * data)
```

Комментарий исходника

```
Gets the bandwidth of an Opus packet.
@param [in] data <tt>char*</tt>: Opus packet
@retval OPUS_BANDWIDTH_NARROWBAND Narrowband (4kHz bandpass)
@retval OPUS_BANDWIDTH_MEDIUMBAND Mediumband (6kHz bandpass)
@retval OPUS_BANDWIDTH_WIDEBAND Wideband (8kHz bandpass)
@retval OPUS_BANDWIDTH_SUPERWIDEBAND Superwideband (12kHz bandpass)
@retval OPUS_BANDWIDTH_FULLBAND Fullband (20kHz bandpass)
@retval OPUS_INVALID_PACKET The compressed data passed is corrupted or of an unsupported type
```

<a id="sym-2052055"></a>

## opus_packet_get_samples_per_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 556 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_packet_get_samples_per_frame(const unsigned char * data,opus_int32 Fs)
```

Комментарий исходника

```
Gets the number of samples per frame from an Opus packet.
@param [in] data <tt>char*</tt>: Opus packet.
                                 This must contain at least one byte of
                                 data.
@param [in] Fs <tt>opus_int32</tt>: Sampling rate in Hz.
                                    This must be a multiple of 400, or
                                    inaccurate results will be returned.
@returns Number of samples per frame.
```

<a id="sym-2052056"></a>

## opus_packet_get_nb_channels

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 563 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_packet_get_nb_channels(const unsigned char * data)
```

Комментарий исходника

```
Gets the number of channels from an Opus packet.
@param [in] data <tt>char*</tt>: Opus packet
@returns Number of channels
@retval OPUS_INVALID_PACKET The compressed data passed is corrupted or of an unsupported type
```

<a id="sym-2052057"></a>

## opus_packet_get_nb_frames

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 572 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_packet_get_nb_frames(const unsigned char packet[],opus_int32 len)
```

Комментарий исходника

```
Gets the number of frames in an Opus packet.
@param [in] packet <tt>char*</tt>: Opus packet
@param [in] len <tt>opus_int32</tt>: Length of packet
@returns Number of frames
@retval OPUS_BAD_ARG Insufficient data was passed to the function
@retval OPUS_INVALID_PACKET The compressed data passed is corrupted or of an unsupported type
```

<a id="sym-2052058"></a>

## opus_packet_get_nb_samples

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 584 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_packet_get_nb_samples(const unsigned char packet[],opus_int32 len,opus_int32 Fs)
```

Комментарий исходника

```
Gets the number of samples of an Opus packet.
@param [in] packet <tt>char*</tt>: Opus packet
@param [in] len <tt>opus_int32</tt>: Length of packet
@param [in] Fs <tt>opus_int32</tt>: Sampling rate in Hz.
                                    This must be a multiple of 400, or
                                    inaccurate results will be returned.
@returns Number of samples
@retval OPUS_BAD_ARG Insufficient data was passed to the function
@retval OPUS_INVALID_PACKET The compressed data passed is corrupted or of an unsupported type
```

<a id="sym-2052059"></a>

## opus_decoder_get_nb_samples

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 594 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_decoder_get_nb_samples(const OpusDecoder * dec,const unsigned char packet[],opus_int32 len)
```

Комментарий исходника

```
Gets the number of samples of an Opus packet.
@param [in] dec <tt>OpusDecoder*</tt>: Decoder state
@param [in] packet <tt>char*</tt>: Opus packet
@param [in] len <tt>opus_int32</tt>: Length of packet
@returns Number of samples
@retval OPUS_BAD_ARG Insufficient data was passed to the function
@retval OPUS_INVALID_PACKET The compressed data passed is corrupted or of an unsupported type
```

<a id="sym-2052060"></a>

## opus_pcm_soft_clip

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 606 · prototype

```
OPUS_EXPORT void opus_pcm_soft_clip(float * pcm,int frame_size,int channels,float * softclip_mem)
```

Комментарий исходника

```
Applies soft-clipping to bring a float signal within the [-1,1] range. If
the signal is already in that range, nothing is done. If there are values
outside of [-1,1], then the signal is clipped as smoothly as possible to
both fit in the range and avoid creating excessive distortion in the
process.
@param [in,out] pcm <tt>float*</tt>: Input PCM and modified PCM
@param [in] frame_size <tt>int</tt> Number of samples per channel to process
@param [in] channels <tt>int</tt>: Number of channels
@param [in,out] softclip_mem <tt>float*</tt>: State memory for the soft clipping process (one float per channel, initialized to zero)
```

<a id="sym-2052061"></a>

## opus_repacketizer_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 759 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_repacketizer_get_size(void)
```

Комментарий исходника

```
Gets the size of an <code>OpusRepacketizer</code> structure.
@returns The size in bytes.
```

<a id="sym-2052062"></a>

## opus_repacketizer_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 778 · prototype

```
OPUS_EXPORT OpusRepacketizer * opus_repacketizer_init(OpusRepacketizer * rp)
```

Комментарий исходника

```
(Re)initializes a previously allocated repacketizer state.
The state must be at least the size returned by opus_repacketizer_get_size().
This can be used for applications which use their own allocator instead of
malloc().
It must also be called to reset the queue of packets waiting to be
repacketized, which is necessary if the maximum packet duration of 120 ms
is reached or if you wish to submit packets with a different Opus
configuration (coding mode, audio bandwidth, frame size, or channel count).
Failure to do so will prevent a new packet from being added with
opus_repacketizer_cat().
@see opus_repacketizer_create
@see opus_repacketizer_get_size
@see opus_repacketizer_cat
@param rp <tt>OpusRepacketizer*</tt>: The repacketizer state to
                                      (re)initialize.
@returns A pointer to the same repacketizer state that was passed in.
```

<a id="sym-2052063"></a>

## opus_repacketizer_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 783 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusRepacketizer * opus_repacketizer_create(void)
```

Комментарий исходника

```
Allocates memory and initializes the new repacketizer with
opus_repacketizer_init().
```

<a id="sym-2052064"></a>

## opus_repacketizer_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 789 · prototype

```
OPUS_EXPORT void opus_repacketizer_destroy(OpusRepacketizer * rp)
```

Комментарий исходника

```
Frees an <code>OpusRepacketizer</code> allocated by
opus_repacketizer_create().
@param[in] rp <tt>OpusRepacketizer*</tt>: State to be freed.
```

<a id="sym-2052065"></a>

## opus_repacketizer_cat

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 838 · prototype

```
OPUS_EXPORT int opus_repacketizer_cat(OpusRepacketizer * rp,const unsigned char * data,opus_int32 len)
```

Комментарий исходника

```
Add a packet to the current repacketizer state.
This packet must match the configuration of any packets already submitted
for repacketization since the last call to opus_repacketizer_init().
This means that it must have the same coding mode, audio bandwidth, frame
size, and channel count.
This can be checked in advance by examining the top 6 bits of the first
byte of the packet, and ensuring they match the top 6 bits of the first
byte of any previously submitted packet.
The total duration of audio in the repacketizer state also must not exceed
120 ms, the maximum duration of a single packet, after adding this packet.

The contents of the current repacketizer state can be extracted into new
packets using opus_repacketizer_out() or opus_repacketizer_out_range().

In order to add a packet with a different configuration or to add more
audio beyond 120 ms, you must clear the repacketizer state by calling
opus_repacketizer_init().
If a packet is too large to add to the current repacketizer state, no part
of it is added, even if it contains multiple frames, some of which might
fit.
If you wish to be able to add parts of such packets, you should first use
another repacketizer to split the packet into pieces and add them
individually.
@see opus_repacketizer_out_range
@see opus_repacketizer_out
@see opus_repacketizer_init
@param rp <tt>OpusRepacketizer*</tt>: The repacketizer state to which to
                                      add the packet.
@param[in] data <tt>const unsigned char*</tt>: The packet data.
                                               The application must ensure
                                               this pointer remains valid
                                               until the next call to
                                               opus_repacketizer_init() or
                                               opus_repacketizer_destroy().
@param len <tt>opus_int32</tt>: The number of bytes in the packet data.
@returns An error code indicating whether or not the operation succeeded.
@retval #OPUS_OK The packet's contents have been added to the repacketizer
                 state.
@retval #OPUS_INVALID_PACKET The packet did not have a valid TOC sequence,
                             the packet's TOC sequence was not compatible
                             with previously submitted packets (because
                             the coding mode, audio bandwidth, frame size,
                             or channel count did not match), or adding
                             this packet would increase the total amount of
                             audio stored in the repacketizer state to more
                             than 120 ms.
```

<a id="sym-2052066"></a>

## opus_repacketizer_out_range

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 872 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_repacketizer_out_range(OpusRepacketizer * rp,int begin,int end,unsigned char * data,opus_int32 maxlen)
```

Комментарий исходника

```
Construct a new packet from data previously submitted to the repacketizer
state via opus_repacketizer_cat().
@param rp <tt>OpusRepacketizer*</tt>: The repacketizer state from which to
                                      construct the new packet.
@param begin <tt>int</tt>: The index of the first frame in the current
                           repacketizer state to include in the output.
@param end <tt>int</tt>: One past the index of the last frame in the
                         current repacketizer state to include in the
                         output.
@param[out] data <tt>const unsigned char*</tt>: The buffer in which to
                                                store the output packet.
@param maxlen <tt>opus_int32</tt>: The maximum number of bytes to store in
                                   the output buffer. In order to guarantee
                                   success, this should be at least
                                   <code>1276</code> for a single frame,
                                   or for multiple frames,
                                   <code>1277*(end-begin)</code>.
                                   However, <code>1*(end-begin)</code> plus
                                   the size of all packet data submitted to
                                   the repacketizer since the last call to
                                   opus_repacketizer_init() or
                                   opus_repacketizer_create() is also
                                   sufficient, and possibly much smaller.
@returns The total size of the output packet on success, or an error code
         on failure.
@retval #OPUS_BAD_ARG <code>[begin,end)</code> was an invalid range of
                      frames (begin < 0, begin >= end, or end >
                      opus_repacketizer_get_nb_frames()).
@retval #OPUS_BUFFER_TOO_SMALL \a maxlen was insufficient to contain the
                               complete output packet.
```

<a id="sym-2052067"></a>

## opus_repacketizer_get_nb_frames

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 884 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_repacketizer_get_nb_frames(OpusRepacketizer * rp)
```

Комментарий исходника

```
Return the total number of frames contained in packet data submitted to
the repacketizer state so far via opus_repacketizer_cat() since the last
call to opus_repacketizer_init() or opus_repacketizer_create().
This defines the valid range of packets that can be extracted with
opus_repacketizer_out_range() or opus_repacketizer_out().
@param rp <tt>OpusRepacketizer*</tt>: The repacketizer state containing the
                                      frames.
@returns The total number of frames contained in the packet data submitted
         to the repacketizer state.
```

<a id="sym-2052068"></a>

## opus_repacketizer_out

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 915 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_repacketizer_out(OpusRepacketizer * rp,unsigned char * data,opus_int32 maxlen)
```

Комментарий исходника

```
Construct a new packet from data previously submitted to the repacketizer
state via opus_repacketizer_cat().
This is a convenience routine that returns all the data submitted so far
in a single packet.
It is equivalent to calling
@code
opus_repacketizer_out_range(rp, 0, opus_repacketizer_get_nb_frames(rp),
                            data, maxlen)
@endcode
@param rp <tt>OpusRepacketizer*</tt>: The repacketizer state from which to
                                      construct the new packet.
@param[out] data <tt>const unsigned char*</tt>: The buffer in which to
                                                store the output packet.
@param maxlen <tt>opus_int32</tt>: The maximum number of bytes to store in
                                   the output buffer. In order to guarantee
                                   success, this should be at least
                                   <code>1277*opus_repacketizer_get_nb_frames(rp)</code>.
                                   However,
                                   <code>1*opus_repacketizer_get_nb_frames(rp)</code>
                                   plus the size of all packet data
                                   submitted to the repacketizer since the
                                   last call to opus_repacketizer_init() or
                                   opus_repacketizer_create() is also
                                   sufficient, and possibly much smaller.
@returns The total size of the output packet on success, or an error code
         on failure.
@retval #OPUS_BUFFER_TOO_SMALL \a maxlen was insufficient to contain the
                               complete output packet.
```

<a id="sym-2052069"></a>

## opus_packet_pad

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 929 · prototype

```
OPUS_EXPORT int opus_packet_pad(unsigned char * data,opus_int32 len,opus_int32 new_len)
```

Комментарий исходника

```
Pads a given Opus packet to a larger size (possibly changing the TOC sequence).
@param[in,out] data <tt>const unsigned char*</tt>: The buffer containing the
                                                  packet to pad.
@param len <tt>opus_int32</tt>: The size of the packet.
                                This must be at least 1.
@param new_len <tt>opus_int32</tt>: The desired size of the packet after padding.
                                This must be at least as large as len.
@returns an error code
@retval #OPUS_OK \a on success.
@retval #OPUS_BAD_ARG \a len was less than 1 or new_len was less than len.
@retval #OPUS_INVALID_PACKET \a data did not contain a valid Opus packet.
```

<a id="sym-2052070"></a>

## opus_packet_unpad

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 942 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_packet_unpad(unsigned char * data,opus_int32 len)
```

Комментарий исходника

```
Remove all padding from a given Opus packet and rewrite the TOC sequence to
minimize space usage.
@param[in,out] data <tt>const unsigned char*</tt>: The buffer containing the
                                                  packet to strip.
@param len <tt>opus_int32</tt>: The size of the packet.
                                This must be at least 1.
@returns The new size of the output packet on success, or an error code
         on failure.
@retval #OPUS_BAD_ARG \a len was less than 1.
@retval #OPUS_INVALID_PACKET \a data did not contain a valid Opus packet.
```

<a id="sym-2052071"></a>

## opus_multistream_packet_pad

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 958 · prototype

```
OPUS_EXPORT int opus_multistream_packet_pad(unsigned char * data,opus_int32 len,opus_int32 new_len,int nb_streams)
```

Комментарий исходника

```
Pads a given Opus multi-stream packet to a larger size (possibly changing the TOC sequence).
@param[in,out] data <tt>const unsigned char*</tt>: The buffer containing the
                                                  packet to pad.
@param len <tt>opus_int32</tt>: The size of the packet.
                                This must be at least 1.
@param new_len <tt>opus_int32</tt>: The desired size of the packet after padding.
                                This must be at least 1.
@param nb_streams <tt>opus_int32</tt>: The number of streams (not channels) in the packet.
                                This must be at least as large as len.
@returns an error code
@retval #OPUS_OK \a on success.
@retval #OPUS_BAD_ARG \a len was less than 1.
@retval #OPUS_INVALID_PACKET \a data did not contain a valid Opus packet.
```

<a id="sym-2052072"></a>

## opus_multistream_packet_unpad

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus.h, строка 973 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_packet_unpad(unsigned char * data,opus_int32 len,int nb_streams)
```

Комментарий исходника

```
Remove all padding from a given Opus multi-stream packet and rewrite the TOC sequence to
minimize space usage.
@param[in,out] data <tt>const unsigned char*</tt>: The buffer containing the
                                                  packet to strip.
@param len <tt>opus_int32</tt>: The size of the packet.
                                This must be at least 1.
@param nb_streams <tt>opus_int32</tt>: The number of streams (not channels) in the packet.
                                This must be at least 1.
@returns The new size of the output packet on success, or an error code
         on failure.
@retval #OPUS_BAD_ARG \a len was less than 1 or new_len was less than len.
@retval #OPUS_INVALID_PACKET \a data did not contain a valid Opus packet.
```

<a id="sym-2052073"></a>

## opus_custom_mode_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 122 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT OpusCustomMode * opus_custom_mode_create(opus_int32 Fs,int frame_size,int * error)
```

Комментарий исходника

```
Creates a new mode struct. This will be passed to an encoder or
decoder. The mode MUST NOT BE DESTROYED until the encoders and
decoders that use it are destroyed as well.
@param [in] Fs <tt>int</tt>: Sampling rate (8000 to 96000 Hz)
@param [in] frame_size <tt>int</tt>: Number of samples (per channel) to encode in each
       packet (64 - 1024, prime factorization must contain zero or more 2s, 3s, or 5s and no other primes)
@param [out] error <tt>int*</tt>: Returned error code (if NULL, no error will be returned)
@return A newly created mode
```

<a id="sym-2052074"></a>

## opus_custom_mode_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 128 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_mode_destroy(OpusCustomMode * mode)
```

Комментарий исходника

```
Destroys a mode struct. Only call this after all encoders and
decoders using this mode are destroyed as well.
@param [in] mode <tt>OpusCustomMode*</tt>: Mode to be freed.
```

<a id="sym-2052075"></a>

## opus_custom_encoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 139 · prototype

```
OPUS_CUSTOM_EXPORT_STATIC OPUS_WARN_UNUSED_RESULT int opus_custom_encoder_get_size(const OpusCustomMode * mode,int channels)
```

Комментарий исходника

```
Gets the size of an OpusCustomEncoder structure.
@param [in] mode <tt>OpusCustomMode *</tt>: Mode configuration
@param [in] channels <tt>int</tt>: Number of channels
@returns size
```

<a id="sym-2052076"></a>

## opus_custom_encoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 157 · prototype

```
OPUS_CUSTOM_EXPORT int opus_custom_encoder_init(OpusCustomEncoder * st,const OpusCustomMode * mode,int channels)
```

Комментарий исходника

```
Initializes a previously allocated encoder state
The memory pointed to by st must be the size returned by opus_custom_encoder_get_size.
This is intended for applications which use their own allocator instead of malloc.
@see opus_custom_encoder_create(),opus_custom_encoder_get_size()
To reset a previously initialized state use the OPUS_RESET_STATE CTL.
@param [in] st <tt>OpusCustomEncoder*</tt>: Encoder state
@param [in] mode <tt>OpusCustomMode *</tt>: Contains all the information about the characteristics of
 the stream (must be the same characteristics as used for the
 decoder)
@param [in] channels <tt>int</tt>: Number of channels
@return OPUS_OK Success or @ref opus_errorcodes
```

<a id="sym-2052077"></a>

## opus_custom_encoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 175 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT OpusCustomEncoder * opus_custom_encoder_create(const OpusCustomMode * mode,int channels,int * error)
```

Комментарий исходника

```
Creates a new encoder state. Each stream needs its own encoder
state (can't be shared across simultaneous streams).
@param [in] mode <tt>OpusCustomMode*</tt>: Contains all the information about the characteristics of
 the stream (must be the same characteristics as used for the
 decoder)
@param [in] channels <tt>int</tt>: Number of channels
@param [out] error <tt>int*</tt>: Returns an error code
@return Newly created encoder state.
```

<a id="sym-2052078"></a>

## opus_custom_encoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 185 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_encoder_destroy(OpusCustomEncoder * st)
```

Комментарий исходника

```
Destroys an encoder state.
@param[in] st <tt>OpusCustomEncoder*</tt>: State to be freed.
```

<a id="sym-2052079"></a>

## opus_custom_encode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 204 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT int opus_custom_encode_float(OpusCustomEncoder * st,const float * pcm,int frame_size,unsigned char * compressed,int maxCompressedBytes)
```

Комментарий исходника

```
Encodes a frame of audio.
@param [in] st <tt>OpusCustomEncoder*</tt>: Encoder state
@param [in] pcm <tt>float*</tt>: PCM audio in float format, with a normal range of +/-1.0.
         Samples with a range beyond +/-1.0 are supported but will
         be clipped by decoders using the integer API and should
         only be used if it is known that the far end supports
         extended dynamic range. There must be exactly
         frame_size samples per channel.
@param [in] frame_size <tt>int</tt>: Number of samples per frame of input signal
@param [out] compressed <tt>char *</tt>: The compressed data is written here. This may not alias pcm and must be at least maxCompressedBytes long.
@param [in] maxCompressedBytes <tt>int</tt>: Maximum number of bytes to use for compressing the frame
         (can change from one frame to another)
@return Number of bytes written to "compressed".
      If negative, an error has occurred (see error codes). It is IMPORTANT that
      the length returned be somehow transmitted to the decoder. Otherwise, no
      decoding is possible.
```

<a id="sym-2052080"></a>

## opus_custom_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 225 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT int opus_custom_encode(OpusCustomEncoder * st,const opus_int16 * pcm,int frame_size,unsigned char * compressed,int maxCompressedBytes)
```

Комментарий исходника

```
Encodes a frame of audio.
@param [in] st <tt>OpusCustomEncoder*</tt>: Encoder state
@param [in] pcm <tt>opus_int16*</tt>: PCM audio in signed 16-bit format (native endian).
         There must be exactly frame_size samples per channel.
@param [in] frame_size <tt>int</tt>: Number of samples per frame of input signal
@param [out] compressed <tt>char *</tt>: The compressed data is written here. This may not alias pcm and must be at least maxCompressedBytes long.
@param [in] maxCompressedBytes <tt>int</tt>: Maximum number of bytes to use for compressing the frame
         (can change from one frame to another)
@return Number of bytes written to "compressed".
      If negative, an error has occurred (see error codes). It is IMPORTANT that
      the length returned be somehow transmitted to the decoder. Otherwise, no
      decoding is possible.
```

<a id="sym-2052081"></a>

## opus_custom_encoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 239 · prototype

```
OPUS_CUSTOM_EXPORT int opus_custom_encoder_ctl(OpusCustomEncoder * OPUS_RESTRICT st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on an Opus custom encoder.

Generally the request and subsequent arguments are generated
by a convenience macro.
@see opus_encoderctls
```

<a id="sym-2052082"></a>

## opus_custom_decoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 250 · prototype

```
OPUS_CUSTOM_EXPORT_STATIC OPUS_WARN_UNUSED_RESULT int opus_custom_decoder_get_size(const OpusCustomMode * mode,int channels)
```

Комментарий исходника

```
Gets the size of an OpusCustomDecoder structure.
@param [in] mode <tt>OpusCustomMode *</tt>: Mode configuration
@param [in] channels <tt>int</tt>: Number of channels
@returns size
```

<a id="sym-2052083"></a>

## opus_custom_decoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 267 · prototype

```
OPUS_CUSTOM_EXPORT_STATIC int opus_custom_decoder_init(OpusCustomDecoder * st,const OpusCustomMode * mode,int channels)
```

Комментарий исходника

```
Initializes a previously allocated decoder state
The memory pointed to by st must be the size returned by opus_custom_decoder_get_size.
This is intended for applications which use their own allocator instead of malloc.
@see opus_custom_decoder_create(),opus_custom_decoder_get_size()
To reset a previously initialized state use the OPUS_RESET_STATE CTL.
@param [in] st <tt>OpusCustomDecoder*</tt>: Decoder state
@param [in] mode <tt>OpusCustomMode *</tt>: Contains all the information about the characteristics of
 the stream (must be the same characteristics as used for the
 encoder)
@param [in] channels <tt>int</tt>: Number of channels
@return OPUS_OK Success or @ref opus_errorcodes
```

<a id="sym-2052084"></a>

## opus_custom_decoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 284 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT OpusCustomDecoder * opus_custom_decoder_create(const OpusCustomMode * mode,int channels,int * error)
```

Комментарий исходника

```
Creates a new decoder state. Each stream needs its own decoder state (can't
be shared across simultaneous streams).
@param [in] mode <tt>OpusCustomMode</tt>: Contains all the information about the characteristics of the
         stream (must be the same characteristics as used for the encoder)
@param [in] channels <tt>int</tt>: Number of channels
@param [out] error <tt>int*</tt>: Returns an error code
@return Newly created decoder state.
```

<a id="sym-2052085"></a>

## opus_custom_decoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 293 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_decoder_destroy(OpusCustomDecoder * st)
```

Комментарий исходника

```
Destroys a decoder state.
@param[in] st <tt>OpusCustomDecoder*</tt>: State to be freed.
```

<a id="sym-2052086"></a>

## opus_custom_decode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 304 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT int opus_custom_decode_float(OpusCustomDecoder * st,const unsigned char * data,int len,float * pcm,int frame_size)
```

Комментарий исходника

```
Decode an opus custom frame with floating point output
@param [in] st <tt>OpusCustomDecoder*</tt>: Decoder state
@param [in] data <tt>char*</tt>: Input payload. Use a NULL pointer to indicate packet loss
@param [in] len <tt>int</tt>: Number of bytes in payload
@param [out] pcm <tt>float*</tt>: Output signal (interleaved if 2 channels). length
 is frame_size*channels*sizeof(float)
@param [in] frame_size Number of samples per channel of available space in *pcm.
@returns Number of decoded samples or @ref opus_errorcodes
```

<a id="sym-2052087"></a>

## opus_custom_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 321 · prototype

```
OPUS_CUSTOM_EXPORT OPUS_WARN_UNUSED_RESULT int opus_custom_decode(OpusCustomDecoder * st,const unsigned char * data,int len,opus_int16 * pcm,int frame_size)
```

Комментарий исходника

```
Decode an opus custom frame
@param [in] st <tt>OpusCustomDecoder*</tt>: Decoder state
@param [in] data <tt>char*</tt>: Input payload. Use a NULL pointer to indicate packet loss
@param [in] len <tt>int</tt>: Number of bytes in payload
@param [out] pcm <tt>opus_int16*</tt>: Output signal (interleaved if 2 channels). length
 is frame_size*channels*sizeof(opus_int16)
@param [in] frame_size Number of samples per channel of available space in *pcm.
@returns Number of decoded samples or @ref opus_errorcodes
```

<a id="sym-2052088"></a>

## opus_custom_decoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_custom.h, строка 335 · prototype

```
OPUS_CUSTOM_EXPORT int opus_custom_decoder_ctl(OpusCustomDecoder * OPUS_RESTRICT st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on an Opus custom decoder.

Generally the request and subsequent arguments are generated
by a convenience macro.
@see opus_genericctls
```

<a id="sym-2052089"></a>

## opus_strerror

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_defines.h, строка 784 · prototype

```
OPUS_EXPORT const char * opus_strerror(int error)
```

Комментарий исходника

```
Converts an opus error code into a human readable string.

@param[in] error <tt>int</tt>: Error number
@returns Error string
```

<a id="sym-2052090"></a>

## opus_get_version_string

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_defines.h, строка 794 · prototype

```
OPUS_EXPORT const char * opus_get_version_string(void)
```

Комментарий исходника

```
Gets the libopus version string.

Applications may look for the substring "-fixed" in the version string to
determine whether they have a fixed-point or floating-point build at
runtime.

@returns Version string
```

<a id="sym-2052091"></a>

## opus_multistream_encoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 203 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_encoder_get_size(int streams,int coupled_streams)
```

Комментарий исходника

```
Gets the size of an OpusMSEncoder structure.
@param streams <tt>int</tt>: The total number of streams to encode from the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number of coupled (2 channel) streams
                                     to encode.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     encoded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@returns The size in bytes on success, or a negative error code
         (see @ref opus_errorcodes) on error.
```

<a id="sym-2052092"></a>

## opus_multistream_surround_encoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 208 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_surround_encoder_get_size(int channels,int mapping_family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052093"></a>

## opus_multistream_encoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 257 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusMSEncoder * opus_multistream_encoder_create(opus_int32 Fs,int channels,int streams,int coupled_streams,const unsigned char * mapping,int application,int * error)
```

Комментарий исходника

```
Allocates and initializes a multistream encoder state.
Call opus_multistream_encoder_destroy() to release
this object when finished.
@param Fs <tt>opus_int32</tt>: Sampling rate of the input signal (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels in the input signal.
                              This must be at most 255.
                              It may be greater than the number of
                              coded channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams to encode from the
                             input.
                             This must be no more than the number of channels.
@param coupled_streams <tt>int</tt>: Number of coupled (2 channel) streams
                                     to encode.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     encoded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than the number of input channels.
@param[in] mapping <code>const unsigned char[channels]</code>: Mapping from
                   encoded channels to input channels, as described in
                   @ref opus_multistream. As an extra constraint, the
                   multistream encoder does not allow encoding coupled
                   streams for which one channel is unused since this
                   is never a good idea.
@param application <tt>int</tt>: The target encoder application.
                                 This must be one of the following:
<dl>
<dt>#OPUS_APPLICATION_VOIP</dt>
<dd>Process signal for improved speech intelligibility.</dd>
<dt>#OPUS_APPLICATION_AUDIO</dt>
<dd>Favor faithfulness to the original input.</dd>
<dt>#OPUS_APPLICATION_RESTRICTED_LOWDELAY</dt>
<dd>Configure the minimum possible coding delay by disabling certain modes
of operation.</dd>
</dl>
@param[out] error <tt>int *</tt>: Returns #OPUS_OK on success, or an error
                                  code (see @ref opus_errorcodes) on
                                  failure.
```

<a id="sym-2052094"></a>

## opus_multistream_surround_encoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 267 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusMSEncoder * opus_multistream_surround_encoder_create(opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052095"></a>

## opus_multistream_encoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 326 · prototype

```
OPUS_EXPORT int opus_multistream_encoder_init(OpusMSEncoder * st,opus_int32 Fs,int channels,int streams,int coupled_streams,const unsigned char * mapping,int application)
```

Комментарий исходника

```
Initialize a previously allocated multistream encoder state.
The memory pointed to by \a st must be at least the size returned by
opus_multistream_encoder_get_size().
This is intended for applications which use their own allocator instead of
malloc.
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@see opus_multistream_encoder_create
@see opus_multistream_encoder_get_size
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state to initialize.
@param Fs <tt>opus_int32</tt>: Sampling rate of the input signal (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels in the input signal.
                              This must be at most 255.
                              It may be greater than the number of
                              coded channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams to encode from the
                             input.
                             This must be no more than the number of channels.
@param coupled_streams <tt>int</tt>: Number of coupled (2 channel) streams
                                     to encode.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     encoded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than the number of input channels.
@param[in] mapping <code>const unsigned char[channels]</code>: Mapping from
                   encoded channels to input channels, as described in
                   @ref opus_multistream. As an extra constraint, the
                   multistream encoder does not allow encoding coupled
                   streams for which one channel is unused since this
                   is never a good idea.
@param application <tt>int</tt>: The target encoder application.
                                 This must be one of the following:
<dl>
<dt>#OPUS_APPLICATION_VOIP</dt>
<dd>Process signal for improved speech intelligibility.</dd>
<dt>#OPUS_APPLICATION_AUDIO</dt>
<dd>Favor faithfulness to the original input.</dd>
<dt>#OPUS_APPLICATION_RESTRICTED_LOWDELAY</dt>
<dd>Configure the minimum possible coding delay by disabling certain modes
of operation.</dd>
</dl>
@returns #OPUS_OK on success, or an error code (see @ref opus_errorcodes)
         on failure.
```

<a id="sym-2052096"></a>

## opus_multistream_surround_encoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 336 · prototype

```
OPUS_EXPORT int opus_multistream_surround_encoder_init(OpusMSEncoder * st,opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052097"></a>

## opus_multistream_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 377 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_multistream_encode(OpusMSEncoder * st,const opus_int16 * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes a multistream Opus frame.
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state.
@param[in] pcm <tt>const opus_int16*</tt>: The input signal as interleaved
                                           samples.
                                           This must contain
                                           <code>frame_size*channels</code>
                                           samples.
@param frame_size <tt>int</tt>: Number of samples per channel in the input
                                signal.
                                This must be an Opus frame size for the
                                encoder's sampling rate.
                                For example, at 48 kHz the permitted values
                                are 120, 240, 480, 960, 1920, and 2880.
                                Passing in a duration of less than 10 ms
                                (480 samples at 48 kHz) will prevent the
                                encoder from using the LPC or hybrid modes.
@param[out] data <tt>unsigned char*</tt>: Output payload.
                                          This must contain storage for at
                                          least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052098"></a>

## opus_multistream_encode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 422 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_multistream_encode_float(OpusMSEncoder * st,const float * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes a multistream Opus frame from floating point input.
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state.
@param[in] pcm <tt>const float*</tt>: The input signal as interleaved
                                      samples with a normal range of
                                      +/-1.0.
                                      Samples with a range beyond +/-1.0
                                      are supported but will be clipped by
                                      decoders using the integer API and
                                      should only be used if it is known
                                      that the far end supports extended
                                      dynamic range.
                                      This must contain
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: Number of samples per channel in the input
                                signal.
                                This must be an Opus frame size for the
                                encoder's sampling rate.
                                For example, at 48 kHz the permitted values
                                are 120, 240, 480, 960, 1920, and 2880.
                                Passing in a duration of less than 10 ms
                                (480 samples at 48 kHz) will prevent the
                                encoder from using the LPC or hybrid modes.
@param[out] data <tt>unsigned char*</tt>: Output payload.
                                          This must contain storage for at
                                          least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052099"></a>

## opus_multistream_encoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 434 · prototype

```
OPUS_EXPORT void opus_multistream_encoder_destroy(OpusMSEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSEncoder</code> allocated by
opus_multistream_encoder_create().
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state to be freed.
```

<a id="sym-2052100"></a>

## opus_multistream_encoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 448 · prototype

```
OPUS_EXPORT int opus_multistream_encoder_ctl(OpusMSEncoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on a multistream Opus encoder.

Generally the request and subsequent arguments are generated by a
convenience macro.
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls,
               @ref opus_encoderctls, or @ref opus_multistream_ctls.
@see opus_genericctls
@see opus_encoderctls
@see opus_multistream_ctls
```

<a id="sym-2052101"></a>

## opus_multistream_decoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 470 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_decoder_get_size(int streams,int coupled_streams)
```

Комментарий исходника

```
Gets the size of an <code>OpusMSDecoder</code> structure.
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@returns The size in bytes on success, or a negative error code
         (see @ref opus_errorcodes) on error.
```

<a id="sym-2052102"></a>

## opus_multistream_decoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 504 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusMSDecoder * opus_multistream_decoder_create(opus_int32 Fs,int channels,int streams,int coupled_streams,const unsigned char * mapping,int * error)
```

Комментарий исходника

```
Allocates and initializes a multistream decoder state.
Call opus_multistream_decoder_destroy() to release
this object when finished.
@param Fs <tt>opus_int32</tt>: Sampling rate to decode at (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels to output.
                              This must be at most 255.
                              It may be different from the number of coded
                              channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number of streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@param[in] mapping <code>const unsigned char[channels]</code>: Mapping from
                   coded channels to output channels, as described in
                   @ref opus_multistream.
@param[out] error <tt>int *</tt>: Returns #OPUS_OK on success, or an error
                                  code (see @ref opus_errorcodes) on
                                  failure.
```

<a id="sym-2052103"></a>

## opus_multistream_decoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 547 · prototype

```
OPUS_EXPORT int opus_multistream_decoder_init(OpusMSDecoder * st,opus_int32 Fs,int channels,int streams,int coupled_streams,const unsigned char * mapping)
```

Комментарий исходника

```
Intialize a previously allocated decoder state object.
The memory pointed to by \a st must be at least the size returned by
opus_multistream_encoder_get_size().
This is intended for applications which use their own allocator instead of
malloc.
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@see opus_multistream_decoder_create
@see opus_multistream_deocder_get_size
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state to initialize.
@param Fs <tt>opus_int32</tt>: Sampling rate to decode at (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels to output.
                              This must be at most 255.
                              It may be different from the number of coded
                              channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number of streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@param[in] mapping <code>const unsigned char[channels]</code>: Mapping from
                   coded channels to output channels, as described in
                   @ref opus_multistream.
@returns #OPUS_OK on success, or an error code (see @ref opus_errorcodes)
         on failure.
```

<a id="sym-2052104"></a>

## opus_multistream_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 585 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_multistream_decode(OpusMSDecoder * st,const unsigned char * data,opus_int32 len,opus_int16 * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode a multistream Opus packet.
@param st <tt>OpusMSDecoder*</tt>: Multistream decoder state.
@param[in] data <tt>const unsigned char*</tt>: Input payload.
                                               Use a <code>NULL</code>
                                               pointer to indicate packet
                                               loss.
@param len <tt>opus_int32</tt>: Number of bytes in payload.
@param[out] pcm <tt>opus_int16*</tt>: Output signal, with interleaved
                                      samples.
                                      This must contain room for
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: The number of samples per channel of
                                available space in \a pcm.
                                If this is less than the maximum packet duration
                                (120 ms; 5760 for 48kHz), this function will not be capable
                                of decoding some packets. In the case of PLC (data==NULL)
                                or FEC (decode_fec=1), then frame_size needs to be exactly
                                the duration of audio that is missing, otherwise the
                                decoder will not be in the optimal state to decode the
                                next incoming packet. For the PLC and FEC cases, frame_size
                                <b>must</b> be a multiple of 2.5 ms.
@param decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band
                                forward error correction data be decoded.
                                If no such data is available, the frame is
                                decoded as if it were lost.
@returns Number of samples decoded on success or a negative error code
         (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052105"></a>

## opus_multistream_decode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 623 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_multistream_decode_float(OpusMSDecoder * st,const unsigned char * data,opus_int32 len,float * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode a multistream Opus packet with floating point output.
@param st <tt>OpusMSDecoder*</tt>: Multistream decoder state.
@param[in] data <tt>const unsigned char*</tt>: Input payload.
                                               Use a <code>NULL</code>
                                               pointer to indicate packet
                                               loss.
@param len <tt>opus_int32</tt>: Number of bytes in payload.
@param[out] pcm <tt>opus_int16*</tt>: Output signal, with interleaved
                                      samples.
                                      This must contain room for
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: The number of samples per channel of
                                available space in \a pcm.
                                If this is less than the maximum packet duration
                                (120 ms; 5760 for 48kHz), this function will not be capable
                                of decoding some packets. In the case of PLC (data==NULL)
                                or FEC (decode_fec=1), then frame_size needs to be exactly
                                the duration of audio that is missing, otherwise the
                                decoder will not be in the optimal state to decode the
                                next incoming packet. For the PLC and FEC cases, frame_size
                                <b>must</b> be a multiple of 2.5 ms.
@param decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band
                                forward error correction data be decoded.
                                If no such data is available, the frame is
                                decoded as if it were lost.
@returns Number of samples decoded on success or a negative error code
         (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052106"></a>

## opus_multistream_decoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 644 · prototype

```
OPUS_EXPORT int opus_multistream_decoder_ctl(OpusMSDecoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on a multistream Opus decoder.

Generally the request and subsequent arguments are generated by a
convenience macro.
@param st <tt>OpusMSDecoder*</tt>: Multistream decoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls,
               @ref opus_decoderctls, or @ref opus_multistream_ctls.
@see opus_genericctls
@see opus_decoderctls
@see opus_multistream_ctls
```

<a id="sym-2052107"></a>

## opus_multistream_decoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_multistream.h, строка 650 · prototype

```
OPUS_EXPORT void opus_multistream_decoder_destroy(OpusMSDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSDecoder</code> allocated by
opus_multistream_decoder_create().
@param st <tt>OpusMSDecoder</tt>: Multistream decoder state to be freed.
```

<a id="sym-2052108"></a>

## opus_projection_ambisonics_encoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 123 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_projection_ambisonics_encoder_get_size(int channels,int mapping_family)
```

Комментарий исходника

```
Gets the size of an OpusProjectionEncoder structure.
@param channels <tt>int</tt>: The total number of input channels to encode.
                              This must be no more than 255.
@param mapping_family <tt>int</tt>: The mapping family to use for selecting
                                    the appropriate projection.
@returns The size in bytes on success, or a negative error code
         (see @ref opus_errorcodes) on error.
```

<a id="sym-2052109"></a>

## opus_projection_ambisonics_encoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 161 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusProjectionEncoder * opus_projection_ambisonics_encoder_create(opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,int application,int * error)
```

Комментарий исходника

```
Allocates and initializes a projection encoder state.
Call opus_projection_encoder_destroy() to release
this object when finished.
@param Fs <tt>opus_int32</tt>: Sampling rate of the input signal (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels in the input signal.
                              This must be at most 255.
                              It may be greater than the number of
                              coded channels (<code>streams +
                              coupled_streams</code>).
@param mapping_family <tt>int</tt>: The mapping family to use for selecting
                                    the appropriate projection.
@param[out] streams <tt>int *</tt>: The total number of streams that will
                                    be encoded from the input.
@param[out] coupled_streams <tt>int *</tt>: Number of coupled (2 channel)
                                streams that will be encoded from the input.
@param application <tt>int</tt>: The target encoder application.
                                 This must be one of the following:
<dl>
<dt>#OPUS_APPLICATION_VOIP</dt>
<dd>Process signal for improved speech intelligibility.</dd>
<dt>#OPUS_APPLICATION_AUDIO</dt>
<dd>Favor faithfulness to the original input.</dd>
<dt>#OPUS_APPLICATION_RESTRICTED_LOWDELAY</dt>
<dd>Configure the minimum possible coding delay by disabling certain modes
of operation.</dd>
</dl>
@param[out] error <tt>int *</tt>: Returns #OPUS_OK on success, or an error
                                  code (see @ref opus_errorcodes) on
                                  failure.
```

<a id="sym-2052110"></a>

## opus_projection_ambisonics_encoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 214 · prototype

```
OPUS_EXPORT int opus_projection_ambisonics_encoder_init(OpusProjectionEncoder * st,opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,int application)
```

Комментарий исходника

```
Initialize a previously allocated projection encoder state.
The memory pointed to by \a st must be at least the size returned by
opus_projection_ambisonics_encoder_get_size().
This is intended for applications which use their own allocator instead of
malloc.
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@see opus_projection_ambisonics_encoder_create
@see opus_projection_ambisonics_encoder_get_size
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state to initialize.
@param Fs <tt>opus_int32</tt>: Sampling rate of the input signal (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels in the input signal.
                              This must be at most 255.
                              It may be greater than the number of
                              coded channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams to encode from the
                             input.
                             This must be no more than the number of channels.
@param coupled_streams <tt>int</tt>: Number of coupled (2 channel) streams
                                     to encode.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     encoded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than the number of input channels.
@param application <tt>int</tt>: The target encoder application.
                                 This must be one of the following:
<dl>
<dt>#OPUS_APPLICATION_VOIP</dt>
<dd>Process signal for improved speech intelligibility.</dd>
<dt>#OPUS_APPLICATION_AUDIO</dt>
<dd>Favor faithfulness to the original input.</dd>
<dt>#OPUS_APPLICATION_RESTRICTED_LOWDELAY</dt>
<dd>Configure the minimum possible coding delay by disabling certain modes
of operation.</dd>
</dl>
@returns #OPUS_OK on success, or an error code (see @ref opus_errorcodes)
         on failure.
```

<a id="sym-2052111"></a>

## opus_projection_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 255 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_projection_encode(OpusProjectionEncoder * st,const opus_int16 * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes a projection Opus frame.
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state.
@param[in] pcm <tt>const opus_int16*</tt>: The input signal as interleaved
                                           samples.
                                           This must contain
                                           <code>frame_size*channels</code>
                                           samples.
@param frame_size <tt>int</tt>: Number of samples per channel in the input
                                signal.
                                This must be an Opus frame size for the
                                encoder's sampling rate.
                                For example, at 48 kHz the permitted values
                                are 120, 240, 480, 960, 1920, and 2880.
                                Passing in a duration of less than 10 ms
                                (480 samples at 48 kHz) will prevent the
                                encoder from using the LPC or hybrid modes.
@param[out] data <tt>unsigned char*</tt>: Output payload.
                                          This must contain storage for at
                                          least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052112"></a>

## opus_projection_encode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 301 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_projection_encode_float(OpusProjectionEncoder * st,const float * pcm,int frame_size,unsigned char * data,opus_int32 max_data_bytes)
```

Комментарий исходника

```
Encodes a projection Opus frame from floating point input.
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state.
@param[in] pcm <tt>const float*</tt>: The input signal as interleaved
                                      samples with a normal range of
                                      +/-1.0.
                                      Samples with a range beyond +/-1.0
                                      are supported but will be clipped by
                                      decoders using the integer API and
                                      should only be used if it is known
                                      that the far end supports extended
                                      dynamic range.
                                      This must contain
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: Number of samples per channel in the input
                                signal.
                                This must be an Opus frame size for the
                                encoder's sampling rate.
                                For example, at 48 kHz the permitted values
                                are 120, 240, 480, 960, 1920, and 2880.
                                Passing in a duration of less than 10 ms
                                (480 samples at 48 kHz) will prevent the
                                encoder from using the LPC or hybrid modes.
@param[out] data <tt>unsigned char*</tt>: Output payload.
                                          This must contain storage for at
                                          least \a max_data_bytes.
@param [in] max_data_bytes <tt>opus_int32</tt>: Size of the allocated
                                                memory for the output
                                                payload. This may be
                                                used to impose an upper limit on
                                                the instant bitrate, but should
                                                not be used as the only bitrate
                                                control. Use #OPUS_SET_BITRATE to
                                                control the bitrate.
@returns The length of the encoded packet (in bytes) on success or a
         negative error code (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052113"></a>

## opus_projection_encoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 314 · prototype

```
OPUS_EXPORT void opus_projection_encoder_destroy(OpusProjectionEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusProjectionEncoder</code> allocated by
opus_projection_ambisonics_encoder_create().
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state to be freed.
```

<a id="sym-2052114"></a>

## opus_projection_encoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 331 · prototype

```
OPUS_EXPORT int opus_projection_encoder_ctl(OpusProjectionEncoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on a projection Opus encoder.

Generally the request and subsequent arguments are generated by a
convenience macro.
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls,
               @ref opus_encoderctls, @ref opus_multistream_ctls, or
               @ref opus_projection_ctls
@see opus_genericctls
@see opus_encoderctls
@see opus_multistream_ctls
@see opus_projection_ctls
```

<a id="sym-2052115"></a>

## opus_projection_decoder_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 356 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_projection_decoder_get_size(int channels,int streams,int coupled_streams)
```

Комментарий исходника

```
Gets the size of an <code>OpusProjectionDecoder</code> structure.
@param channels <tt>int</tt>: The total number of output channels.
                              This must be no more than 255.
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@returns The size in bytes on success, or a negative error code
         (see @ref opus_errorcodes) on error.
```

<a id="sym-2052116"></a>

## opus_projection_decoder_create

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 397 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusProjectionDecoder * opus_projection_decoder_create(opus_int32 Fs,int channels,int streams,int coupled_streams,unsigned char * demixing_matrix,opus_int32 demixing_matrix_size,int * error)
```

Комментарий исходника

```
Allocates and initializes a projection decoder state.
Call opus_projection_decoder_destroy() to release
this object when finished.
@param Fs <tt>opus_int32</tt>: Sampling rate to decode at (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels to output.
                              This must be at most 255.
                              It may be different from the number of coded
                              channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number of streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@param[in] demixing_matrix <tt>const unsigned char[demixing_matrix_size]</tt>: Demixing matrix
                        that mapping from coded channels to output channels,
                        as described in @ref opus_projection and
                        @ref opus_projection_ctls.
@param demixing_matrix_size <tt>opus_int32</tt>: The size in bytes of the
                                                 demixing matrix, as
                                                 described in @ref
                                                 opus_projection_ctls.
@param[out] error <tt>int *</tt>: Returns #OPUS_OK on success, or an error
                                  code (see @ref opus_errorcodes) on
                                  failure.
```

<a id="sym-2052117"></a>

## opus_projection_decoder_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 447 · prototype

```
OPUS_EXPORT int opus_projection_decoder_init(OpusProjectionDecoder * st,opus_int32 Fs,int channels,int streams,int coupled_streams,unsigned char * demixing_matrix,opus_int32 demixing_matrix_size)
```

Комментарий исходника

```
Intialize a previously allocated projection decoder state object.
The memory pointed to by \a st must be at least the size returned by
opus_projection_decoder_get_size().
This is intended for applications which use their own allocator instead of
malloc.
To reset a previously initialized state, use the #OPUS_RESET_STATE CTL.
@see opus_projection_decoder_create
@see opus_projection_deocder_get_size
@param st <tt>OpusProjectionDecoder*</tt>: Projection encoder state to initialize.
@param Fs <tt>opus_int32</tt>: Sampling rate to decode at (in Hz).
                               This must be one of 8000, 12000, 16000,
                               24000, or 48000.
@param channels <tt>int</tt>: Number of channels to output.
                              This must be at most 255.
                              It may be different from the number of coded
                              channels (<code>streams +
                              coupled_streams</code>).
@param streams <tt>int</tt>: The total number of streams coded in the
                             input.
                             This must be no more than 255.
@param coupled_streams <tt>int</tt>: Number of streams to decode as coupled
                                     (2 channel) streams.
                                     This must be no larger than the total
                                     number of streams.
                                     Additionally, The total number of
                                     coded channels (<code>streams +
                                     coupled_streams</code>) must be no
                                     more than 255.
@param[in] demixing_matrix <tt>const unsigned char[demixing_matrix_size]</tt>: Demixing matrix
                        that mapping from coded channels to output channels,
                        as described in @ref opus_projection and
                        @ref opus_projection_ctls.
@param demixing_matrix_size <tt>opus_int32</tt>: The size in bytes of the
                                                 demixing matrix, as
                                                 described in @ref
                                                 opus_projection_ctls.
@returns #OPUS_OK on success, or an error code (see @ref opus_errorcodes)
         on failure.
```

<a id="sym-2052118"></a>

## opus_projection_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 487 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_projection_decode(OpusProjectionDecoder * st,const unsigned char * data,opus_int32 len,opus_int16 * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode a projection Opus packet.
@param st <tt>OpusProjectionDecoder*</tt>: Projection decoder state.
@param[in] data <tt>const unsigned char*</tt>: Input payload.
                                               Use a <code>NULL</code>
                                               pointer to indicate packet
                                               loss.
@param len <tt>opus_int32</tt>: Number of bytes in payload.
@param[out] pcm <tt>opus_int16*</tt>: Output signal, with interleaved
                                      samples.
                                      This must contain room for
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: The number of samples per channel of
                                available space in \a pcm.
                                If this is less than the maximum packet duration
                                (120 ms; 5760 for 48kHz), this function will not be capable
                                of decoding some packets. In the case of PLC (data==NULL)
                                or FEC (decode_fec=1), then frame_size needs to be exactly
                                the duration of audio that is missing, otherwise the
                                decoder will not be in the optimal state to decode the
                                next incoming packet. For the PLC and FEC cases, frame_size
                                <b>must</b> be a multiple of 2.5 ms.
@param decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band
                                forward error correction data be decoded.
                                If no such data is available, the frame is
                                decoded as if it were lost.
@returns Number of samples decoded on success or a negative error code
         (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052119"></a>

## opus_projection_decode_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 526 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_projection_decode_float(OpusProjectionDecoder * st,const unsigned char * data,opus_int32 len,float * pcm,int frame_size,int decode_fec)
```

Комментарий исходника

```
Decode a projection Opus packet with floating point output.
@param st <tt>OpusProjectionDecoder*</tt>: Projection decoder state.
@param[in] data <tt>const unsigned char*</tt>: Input payload.
                                               Use a <code>NULL</code>
                                               pointer to indicate packet
                                               loss.
@param len <tt>opus_int32</tt>: Number of bytes in payload.
@param[out] pcm <tt>opus_int16*</tt>: Output signal, with interleaved
                                      samples.
                                      This must contain room for
                                      <code>frame_size*channels</code>
                                      samples.
@param frame_size <tt>int</tt>: The number of samples per channel of
                                available space in \a pcm.
                                If this is less than the maximum packet duration
                                (120 ms; 5760 for 48kHz), this function will not be capable
                                of decoding some packets. In the case of PLC (data==NULL)
                                or FEC (decode_fec=1), then frame_size needs to be exactly
                                the duration of audio that is missing, otherwise the
                                decoder will not be in the optimal state to decode the
                                next incoming packet. For the PLC and FEC cases, frame_size
                                <b>must</b> be a multiple of 2.5 ms.
@param decode_fec <tt>int</tt>: Flag (0 or 1) to request that any in-band
                                forward error correction data be decoded.
                                If no such data is available, the frame is
                                decoded as if it were lost.
@returns Number of samples decoded on success or a negative error code
         (see @ref opus_errorcodes) on failure.
```

<a id="sym-2052120"></a>

## opus_projection_decoder_ctl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 550 · prototype

```
OPUS_EXPORT int opus_projection_decoder_ctl(OpusProjectionDecoder * st,int request,...)
```

Комментарий исходника

```
Perform a CTL function on a projection Opus decoder.

Generally the request and subsequent arguments are generated by a
convenience macro.
@param st <tt>OpusProjectionDecoder*</tt>: Projection decoder state.
@param request This and all remaining parameters should be replaced by one
               of the convenience macros in @ref opus_genericctls,
               @ref opus_decoderctls, @ref opus_multistream_ctls, or
               @ref opus_projection_ctls.
@see opus_genericctls
@see opus_decoderctls
@see opus_multistream_ctls
@see opus_projection_ctls
```

<a id="sym-2052121"></a>

## opus_projection_decoder_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/include/opus_projection.h, строка 557 · prototype

```
OPUS_EXPORT void opus_projection_decoder_destroy(OpusProjectionDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusProjectionDecoder</code> allocated by
opus_projection_decoder_create().
@param st <tt>OpusProjectionDecoder</tt>: Projection decoder state to be freed.
```

<a id="sym-2052122"></a>

## silk_Get_Encoder_Size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 58 · prototype

```
opus_int silk_Get_Encoder_Size(opus_int * encSizeBytes)
```

Комментарий исходника

```
********************************************
```

<a id="sym-2052123"></a>

## silk_InitEncoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 65 · prototype

```
opus_int silk_InitEncoder(void * encState,int arch,silk_EncControlStruct * encStatus)
```

Комментарий исходника

```
**********************
```

<a id="sym-2052124"></a>

## silk_Encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 76 · prototype

```
opus_int silk_Encode(void * encState,silk_EncControlStruct * encControl,const opus_int16 * samplesIn,opus_int nSamplesIn,ec_enc * psRangeEnc,opus_int32 * nBytesOut,const opus_int prefillFlag,int activity)
```

Комментарий исходника

```
encControl->payloadSize_ms is set to
```

<a id="sym-2052125"></a>

## silk_Get_Decoder_Size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 94 · prototype

```
opus_int silk_Get_Decoder_Size(opus_int * decSizeBytes)
```

Комментарий исходника

```
********************************************
```

<a id="sym-2052126"></a>

## silk_InitDecoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 101 · prototype

```
opus_int silk_InitDecoder(void * decState)
```

Комментарий исходника

```
**********************
```

<a id="sym-2052127"></a>

## silk_Decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/API.h, строка 108 · prototype

```
opus_int silk_Decode(void * decState,silk_DecControlStruct * decControl,opus_int lostFlag,opus_int newPacketFlag,ec_dec * psRangeDec,opus_int16 * samplesOut,opus_int32 * nSamplesOut,int arch)
```

Комментарий исходника

```
***************
```

<a id="sym-2052128"></a>

## silk_CLZ64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/Inlines.h, строка 41 · function

```
OPUS_INLINE opus_int32 silk_CLZ64(opus_int64 in)
```

AST · строки 41–53

```
43 Объявляет — opus_int32 in_upper;
45 Записывает в in_upper значение (opus_int32)silk_RSHIFT64(in, 32)
46 Если (in_upper == 0)
48   Возвращает 32 + silk_CLZ32( (opus_int32) in )
49 Иначе
51   Возвращает silk_CLZ32( in_upper )
```

<a id="sym-2052129"></a>

## silk_CLZ_FRAC

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/Inlines.h, строка 56 · function

```
OPUS_INLINE void silk_CLZ_FRAC(opus_int32 in,opus_int32 * lz,opus_int32 * frac_Q7)
```

AST · строки 56–66

```
62 Объявляет — opus_int32 lzeros = silk_CLZ32(in);
64 Записывает в * lz значение lzeros
65 Записывает в * frac_Q7 значение silk_ROR32(in, 24 - lzeros) & 0x7f
```

<a id="sym-2052130"></a>

## silk_SQRT_APPROX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/Inlines.h, строка 71 · function

```
OPUS_INLINE opus_int32 silk_SQRT_APPROX(opus_int32 x)
```

AST · строки 71–94

```
73 Объявляет — opus_int32 y, lz, frac_Q7;
75 Если ( x <= 0 )
76   Возвращает 0
79 Вызывает silk_CLZ_FRAC(x, &lz, &frac_Q7)
81 Если ( lz & 1 )
82   Записывает в y значение 32768
83 Иначе
84   Записывает в y значение 46214
88 Обновляет y операцией >>= с silk_RSHIFT(lz, 1)
91 Записывает в y значение silk_SMLAWB(y, y, silk_SMULBB(213, frac_Q7))
93 Возвращает y
```

<a id="sym-2052131"></a>

## silk_DIV32_varQ

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/Inlines.h, строка 97 · function

```
OPUS_INLINE opus_int32 silk_DIV32_varQ(const opus_int32 a32,const opus_int32 b32,const opus_int Qres)
```

AST · строки 97–140

```
103 Объявляет — opus_int a_headrm, b_headrm, lshift;
104 Объявляет — opus_int32 b32_inv, a32_nrm, b32_nrm, result;
106 Вызывает silk_assert( b32 != 0 )
107 Вызывает silk_assert( Qres >= 0 )
110 Записывает в a_headrm значение silk_CLZ32( silk_abs(a32) ) - 1
111 Записывает в a32_nrm значение silk_LSHIFT(a32, a_headrm)
112 Записывает в b_headrm значение silk_CLZ32( silk_abs(b32) ) - 1
113 Записывает в b32_nrm значение silk_LSHIFT(b32, b_headrm)
116 Записывает в b32_inv значение silk_DIV32_16( silk_int32_MAX >> 2, silk_RSHIFT(b32_nrm, 16) )
119 Записывает в result значение silk_SMULWB(a32_nrm, b32_inv)
123 Записывает в a32_nrm значение silk_SUB32_ovflw(a32_nrm, silk_LSHIFT_ovflw( silk_SMMUL(b32_nrm, result), 3 ))
126 Записывает в result значение silk_SMLAWB(result, a32_nrm, b32_inv)
129 Записывает в lshift значение 29 + a_headrm - b_headrm - Qres
130 Если ( lshift < 0 )
131   Возвращает silk_LSHIFT_SAT32(result, -lshift)
132 Иначе
133   Если ( lshift < 32)
134     Возвращает silk_RSHIFT(result, lshift)
135   Иначе
137     Возвращает 0
```

<a id="sym-2052132"></a>

## silk_INVERSE32_varQ

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/Inlines.h, строка 143 · function

```
OPUS_INLINE opus_int32 silk_INVERSE32_varQ(const opus_int32 b32,const opus_int Qres)
```

AST · строки 143–182

```
148 Объявляет — opus_int b_headrm, lshift;
149 Объявляет — opus_int32 b32_inv, b32_nrm, err_Q32, result;
151 Вызывает silk_assert( b32 != 0 )
152 Вызывает silk_assert( Qres > 0 )
155 Записывает в b_headrm значение silk_CLZ32( silk_abs(b32) ) - 1
156 Записывает в b32_nrm значение silk_LSHIFT(b32, b_headrm)
159 Записывает в b32_inv значение silk_DIV32_16( silk_int32_MAX >> 2, silk_RSHIFT(b32_nrm, 16) )
162 Записывает в result значение silk_LSHIFT(b32_inv, 16)
165 Записывает в err_Q32 значение silk_LSHIFT( ((opus_int32)1<<29) - silk_SMULWB(b32_nrm, b32_inv), 3 )
168 Записывает в result значение silk_SMLAWW(result, err_Q32, b32_inv)
171 Записывает в lshift значение 61 - b_headrm - Qres
172 Если ( lshift <= 0 )
173   Возвращает silk_LSHIFT_SAT32(result, -lshift)
174 Иначе
175   Если ( lshift < 32)
176     Возвращает silk_RSHIFT(result, lshift)
177   Иначе
179     Возвращает 0
```

<a id="sym-2052133"></a>

## silk_SaveCount

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 37 · function

```
OPUS_INLINE opus_int64 silk_SaveCount()
```

AST · строки 37–39

```
38 Возвращает (ops_count)
```

<a id="sym-2052134"></a>

## silk_SaveResetCount

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 41 · function

```
OPUS_INLINE opus_int64 silk_SaveResetCount()
```

AST · строки 41–47

```
42 Объявляет — opus_int64 ret;
44 Записывает в ret значение ops_count
45 Записывает в ops_count значение 0
46 Возвращает (ret)
```

<a id="sym-2052135"></a>

## silk_PrintCount

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 49 · function

```
OPUS_INLINE silk_PrintCount()
```

AST · строки 49–51

```
50 Вызывает printf("ops_count = %d \n ", (opus_int32)ops_count)
```

<a id="sym-2052136"></a>

## silk_MUL

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 54 · function

```
OPUS_INLINE opus_int32 silk_MUL(opus_int32 a32,opus_int32 b32)
```

AST · строки 54–59

```
55 Объявляет — opus_int32 ret;
56 Обновляет ops_count операцией += с 4
57 Записывает в ret значение a32 * b32
58 Возвращает ret
```

<a id="sym-2052137"></a>

## silk_MUL_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 62 · function

```
OPUS_INLINE opus_uint32 silk_MUL_uint(opus_uint32 a32,opus_uint32 b32)
```

AST · строки 62–67

```
63 Объявляет — opus_uint32 ret;
64 Обновляет ops_count операцией += с 4
65 Записывает в ret значение a32 * b32
66 Возвращает ret
```

<a id="sym-2052138"></a>

## silk_MLA

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 69 · function

```
OPUS_INLINE opus_int32 silk_MLA(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 69–74

```
70 Объявляет — opus_int32 ret;
71 Обновляет ops_count операцией += с 4
72 Записывает в ret значение a32 + b32 * c32
73 Возвращает ret
```

<a id="sym-2052139"></a>

## silk_MLA_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 77 · function

```
OPUS_INLINE opus_int32 silk_MLA_uint(opus_uint32 a32,opus_uint32 b32,opus_uint32 c32)
```

AST · строки 77–82

```
78 Объявляет — opus_uint32 ret;
79 Обновляет ops_count операцией += с 4
80 Записывает в ret значение a32 + b32 * c32
81 Возвращает ret
```

<a id="sym-2052140"></a>

## silk_SMULWB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 85 · function

```
OPUS_INLINE opus_int32 silk_SMULWB(opus_int32 a32,opus_int32 b32)
```

AST · строки 85–90

```
86 Объявляет — opus_int32 ret;
87 Обновляет ops_count операцией += с 5
88 Записывает в ret значение (a32 >> 16) * (opus_int32)((opus_int16)b32) + (((a32 & 0x0000FFFF) * (opus_int32)((opus_int16)b32)) >> 16)
89 Возвращает ret
```

<a id="sym-2052141"></a>

## silk_SMLAWB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 92 · function

```
OPUS_INLINE opus_int32 silk_SMLAWB(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 92–97

```
93 Объявляет — opus_int32 ret;
94 Обновляет ops_count операцией += с 5
95 Записывает в ret значение ((a32) + ((((b32) >> 16) * (opus_int32)((opus_int16)(c32))) + ((((b32) & 0x0000FFFF) * (opus_int32)((opus_int16)(c32))) >> 16)))
96 Возвращает ret
```

<a id="sym-2052142"></a>

## silk_SMULWT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 100 · function

```
OPUS_INLINE opus_int32 silk_SMULWT(opus_int32 a32,opus_int32 b32)
```

AST · строки 100–105

```
101 Объявляет — opus_int32 ret;
102 Обновляет ops_count операцией += с 4
103 Записывает в ret значение (a32 >> 16) * (b32 >> 16) + (((a32 & 0x0000FFFF) * (b32 >> 16)) >> 16)
104 Возвращает ret
```

<a id="sym-2052143"></a>

## silk_SMLAWT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 107 · function

```
OPUS_INLINE opus_int32 silk_SMLAWT(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 107–112

```
108 Объявляет — opus_int32 ret;
109 Обновляет ops_count операцией += с 4
110 Записывает в ret значение a32 + ((b32 >> 16) * (c32 >> 16)) + (((b32 & 0x0000FFFF) * ((c32 >> 16)) >> 16))
111 Возвращает ret
```

<a id="sym-2052144"></a>

## silk_SMULBB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 115 · function

```
OPUS_INLINE opus_int32 silk_SMULBB(opus_int32 a32,opus_int32 b32)
```

AST · строки 115–120

```
116 Объявляет — opus_int32 ret;
117 Обновляет ops_count операцией += с 1
118 Записывает в ret значение (opus_int32)((opus_int16)a32) * (opus_int32)((opus_int16)b32)
119 Возвращает ret
```

<a id="sym-2052145"></a>

## silk_SMLABB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 122 · function

```
OPUS_INLINE opus_int32 silk_SMLABB(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 122–127

```
123 Объявляет — opus_int32 ret;
124 Обновляет ops_count операцией += с 1
125 Записывает в ret значение a32 + (opus_int32)((opus_int16)b32) * (opus_int32)((opus_int16)c32)
126 Возвращает ret
```

<a id="sym-2052146"></a>

## silk_SMULBT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 130 · function

```
OPUS_INLINE opus_int32 silk_SMULBT(opus_int32 a32,opus_int32 b32)
```

AST · строки 130–135

```
131 Объявляет — opus_int32 ret;
132 Обновляет ops_count операцией += с 4
133 Записывает в ret значение ((opus_int32)((opus_int16)a32)) * (b32 >> 16)
134 Возвращает ret
```

<a id="sym-2052147"></a>

## silk_SMLABT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 138 · function

```
OPUS_INLINE opus_int32 silk_SMLABT(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 138–143

```
139 Объявляет — opus_int32 ret;
140 Обновляет ops_count операцией += с 1
141 Записывает в ret значение a32 + ((opus_int32)((opus_int16)b32)) * (c32 >> 16)
142 Возвращает ret
```

<a id="sym-2052148"></a>

## silk_SMULTT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 146 · function

```
OPUS_INLINE opus_int32 silk_SMULTT(opus_int32 a32,opus_int32 b32)
```

AST · строки 146–151

```
147 Объявляет — opus_int32 ret;
148 Обновляет ops_count операцией += с 1
149 Записывает в ret значение (a32 >> 16) * (b32 >> 16)
150 Возвращает ret
```

<a id="sym-2052149"></a>

## silk_SMLATT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 154 · function

```
OPUS_INLINE opus_int32 silk_SMLATT(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 154–159

```
155 Объявляет — opus_int32 ret;
156 Обновляет ops_count операцией += с 1
157 Записывает в ret значение a32 + (b32 >> 16) * (c32 >> 16)
158 Возвращает ret
```

<a id="sym-2052150"></a>

## silk_SMULL

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 182 · function

```
OPUS_INLINE opus_int64 silk_SMULL(opus_int32 a32,opus_int32 b32)
```

AST · строки 182–187

```
183 Объявляет — opus_int64 ret;
184 Обновляет ops_count операцией += с 8
185 Записывает в ret значение ((opus_int64)(a32) * /*(opus_int64)*/(b32))
186 Возвращает ret
```

<a id="sym-2052151"></a>

## silk_SMLAL

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 190 · function

```
OPUS_INLINE opus_int64 silk_SMLAL(opus_int64 a64,opus_int32 b32,opus_int32 c32)
```

AST · строки 190–195

```
191 Объявляет — opus_int64 ret;
192 Обновляет ops_count операцией += с 8
193 Записывает в ret значение a64 + ((opus_int64)(b32) * /*(opus_int64)*/(c32))
194 Возвращает ret
```

<a id="sym-2052152"></a>

## silk_SMLALBB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 197 · function

```
OPUS_INLINE opus_int64 silk_SMLALBB(opus_int64 a64,opus_int16 b16,opus_int16 c16)
```

AST · строки 197–202

```
198 Объявляет — opus_int64 ret;
199 Обновляет ops_count операцией += с 4
200 Записывает в ret значение a64 + ((opus_int64)(b16) * /*(opus_int64)*/(c16))
201 Возвращает ret
```

<a id="sym-2052153"></a>

## SigProcFIX_CLZ16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 205 · function

```
OPUS_INLINE opus_int32 SigProcFIX_CLZ16(opus_int16 in16)
```

AST · строки 205–240

```
207 Объявляет — opus_int32 out32 = 0;
208 Обновляет ops_count операцией += с 10
209 Если ( in16 == 0 )
210   Возвращает 16
213 Если ( in16 & 0xFF00 )
214   Если ( in16 & 0xF000 )
215     Обновляет in16 операцией >>= с 12
216   Иначе
217     Обновляет out32 операцией += с 4
218     Обновляет in16 операцией >>= с 8
220 Иначе
221   Если ( in16 & 0xFFF0 )
222     Обновляет out32 операцией += с 8
223     Обновляет in16 операцией >>= с 4
224   Иначе
225     Обновляет out32 операцией += с 12
229 Если ( in16 & 0xC )
230   Если ( in16 & 0x8 )
231     Возвращает out32 + 0
232   Иначе
233     Возвращает out32 + 1
234 Иначе
235   Если ( in16 & 0xE )
236     Возвращает out32 + 2
237   Иначе
238     Возвращает out32 + 3
```

<a id="sym-2052154"></a>

## SigProcFIX_CLZ32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 243 · function

```
OPUS_INLINE opus_int32 SigProcFIX_CLZ32(opus_int32 in32)
```

AST · строки 243–252

```
246 Обновляет ops_count операцией += с 2
247 Если ( in32 & 0xFFFF0000 )
248   Возвращает SigProcFIX_CLZ16((opus_int16)(in32 >> 16))
249 Иначе
250   Возвращает SigProcFIX_CLZ16((opus_int16)in32) + 16
```

<a id="sym-2052155"></a>

## silk_DIV32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 255 · function

```
OPUS_INLINE opus_int32 silk_DIV32(opus_int32 a32,opus_int32 b32)
```

AST · строки 255–258

```
256 Обновляет ops_count операцией += с 64
257 Возвращает a32 / b32
```

<a id="sym-2052156"></a>

## silk_DIV32_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 261 · function

```
OPUS_INLINE opus_int32 silk_DIV32_16(opus_int32 a32,opus_int32 b32)
```

AST · строки 261–264

```
262 Обновляет ops_count операцией += с 32
263 Возвращает a32 / b32
```

<a id="sym-2052157"></a>

## silk_SAT8

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 267 · function

```
OPUS_INLINE opus_int8 silk_SAT8(opus_int64 a)
```

AST · строки 267–273

```
268 Объявляет — opus_int8 tmp;
269 Обновляет ops_count операцией += с 1
270 Записывает в tmp значение (opus_int8)((a) > silk_int8_MAX ? silk_int8_MAX : \ ((a) < silk_int8_MIN ? silk_int8_MIN : (a)))
272 Возвращает (tmp)
```

<a id="sym-2052158"></a>

## silk_SAT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 276 · function

```
OPUS_INLINE opus_int16 silk_SAT16(opus_int64 a)
```

AST · строки 276–282

```
277 Объявляет — opus_int16 tmp;
278 Обновляет ops_count операцией += с 1
279 Записывает в tmp значение (opus_int16)((a) > silk_int16_MAX ? silk_int16_MAX : \ ((a) < silk_int16_MIN ? silk_int16_MIN : (a)))
281 Возвращает (tmp)
```

<a id="sym-2052159"></a>

## silk_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 284 · function

```
OPUS_INLINE opus_int32 silk_SAT32(opus_int64 a)
```

AST · строки 284–290

```
285 Объявляет — opus_int32 tmp;
286 Обновляет ops_count операцией += с 1
287 Записывает в tmp значение (opus_int32)((a) > silk_int32_MAX ? silk_int32_MAX : \ ((a) < silk_int32_MIN ? silk_int32_MIN : (a)))
289 Возвращает (tmp)
```

<a id="sym-2052160"></a>

## silk_POS_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 292 · function

```
OPUS_INLINE opus_int32 silk_POS_SAT32(opus_int64 a)
```

AST · строки 292–297

```
293 Объявляет — opus_int32 tmp;
294 Обновляет ops_count операцией += с 1
295 Записывает в tmp значение (opus_int32)((a) > silk_int32_MAX ? silk_int32_MAX : (a))
296 Возвращает (tmp)
```

<a id="sym-2052161"></a>

## silk_ADD_POS_SAT8

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 300 · function

```
OPUS_INLINE opus_int8 silk_ADD_POS_SAT8(opus_int64 a,opus_int64 b)
```

AST · строки 300–305

```
301 Объявляет — opus_int8 tmp;
302 Обновляет ops_count операцией += с 1
303 Записывает в tmp значение (opus_int8)((((a)+(b)) & 0x80) ? silk_int8_MAX : ((a)+(b)))
304 Возвращает (tmp)
```

<a id="sym-2052162"></a>

## silk_ADD_POS_SAT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 307 · function

```
OPUS_INLINE opus_int16 silk_ADD_POS_SAT16(opus_int64 a,opus_int64 b)
```

AST · строки 307–312

```
308 Объявляет — opus_int16 tmp;
309 Обновляет ops_count операцией += с 1
310 Записывает в tmp значение (opus_int16)((((a)+(b)) & 0x8000) ? silk_int16_MAX : ((a)+(b)))
311 Возвращает (tmp)
```

<a id="sym-2052163"></a>

## silk_ADD_POS_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 315 · function

```
OPUS_INLINE opus_int32 silk_ADD_POS_SAT32(opus_int64 a,opus_int64 b)
```

AST · строки 315–320

```
316 Объявляет — opus_int32 tmp;
317 Обновляет ops_count операцией += с 1
318 Записывает в tmp значение (opus_int32)((((a)+(b)) & 0x80000000) ? silk_int32_MAX : ((a)+(b)))
319 Возвращает (tmp)
```

<a id="sym-2052164"></a>

## silk_LSHIFT8

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 323 · function

```
OPUS_INLINE opus_int8 silk_LSHIFT8(opus_int8 a,opus_int32 shift)
```

AST · строки 323–328

```
324 Объявляет — opus_int8 ret;
325 Обновляет ops_count операцией += с 1
326 Записывает в ret значение a << shift
327 Возвращает ret
```

<a id="sym-2052165"></a>

## silk_LSHIFT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 330 · function

```
OPUS_INLINE opus_int16 silk_LSHIFT16(opus_int16 a,opus_int32 shift)
```

AST · строки 330–335

```
331 Объявляет — opus_int16 ret;
332 Обновляет ops_count операцией += с 1
333 Записывает в ret значение a << shift
334 Возвращает ret
```

<a id="sym-2052166"></a>

## silk_LSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 337 · function

```
OPUS_INLINE opus_int32 silk_LSHIFT32(opus_int32 a,opus_int32 shift)
```

AST · строки 337–342

```
338 Объявляет — opus_int32 ret;
339 Обновляет ops_count операцией += с 1
340 Записывает в ret значение a << shift
341 Возвращает ret
```

<a id="sym-2052167"></a>

## silk_LSHIFT64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 344 · function

```
OPUS_INLINE opus_int64 silk_LSHIFT64(opus_int64 a,opus_int shift)
```

AST · строки 344–347

```
345 Обновляет ops_count операцией += с 1
346 Возвращает a << shift
```

<a id="sym-2052168"></a>

## silk_LSHIFT_ovflw

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 350 · function

```
OPUS_INLINE opus_int32 silk_LSHIFT_ovflw(opus_int32 a,opus_int32 shift)
```

AST · строки 350–353

```
351 Обновляет ops_count операцией += с 1
352 Возвращает a << shift
```

<a id="sym-2052169"></a>

## silk_LSHIFT_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 356 · function

```
OPUS_INLINE opus_uint32 silk_LSHIFT_uint(opus_uint32 a,opus_int32 shift)
```

AST · строки 356–361

```
357 Объявляет — opus_uint32 ret;
358 Обновляет ops_count операцией += с 1
359 Записывает в ret значение a << shift
360 Возвращает ret
```

<a id="sym-2052170"></a>

## silk_RSHIFT8

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 364 · function

```
OPUS_INLINE opus_int8 silk_RSHIFT8(opus_int8 a,opus_int32 shift)
```

AST · строки 364–367

```
365 Обновляет ops_count операцией += с 1
366 Возвращает a >> shift
```

<a id="sym-2052171"></a>

## silk_RSHIFT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 369 · function

```
OPUS_INLINE opus_int16 silk_RSHIFT16(opus_int16 a,opus_int32 shift)
```

AST · строки 369–372

```
370 Обновляет ops_count операцией += с 1
371 Возвращает a >> shift
```

<a id="sym-2052172"></a>

## silk_RSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 374 · function

```
OPUS_INLINE opus_int32 silk_RSHIFT32(opus_int32 a,opus_int32 shift)
```

AST · строки 374–377

```
375 Обновляет ops_count операцией += с 1
376 Возвращает a >> shift
```

<a id="sym-2052173"></a>

## silk_RSHIFT64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 379 · function

```
OPUS_INLINE opus_int64 silk_RSHIFT64(opus_int64 a,opus_int64 shift)
```

AST · строки 379–382

```
380 Обновляет ops_count операцией += с 1
381 Возвращает a >> shift
```

<a id="sym-2052174"></a>

## silk_RSHIFT_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 385 · function

```
OPUS_INLINE opus_uint32 silk_RSHIFT_uint(opus_uint32 a,opus_int32 shift)
```

AST · строки 385–388

```
386 Обновляет ops_count операцией += с 1
387 Возвращает a >> shift
```

<a id="sym-2052175"></a>

## silk_ADD_LSHIFT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 391 · function

```
OPUS_INLINE opus_int32 silk_ADD_LSHIFT(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 391–396

```
392 Объявляет — opus_int32 ret;
393 Обновляет ops_count операцией += с 1
394 Записывает в ret значение a + (b << shift)
395 Возвращает ret
```

<a id="sym-2052176"></a>

## silk_ADD_LSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 398 · function

```
OPUS_INLINE opus_int32 silk_ADD_LSHIFT32(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 398–403

```
399 Объявляет — opus_int32 ret;
400 Обновляет ops_count операцией += с 1
401 Записывает в ret значение a + (b << shift)
402 Возвращает ret
```

<a id="sym-2052177"></a>

## silk_ADD_LSHIFT_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 405 · function

```
OPUS_INLINE opus_uint32 silk_ADD_LSHIFT_uint(opus_uint32 a,opus_uint32 b,opus_int32 shift)
```

AST · строки 405–410

```
406 Объявляет — opus_uint32 ret;
407 Обновляет ops_count операцией += с 1
408 Записывает в ret значение a + (b << shift)
409 Возвращает ret
```

<a id="sym-2052178"></a>

## silk_ADD_RSHIFT

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 412 · function

```
OPUS_INLINE opus_int32 silk_ADD_RSHIFT(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 412–417

```
413 Объявляет — opus_int32 ret;
414 Обновляет ops_count операцией += с 1
415 Записывает в ret значение a + (b >> shift)
416 Возвращает ret
```

<a id="sym-2052179"></a>

## silk_ADD_RSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 419 · function

```
OPUS_INLINE opus_int32 silk_ADD_RSHIFT32(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 419–424

```
420 Объявляет — opus_int32 ret;
421 Обновляет ops_count операцией += с 1
422 Записывает в ret значение a + (b >> shift)
423 Возвращает ret
```

<a id="sym-2052180"></a>

## silk_ADD_RSHIFT_uint

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 426 · function

```
OPUS_INLINE opus_uint32 silk_ADD_RSHIFT_uint(opus_uint32 a,opus_uint32 b,opus_int32 shift)
```

AST · строки 426–431

```
427 Объявляет — opus_uint32 ret;
428 Обновляет ops_count операцией += с 1
429 Записывает в ret значение a + (b >> shift)
430 Возвращает ret
```

<a id="sym-2052181"></a>

## silk_SUB_LSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 433 · function

```
OPUS_INLINE opus_int32 silk_SUB_LSHIFT32(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 433–438

```
434 Объявляет — opus_int32 ret;
435 Обновляет ops_count операцией += с 1
436 Записывает в ret значение a - (b << shift)
437 Возвращает ret
```

<a id="sym-2052182"></a>

## silk_SUB_RSHIFT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 440 · function

```
OPUS_INLINE opus_int32 silk_SUB_RSHIFT32(opus_int32 a,opus_int32 b,opus_int32 shift)
```

AST · строки 440–445

```
441 Объявляет — opus_int32 ret;
442 Обновляет ops_count операцией += с 1
443 Записывает в ret значение a - (b >> shift)
444 Возвращает ret
```

<a id="sym-2052183"></a>

## silk_RSHIFT_ROUND

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 448 · function

```
OPUS_INLINE opus_int32 silk_RSHIFT_ROUND(opus_int32 a,opus_int32 shift)
```

AST · строки 448–453

```
449 Объявляет — opus_int32 ret;
450 Обновляет ops_count операцией += с 3
451 Записывает в ret значение shift == 1 ? (a >> 1) + (a & 1) : ((a >> (shift - 1)) + 1) >> 1
452 Возвращает ret
```

<a id="sym-2052184"></a>

## silk_RSHIFT_ROUND64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 456 · function

```
OPUS_INLINE opus_int64 silk_RSHIFT_ROUND64(opus_int64 a,opus_int32 shift)
```

AST · строки 456–461

```
457 Объявляет — opus_int64 ret;
458 Обновляет ops_count операцией += с 6
459 Записывает в ret значение shift == 1 ? (a >> 1) + (a & 1) : ((a >> (shift - 1)) + 1) >> 1
460 Возвращает ret
```

<a id="sym-2052185"></a>

## silk_abs_int64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 464 · function

```
OPUS_INLINE opus_int64 silk_abs_int64(opus_int64 a)
```

AST · строки 464–467

```
465 Обновляет ops_count операцией += с 1
466 Возвращает (((a) > 0) ? (a) : -(a))
```

<a id="sym-2052186"></a>

## silk_abs_int32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 470 · function

```
OPUS_INLINE opus_int32 silk_abs_int32(opus_int32 a)
```

AST · строки 470–473

```
471 Обновляет ops_count операцией += с 1
472 Возвращает silk_abs(a)
```

<a id="sym-2052187"></a>

## silk_min

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 477 · function

```
silk_min(a,b)
```

AST · строки 477–480

```
478 Обновляет ops_count операцией += с 1
479 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052188"></a>

## silk_max

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 482 · function

```
silk_max(a,b)
```

AST · строки 482–485

```
483 Обновляет ops_count операцией += с 1
484 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052189"></a>

## silk_sign

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 487 · function

```
silk_sign(a)
```

AST · строки 487–490

```
488 Обновляет ops_count операцией += с 1
489 Возвращает ((a) > 0 ? 1 : ( (a) < 0 ? -1 : 0 ))
```

<a id="sym-2052190"></a>

## silk_ADD16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 493 · function

```
OPUS_INLINE opus_int16 silk_ADD16(opus_int16 a,opus_int16 b)
```

AST · строки 493–498

```
494 Объявляет — opus_int16 ret;
495 Обновляет ops_count операцией += с 1
496 Записывает в ret значение a + b
497 Возвращает ret
```

<a id="sym-2052191"></a>

## silk_ADD32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 501 · function

```
OPUS_INLINE opus_int32 silk_ADD32(opus_int32 a,opus_int32 b)
```

AST · строки 501–506

```
502 Объявляет — opus_int32 ret;
503 Обновляет ops_count операцией += с 1
504 Записывает в ret значение a + b
505 Возвращает ret
```

<a id="sym-2052192"></a>

## silk_ADD64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 509 · function

```
OPUS_INLINE opus_int64 silk_ADD64(opus_int64 a,opus_int64 b)
```

AST · строки 509–514

```
510 Объявляет — opus_int64 ret;
511 Обновляет ops_count операцией += с 2
512 Записывает в ret значение a + b
513 Возвращает ret
```

<a id="sym-2052193"></a>

## silk_SUB16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 517 · function

```
OPUS_INLINE opus_int16 silk_SUB16(opus_int16 a,opus_int16 b)
```

AST · строки 517–522

```
518 Объявляет — opus_int16 ret;
519 Обновляет ops_count операцией += с 1
520 Записывает в ret значение a - b
521 Возвращает ret
```

<a id="sym-2052194"></a>

## silk_SUB32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 525 · function

```
OPUS_INLINE opus_int32 silk_SUB32(opus_int32 a,opus_int32 b)
```

AST · строки 525–530

```
526 Объявляет — opus_int32 ret;
527 Обновляет ops_count операцией += с 1
528 Записывает в ret значение a - b
529 Возвращает ret
```

<a id="sym-2052195"></a>

## silk_SUB64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 533 · function

```
OPUS_INLINE opus_int64 silk_SUB64(opus_int64 a,opus_int64 b)
```

AST · строки 533–538

```
534 Объявляет — opus_int64 ret;
535 Обновляет ops_count операцией += с 2
536 Записывает в ret значение a - b
537 Возвращает ret
```

<a id="sym-2052196"></a>

## silk_ADD_SAT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 541 · function

```
OPUS_INLINE opus_int16 silk_ADD_SAT16(opus_int16 a16,opus_int16 b16)
```

AST · строки 541–546

```
542 Объявляет — opus_int16 res;
544 Записывает в res значение (opus_int16)silk_SAT16( silk_ADD32( (opus_int32)(a16), (b16) ) )
545 Возвращает res
```

<a id="sym-2052197"></a>

## silk_ADD_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 549 · function

```
OPUS_INLINE opus_int32 silk_ADD_SAT32(opus_int32 a32,opus_int32 b32)
```

AST · строки 549–556

```
550 Объявляет — opus_int32 res;
551 Обновляет ops_count операцией += с 1
552 Записывает в res значение ((((a32) + (b32)) & 0x80000000) == 0 ? \ ((((a32) & (b32)) & 0x80000000) != 0 ? silk_int32_MIN : (a32)+(b32)) : \ ((((a32) | (b32)) & 0x80000000) == 0 ? silk_int32_MAX : (a32)+(b32)) )
555 Возвращает res
```

<a id="sym-2052198"></a>

## silk_ADD_SAT64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 559 · function

```
OPUS_INLINE opus_int64 silk_ADD_SAT64(opus_int64 a64,opus_int64 b64)
```

AST · строки 559–566

```
560 Объявляет — opus_int64 res;
561 Обновляет ops_count операцией += с 1
562 Записывает в res значение ((((a64) + (b64)) & 0x8000000000000000LL) == 0 ? \ ((((a64) & (b64)) & 0x8000000000000000LL) != 0 ? silk_int64_MIN : (a64)+(b64)) : \ ((((a64) | (b64)) & 0x8000000000000000LL) == 0 ? silk_int64_MAX : (a64)+(b64)) )
565 Возвращает res
```

<a id="sym-2052199"></a>

## silk_SUB_SAT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 569 · function

```
OPUS_INLINE opus_int16 silk_SUB_SAT16(opus_int16 a16,opus_int16 b16)
```

AST · строки 569–575

```
570 Объявляет — opus_int16 res;
571 Вызывает silk_assert(0)
573 Записывает в res значение (opus_int16)silk_SAT16( silk_SUB32( (opus_int32)(a16), (b16) ) )
574 Возвращает res
```

<a id="sym-2052200"></a>

## silk_SUB_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 578 · function

```
OPUS_INLINE opus_int32 silk_SUB_SAT32(opus_int32 a32,opus_int32 b32)
```

AST · строки 578–585

```
579 Объявляет — opus_int32 res;
580 Обновляет ops_count операцией += с 1
581 Записывает в res значение ((((a32)-(b32)) & 0x80000000) == 0 ? \ (( (a32) & ((b32)^0x80000000) & 0x80000000) ? silk_int32_MIN : (a32)-(b32)) : \ ((((a32)^0x80000000) & (b32) & 0x80000000) ? silk_int32_MAX : (a32)-(b32)) )
584 Возвращает res
```

<a id="sym-2052201"></a>

## silk_SUB_SAT64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 588 · function

```
OPUS_INLINE opus_int64 silk_SUB_SAT64(opus_int64 a64,opus_int64 b64)
```

AST · строки 588–596

```
589 Объявляет — opus_int64 res;
590 Обновляет ops_count операцией += с 1
591 Записывает в res значение ((((a64)-(b64)) & 0x8000000000000000LL) == 0 ? \ (( (a64) & ((b64)^0x8000000000000000LL) & 0x8000000000000000LL) ? silk_int64_MIN : (a64)-(b64)) : \ ((((a64)^0x8000000000000000LL) & (b64) & 0x8000000000000000LL) ? silk_int64_MAX : (a64)-(b64)) )
595 Возвращает res
```

<a id="sym-2052202"></a>

## silk_SMULWW

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 599 · function

```
OPUS_INLINE opus_int32 silk_SMULWW(opus_int32 a32,opus_int32 b32)
```

AST · строки 599–604

```
600 Объявляет — opus_int32 ret;
602 Записывает в ret значение silk_MLA(silk_SMULWB((a32), (b32)), (a32), silk_RSHIFT_ROUND((b32), 16))
603 Возвращает ret
```

<a id="sym-2052203"></a>

## silk_SMLAWW

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 607 · function

```
OPUS_INLINE opus_int32 silk_SMLAWW(opus_int32 a32,opus_int32 b32,opus_int32 c32)
```

AST · строки 607–612

```
608 Объявляет — opus_int32 ret;
610 Записывает в ret значение silk_MLA(silk_SMLAWB((a32), (b32), (c32)), (b32), silk_RSHIFT_ROUND((c32), 16))
611 Возвращает ret
```

<a id="sym-2052204"></a>

## silk_min_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 615 · function

```
OPUS_INLINE opus_int silk_min_int(opus_int a,opus_int b)
```

AST · строки 615–619

```
617 Обновляет ops_count операцией += с 1
618 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052205"></a>

## silk_min_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 622 · function

```
OPUS_INLINE opus_int16 silk_min_16(opus_int16 a,opus_int16 b)
```

AST · строки 622–626

```
624 Обновляет ops_count операцией += с 1
625 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052206"></a>

## silk_min_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 628 · function

```
OPUS_INLINE opus_int32 silk_min_32(opus_int32 a,opus_int32 b)
```

AST · строки 628–632

```
630 Обновляет ops_count операцией += с 1
631 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052207"></a>

## silk_min_64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 634 · function

```
OPUS_INLINE opus_int64 silk_min_64(opus_int64 a,opus_int64 b)
```

AST · строки 634–638

```
636 Обновляет ops_count операцией += с 1
637 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052208"></a>

## silk_max_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 642 · function

```
OPUS_INLINE opus_int silk_max_int(opus_int a,opus_int b)
```

AST · строки 642–646

```
644 Обновляет ops_count операцией += с 1
645 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052209"></a>

## silk_max_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 648 · function

```
OPUS_INLINE opus_int16 silk_max_16(opus_int16 a,opus_int16 b)
```

AST · строки 648–652

```
650 Обновляет ops_count операцией += с 1
651 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052210"></a>

## silk_max_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 654 · function

```
OPUS_INLINE opus_int32 silk_max_32(opus_int32 a,opus_int32 b)
```

AST · строки 654–658

```
656 Обновляет ops_count операцией += с 1
657 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052211"></a>

## silk_max_64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 661 · function

```
OPUS_INLINE opus_int64 silk_max_64(opus_int64 a,opus_int64 b)
```

AST · строки 661–665

```
663 Обновляет ops_count операцией += с 1
664 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052212"></a>

## silk_LIMIT_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 669 · function

```
OPUS_INLINE opus_int silk_LIMIT_int(opus_int a,opus_int limit1,opus_int limit2)
```

AST · строки 669–678

```
671 Объявляет — opus_int ret;
672 Обновляет ops_count операцией += с 6
674 Записывает в ret значение ((limit1) > (limit2) ? ((a) > (limit1) ? (limit1) : ((a) < (limit2) ? (limit2) : (a))) \ : ((a) > (limit2) ? (limit2) : ((a) < (limit1) ? (limit1) : (a))))
677 Возвращает (ret)
```

<a id="sym-2052213"></a>

## silk_LIMIT_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 681 · function

```
OPUS_INLINE opus_int16 silk_LIMIT_16(opus_int16 a,opus_int16 limit1,opus_int16 limit2)
```

AST · строки 681–690

```
683 Объявляет — opus_int16 ret;
684 Обновляет ops_count операцией += с 6
686 Записывает в ret значение ((limit1) > (limit2) ? ((a) > (limit1) ? (limit1) : ((a) < (limit2) ? (limit2) : (a))) \ : ((a) > (limit2) ? (limit2) : ((a) < (limit1) ? (limit1) : (a))))
689 Возвращает (ret)
```

<a id="sym-2052214"></a>

## silk_LIMIT_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroCount.h, строка 694 · function

```
OPUS_INLINE opus_int32 silk_LIMIT_32(opus_int32 a,opus_int32 limit1,opus_int32 limit2)
```

AST · строки 694–702

```
696 Объявляет — opus_int32 ret;
697 Обновляет ops_count операцией += с 6
699 Записывает в ret значение ((limit1) > (limit2) ? ((a) > (limit1) ? (limit1) : ((a) < (limit2) ? (limit2) : (a))) \ : ((a) > (limit2) ? (limit2) : ((a) < (limit1) ? (limit1) : (a))))
701 Возвращает (ret)
```

<a id="sym-2052215"></a>

## silk_ADD16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 39 · function

```
OPUS_INLINE opus_int16 silk_ADD16_(opus_int16 a,opus_int16 b,char * file,int line)
```

AST · строки 39–51

```
40 Объявляет — opus_int16 ret;
42 Записывает в ret значение a + b
43 Если ( ret != silk_ADD_SAT16( a, b ) )
45   Вызывает fprintf (stderr, "silk_ADD16(%d, %d) in %s: line %d\n", a, b, file, line)
46   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
47     Вызывает silk_assert( 0 )
50 Возвращает ret
```

<a id="sym-2052216"></a>

## silk_ADD32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 55 · function

```
OPUS_INLINE opus_int32 silk_ADD32_(opus_int32 a,opus_int32 b,char * file,int line)
```

AST · строки 55–67

```
56 Объявляет — opus_int32 ret;
58 Записывает в ret значение (opus_int32)((opus_uint32)a + (opus_uint32)b)
59 Если ( ret != silk_ADD_SAT32( a, b ) )
61   Вызывает fprintf (stderr, "silk_ADD32(%d, %d) in %s: line %d\n", a, b, file, line)
62   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
63     Вызывает silk_assert( 0 )
66 Возвращает ret
```

<a id="sym-2052217"></a>

## silk_ADD64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 71 · function

```
OPUS_INLINE opus_int64 silk_ADD64_(opus_int64 a,opus_int64 b,char * file,int line)
```

AST · строки 71–83

```
72 Объявляет — opus_int64 ret;
74 Записывает в ret значение a + b
75 Если ( ret != silk_ADD_SAT64( a, b ) )
77   Вызывает fprintf (stderr, "silk_ADD64(%lld, %lld) in %s: line %d\n", (long long)a, (long long)b, file, line)
78   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
79     Вызывает silk_assert( 0 )
82 Возвращает ret
```

<a id="sym-2052218"></a>

## silk_SUB16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 87 · function

```
OPUS_INLINE opus_int16 silk_SUB16_(opus_int16 a,opus_int16 b,char * file,int line)
```

AST · строки 87–99

```
88 Объявляет — opus_int16 ret;
90 Записывает в ret значение a - b
91 Если ( ret != silk_SUB_SAT16( a, b ) )
93   Вызывает fprintf (stderr, "silk_SUB16(%d, %d) in %s: line %d\n", a, b, file, line)
94   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
95     Вызывает silk_assert( 0 )
98 Возвращает ret
```

<a id="sym-2052219"></a>

## silk_SUB32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 103 · function

```
OPUS_INLINE opus_int32 silk_SUB32_(opus_int32 a,opus_int32 b,char * file,int line)
```

AST · строки 103–115

```
104 Объявляет — opus_int64 ret;
106 Записывает в ret значение a - (opus_int64)b
107 Если ( ret != silk_SUB_SAT32( a, b ) )
109   Вызывает fprintf (stderr, "silk_SUB32(%d, %d) in %s: line %d\n", a, b, file, line)
110   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
111     Вызывает silk_assert( 0 )
114 Возвращает ret
```

<a id="sym-2052220"></a>

## silk_SUB64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 119 · function

```
OPUS_INLINE opus_int64 silk_SUB64_(opus_int64 a,opus_int64 b,char * file,int line)
```

AST · строки 119–131

```
120 Объявляет — opus_int64 ret;
122 Записывает в ret значение a - b
123 Если ( ret != silk_SUB_SAT64( a, b ) )
125   Вызывает fprintf (stderr, "silk_SUB64(%lld, %lld) in %s: line %d\n", (long long)a, (long long)b, file, line)
126   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
127     Вызывает silk_assert( 0 )
130 Возвращает ret
```

<a id="sym-2052221"></a>

## silk_ADD_SAT16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 135 · function

```
OPUS_INLINE opus_int16 silk_ADD_SAT16_(opus_int16 a16,opus_int16 b16,char * file,int line)
```

AST · строки 135–146

```
136 Объявляет — opus_int16 res;
137 Записывает в res значение (opus_int16)silk_SAT16( silk_ADD32( (opus_int32)(a16), (b16) ) )
138 Если ( res != silk_SAT16( (opus_int32)a16 + (opus_int32)b16 ) )
140   Вызывает fprintf (stderr, "silk_ADD_SAT16(%d, %d) in %s: line %d\n", a16, b16, file, line)
141   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
142     Вызывает silk_assert( 0 )
145 Возвращает res
```

<a id="sym-2052222"></a>

## silk_ADD_SAT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 150 · function

```
OPUS_INLINE opus_int32 silk_ADD_SAT32_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 150–163

```
151 Объявляет — opus_int32 res;
152 Записывает в res значение ((((opus_uint32)(a32) + (opus_uint32)(b32)) & 0x80000000) == 0 ? \ ((((a32) & (b32)) & 0x80000000) != 0 ? silk_int32_MIN : (a32)+(b32)) : \ ((((a32) | (b32)) & 0x80000000) == 0 ? silk_int32_MAX : (a32)+(b32)) )
155 Если ( res != silk_SAT32( (opus_int64)a32 + (opus_int64)b32 ) )
157   Вызывает fprintf (stderr, "silk_ADD_SAT32(%d, %d) in %s: line %d\n", a32, b32, file, line)
158   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
159     Вызывает silk_assert( 0 )
162 Возвращает res
```

<a id="sym-2052223"></a>

## silk_ADD_SAT64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 167 · function

```
OPUS_INLINE opus_int64 silk_ADD_SAT64_(opus_int64 a64,opus_int64 b64,char * file,int line)
```

AST · строки 167–192

```
168 Объявляет — opus_int64 res;
169 Объявляет — int fail = 0;
170 Записывает в res значение ((((a64) + (b64)) & 0x8000000000000000LL) == 0 ? \ ((((a64) & (b64)) & 0x8000000000000000LL) != 0 ? silk_int64_MIN : (a64)+(b64)) : \ ((((a64) | (b64)) & 0x8000000000000000LL) == 0 ? silk_int64_MAX : (a64)+(b64)) )
173 Если ( res != a64 + b64 )
175   Если ( !(( res == silk_int64_MAX && ( ( a64 >> 1 ) + ( b64 >> 1 ) > ( silk_int64_MAX >> 3 ) ) ) || ( res == silk_int64_MIN && ( ( a64 >> 1 ) + ( b64 >> 1 ) < ( silk_int64_MIN >> 3 ) ) ) ) )
178     Записывает в fail значение 1
180 Иначе
182   Записывает в fail значение res != a64 + b64
184 Если ( fail )
186   Вызывает fprintf (stderr, "silk_ADD_SAT64(%lld, %lld) in %s: line %d\n", (long long)a64, (long long)b64, file, line)
187   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
188     Вызывает silk_assert( 0 )
191 Возвращает res
```

<a id="sym-2052224"></a>

## silk_SUB_SAT16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 196 · function

```
OPUS_INLINE opus_int16 silk_SUB_SAT16_(opus_int16 a16,opus_int16 b16,char * file,int line)
```

AST · строки 196–207

```
197 Объявляет — opus_int16 res;
198 Записывает в res значение (opus_int16)silk_SAT16( silk_SUB32( (opus_int32)(a16), (b16) ) )
199 Если ( res != silk_SAT16( (opus_int32)a16 - (opus_int32)b16 ) )
201   Вызывает fprintf (stderr, "silk_SUB_SAT16(%d, %d) in %s: line %d\n", a16, b16, file, line)
202   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
203     Вызывает silk_assert( 0 )
206 Возвращает res
```

<a id="sym-2052225"></a>

## silk_SUB_SAT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 211 · function

```
OPUS_INLINE opus_int32 silk_SUB_SAT32_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 211–224

```
212 Объявляет — opus_int32 res;
213 Записывает в res значение ((((opus_uint32)(a32)-(opus_uint32)(b32)) & 0x80000000) == 0 ? \ (( (a32) & ((b32)^0x80000000) & 0x80000000) ? silk_int32_MIN : (a32)-(b32)) : \ ((((a32)^0x80000000) & (b32) & 0x80000000) ? silk_int32_MAX : (a32)-(b32)) )
216 Если ( res != silk_SAT32( (opus_int64)a32 - (opus_int64)b32 ) )
218   Вызывает fprintf (stderr, "silk_SUB_SAT32(%d, %d) in %s: line %d\n", a32, b32, file, line)
219   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
220     Вызывает silk_assert( 0 )
223 Возвращает res
```

<a id="sym-2052226"></a>

## silk_SUB_SAT64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 228 · function

```
OPUS_INLINE opus_int64 silk_SUB_SAT64_(opus_int64 a64,opus_int64 b64,char * file,int line)
```

AST · строки 228–253

```
229 Объявляет — opus_int64 res;
230 Объявляет — int fail = 0;
231 Записывает в res значение ((((a64)-(b64)) & 0x8000000000000000LL) == 0 ? \ (( (a64) & ((b64)^0x8000000000000000LL) & 0x8000000000000000LL) ? silk_int64_MIN : (a64)-(b64)) : \ ((((a64)^0x8000000000000000LL) & (b64) & 0x8000000000000000LL) ? silk_int64_MAX : (a64)-(b64)) )
234 Если ( res != a64 - b64 )
236   Если ( !(( res == silk_int64_MAX && ( ( a64 >> 1 ) + ( b64 >> 1 ) > ( silk_int64_MAX >> 3 ) ) ) || ( res == silk_int64_MIN && ( ( a64 >> 1 ) + ( b64 >> 1 ) < ( silk_int64_MIN >> 3 ) ) ) ))
239     Записывает в fail значение 1
241 Иначе
243   Записывает в fail значение res != a64 - b64
245 Если ( fail )
247   Вызывает fprintf (stderr, "silk_SUB_SAT64(%lld, %lld) in %s: line %d\n", (long long)a64, (long long)b64, file, line)
248   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
249     Вызывает silk_assert( 0 )
252 Возвращает res
```

<a id="sym-2052227"></a>

## silk_MUL_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 257 · function

```
OPUS_INLINE opus_int32 silk_MUL_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 257–270

```
258 Объявляет — opus_int32 ret;
259 Объявляет — opus_int64 ret64;
260 Записывает в ret значение (opus_int32)((opus_uint32)a32 * (opus_uint32)b32)
261 Записывает в ret64 значение (opus_int64)a32 * (opus_int64)b32
262 Если ( (opus_int64)ret != ret64 )
264   Вызывает fprintf (stderr, "silk_MUL(%d, %d) in %s: line %d\n", a32, b32, file, line)
265   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
266     Вызывает silk_assert( 0 )
269 Возвращает ret
```

<a id="sym-2052228"></a>

## silk_MUL_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 274 · function

```
OPUS_INLINE opus_uint32 silk_MUL_uint_(opus_uint32 a32,opus_uint32 b32,char * file,int line)
```

AST · строки 274–285

```
275 Объявляет — opus_uint32 ret;
276 Записывает в ret значение a32 * b32
277 Если ( (opus_uint64)ret != (opus_uint64)a32 * (opus_uint64)b32 )
279   Вызывает fprintf (stderr, "silk_MUL_uint(%u, %u) in %s: line %d\n", a32, b32, file, line)
280   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
281     Вызывает silk_assert( 0 )
284 Возвращает ret
```

<a id="sym-2052229"></a>

## silk_MLA_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 289 · function

```
OPUS_INLINE opus_int32 silk_MLA_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 289–300

```
290 Объявляет — opus_int32 ret;
291 Записывает в ret значение a32 + b32 * c32
292 Если ( (opus_int64)ret != (opus_int64)a32 + (opus_int64)b32 * (opus_int64)c32 )
294   Вызывает fprintf (stderr, "silk_MLA(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
295   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
296     Вызывает silk_assert( 0 )
299 Возвращает ret
```

<a id="sym-2052230"></a>

## silk_MLA_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 304 · function

```
OPUS_INLINE opus_int32 silk_MLA_uint_(opus_uint32 a32,opus_uint32 b32,opus_uint32 c32,char * file,int line)
```

AST · строки 304–315

```
305 Объявляет — opus_uint32 ret;
306 Записывает в ret значение a32 + b32 * c32
307 Если ( (opus_int64)ret != (opus_int64)a32 + (opus_int64)b32 * (opus_int64)c32 )
309   Вызывает fprintf (stderr, "silk_MLA_uint(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
310   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
311     Вызывает silk_assert( 0 )
314 Возвращает ret
```

<a id="sym-2052231"></a>

## silk_SMULWB_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 319 · function

```
OPUS_INLINE opus_int32 silk_SMULWB_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 319–330

```
320 Объявляет — opus_int32 ret;
321 Записывает в ret значение (a32 >> 16) * (opus_int32)((opus_int16)b32) + (((a32 & 0x0000FFFF) * (opus_int32)((opus_int16)b32)) >> 16)
322 Если ( (opus_int64)ret != ((opus_int64)a32 * (opus_int16)b32) >> 16 )
324   Вызывает fprintf (stderr, "silk_SMULWB(%d, %d) in %s: line %d\n", a32, b32, file, line)
325   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
326     Вызывает silk_assert( 0 )
329 Возвращает ret
```

<a id="sym-2052232"></a>

## silk_SMLAWB_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 334 · function

```
OPUS_INLINE opus_int32 silk_SMLAWB_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 334–345

```
335 Объявляет — opus_int32 ret;
336 Записывает в ret значение silk_ADD32_ovflw( a32, silk_SMULWB( b32, c32 ) )
337 Если ( ret != silk_ADD_SAT32( a32, silk_SMULWB( b32, c32 ) ) )
339   Вызывает fprintf (stderr, "silk_SMLAWB(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
340   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
341     Вызывает silk_assert( 0 )
344 Возвращает ret
```

<a id="sym-2052233"></a>

## silk_SMULWT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 349 · function

```
OPUS_INLINE opus_int32 silk_SMULWT_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 349–360

```
350 Объявляет — opus_int32 ret;
351 Записывает в ret значение (a32 >> 16) * (b32 >> 16) + (((a32 & 0x0000FFFF) * (b32 >> 16)) >> 16)
352 Если ( (opus_int64)ret != ((opus_int64)a32 * (b32 >> 16)) >> 16 )
354   Вызывает fprintf (stderr, "silk_SMULWT(%d, %d) in %s: line %d\n", a32, b32, file, line)
355   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
356     Вызывает silk_assert( 0 )
359 Возвращает ret
```

<a id="sym-2052234"></a>

## silk_SMLAWT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 364 · function

```
OPUS_INLINE opus_int32 silk_SMLAWT_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 364–375

```
365 Объявляет — opus_int32 ret;
366 Записывает в ret значение a32 + ((b32 >> 16) * (c32 >> 16)) + (((b32 & 0x0000FFFF) * ((c32 >> 16)) >> 16))
367 Если ( (opus_int64)ret != (opus_int64)a32 + (((opus_int64)b32 * (c32 >> 16)) >> 16) )
369   Вызывает fprintf (stderr, "silk_SMLAWT(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
370   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
371     Вызывает silk_assert( 0 )
374 Возвращает ret
```

<a id="sym-2052235"></a>

## silk_SMULL_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 379 · function

```
OPUS_INLINE opus_int64 silk_SMULL_(opus_int64 a64,opus_int64 b64,char * file,int line)
```

AST · строки 379–396

```
380 Объявляет — opus_int64 ret64;
381 Объявляет — int fail = 0;
382 Записывает в ret64 значение a64 * b64
383 Если ( b64 != 0 )
384   Записывает в fail значение a64 != (ret64 / b64)
385 Иначе
385   Если ( a64 != 0 )
386     Записывает в fail значение b64 != (ret64 / a64)
388 Если ( fail )
390   Вызывает fprintf (stderr, "silk_SMULL(%lld, %lld) in %s: line %d\n", (long long)a64, (long long)b64, file, line)
391   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
392     Вызывает silk_assert( 0 )
395 Возвращает ret64
```

<a id="sym-2052236"></a>

## silk_SMLABB_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 401 · function

```
OPUS_INLINE opus_int32 silk_SMLABB_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 401–412

```
402 Объявляет — opus_int32 ret;
403 Записывает в ret значение a32 + (opus_int32)((opus_int16)b32) * (opus_int32)((opus_int16)c32)
404 Если ( (opus_int64)ret != (opus_int64)a32 + (opus_int64)b32 * (opus_int16)c32 )
406   Вызывает fprintf (stderr, "silk_SMLABB(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
407   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
408     Вызывает silk_assert( 0 )
411 Возвращает ret
```

<a id="sym-2052237"></a>

## silk_SMLABT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 417 · function

```
OPUS_INLINE opus_int32 silk_SMLABT_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 417–428

```
418 Объявляет — opus_int32 ret;
419 Записывает в ret значение a32 + ((opus_int32)((opus_int16)b32)) * (c32 >> 16)
420 Если ( (opus_int64)ret != (opus_int64)a32 + (opus_int64)b32 * (c32 >> 16) )
422   Вызывает fprintf (stderr, "silk_SMLABT(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
423   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
424     Вызывает silk_assert( 0 )
427 Возвращает ret
```

<a id="sym-2052238"></a>

## silk_SMLATT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 433 · function

```
OPUS_INLINE opus_int32 silk_SMLATT_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 433–444

```
434 Объявляет — opus_int32 ret;
435 Записывает в ret значение a32 + (b32 >> 16) * (c32 >> 16)
436 Если ( (opus_int64)ret != (opus_int64)a32 + (b32 >> 16) * (c32 >> 16) )
438   Вызывает fprintf (stderr, "silk_SMLATT(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
439   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
440     Вызывает silk_assert( 0 )
443 Возвращает ret
```

<a id="sym-2052239"></a>

## silk_SMULWW_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 448 · function

```
OPUS_INLINE opus_int32 silk_SMULWW_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 448–475

```
449 Объявляет — opus_int32 ret, tmp1, tmp2;
450 Объявляет — opus_int64 ret64;
451 Объявляет — int fail = 0;
453 Записывает в ret значение silk_SMULWB( a32, b32 )
454 Записывает в tmp1 значение silk_RSHIFT_ROUND( b32, 16 )
455 Записывает в tmp2 значение silk_MUL( a32, tmp1 )
457 Обновляет fail операцией |= с (opus_int64)tmp2 != (opus_int64) a32 * (opus_int64) tmp1
459 Записывает в tmp1 значение ret
460 Записывает в ret значение silk_ADD32( tmp1, tmp2 )
461 Обновляет fail операцией |= с silk_ADD32( tmp1, tmp2 ) != silk_ADD_SAT32( tmp1, tmp2 )
463 Записывает в ret64 значение silk_RSHIFT64( silk_SMULL( a32, b32 ), 16 )
464 Обновляет fail операцией |= с (opus_int64)ret != ret64
466 Если ( fail )
468   Вызывает fprintf (stderr, "silk_SMULWW(%d, %d) in %s: line %d\n", a32, b32, file, line)
469   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
470     Вызывает silk_assert( 0 )
474 Возвращает ret
```

<a id="sym-2052240"></a>

## silk_SMLAWW_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 479 · function

```
OPUS_INLINE opus_int32 silk_SMLAWW_(opus_int32 a32,opus_int32 b32,opus_int32 c32,char * file,int line)
```

AST · строки 479–492

```
480 Объявляет — opus_int32 ret, tmp;
482 Записывает в tmp значение silk_SMULWW( b32, c32 )
483 Записывает в ret значение silk_ADD32( a32, tmp )
484 Если ( ret != silk_ADD_SAT32( a32, tmp ) )
486   Вызывает fprintf (stderr, "silk_SMLAWW(%d, %d, %d) in %s: line %d\n", a32, b32, c32, file, line)
487   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
488     Вызывает silk_assert( 0 )
491 Возвращает ret
```

<a id="sym-2052241"></a>

## silk_DIV32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 502 · function

```
OPUS_INLINE opus_int32 silk_DIV32_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 502–511

```
503 Если ( b32 == 0 )
505   Вызывает fprintf (stderr, "silk_DIV32(%d, %d) in %s: line %d\n", a32, b32, file, line)
506   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
507     Вызывает silk_assert( 0 )
510 Возвращает a32 / b32
```

<a id="sym-2052242"></a>

## silk_DIV32_16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 515 · function

```
OPUS_INLINE opus_int32 silk_DIV32_16_(opus_int32 a32,opus_int32 b32,char * file,int line)
```

AST · строки 515–528

```
516 Объявляет — int fail = 0;
517 Обновляет fail операцией |= с b32 == 0
518 Обновляет fail операцией |= с b32 > silk_int16_MAX
519 Обновляет fail операцией |= с b32 < silk_int16_MIN
520 Если ( fail )
522   Вызывает fprintf (stderr, "silk_DIV32_16(%d, %d) in %s: line %d\n", a32, b32, file, line)
523   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
524     Вызывает silk_assert( 0 )
527 Возвращает a32 / b32
```

<a id="sym-2052243"></a>

## silk_LSHIFT8_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 540 · function

```
OPUS_INLINE opus_int8 silk_LSHIFT8_(opus_int8 a,opus_int32 shift,char * file,int line)
```

AST · строки 540–555

```
541 Объявляет — opus_int8 ret;
542 Объявляет — int fail = 0;
543 Записывает в ret значение (opus_int8)((opus_uint8)a << shift)
544 Обновляет fail операцией |= с shift < 0
545 Обновляет fail операцией |= с shift >= 8
546 Обновляет fail операцией |= с (opus_int64)ret != (opus_int64)(((opus_uint64)a) << shift)
547 Если ( fail )
549   Вызывает fprintf (stderr, "silk_LSHIFT8(%d, %d) in %s: line %d\n", a, shift, file, line)
550   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
551     Вызывает silk_assert( 0 )
554 Возвращает ret
```

<a id="sym-2052244"></a>

## silk_LSHIFT16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 559 · function

```
OPUS_INLINE opus_int16 silk_LSHIFT16_(opus_int16 a,opus_int32 shift,char * file,int line)
```

AST · строки 559–574

```
560 Объявляет — opus_int16 ret;
561 Объявляет — int fail = 0;
562 Записывает в ret значение (opus_int16)((opus_uint16)a << shift)
563 Обновляет fail операцией |= с shift < 0
564 Обновляет fail операцией |= с shift >= 16
565 Обновляет fail операцией |= с (opus_int64)ret != (opus_int64)(((opus_uint64)a) << shift)
566 Если ( fail )
568   Вызывает fprintf (stderr, "silk_LSHIFT16(%d, %d) in %s: line %d\n", a, shift, file, line)
569   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
570     Вызывает silk_assert( 0 )
573 Возвращает ret
```

<a id="sym-2052245"></a>

## silk_LSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 578 · function

```
OPUS_INLINE opus_int32 silk_LSHIFT32_(opus_int32 a,opus_int32 shift,char * file,int line)
```

AST · строки 578–593

```
579 Объявляет — opus_int32 ret;
580 Объявляет — int fail = 0;
581 Записывает в ret значение (opus_int32)((opus_uint32)a << shift)
582 Обновляет fail операцией |= с shift < 0
583 Обновляет fail операцией |= с shift >= 32
584 Обновляет fail операцией |= с (opus_int64)ret != (opus_int64)(((opus_uint64)a) << shift)
585 Если ( fail )
587   Вызывает fprintf (stderr, "silk_LSHIFT32(%d, %d) in %s: line %d\n", a, shift, file, line)
588   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
589     Вызывает silk_assert( 0 )
592 Возвращает ret
```

<a id="sym-2052246"></a>

## silk_LSHIFT64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 597 · function

```
OPUS_INLINE opus_int64 silk_LSHIFT64_(opus_int64 a,opus_int shift,char * file,int line)
```

AST · строки 597–612

```
598 Объявляет — opus_int64 ret;
599 Объявляет — int fail = 0;
600 Записывает в ret значение (opus_int64)((opus_uint64)a << shift)
601 Обновляет fail операцией |= с shift < 0
602 Обновляет fail операцией |= с shift >= 64
603 Обновляет fail операцией |= с (ret>>shift) != ((opus_int64)a)
604 Если ( fail )
606   Вызывает fprintf (stderr, "silk_LSHIFT64(%lld, %d) in %s: line %d\n", (long long)a, shift, file, line)
607   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
608     Вызывает silk_assert( 0 )
611 Возвращает ret
```

<a id="sym-2052247"></a>

## silk_LSHIFT_ovflw_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 616 · function

```
OPUS_INLINE opus_int32 silk_LSHIFT_ovflw_(opus_int32 a,opus_int32 shift,char * file,int line)
```

AST · строки 616–625

```
617 Если ( (shift < 0) || (shift >= 32) )
619   Вызывает fprintf (stderr, "silk_LSHIFT_ovflw(%d, %d) in %s: line %d\n", a, shift, file, line)
620   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
621     Вызывает silk_assert( 0 )
624 Возвращает a << shift
```

<a id="sym-2052248"></a>

## silk_LSHIFT_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 629 · function

```
OPUS_INLINE opus_uint32 silk_LSHIFT_uint_(opus_uint32 a,opus_int32 shift,char * file,int line)
```

AST · строки 629–640

```
630 Объявляет — opus_uint32 ret;
631 Записывает в ret значение a << shift
632 Если ( (shift < 0) || ((opus_int64)ret != ((opus_int64)a) << shift))
634   Вызывает fprintf (stderr, "silk_LSHIFT_uint(%u, %d) in %s: line %d\n", a, shift, file, line)
635   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
636     Вызывает silk_assert( 0 )
639 Возвращает ret
```

<a id="sym-2052249"></a>

## silk_RSHIFT8_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 644 · function

```
OPUS_INLINE opus_int8 silk_RSHIFT8_(opus_int8 a,opus_int32 shift,char * file,int line)
```

AST · строки 644–653

```
645 Если ( (shift < 0) || (shift>=8) )
647   Вызывает fprintf (stderr, "silk_RSHITF8(%d, %d) in %s: line %d\n", a, shift, file, line)
648   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
649     Вызывает silk_assert( 0 )
652 Возвращает a >> shift
```

<a id="sym-2052250"></a>

## silk_RSHIFT16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 657 · function

```
OPUS_INLINE opus_int16 silk_RSHIFT16_(opus_int16 a,opus_int32 shift,char * file,int line)
```

AST · строки 657–666

```
658 Если ( (shift < 0) || (shift>=16) )
660   Вызывает fprintf (stderr, "silk_RSHITF16(%d, %d) in %s: line %d\n", a, shift, file, line)
661   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
662     Вызывает silk_assert( 0 )
665 Возвращает a >> shift
```

<a id="sym-2052251"></a>

## silk_RSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 670 · function

```
OPUS_INLINE opus_int32 silk_RSHIFT32_(opus_int32 a,opus_int32 shift,char * file,int line)
```

AST · строки 670–679

```
671 Если ( (shift < 0) || (shift>=32) )
673   Вызывает fprintf (stderr, "silk_RSHITF32(%d, %d) in %s: line %d\n", a, shift, file, line)
674   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
675     Вызывает silk_assert( 0 )
678 Возвращает a >> shift
```

<a id="sym-2052252"></a>

## silk_RSHIFT64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 683 · function

```
OPUS_INLINE opus_int64 silk_RSHIFT64_(opus_int64 a,opus_int64 shift,char * file,int line)
```

AST · строки 683–692

```
684 Если ( (shift < 0) || (shift>=64) )
686   Вызывает fprintf (stderr, "silk_RSHITF64(%lld, %lld) in %s: line %d\n", (long long)a, (long long)shift, file, line)
687   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
688     Вызывает silk_assert( 0 )
691 Возвращает a >> shift
```

<a id="sym-2052253"></a>

## silk_RSHIFT_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 696 · function

```
OPUS_INLINE opus_uint32 silk_RSHIFT_uint_(opus_uint32 a,opus_int32 shift,char * file,int line)
```

AST · строки 696–705

```
697 Если ( (shift < 0) || (shift>32) )
699   Вызывает fprintf (stderr, "silk_RSHIFT_uint(%u, %d) in %s: line %d\n", a, shift, file, line)
700   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
701     Вызывает silk_assert( 0 )
704 Возвращает a >> shift
```

<a id="sym-2052254"></a>

## silk_ADD_LSHIFT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 709 · function

```
OPUS_INLINE int silk_ADD_LSHIFT_(int a,int b,int shift,char * file,int line)
```

AST · строки 709–720

```
710 Объявляет — opus_int16 ret;
711 Записывает в ret значение a + (opus_int16)((opus_uint16)b << shift)
712 Если ( (shift < 0) || (shift>15) || ((opus_int64)ret != (opus_int64)a + (opus_int64)(((opus_uint64)b) << shift)) )
714   Вызывает fprintf (stderr, "silk_ADD_LSHIFT(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
715   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
716     Вызывает silk_assert( 0 )
719 Возвращает ret
```

<a id="sym-2052255"></a>

## silk_ADD_LSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 724 · function

```
OPUS_INLINE opus_int32 silk_ADD_LSHIFT32_(opus_int32 a,opus_int32 b,opus_int32 shift,char * file,int line)
```

AST · строки 724–735

```
725 Объявляет — opus_int32 ret;
726 Записывает в ret значение silk_ADD32_ovflw(a, (opus_int32)((opus_uint32)b << shift))
727 Если ( (shift < 0) || (shift>31) || ((opus_int64)ret != (opus_int64)a + (opus_int64)(((opus_uint64)b) << shift)) )
729   Вызывает fprintf (stderr, "silk_ADD_LSHIFT32(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
730   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
731     Вызывает silk_assert( 0 )
734 Возвращает ret
```

<a id="sym-2052256"></a>

## silk_ADD_LSHIFT_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 739 · function

```
OPUS_INLINE opus_uint32 silk_ADD_LSHIFT_uint_(opus_uint32 a,opus_uint32 b,opus_int32 shift,char * file,int line)
```

AST · строки 739–750

```
740 Объявляет — opus_uint32 ret;
741 Записывает в ret значение a + (b << shift)
742 Если ( (shift < 0) || (shift>32) || ((opus_int64)ret != (opus_int64)a + (((opus_int64)b) << shift)) )
744   Вызывает fprintf (stderr, "silk_ADD_LSHIFT_uint(%u, %u, %d) in %s: line %d\n", a, b, shift, file, line)
745   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
746     Вызывает silk_assert( 0 )
749 Возвращает ret
```

<a id="sym-2052257"></a>

## silk_ADD_RSHIFT_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 754 · function

```
OPUS_INLINE int silk_ADD_RSHIFT_(int a,int b,int shift,char * file,int line)
```

AST · строки 754–765

```
755 Объявляет — opus_int16 ret;
756 Записывает в ret значение a + (b >> shift)
757 Если ( (shift < 0) || (shift>15) || ((opus_int64)ret != (opus_int64)a + (((opus_int64)b) >> shift)) )
759   Вызывает fprintf (stderr, "silk_ADD_RSHIFT(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
760   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
761     Вызывает silk_assert( 0 )
764 Возвращает ret
```

<a id="sym-2052258"></a>

## silk_ADD_RSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 769 · function

```
OPUS_INLINE opus_int32 silk_ADD_RSHIFT32_(opus_int32 a,opus_int32 b,opus_int32 shift,char * file,int line)
```

AST · строки 769–780

```
770 Объявляет — opus_int32 ret;
771 Записывает в ret значение silk_ADD32_ovflw(a, (b >> shift))
772 Если ( (shift < 0) || (shift>31) || ((opus_int64)ret != (opus_int64)a + (((opus_int64)b) >> shift)) )
774   Вызывает fprintf (stderr, "silk_ADD_RSHIFT32(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
775   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
776     Вызывает silk_assert( 0 )
779 Возвращает ret
```

<a id="sym-2052259"></a>

## silk_ADD_RSHIFT_uint_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 784 · function

```
OPUS_INLINE opus_uint32 silk_ADD_RSHIFT_uint_(opus_uint32 a,opus_uint32 b,opus_int32 shift,char * file,int line)
```

AST · строки 784–795

```
785 Объявляет — opus_uint32 ret;
786 Записывает в ret значение a + (b >> shift)
787 Если ( (shift < 0) || (shift>32) || ((opus_int64)ret != (opus_int64)a + (((opus_int64)b) >> shift)) )
789   Вызывает fprintf (stderr, "silk_ADD_RSHIFT_uint(%u, %u, %d) in %s: line %d\n", a, b, shift, file, line)
790   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
791     Вызывает silk_assert( 0 )
794 Возвращает ret
```

<a id="sym-2052260"></a>

## silk_SUB_LSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 799 · function

```
OPUS_INLINE opus_int32 silk_SUB_LSHIFT32_(opus_int32 a,opus_int32 b,opus_int32 shift,char * file,int line)
```

AST · строки 799–810

```
800 Объявляет — opus_int32 ret;
801 Записывает в ret значение silk_SUB32_ovflw(a, (opus_int32)((opus_uint32)b << shift))
802 Если ( (shift < 0) || (shift>31) || ((opus_int64)ret != (opus_int64)a - (opus_int64)(((opus_uint64)b) << shift)) )
804   Вызывает fprintf (stderr, "silk_SUB_LSHIFT32(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
805   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
806     Вызывает silk_assert( 0 )
809 Возвращает ret
```

<a id="sym-2052261"></a>

## silk_SUB_RSHIFT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 814 · function

```
OPUS_INLINE opus_int32 silk_SUB_RSHIFT32_(opus_int32 a,opus_int32 b,opus_int32 shift,char * file,int line)
```

AST · строки 814–825

```
815 Объявляет — opus_int32 ret;
816 Записывает в ret значение silk_SUB32_ovflw(a, (b >> shift))
817 Если ( (shift < 0) || (shift>31) || ((opus_int64)ret != (opus_int64)a - (((opus_int64)b) >> shift)) )
819   Вызывает fprintf (stderr, "silk_SUB_RSHIFT32(%d, %d, %d) in %s: line %d\n", a, b, shift, file, line)
820   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
821     Вызывает silk_assert( 0 )
824 Возвращает ret
```

<a id="sym-2052262"></a>

## silk_RSHIFT_ROUND_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 829 · function

```
OPUS_INLINE opus_int32 silk_RSHIFT_ROUND_(opus_int32 a,opus_int32 shift,char * file,int line)
```

AST · строки 829–841

```
830 Объявляет — opus_int32 ret;
831 Записывает в ret значение shift == 1 ? (a >> 1) + (a & 1) : ((a >> (shift - 1)) + 1) >> 1
833 Если ( (shift <= 0) || (shift>31) || ((opus_int64)ret != ((opus_int64)a + ((opus_int64)1 << (shift - 1))) >> shift) )
835   Вызывает fprintf (stderr, "silk_RSHIFT_ROUND(%d, %d) in %s: line %d\n", a, shift, file, line)
836   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
837     Вызывает silk_assert( 0 )
840 Возвращает ret
```

<a id="sym-2052263"></a>

## silk_RSHIFT_ROUND64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 845 · function

```
OPUS_INLINE opus_int64 silk_RSHIFT_ROUND64_(opus_int64 a,opus_int32 shift,char * file,int line)
```

AST · строки 845–857

```
846 Объявляет — opus_int64 ret;
848 Если ( (shift <= 0) || (shift>=64) )
850   Вызывает fprintf (stderr, "silk_RSHIFT_ROUND64(%lld, %d) in %s: line %d\n", (long long)a, shift, file, line)
851   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
852     Вызывает silk_assert( 0 )
855 Записывает в ret значение shift == 1 ? (a >> 1) + (a & 1) : ((a >> (shift - 1)) + 1) >> 1
856 Возвращает ret
```

<a id="sym-2052264"></a>

## silk_abs_int64_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 868 · function

```
OPUS_INLINE opus_int64 silk_abs_int64_(opus_int64 a,char * file,int line)
```

AST · строки 868–877

```
869 Если ( a == silk_int64_MIN )
871   Вызывает fprintf (stderr, "silk_abs_int64(%lld) in %s: line %d\n", (long long)a, file, line)
872   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
873     Вызывает silk_assert( 0 )
876 Возвращает (((a) > 0) ? (a) : -(a))
```

<a id="sym-2052265"></a>

## silk_abs_int32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 881 · function

```
OPUS_INLINE opus_int32 silk_abs_int32_(opus_int32 a,char * file,int line)
```

AST · строки 881–890

```
882 Если ( a == silk_int32_MIN )
884   Вызывает fprintf (stderr, "silk_abs_int32(%d) in %s: line %d\n", a, file, line)
885   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
886     Вызывает silk_assert( 0 )
889 Возвращает silk_abs(a)
```

<a id="sym-2052266"></a>

## silk_CHECK_FIT8_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 894 · function

```
OPUS_INLINE opus_int8 silk_CHECK_FIT8_(opus_int64 a,char * file,int line)
```

AST · строки 894–905

```
895 Объявляет — opus_int8 ret;
896 Записывает в ret значение (opus_int8)a
897 Если ( (opus_int64)ret != a )
899   Вызывает fprintf (stderr, "silk_CHECK_FIT8(%lld) in %s: line %d\n", (long long)a, file, line)
900   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
901     Вызывает silk_assert( 0 )
904 Возвращает ( ret )
```

<a id="sym-2052267"></a>

## silk_CHECK_FIT16_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 909 · function

```
OPUS_INLINE opus_int16 silk_CHECK_FIT16_(opus_int64 a,char * file,int line)
```

AST · строки 909–920

```
910 Объявляет — opus_int16 ret;
911 Записывает в ret значение (opus_int16)a
912 Если ( (opus_int64)ret != a )
914   Вызывает fprintf (stderr, "silk_CHECK_FIT16(%lld) in %s: line %d\n", (long long)a, file, line)
915   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
916     Вызывает silk_assert( 0 )
919 Возвращает ( ret )
```

<a id="sym-2052268"></a>

## silk_CHECK_FIT32_

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/MacroDebug.h, строка 924 · function

```
OPUS_INLINE opus_int32 silk_CHECK_FIT32_(opus_int64 a,char * file,int line)
```

AST · строки 924–935

```
925 Объявляет — opus_int32 ret;
926 Записывает в ret значение (opus_int32)a
927 Если ( (opus_int64)ret != a )
929   Вызывает fprintf (stderr, "silk_CHECK_FIT32(%lld) in %s: line %d\n", (long long)a, file, line)
930   Ветка препроцессора — #ifdef FIXED_DEBUG_ASSERT
931     Вызывает silk_assert( 0 )
934 Возвращает ( ret )
```

<a id="sym-2052269"></a>

## silk_noise_shape_quantizer_short_prediction_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/NSQ.h, строка 35 · function

```
OPUS_INLINE opus_int32 silk_noise_shape_quantizer_short_prediction_c(const opus_int32 * buf32,const opus_int16 * coef16,opus_int order)
```

AST · строки 35–63

```
37 Объявляет — opus_int32 out;
38 Вызывает silk_assert( order == 10 || order == 16 )
41 Записывает в out значение silk_RSHIFT( order, 1 )
42 Записывает в out значение silk_SMLAWB( out, buf32[ 0 ], coef16[ 0 ] )
43 Записывает в out значение silk_SMLAWB( out, buf32[ -1 ], coef16[ 1 ] )
44 Записывает в out значение silk_SMLAWB( out, buf32[ -2 ], coef16[ 2 ] )
45 Записывает в out значение silk_SMLAWB( out, buf32[ -3 ], coef16[ 3 ] )
46 Записывает в out значение silk_SMLAWB( out, buf32[ -4 ], coef16[ 4 ] )
47 Записывает в out значение silk_SMLAWB( out, buf32[ -5 ], coef16[ 5 ] )
48 Записывает в out значение silk_SMLAWB( out, buf32[ -6 ], coef16[ 6 ] )
49 Записывает в out значение silk_SMLAWB( out, buf32[ -7 ], coef16[ 7 ] )
50 Записывает в out значение silk_SMLAWB( out, buf32[ -8 ], coef16[ 8 ] )
51 Записывает в out значение silk_SMLAWB( out, buf32[ -9 ], coef16[ 9 ] )
53 Если ( order == 16 )
55   Записывает в out значение silk_SMLAWB( out, buf32[ -10 ], coef16[ 10 ] )
56   Записывает в out значение silk_SMLAWB( out, buf32[ -11 ], coef16[ 11 ] )
57   Записывает в out значение silk_SMLAWB( out, buf32[ -12 ], coef16[ 12 ] )
58   Записывает в out значение silk_SMLAWB( out, buf32[ -13 ], coef16[ 13 ] )
59   Записывает в out значение silk_SMLAWB( out, buf32[ -14 ], coef16[ 14 ] )
60   Записывает в out значение silk_SMLAWB( out, buf32[ -15 ], coef16[ 15 ] )
62 Возвращает out
```

<a id="sym-2052270"></a>

## silk_NSQ_noise_shape_feedback_loop_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/NSQ.h, строка 67 · function

```
OPUS_INLINE opus_int32 silk_NSQ_noise_shape_feedback_loop_c(const opus_int32 * data0,opus_int32 * data1,const opus_int16 * coef,opus_int order)
```

AST · строки 67–93

```
69 Объявляет — opus_int32 out;
70 Объявляет — opus_int32 tmp1, tmp2;
71 Объявляет — opus_int j;
73 Записывает в tmp2 значение data0[0]
74 Записывает в tmp1 значение data1[0]
75 Записывает в data1[0] значение tmp2
77 Записывает в out значение silk_RSHIFT(order, 1)
78 Записывает в out значение silk_SMLAWB(out, tmp2, coef[0])
80 Цикл — for (j = 2; j < order; j += 2)
81   Записывает в tmp2 значение data1[j - 1]
82   Записывает в data1[j - 1] значение tmp1
83   Записывает в out значение silk_SMLAWB(out, tmp1, coef[j - 1])
84   Записывает в tmp1 значение data1[j + 0]
85   Записывает в data1[j + 0] значение tmp2
86   Записывает в out значение silk_SMLAWB(out, tmp2, coef[j])
88 Записывает в data1[order - 1] значение tmp1
89 Записывает в out значение silk_SMLAWB(out, tmp1, coef[order - 1])
91 Записывает в out значение silk_LSHIFT32( out, 1 )
92 Возвращает out
```

<a id="sym-2052271"></a>

## silk_PLC_Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/PLC.h, строка 43 · prototype

```
void silk_PLC_Reset(silk_decoder_state * psDec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052272"></a>

## silk_PLC

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/PLC.h, строка 47 · prototype

```
void silk_PLC(silk_decoder_state * psDec,silk_decoder_control * psDecCtrl,opus_int16 frame[],opus_int lost,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052273"></a>

## silk_PLC_glue_frames

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/PLC.h, строка 55 · prototype

```
void silk_PLC_glue_frames(silk_decoder_state * psDec,opus_int16 frame[],opus_int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052274"></a>

## silk_resampler_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 62 · prototype

```
opus_int silk_resampler_init(silk_resampler_state_struct * S,opus_int32 Fs_Hz_in,opus_int32 Fs_Hz_out,opus_int forEnc)
```

Комментарий исходника

```
!
Initialize/reset the resampler state for a given pair of input/output sampling rates
```

<a id="sym-2052275"></a>

## silk_resampler

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 72 · prototype

```
opus_int silk_resampler(silk_resampler_state_struct * S,opus_int16 out[],const opus_int16 in[],opus_int32 inLen)
```

Комментарий исходника

```
!
Resampler: convert from one sampling rate to another
```

<a id="sym-2052276"></a>

## silk_resampler_down2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 82 · prototype

```
void silk_resampler_down2(opus_int32 * S,opus_int16 * out,const opus_int16 * in,opus_int32 inLen)
```

Комментарий исходника

```
!
Downsample 2x, mediocre quality
```

<a id="sym-2052277"></a>

## silk_resampler_down2_3

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 92 · prototype

```
void silk_resampler_down2_3(opus_int32 * S,opus_int16 * out,const opus_int16 * in,opus_int32 inLen)
```

Комментарий исходника

```
!
Downsample by a factor 2/3, low quality
```

<a id="sym-2052278"></a>

## silk_biquad_alt_stride1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 104 · prototype

```
void silk_biquad_alt_stride1(const opus_int16 * in,const opus_int32 * B_Q28,const opus_int32 * A_Q28,opus_int32 * S,opus_int16 * out,const opus_int32 len)
```

Комментарий исходника

```
!
second order ARMA filter;
slower than biquad() but uses more precise coefficients
can handle (slowly) varying coefficients
```

<a id="sym-2052279"></a>

## silk_biquad_alt_stride2_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 113 · prototype

```
void silk_biquad_alt_stride2_c(const opus_int16 * in,const opus_int32 * B_Q28,const opus_int32 * A_Q28,opus_int32 * S,opus_int16 * out,const opus_int32 len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052280"></a>

## silk_LPC_analysis_filter

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 123 · prototype

```
void silk_LPC_analysis_filter(opus_int16 * out,const opus_int16 * in,const opus_int16 * B,const opus_int32 len,const opus_int32 d,int arch)
```

Комментарий исходника

```
Variable order MA prediction error filter.
```

<a id="sym-2052281"></a>

## silk_bwexpander

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 133 · prototype

```
void silk_bwexpander(opus_int16 * ar,const opus_int d,opus_int32 chirp_Q16)
```

Комментарий исходника

```
Chirp (bandwidth expand) LP AR filter
```

<a id="sym-2052282"></a>

## silk_bwexpander_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 140 · prototype

```
void silk_bwexpander_32(opus_int32 * ar,const opus_int d,opus_int32 chirp_Q16)
```

Комментарий исходника

```
Chirp (bandwidth expand) LP AR filter
```

<a id="sym-2052283"></a>

## silk_LPC_inverse_pred_gain_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 148 · prototype

```
opus_int32 silk_LPC_inverse_pred_gain_c(const opus_int16 * A_Q12,const opus_int order)
```

Комментарий исходника

```
test if LPC coefficients are stable (all poles within unit circle)
```

<a id="sym-2052284"></a>

## silk_ana_filt_bank_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 154 · prototype

```
void silk_ana_filt_bank_1(const opus_int16 * in,opus_int32 * S,opus_int16 * outL,opus_int16 * outH,const opus_int32 N)
```

Комментарий исходника

```
Split signal in two decimated bands using first-order allpass filters
```

<a id="sym-2052285"></a>

## silk_lin2log

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 176 · prototype

```
opus_int32 silk_lin2log(const opus_int32 inLin)
```

Комментарий исходника

```
Convert input to a log scale
```

<a id="sym-2052286"></a>

## silk_sigm_Q15

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 181 · prototype

```
opus_int silk_sigm_Q15(opus_int in_Q5)
```

Комментарий исходника

```
Approximation of a sigmoid function
```

<a id="sym-2052287"></a>

## silk_log2lin

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 187 · prototype

```
opus_int32 silk_log2lin(const opus_int32 inLog_Q7)
```

Комментарий исходника

```
Convert input to a linear scale
```

<a id="sym-2052288"></a>

## silk_sum_sqr_shift

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 193 · prototype

```
void silk_sum_sqr_shift(opus_int32 * energy,opus_int * shift,const opus_int16 * x,opus_int len)
```

Комментарий исходника

```
of int16s to make it fit in an int32
```

<a id="sym-2052289"></a>

## silk_schur

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 203 · prototype

```
opus_int32 silk_schur(opus_int16 * rc_Q15,const opus_int32 * c,const opus_int32 order)
```

Комментарий исходника

```
uses SMLAWB(), requiring armv5E and higher.
```

<a id="sym-2052290"></a>

## silk_schur64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 212 · prototype

```
opus_int32 silk_schur64(opus_int32 rc_Q16[],const opus_int32 c[],opus_int32 order)
```

Комментарий исходника

```
Uses SMULL(), available on armv4
```

<a id="sym-2052291"></a>

## silk_k2a

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 219 · prototype

```
void silk_k2a(opus_int32 * A_Q24,const opus_int16 * rc_Q15,const opus_int32 order)
```

Комментарий исходника

```
Step up function, converts reflection coefficients to prediction coefficients
```

<a id="sym-2052292"></a>

## silk_k2a_Q16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 226 · prototype

```
void silk_k2a_Q16(opus_int32 * A_Q24,const opus_int32 * rc_Q16,const opus_int32 order)
```

Комментарий исходника

```
Step up function, converts reflection coefficients to prediction coefficients
```

<a id="sym-2052293"></a>

## silk_apply_sine_window

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 237 · prototype

```
void silk_apply_sine_window(opus_int16 px_win[],const opus_int16 px[],const opus_int win_type,const opus_int length)
```

Комментарий исходника

```
every other sample of window is linearly interpolated, for speed
```

<a id="sym-2052294"></a>

## silk_autocorr

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 245 · prototype

```
void silk_autocorr(opus_int32 * results,opus_int * scale,const opus_int16 * inputData,const opus_int inputDataSize,const opus_int correlationCount,int arch)
```

Комментарий исходника

```
Compute autocorrelation
```

<a id="sym-2052295"></a>

## silk_decode_pitch

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 254 · prototype

```
void silk_decode_pitch(opus_int16 lagIndex,opus_int8 contourIndex,opus_int pitch_lags[],const opus_int Fs_kHz,const opus_int nb_subfr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052296"></a>

## silk_pitch_analysis_core

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 262 · prototype

```
opus_int silk_pitch_analysis_core(const opus_int16 * frame,opus_int * pitch_out,opus_int16 * lagIndex,opus_int8 * contourIndex,opus_int * LTPCorr_Q15,opus_int prevLag,const opus_int32 search_thres1_Q16,const opus_int search_thres2_Q13,const opus_int Fs_kHz,const opus_int complexity,const opus_int nb_subfr,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052297"></a>

## silk_A2NLSF

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 279 · prototype

```
void silk_A2NLSF(opus_int16 * NLSF,opus_int32 * a_Q16,const opus_int d)
```

Комментарий исходника

```
If not all roots are found, the a_Q16 coefficients are bandwidth expanded until convergence.
```

<a id="sym-2052298"></a>

## silk_NLSF2A

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 286 · prototype

```
void silk_NLSF2A(opus_int16 * a_Q12,const opus_int16 * NLSF,const opus_int d,int arch)
```

Комментарий исходника

```
compute whitening filter coefficients from normalized line spectral frequencies
```

<a id="sym-2052299"></a>

## silk_LPC_fit

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 294 · prototype

```
void silk_LPC_fit(opus_int16 * a_QOUT,opus_int32 * a_QIN,const opus_int QOUT,const opus_int QIN,const opus_int d)
```

Комментарий исходника

```
Convert int32 coefficients to int16 coefs and make sure there's no wrap-around
```

<a id="sym-2052300"></a>

## silk_insertion_sort_increasing

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 302 · prototype

```
void silk_insertion_sort_increasing(opus_int32 * a,opus_int * idx,const opus_int L,const opus_int K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052301"></a>

## silk_insertion_sort_decreasing_int16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 309 · prototype

```
void silk_insertion_sort_decreasing_int16(opus_int16 * a,opus_int * idx,const opus_int L,const opus_int K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052302"></a>

## silk_insertion_sort_increasing_all_values_int16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 316 · prototype

```
void silk_insertion_sort_increasing_all_values_int16(opus_int16 * a,const opus_int L)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052303"></a>

## silk_NLSF_stabilize

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 322 · prototype

```
void silk_NLSF_stabilize(opus_int16 * NLSF_Q15,const opus_int16 * NDeltaMin_Q15,const opus_int L)
```

Комментарий исходника

```
NLSF stabilizer, for a single input data vector
```

<a id="sym-2052304"></a>

## silk_NLSF_VQ_weights_laroia

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 329 · prototype

```
void silk_NLSF_VQ_weights_laroia(opus_int16 * pNLSFW_Q_OUT,const opus_int16 * pNLSF_Q15,const opus_int D)
```

Комментарий исходника

```
Laroia low complexity NLSF weights
```

<a id="sym-2052305"></a>

## silk_burg_modified_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 336 · prototype

```
void silk_burg_modified_c(opus_int32 * res_nrg,opus_int * res_nrg_Q,opus_int32 A_Q16[],const opus_int16 x[],const opus_int32 minInvGain_Q30,const opus_int subfr_length,const opus_int nb_subfr,const opus_int D,int arch)
```

Комментарий исходника

```
Compute reflection coefficients from input signal
```

<a id="sym-2052306"></a>

## silk_scale_copy_vector16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 349 · prototype

```
void silk_scale_copy_vector16(opus_int16 * data_out,const opus_int16 * data_in,opus_int32 gain_Q16,const opus_int dataSize)
```

Комментарий исходника

```
Copy and multiply a vector by a constant
```

<a id="sym-2052307"></a>

## silk_scale_vector32_Q26_lshift_18

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 357 · prototype

```
void silk_scale_vector32_Q26_lshift_18(opus_int32 * data1,opus_int32 gain_Q26,opus_int dataSize)
```

Комментарий исходника

```
Some for the LTP related function requires Q26 to work.
```

<a id="sym-2052308"></a>

## silk_inner_prod_aligned

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 369 · prototype

```
opus_int32 silk_inner_prod_aligned(const opus_int16 * const inVec1,const opus_int16 * const inVec2,const opus_int len,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052309"></a>

## silk_inner_prod_aligned_scale

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 377 · prototype

```
opus_int32 silk_inner_prod_aligned_scale(const opus_int16 * const inVec1,const opus_int16 * const inVec2,const opus_int scale,const opus_int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052310"></a>

## silk_inner_prod16_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 384 · prototype

```
opus_int64 silk_inner_prod16_c(const opus_int16 * inVec1,const opus_int16 * inVec2,const opus_int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052311"></a>

## silk_ROR32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 398 · function

```
OPUS_INLINE opus_int32 silk_ROR32(opus_int32 a32,opus_int rot)
```

AST · строки 398–410

```
400 Объявляет — opus_uint32 x = (opus_uint32) a32;
401 Объявляет — opus_uint32 r = (opus_uint32) rot;
402 Объявляет — opus_uint32 m = (opus_uint32) -rot;
403 Если ( rot == 0 )
404   Возвращает a32
405 Иначе
405   Если ( rot < 0 )
406     Возвращает (opus_int32) ((x << m) | (x >> (32 - m)))
407   Иначе
408     Возвращает (opus_int32) ((x << (32 - r)) | (x >> r))
```

<a id="sym-2052312"></a>

## silk_min_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 546 · function

```
OPUS_INLINE opus_int silk_min_int(opus_int a,opus_int b)
```

AST · строки 546–549

```
548 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052313"></a>

## silk_min_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 550 · function

```
OPUS_INLINE opus_int16 silk_min_16(opus_int16 a,opus_int16 b)
```

AST · строки 550–553

```
552 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052314"></a>

## silk_min_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 554 · function

```
OPUS_INLINE opus_int32 silk_min_32(opus_int32 a,opus_int32 b)
```

AST · строки 554–557

```
556 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052315"></a>

## silk_min_64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 558 · function

```
OPUS_INLINE opus_int64 silk_min_64(opus_int64 a,opus_int64 b)
```

AST · строки 558–561

```
560 Возвращает (((a) < (b)) ? (a) : (b))
```

<a id="sym-2052316"></a>

## silk_max_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 564 · function

```
OPUS_INLINE opus_int silk_max_int(opus_int a,opus_int b)
```

AST · строки 564–567

```
566 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052317"></a>

## silk_max_16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 568 · function

```
OPUS_INLINE opus_int16 silk_max_16(opus_int16 a,opus_int16 b)
```

AST · строки 568–571

```
570 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052318"></a>

## silk_max_32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 572 · function

```
OPUS_INLINE opus_int32 silk_max_32(opus_int32 a,opus_int32 b)
```

AST · строки 572–575

```
574 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052319"></a>

## silk_max_64

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/SigProc_FIX.h, строка 576 · function

```
OPUS_INLINE opus_int64 silk_max_64(opus_int64 a,opus_int64 b)
```

AST · строки 576–579

```
578 Возвращает (((a) > (b)) ? (a) : (b))
```

<a id="sym-2052320"></a>

## silk_LPC_inverse_pred_gain_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/LPC_inv_pred_gain_arm.h, строка 34 · prototype

```
opus_int32 silk_LPC_inverse_pred_gain_neon(const opus_int16 * A_Q12,const opus_int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052321"></a>

## silk_NSQ_del_dec_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/NSQ_del_dec_arm.h, строка 34 · prototype

```
void silk_NSQ_del_dec_neon(const silk_encoder_state * psEncC,silk_nsq_state * NSQ,SideInfoIndices * psIndices,const opus_int16 x16[],opus_int8 pulses[],const opus_int16 PredCoef_Q12[2* MAX_LPC_ORDER],const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int16 AR_Q13[MAX_NB_SUBFR * MAX_SHAPE_LPC_ORDER],const opus_int HarmShapeGain_Q14[MAX_NB_SUBFR],const opus_int Tilt_Q14[MAX_NB_SUBFR],const opus_int32 LF_shp_Q14[MAX_NB_SUBFR],const opus_int32 Gains_Q16[MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int Lambda_Q10,const opus_int LTP_scale_Q14)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052322"></a>

## silk_short_prediction_create_arch_coef_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/NSQ_neon.h, строка 35 · function

```
OPUS_INLINE void silk_short_prediction_create_arch_coef_neon(opus_int32 * out,const opus_int16 * in,opus_int order)
```

AST · строки 35–66

```
37 Записывает в out[15] значение silk_LSHIFT32(in[0], 15)
38 Записывает в out[14] значение silk_LSHIFT32(in[1], 15)
39 Записывает в out[13] значение silk_LSHIFT32(in[2], 15)
40 Записывает в out[12] значение silk_LSHIFT32(in[3], 15)
41 Записывает в out[11] значение silk_LSHIFT32(in[4], 15)
42 Записывает в out[10] значение silk_LSHIFT32(in[5], 15)
43 Записывает в out[9] значение silk_LSHIFT32(in[6], 15)
44 Записывает в out[8] значение silk_LSHIFT32(in[7], 15)
45 Записывает в out[7] значение silk_LSHIFT32(in[8], 15)
46 Записывает в out[6] значение silk_LSHIFT32(in[9], 15)
48 Если (order == 16)
50   Записывает в out[5] значение silk_LSHIFT32(in[10], 15)
51   Записывает в out[4] значение silk_LSHIFT32(in[11], 15)
52   Записывает в out[3] значение silk_LSHIFT32(in[12], 15)
53   Записывает в out[2] значение silk_LSHIFT32(in[13], 15)
54   Записывает в out[1] значение silk_LSHIFT32(in[14], 15)
55   Записывает в out[0] значение silk_LSHIFT32(in[15], 15)
57 Иначе
59   Записывает в out[5] значение 0
60   Записывает в out[4] значение 0
61   Записывает в out[3] значение 0
62   Записывает в out[2] значение 0
63   Записывает в out[1] значение 0
64   Записывает в out[0] значение 0
```

<a id="sym-2052323"></a>

## silk_noise_shape_quantizer_short_prediction_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/NSQ_neon.h, строка 80 · prototype

```
opus_int32 silk_noise_shape_quantizer_short_prediction_neon(const opus_int32 * buf32,const opus_int32 * coef32,opus_int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052324"></a>

## silk_NSQ_noise_shape_feedback_loop_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/NSQ_neon.h, строка 82 · prototype

```
opus_int32 silk_NSQ_noise_shape_feedback_loop_neon(const opus_int32 * data0,opus_int32 * data1,const opus_int16 * coef,opus_int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052325"></a>

## silk_MLA_armv4

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/SigProc_FIX_armv4.h, строка 33 · function

```
OPUS_INLINE opus_int32 silk_MLA_armv4(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 33–44

```
36 Объявляет — opus_int32 res;
37 Операция — __asm__( "#silk_MLA\n\t" "mla %0, %1, %2, %3\n\t" : "=&r"(res) : "r"(b), "r"(c), "r"(a) )
43 Возвращает res
```

<a id="sym-2052326"></a>

## silk_SMULTT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/SigProc_FIX_armv5e.h, строка 33 · function

```
OPUS_INLINE opus_int32 silk_SMULTT_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 33–43

```
35 Объявляет — opus_int32 res;
36 Операция — __asm__( "#silk_SMULTT\n\t" "smultt %0, %1, %2\n\t" : "=r"(res) : "%r"(a), "r"(b) )
42 Возвращает res
```

<a id="sym-2052327"></a>

## silk_SMLATT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/SigProc_FIX_armv5e.h, строка 47 · function

```
OPUS_INLINE opus_int32 silk_SMLATT_armv5e(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 47–58

```
50 Объявляет — opus_int32 res;
51 Операция — __asm__( "#silk_SMLATT\n\t" "smlatt %0, %1, %2, %3\n\t" : "=r"(res) : "%r"(b), "r"(c), "r"(a) )
57 Возвращает res
```

<a id="sym-2052328"></a>

## silk_biquad_alt_stride2_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/biquad_alt_arm.h, строка 34 · prototype

```
void silk_biquad_alt_stride2_neon(const opus_int16 * in,const opus_int32 * B_Q28,const opus_int32 * A_Q28,opus_int32 * S,opus_int16 * out,const opus_int32 len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052329"></a>

## silk_SMULWB_armv4

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv4.h, строка 38 · function

```
OPUS_INLINE opus_int32 silk_SMULWB_armv4(opus_int32 a,opus_int16 b)
```

AST · строки 38–49

```
40 Объявляет — unsigned rd_lo;
41 Объявляет — int rd_hi;
42 Операция — __asm__( "#silk_SMULWB\n\t" "smull %0, %1, %2, %3\n\t" : "=&r"(rd_lo), "=&r"(rd_hi) : "%r"(a), "r"(SAFE_SHL(b,16)) )
48 Возвращает rd_hi
```

<a id="sym-2052330"></a>

## silk_SMULWT_armv4

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv4.h, строка 58 · function

```
OPUS_INLINE opus_int32 silk_SMULWT_armv4(opus_int32 a,opus_int32 b)
```

AST · строки 58–69

```
60 Объявляет — unsigned rd_lo;
61 Объявляет — int rd_hi;
62 Операция — __asm__( "#silk_SMULWT\n\t" "smull %0, %1, %2, %3\n\t" : "=&r"(rd_lo), "=&r"(rd_hi) : "%r"(a), "r"(b&~0xFFFF) )
68 Возвращает rd_hi
```

<a id="sym-2052331"></a>

## silk_SMULWW_armv4

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv4.h, строка 78 · function

```
OPUS_INLINE opus_int32 silk_SMULWW_armv4(opus_int32 a,opus_int32 b)
```

AST · строки 78–89

```
80 Объявляет — unsigned rd_lo;
81 Объявляет — int rd_hi;
82 Операция — __asm__( "#silk_SMULWW\n\t" "smull %0, %1, %2, %3\n\t" : "=&r"(rd_lo), "=&r"(rd_hi) : "%r"(a), "r"(b) )
88 Возвращает SAFE_SHL(rd_hi,16)+(rd_lo>>16)
```

<a id="sym-2052332"></a>

## silk_SMLAWW_armv4

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv4.h, строка 93 · function

```
OPUS_INLINE opus_int32 silk_SMLAWW_armv4(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 93–105

```
96 Объявляет — unsigned rd_lo;
97 Объявляет — int rd_hi;
98 Операция — __asm__( "#silk_SMLAWW\n\t" "smull %0, %1, %2, %3\n\t" : "=&r"(rd_lo), "=&r"(rd_hi) : "%r"(b), "r"(c) )
104 Возвращает a+SAFE_SHL(rd_hi,16)+(rd_lo>>16)
```

<a id="sym-2052333"></a>

## silk_SMULWB_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 39 · function

```
OPUS_INLINE opus_int32 silk_SMULWB_armv5e(opus_int32 a,opus_int16 b)
```

AST · строки 39–49

```
41 Объявляет — int res;
42 Операция — __asm__( "#silk_SMULWB\n\t" "smulwb %0, %1, %2\n\t" : "=r"(res) : "r"(a), "r"(b) )
48 Возвращает res
```

<a id="sym-2052334"></a>

## silk_SMLAWB_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 54 · function

```
OPUS_INLINE opus_int32 silk_SMLAWB_armv5e(opus_int32 a,opus_int32 b,opus_int16 c)
```

AST · строки 54–65

```
57 Объявляет — int res;
58 Операция — __asm__( "#silk_SMLAWB\n\t" "smlawb %0, %1, %2, %3\n\t" : "=r"(res) : "r"(b), "r"(c), "r"(a) )
64 Возвращает res
```

<a id="sym-2052335"></a>

## silk_SMULWT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 70 · function

```
OPUS_INLINE opus_int32 silk_SMULWT_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 70–80

```
72 Объявляет — int res;
73 Операция — __asm__( "#silk_SMULWT\n\t" "smulwt %0, %1, %2\n\t" : "=r"(res) : "r"(a), "r"(b) )
79 Возвращает res
```

<a id="sym-2052336"></a>

## silk_SMLAWT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 85 · function

```
OPUS_INLINE opus_int32 silk_SMLAWT_armv5e(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 85–96

```
88 Объявляет — int res;
89 Операция — __asm__( "#silk_SMLAWT\n\t" "smlawt %0, %1, %2, %3\n\t" : "=r"(res) : "r"(b), "r"(c), "r"(a) )
95 Возвращает res
```

<a id="sym-2052337"></a>

## silk_SMULBB_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 101 · function

```
OPUS_INLINE opus_int32 silk_SMULBB_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 101–111

```
103 Объявляет — int res;
104 Операция — __asm__( "#silk_SMULBB\n\t" "smulbb %0, %1, %2\n\t" : "=r"(res) : "%r"(a), "r"(b) )
110 Возвращает res
```

<a id="sym-2052338"></a>

## silk_SMLABB_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 116 · function

```
OPUS_INLINE opus_int32 silk_SMLABB_armv5e(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 116–127

```
119 Объявляет — int res;
120 Операция — __asm__( "#silk_SMLABB\n\t" "smlabb %0, %1, %2, %3\n\t" : "=r"(res) : "%r"(b), "r"(c), "r"(a) )
126 Возвращает res
```

<a id="sym-2052339"></a>

## silk_SMULBT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 132 · function

```
OPUS_INLINE opus_int32 silk_SMULBT_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 132–142

```
134 Объявляет — int res;
135 Операция — __asm__( "#silk_SMULBT\n\t" "smulbt %0, %1, %2\n\t" : "=r"(res) : "r"(a), "r"(b) )
141 Возвращает res
```

<a id="sym-2052340"></a>

## silk_SMLABT_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 147 · function

```
OPUS_INLINE opus_int32 silk_SMLABT_armv5e(opus_int32 a,opus_int32 b,opus_int32 c)
```

AST · строки 147–158

```
150 Объявляет — int res;
151 Операция — __asm__( "#silk_SMLABT\n\t" "smlabt %0, %1, %2, %3\n\t" : "=r"(res) : "r"(b), "r"(c), "r"(a) )
157 Возвращает res
```

<a id="sym-2052341"></a>

## silk_ADD_SAT32_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 163 · function

```
OPUS_INLINE opus_int32 silk_ADD_SAT32_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 163–173

```
165 Объявляет — int res;
166 Операция — __asm__( "#silk_ADD_SAT32\n\t" "qadd %0, %1, %2\n\t" : "=r"(res) : "%r"(a), "r"(b) )
172 Возвращает res
```

<a id="sym-2052342"></a>

## silk_SUB_SAT32_armv5e

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 177 · function

```
OPUS_INLINE opus_int32 silk_SUB_SAT32_armv5e(opus_int32 a,opus_int32 b)
```

AST · строки 177–187

```
179 Объявляет — int res;
180 Операция — __asm__( "#silk_SUB_SAT32\n\t" "qsub %0, %1, %2\n\t" : "=r"(res) : "r"(a), "r"(b) )
186 Возвращает res
```

<a id="sym-2052343"></a>

## silk_CLZ16_armv5

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 191 · function

```
OPUS_INLINE opus_int32 silk_CLZ16_armv5(opus_int16 in16)
```

AST · строки 191–201

```
193 Объявляет — int res;
194 Операция — __asm__( "#silk_CLZ16\n\t" "clz %0, %1;\n" : "=r"(res) : "r"(SAFE_SHL(in16,16)|0x8000) )
200 Возвращает res
```

<a id="sym-2052344"></a>

## silk_CLZ32_armv5

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/arm/macros_armv5e.h, строка 205 · function

```
OPUS_INLINE opus_int32 silk_CLZ32_armv5(opus_int32 in32)
```

AST · строки 205–215

```
207 Объявляет — int res;
208 Операция — __asm__( "#silk_CLZ32\n\t" "clz %0, %1\n\t" : "=r"(res) : "r"(in32) )
214 Возвращает res
```

<a id="sym-2052345"></a>

## GetHighResolutionTime

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/debug.h, строка 52 · prototype

```
unsigned long GetHighResolutionTime(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052346"></a>

## silk_TimerSave

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/debug.h, строка 75 · prototype

```
void silk_TimerSave(char * file_name)
```

[Одноимённые определения макроса](macros.md#macro-2342)

<a id="sym-2052347"></a>

## silk_warped_autocorrelation_FIX_neon

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/arm/warped_autocorrelation_FIX_arm.h, строка 36 · prototype

```
void silk_warped_autocorrelation_FIX_neon(opus_int32 * corr,opus_int * scale,const opus_int16 * input,const opus_int warping_Q16,const opus_int length,const opus_int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052348"></a>

## silk_HP_variable_cutoff

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 63 · prototype

```
void silk_HP_variable_cutoff(silk_encoder_state_Fxx state_Fxx[])
```

Комментарий исходника

```
High-pass filter with cutoff frequency adaptation based on pitch lag statistics
```

<a id="sym-2052349"></a>

## silk_encode_do_VAD_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 68 · prototype

```
void silk_encode_do_VAD_FIX(silk_encoder_state_FIX * psEnc,opus_int activity)
```

Комментарий исходника

```
Encoder main function
```

<a id="sym-2052350"></a>

## silk_encode_frame_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 74 · prototype

```
opus_int silk_encode_frame_FIX(silk_encoder_state_FIX * psEnc,opus_int32 * pnBytesOut,ec_enc * psRangeEnc,opus_int condCoding,opus_int maxBits,opus_int useCBR)
```

Комментарий исходника

```
Encoder main function
```

<a id="sym-2052351"></a>

## silk_init_encoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 84 · prototype

```
opus_int silk_init_encoder(silk_encoder_state_Fxx * psEnc,int arch)
```

Комментарий исходника

```
Initializes the Silk encoder state
```

<a id="sym-2052352"></a>

## silk_control_encoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 90 · prototype

```
opus_int silk_control_encoder(silk_encoder_state_Fxx * psEnc,silk_EncControlStruct * encControl,const opus_int allow_bw_switch,const opus_int channelNb,const opus_int force_fs_kHz)
```

Комментарий исходника

```
Control the Silk encoder
```

<a id="sym-2052353"></a>

## silk_noise_shape_analysis_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 102 · prototype

```
void silk_noise_shape_analysis_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,const opus_int16 * pitch_res,const opus_int16 * x,int arch)
```

Комментарий исходника

```
Compute noise shaping coefficients and initial gain values
```

<a id="sym-2052354"></a>

## silk_warped_autocorrelation_FIX_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 111 · prototype

```
void silk_warped_autocorrelation_FIX_c(opus_int32 * corr,opus_int * scale,const opus_int16 * input,const opus_int warping_Q16,const opus_int length,const opus_int order)
```

Комментарий исходника

```
Autocorrelations for a warped frequency axis
```

<a id="sym-2052355"></a>

## silk_LTP_scale_ctrl_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 126 · prototype

```
void silk_LTP_scale_ctrl_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,opus_int condCoding)
```

Комментарий исходника

```
Calculation of LTP state scaling
```

<a id="sym-2052356"></a>

## silk_find_pitch_lags_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 136 · prototype

```
void silk_find_pitch_lags_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,opus_int16 res[],const opus_int16 x[],int arch)
```

Комментарий исходника

```
Find pitch lags
```

<a id="sym-2052357"></a>

## silk_find_pred_coefs_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 145 · prototype

```
void silk_find_pred_coefs_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,const opus_int16 res_pitch[],const opus_int16 x[],opus_int condCoding)
```

Комментарий исходника

```
Find LPC and LTP coefficients
```

<a id="sym-2052358"></a>

## silk_find_LPC_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 154 · prototype

```
void silk_find_LPC_FIX(silk_encoder_state * psEncC,opus_int16 NLSF_Q15[],const opus_int16 x[],const opus_int32 minInvGain_Q30)
```

Комментарий исходника

```
LPC analysis
```

<a id="sym-2052359"></a>

## silk_find_LTP_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 162 · prototype

```
void silk_find_LTP_FIX(opus_int32 XXLTP_Q17[MAX_NB_SUBFR * LTP_ORDER * LTP_ORDER],opus_int32 xXLTP_Q17[MAX_NB_SUBFR * LTP_ORDER],const opus_int16 r_lpc[],const opus_int lag[MAX_NB_SUBFR],const opus_int subfr_length,const opus_int nb_subfr,int arch)
```

Комментарий исходника

```
LTP analysis
```

<a id="sym-2052360"></a>

## silk_LTP_analysis_filter_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 172 · prototype

```
void silk_LTP_analysis_filter_FIX(opus_int16 * LTP_res,const opus_int16 * x,const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int32 invGains_Q16[MAX_NB_SUBFR],const opus_int subfr_length,const opus_int nb_subfr,const opus_int pre_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052361"></a>

## silk_residual_energy_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 185 · prototype

```
void silk_residual_energy_FIX(opus_int32 nrgs[MAX_NB_SUBFR],opus_int nrgsQ[MAX_NB_SUBFR],const opus_int16 x[],opus_int16 a_Q12[2][MAX_LPC_ORDER],const opus_int32 gains[MAX_NB_SUBFR],const opus_int subfr_length,const opus_int nb_subfr,const opus_int LPC_order,int arch)
```

Комментарий исходника

```
of preceding samples
```

<a id="sym-2052362"></a>

## silk_residual_energy16_covar_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 198 · prototype

```
opus_int32 silk_residual_energy16_covar_FIX(const opus_int16 * c,const opus_int32 * wXX,const opus_int32 * wXx,opus_int32 wxx,opus_int D,opus_int cQ)
```

Комментарий исходника

```
Residual energy: nrg = wxx - 2 * wXx * c + c' * wXX * c
```

<a id="sym-2052363"></a>

## silk_process_gains_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 208 · prototype

```
void silk_process_gains_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,opus_int condCoding)
```

Комментарий исходника

```
Processing of gains
```

<a id="sym-2052364"></a>

## silk_corrMatrix_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 218 · prototype

```
void silk_corrMatrix_FIX(const opus_int16 * x,const opus_int L,const opus_int order,opus_int32 * XX,opus_int32 * nrg,opus_int * rshifts,int arch)
```

Комментарий исходника

```
Calculates correlation matrix X'*X
```

<a id="sym-2052365"></a>

## silk_corrVector_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/main_FIX.h, строка 229 · prototype

```
void silk_corrVector_FIX(const opus_int16 * x,const opus_int16 * t,const opus_int L,const opus_int order,opus_int32 * Xt,const opus_int rshifts,int arch)
```

Комментарий исходника

```
Calculates correlation vector X'*t
```

<a id="sym-2052366"></a>

## silk_noise_shape_analysis_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/mips/noise_shape_analysis_FIX_mipsr1.h, строка 34 · function

```
void silk_noise_shape_analysis_FIX(silk_encoder_state_FIX * psEnc,silk_encoder_control_FIX * psEncCtrl,const opus_int16 * pitch_res,const opus_int16 * x,int arch)
```

AST · строки 34–336

```
42 Объявляет — silk_shape_state_FIX *psShapeSt = &psEnc->sShape;
43 Объявляет — opus_int k, i, nSamples, Qnrg, b_Q14, warping_Q16, scale = 0;
44 Объявляет — opus_int32 SNR_adj_dB_Q7, HarmBoost_Q16, HarmShapeGain_Q16, Tilt_Q16, tmp32;
45 Объявляет — opus_int32 nrg, pre_nrg_Q30, log_energy_Q7, log_energy_prev_Q7, energy_variation_Q7;
46 Объявляет — opus_int32 delta_Q16, BWExp1_Q16, BWExp2_Q16, gain_mult_Q16, gain_add_Q16, strength_Q16, b_Q8;
47 Объявляет — opus_int32 auto_corr[ MAX_SHAPE_LPC_ORDER + 1 ];
48 Объявляет — opus_int32 refl_coef_Q16[ MAX_SHAPE_LPC_ORDER ];
49 Объявляет — opus_int32 AR1_Q24[ MAX_SHAPE_LPC_ORDER ];
50 Объявляет — opus_int32 AR2_Q24[ MAX_SHAPE_LPC_ORDER ];
51 Вызывает VARDECL( opus_int16, x_windowed )
52 Объявляет — const opus_int16 *x_ptr, *pitch_res_ptr;
53 Операция — SAVE_STACK
56 Записывает в x_ptr значение x - psEnc->sCmn.la_shape
61 Записывает в SNR_adj_dB_Q7 значение psEnc->sCmn.SNR_dB_Q7
64 Записывает в psEncCtrl->input_quality_Q14 значение ( opus_int )silk_RSHIFT( (opus_int32)psEnc->sCmn.input_quality_bands_Q15[ 0 ] + psEnc->sCmn.input_quality_bands_Q15[ 1 ], 2 )
68 Записывает в psEncCtrl->coding_quality_Q14 значение silk_RSHIFT( silk_sigm_Q15( silk_RSHIFT_ROUND( SNR_adj_dB_Q7 - SILK_FIX_CONST( 20.0, 7 ), 4 ) ), 1 )
72 Если ( psEnc->sCmn.useCBR == 0 )
73   Записывает в b_Q8 значение SILK_FIX_CONST( 1.0, 8 ) - psEnc->sCmn.speech_activity_Q8
74   Записывает в b_Q8 значение silk_SMULWB( silk_LSHIFT( b_Q8, 8 ), b_Q8 )
75   Записывает в SNR_adj_dB_Q7 значение silk_SMLAWB( SNR_adj_dB_Q7, silk_SMULBB( SILK_FIX_CONST( -BG_SNR_DECR_dB, 7 ) >> ( 4 + 1 ), b_Q8 ), /* Q11*/ silk_SMULWB( SILK_FIX_CONST( 1.0, 14 ) + psEncCtrl->input_quality_Q14, psEncCtrl->coding_quality_Q14 ) )
80 Если ( psEnc->sCmn.indices.signalType == TYPE_VOICED )
82   Записывает в SNR_adj_dB_Q7 значение silk_SMLAWB( SNR_adj_dB_Q7, SILK_FIX_CONST( HARM_SNR_INCR_dB, 8 ), psEnc->LTPCorr_Q15 )
83 Иначе
85   Записывает в SNR_adj_dB_Q7 значение silk_SMLAWB( SNR_adj_dB_Q7, silk_SMLAWB( SILK_FIX_CONST( 6.0, 9 ), -SILK_FIX_CONST( 0.4, 18 ), psEnc->sCmn.SNR_dB_Q7 ), SILK_FIX_CONST( 1.0, 14 ) - psEncCtrl->input_quality_Q14 )
94 Если ( psEnc->sCmn.indices.signalType == TYPE_VOICED )
96   Записывает в psEnc->sCmn.indices.quantOffsetType значение 0
97   Записывает в psEncCtrl->sparseness_Q8 значение 0
98 Иначе
100   Записывает в nSamples значение silk_LSHIFT( psEnc->sCmn.fs_kHz, 1 )
101   Записывает в energy_variation_Q7 значение 0
102   Записывает в log_energy_prev_Q7 значение 0
103   Записывает в pitch_res_ptr значение pitch_res
104   Цикл — for( k = 0; k < silk_SMULBB( SUB_FRAME_LENGTH_MS, psEnc->sCmn.nb_subfr ) / 2; k++ )
105     Вызывает silk_sum_sqr_shift( &nrg, &scale, pitch_res_ptr, nSamples )
106     Обновляет nrg операцией += с silk_RSHIFT( nSamples, scale )
108     Записывает в log_energy_Q7 значение silk_lin2log( nrg )
109     Если ( k > 0 )
110       Обновляет energy_variation_Q7 операцией += с silk_abs( log_energy_Q7 - log_energy_prev_Q7 )
112     Записывает в log_energy_prev_Q7 значение log_energy_Q7
113     Обновляет pitch_res_ptr операцией += с nSamples
116   Записывает в psEncCtrl->sparseness_Q8 значение silk_RSHIFT( silk_sigm_Q15( silk_SMULWB( energy_variation_Q7 - SILK_FIX_CONST( 5.0, 7 ), SILK_FIX_CONST( 0.1, 16 ) ) ), 7 )
120   Если ( psEncCtrl->sparseness_Q8 > SILK_FIX_CONST( SPARSENESS_THRESHOLD_QNT_OFFSET, 8 ) )
121     Записывает в psEnc->sCmn.indices.quantOffsetType значение 0
122   Иначе
123     Записывает в psEnc->sCmn.indices.quantOffsetType значение 1
127   Записывает в SNR_adj_dB_Q7 значение silk_SMLAWB( SNR_adj_dB_Q7, SILK_FIX_CONST( SPARSE_SNR_INCR_dB, 15 ), psEncCtrl->sparseness_Q8 - SILK_FIX_CONST( 0.5, 8 ) )
134 Записывает в strength_Q16 значение silk_SMULWB( psEncCtrl->predGain_Q16, SILK_FIX_CONST( FIND_PITCH_WHITE_NOISE_FRACTION, 16 ) )
135 Записывает в BWExp1_Q16 значение BWExp2_Q16 = silk_DIV32_varQ( SILK_FIX_CONST( BANDWIDTH_EXPANSION, 16 ), silk_SMLAWW( SILK_FIX_CONST( 1.0, 16 ), strength_Q16, strength_Q16 ), 16 )
137 Записывает в delta_Q16 значение silk_SMULWB( SILK_FIX_CONST( 1.0, 16 ) - silk_SMULBB( 3, psEncCtrl->coding_quality_Q14 ), SILK_FIX_CONST( LOW_RATE_BANDWIDTH_EXPANSION_DELTA, 16 ) )
139 Записывает в BWExp1_Q16 значение silk_SUB32( BWExp1_Q16, delta_Q16 )
140 Записывает в BWExp2_Q16 значение silk_ADD32( BWExp2_Q16, delta_Q16 )
142 Записывает в BWExp1_Q16 значение silk_DIV32_16( silk_LSHIFT( BWExp1_Q16, 14 ), silk_RSHIFT( BWExp2_Q16, 2 ) )
144 Если ( psEnc->sCmn.warping_Q16 > 0 )
146   Записывает в warping_Q16 значение silk_SMLAWB( psEnc->sCmn.warping_Q16, (opus_int32)psEncCtrl->coding_quality_Q14, SILK_FIX_CONST( 0.01, 18 ) )
147 Иначе
148   Записывает в warping_Q16 значение 0
154 Вызывает ALLOC( x_windowed, psEnc->sCmn.shapeWinLength, opus_int16 )
155 Цикл — for( k = 0; k < psEnc->sCmn.nb_subfr; k++ )
157   Объявляет — opus_int shift, slope_part, flat_part;
158   Записывает в flat_part значение psEnc->sCmn.fs_kHz * 3
159   Записывает в slope_part значение silk_RSHIFT( psEnc->sCmn.shapeWinLength - flat_part, 1 )
161   Вызывает silk_apply_sine_window( x_windowed, x_ptr, 1, slope_part )
162   Записывает в shift значение slope_part
163   Вызывает silk_memcpy( x_windowed + shift, x_ptr + shift, flat_part * sizeof(opus_int16) )
164   Обновляет shift операцией += с flat_part
165   Вызывает silk_apply_sine_window( x_windowed + shift, x_ptr + shift, 2, slope_part )
168   Обновляет x_ptr операцией += с psEnc->sCmn.subfr_length
170   Если ( psEnc->sCmn.warping_Q16 > 0 )
172     Вызывает silk_warped_autocorrelation_FIX( auto_corr, &scale, x_windowed, warping_Q16, psEnc->sCmn.shapeWinLength, psEnc->sCmn.shapingLPCOrder, arch )
173   Иначе
175     Вызывает silk_autocorr( auto_corr, &scale, x_windowed, psEnc->sCmn.shapeWinLength, psEnc->sCmn.shapingLPCOrder + 1, arch )
179   Записывает в auto_corr[0] значение silk_ADD32( auto_corr[0], silk_max_32( silk_SMULWB( silk_RSHIFT( auto_corr[ 0 ], 4 ), SILK_FIX_CONST( SHAPE_WHITE_NOISE_FRACTION, 20 ) ), 1 ) )
183   Записывает в nrg значение silk_schur64( refl_coef_Q16, auto_corr, psEnc->sCmn.shapingLPCOrder )
184   Вызывает silk_assert( nrg >= 0 )
187   Вызывает silk_k2a_Q16( AR2_Q24, refl_coef_Q16, psEnc->sCmn.shapingLPCOrder )
189   Записывает в Qnrg значение -scale
190   Вызывает silk_assert( Qnrg >= -12 )
191   Вызывает silk_assert( Qnrg <= 30 )
194   Если ( Qnrg & 1 )
195     Обновляет Qnrg операцией -= с 1
196     Обновляет nrg операцией >>= с 1
199   Записывает в tmp32 значение silk_SQRT_APPROX( nrg )
200   Обновляет Qnrg операцией >>= с 1
202   Записывает в psEncCtrl->Gains_Q16[ k ] значение (silk_LSHIFT32( silk_LIMIT( (tmp32), silk_RSHIFT32( silk_int32_MIN, (16 - Qnrg) ), \ silk_RSHIFT32( silk_int32_MAX, (16 - Qnrg) ) ), (16 - Qnrg) ))
205   Если ( psEnc->sCmn.warping_Q16 > 0 )
207     Записывает в gain_mult_Q16 значение warped_gain( AR2_Q24, warping_Q16, psEnc->sCmn.shapingLPCOrder )
208     Вызывает silk_assert( psEncCtrl->Gains_Q16[ k ] >= 0 )
209     Если ( silk_SMULWW( silk_RSHIFT_ROUND( psEncCtrl->Gains_Q16[ k ], 1 ), gain_mult_Q16 ) >= ( silk_int32_MAX >> 1 ) )
210       Записывает в psEncCtrl->Gains_Q16[ k ] значение silk_int32_MAX
211     Иначе
212       Записывает в psEncCtrl->Gains_Q16[ k ] значение silk_SMULWW( psEncCtrl->Gains_Q16[ k ], gain_mult_Q16 )
217   Вызывает silk_bwexpander_32( AR2_Q24, psEnc->sCmn.shapingLPCOrder, BWExp2_Q16 )
220   Вызывает silk_memcpy( AR1_Q24, AR2_Q24, psEnc->sCmn.shapingLPCOrder * sizeof( opus_int32 ) )
223   Вызывает silk_assert( BWExp1_Q16 <= SILK_FIX_CONST( 1.0, 16 ) )
224   Вызывает silk_bwexpander_32( AR1_Q24, psEnc->sCmn.shapingLPCOrder, BWExp1_Q16 )
227   Записывает в pre_nrg_Q30 значение silk_LPC_inverse_pred_gain_Q24( AR2_Q24, psEnc->sCmn.shapingLPCOrder, arch )
228   Записывает в nrg значение silk_LPC_inverse_pred_gain_Q24( AR1_Q24, psEnc->sCmn.shapingLPCOrder, arch )
231   Записывает в pre_nrg_Q30 значение silk_LSHIFT32( silk_SMULWB( pre_nrg_Q30, SILK_FIX_CONST( 0.7, 15 ) ), 1 )
232   Записывает в psEncCtrl->GainsPre_Q14[ k ] значение ( opus_int ) SILK_FIX_CONST( 0.3, 14 ) + silk_DIV32_varQ( pre_nrg_Q30, nrg, 14 )
235   Вызывает limit_warped_coefs( AR2_Q24, AR1_Q24, warping_Q16, SILK_FIX_CONST( 3.999, 24 ), psEnc->sCmn.shapingLPCOrder )
238   Цикл — for( i = 0; i < psEnc->sCmn.shapingLPCOrder; i++ )
239     Записывает в psEncCtrl->AR1_Q13[ k * MAX_SHAPE_LPC_ORDER + i ] значение (opus_int16)silk_SAT16( silk_RSHIFT_ROUND( AR1_Q24[ i ], 11 ) )
240     Записывает в psEncCtrl->AR2_Q13[ k * MAX_SHAPE_LPC_ORDER + i ] значение (opus_int16)silk_SAT16( silk_RSHIFT_ROUND( AR2_Q24[ i ], 11 ) )
248 Записывает в gain_mult_Q16 значение silk_log2lin( -silk_SMLAWB( -SILK_FIX_CONST( 16.0, 7 ), SNR_adj_dB_Q7, SILK_FIX_CONST( 0.16, 16 ) ) )
249 Записывает в gain_add_Q16 значение silk_log2lin( silk_SMLAWB( SILK_FIX_CONST( 16.0, 7 ), SILK_FIX_CONST( MIN_QGAIN_DB, 7 ), SILK_FIX_CONST( 0.16, 16 ) ) )
250 Вызывает silk_assert( gain_mult_Q16 > 0 )
251 Цикл — for( k = 0; k < psEnc->sCmn.nb_subfr; k++ )
252   Записывает в psEncCtrl->Gains_Q16[ k ] значение silk_SMULWW( psEncCtrl->Gains_Q16[ k ], gain_mult_Q16 )
253   Вызывает silk_assert( psEncCtrl->Gains_Q16[ k ] >= 0 )
254   Записывает в psEncCtrl->Gains_Q16[ k ] значение silk_ADD_POS_SAT32( psEncCtrl->Gains_Q16[ k ], gain_add_Q16 )
257 Записывает в gain_mult_Q16 значение SILK_FIX_CONST( 1.0, 16 ) + silk_RSHIFT_ROUND( silk_MLA( SILK_FIX_CONST( INPUT_TILT, 26 ), psEncCtrl->coding_quality_Q14, SILK_FIX_CONST( HIGH_RATE_INPUT_TILT, 12 ) ), 10 )
259 Цикл — for( k = 0; k < psEnc->sCmn.nb_subfr; k++ )
260   Записывает в psEncCtrl->GainsPre_Q14[ k ] значение silk_SMULWB( gain_mult_Q16, psEncCtrl->GainsPre_Q14[ k ] )
267 Записывает в strength_Q16 значение silk_MUL( SILK_FIX_CONST( LOW_FREQ_SHAPING, 4 ), silk_SMLAWB( SILK_FIX_CONST( 1.0, 12 ), SILK_FIX_CONST( LOW_QUALITY_LOW_FREQ_SHAPING_DECR, 13 ), psEnc->sCmn.input_quality_bands_Q15[ 0 ] - SILK_FIX_CONST( 1.0, 15 ) ) )
269 Записывает в strength_Q16 значение silk_RSHIFT( silk_MUL( strength_Q16, psEnc->sCmn.speech_activity_Q8 ), 8 )
270 Если ( psEnc->sCmn.indices.signalType == TYPE_VOICED )
273   Объявляет — opus_int fs_kHz_inv = silk_DIV32_16( SILK_FIX_CONST( 0.2, 14 ), psEnc->sCmn.fs_kHz );
274   Цикл — for( k = 0; k < psEnc->sCmn.nb_subfr; k++ )
275     Записывает в b_Q14 значение fs_kHz_inv + silk_DIV32_16( SILK_FIX_CONST( 3.0, 14 ), psEncCtrl->pitchL[ k ] )
277     Записывает в psEncCtrl->LF_shp_Q14[ k ] значение silk_LSHIFT( SILK_FIX_CONST( 1.0, 14 ) - b_Q14 - silk_SMULWB( strength_Q16, b_Q14 ), 16 )
278     Обновляет psEncCtrl->LF_shp_Q14[ k ] операцией |= с (opus_uint16)( b_Q14 - SILK_FIX_CONST( 1.0, 14 ) )
280   Вызывает silk_assert( SILK_FIX_CONST( HARM_HP_NOISE_COEF, 24 ) < SILK_FIX_CONST( 0.5, 24 ) )
281   Записывает в Tilt_Q16 значение - SILK_FIX_CONST( HP_NOISE_COEF, 16 ) - silk_SMULWB( SILK_FIX_CONST( 1.0, 16 ) - SILK_FIX_CONST( HP_NOISE_COEF, 16 ), silk_SMULWB( SILK_FIX_CONST( HARM_HP_NOISE_COEF, 24 ), psEnc->sCmn.speech_activity_Q8 ) )
284 Иначе
285   Записывает в b_Q14 значение silk_DIV32_16( 21299, psEnc->sCmn.fs_kHz )
287   Записывает в psEncCtrl->LF_shp_Q14[ 0 ] значение silk_LSHIFT( SILK_FIX_CONST( 1.0, 14 ) - b_Q14 - silk_SMULWB( strength_Q16, silk_SMULWB( SILK_FIX_CONST( 0.6, 16 ), b_Q14 ) ), 16 )
289   Обновляет psEncCtrl->LF_shp_Q14[ 0 ] операцией |= с (opus_uint16)( b_Q14 - SILK_FIX_CONST( 1.0, 14 ) )
290   Цикл — for( k = 1; k < psEnc->sCmn.nb_subfr; k++ )
291     Записывает в psEncCtrl->LF_shp_Q14[ k ] значение psEncCtrl->LF_shp_Q14[ 0 ]
293   Записывает в Tilt_Q16 значение -SILK_FIX_CONST( HP_NOISE_COEF, 16 )
300 Записывает в HarmBoost_Q16 значение silk_SMULWB( silk_SMULWB( SILK_FIX_CONST( 1.0, 17 ) - silk_LSHIFT( psEncCtrl->coding_quality_Q14, 3 ), psEnc->LTPCorr_Q15 ), SILK_FIX_CONST( LOW_RATE_HARMONIC_BOOST, 16 ) )
304 Записывает в HarmBoost_Q16 значение silk_SMLAWB( HarmBoost_Q16, SILK_FIX_CONST( 1.0, 16 ) - silk_LSHIFT( psEncCtrl->input_quality_Q14, 2 ), SILK_FIX_CONST( LOW_INPUT_QUALITY_HARMONIC_BOOST, 16 ) )
307 Если ( USE_HARM_SHAPING && psEnc->sCmn.indices.signalType == TYPE_VOICED )
309   Записывает в HarmShapeGain_Q16 значение silk_SMLAWB( SILK_FIX_CONST( HARMONIC_SHAPING, 16 ), SILK_FIX_CONST( 1.0, 16 ) - silk_SMULWB( SILK_FIX_CONST( 1.0, 18 ) - silk_LSHIFT( psEncCtrl->coding_quality_Q14, 4 ), psEncCtrl->input_quality_Q14 ), SILK_FIX_CONST( HIGH_RATE_OR_LOW_QUALITY_HARMONIC_SHAPING, 16 ) )
314   Записывает в HarmShapeGain_Q16 значение silk_SMULWB( silk_LSHIFT( HarmShapeGain_Q16, 1 ), silk_SQRT_APPROX( silk_LSHIFT( psEnc->LTPCorr_Q15, 15 ) ) )
316 Иначе
317   Записывает в HarmShapeGain_Q16 значение 0
323 Цикл — for( k = 0; k < MAX_NB_SUBFR; k++ )
324   Записывает в psShapeSt->HarmBoost_smth_Q16 значение silk_SMLAWB( psShapeSt->HarmBoost_smth_Q16, HarmBoost_Q16 - psShapeSt->HarmBoost_smth_Q16, SILK_FIX_CONST( SUBFR_SMTH_COEF, 16 ) )
326   Записывает в psShapeSt->HarmShapeGain_smth_Q16 значение silk_SMLAWB( psShapeSt->HarmShapeGain_smth_Q16, HarmShapeGain_Q16 - psShapeSt->HarmShapeGain_smth_Q16, SILK_FIX_CONST( SUBFR_SMTH_COEF, 16 ) )
328   Записывает в psShapeSt->Tilt_smth_Q16 значение silk_SMLAWB( psShapeSt->Tilt_smth_Q16, Tilt_Q16 - psShapeSt->Tilt_smth_Q16, SILK_FIX_CONST( SUBFR_SMTH_COEF, 16 ) )
331   Записывает в psEncCtrl->HarmBoost_Q14[ k ] значение ( opus_int )silk_RSHIFT_ROUND( psShapeSt->HarmBoost_smth_Q16, 2 )
332   Записывает в psEncCtrl->HarmShapeGain_Q14[ k ] значение ( opus_int )silk_RSHIFT_ROUND( psShapeSt->HarmShapeGain_smth_Q16, 2 )
333   Записывает в psEncCtrl->Tilt_Q14[ k ] значение ( opus_int )silk_RSHIFT_ROUND( psShapeSt->Tilt_smth_Q16, 2 )
335 Операция — RESTORE_STACK
```

<a id="sym-2052367"></a>

## silk_warped_LPC_analysis_filter_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/mips/prefilter_FIX_mipsr1.h, строка 39 · function

```
void silk_warped_LPC_analysis_filter_FIX(opus_int32 state[],opus_int32 res_Q2[],const opus_int16 coef_Q13[],const opus_int16 input[],const opus_int16 lambda_Q16,const opus_int length,const opus_int order,int arch)
```

AST · строки 39–110

```
50 Объявляет — opus_int n, i;
51 Объявляет — opus_int32 acc_Q11, acc_Q22, tmp1, tmp2, tmp3, tmp4;
52 Объявляет — opus_int32 state_cur, state_next;
54 Операция — (void)arch
59 Вызывает silk_assert( ( order & 1 ) == 0 )
60 Вызывает silk_assert( ( length & 1 ) == 0 )
62 Цикл — for( n = 0; n < length; n+=2 )
64   Записывает в tmp2 значение silk_SMLAWB( state[ 0 ], state[ 1 ], lambda_Q16 )
65   Записывает в state_cur значение silk_LSHIFT( input[ n ], 14 )
67   Записывает в tmp1 значение silk_SMLAWB( state[ 1 ], state[ 2 ] - tmp2, lambda_Q16 )
68   Записывает в state_next значение tmp2
69   Записывает в acc_Q11 значение silk_RSHIFT( order, 1 )
70   Записывает в acc_Q11 значение silk_SMLAWB( acc_Q11, tmp2, coef_Q13[ 0 ] )
74   Записывает в tmp4 значение silk_SMLAWB( state_cur, state_next, lambda_Q16 )
75   Записывает в state[ 0 ] значение silk_LSHIFT( input[ n+1 ], 14 )
77   Записывает в tmp3 значение silk_SMLAWB( state_next, tmp1 - tmp4, lambda_Q16 )
78   Записывает в state[ 1 ] значение tmp4
79   Записывает в acc_Q22 значение silk_RSHIFT( order, 1 )
80   Записывает в acc_Q22 значение silk_SMLAWB( acc_Q22, tmp4, coef_Q13[ 0 ] )
83   Цикл — for( i = 2; i < order; i += 2 )
85     Записывает в tmp2 значение silk_SMLAWB( state[ i ], state[ i + 1 ] - tmp1, lambda_Q16 )
86     Записывает в state_cur значение tmp1
87     Записывает в acc_Q11 значение silk_SMLAWB( acc_Q11, tmp1, coef_Q13[ i - 1 ] )
89     Записывает в tmp1 значение silk_SMLAWB( state[ i + 1 ], state[ i + 2 ] - tmp2, lambda_Q16 )
90     Записывает в state_next значение tmp2
91     Записывает в acc_Q11 значение silk_SMLAWB( acc_Q11, tmp2, coef_Q13[ i ] )
95     Записывает в tmp4 значение silk_SMLAWB( state_cur, state_next - tmp3, lambda_Q16 )
96     Записывает в state[ i ] значение tmp3
97     Записывает в acc_Q22 значение silk_SMLAWB( acc_Q22, tmp3, coef_Q13[ i - 1 ] )
99     Записывает в tmp3 значение silk_SMLAWB( state_next, tmp1 - tmp4, lambda_Q16 )
100     Записывает в state[ i + 1 ] значение tmp4
101     Записывает в acc_Q22 значение silk_SMLAWB( acc_Q22, tmp4, coef_Q13[ i ] )
103   Записывает в acc_Q11 значение silk_SMLAWB( acc_Q11, tmp1, coef_Q13[ order - 1 ] )
104   Записывает в res_Q2[ n ] значение silk_LSHIFT( (opus_int32)input[ n ], 2 ) - silk_RSHIFT_ROUND( acc_Q11, 9 )
106   Записывает в state[ order ] значение tmp3
107   Записывает в acc_Q22 значение silk_SMLAWB( acc_Q22, tmp3, coef_Q13[ order - 1 ] )
108   Записывает в res_Q2[ n+1 ] значение silk_LSHIFT( (opus_int32)input[ n+1 ], 2 ) - silk_RSHIFT_ROUND( acc_Q22, 9 )
```

<a id="sym-2052368"></a>

## silk_prefilt_FIX

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/mips/prefilter_FIX_mipsr1.h, строка 116 · function

```
void silk_prefilt_FIX(silk_prefilter_state_FIX * P,opus_int32 st_res_Q12[],opus_int32 xw_Q3[],opus_int32 HarmShapeFIRPacked_Q12,opus_int Tilt_Q14,opus_int32 LF_shp_Q14,opus_int lag,opus_int length)
```

AST · строки 116–182

```
127 Объявляет — opus_int i, idx, LTP_shp_buf_idx;
128 Объявляет — opus_int32 n_LTP_Q12, n_Tilt_Q10, n_LF_Q10;
129 Объявляет — opus_int32 sLF_MA_shp_Q12, sLF_AR_shp_Q12;
130 Объявляет — opus_int16 *LTP_shp_buf;
133 Записывает в LTP_shp_buf значение P->sLTP_shp
134 Записывает в LTP_shp_buf_idx значение P->sLTP_shp_buf_idx
135 Записывает в sLF_AR_shp_Q12 значение P->sLF_AR_shp_Q12
136 Записывает в sLF_MA_shp_Q12 значение P->sLF_MA_shp_Q12
138 Если ( lag > 0 )
139   Цикл — for( i = 0; i < length; i++ )
141     Вызывает silk_assert( HARM_SHAPE_FIR_TAPS == 3 )
142     Записывает в idx значение lag + LTP_shp_buf_idx
143     Записывает в n_LTP_Q12 значение silk_SMULBB( LTP_shp_buf[ ( idx - HARM_SHAPE_FIR_TAPS / 2 - 1) & LTP_MASK ], HarmShapeFIRPacked_Q12 )
144     Записывает в n_LTP_Q12 значение silk_SMLABT( n_LTP_Q12, LTP_shp_buf[ ( idx - HARM_SHAPE_FIR_TAPS / 2 ) & LTP_MASK ], HarmShapeFIRPacked_Q12 )
145     Записывает в n_LTP_Q12 значение silk_SMLABB( n_LTP_Q12, LTP_shp_buf[ ( idx - HARM_SHAPE_FIR_TAPS / 2 + 1) & LTP_MASK ], HarmShapeFIRPacked_Q12 )
147     Записывает в n_Tilt_Q10 значение silk_SMULWB( sLF_AR_shp_Q12, Tilt_Q14 )
148     Записывает в n_LF_Q10 значение silk_SMLAWB( silk_SMULWT( sLF_AR_shp_Q12, LF_shp_Q14 ), sLF_MA_shp_Q12, LF_shp_Q14 )
150     Записывает в sLF_AR_shp_Q12 значение silk_SUB32( st_res_Q12[ i ], silk_LSHIFT( n_Tilt_Q10, 2 ) )
151     Записывает в sLF_MA_shp_Q12 значение silk_SUB32( sLF_AR_shp_Q12, silk_LSHIFT( n_LF_Q10, 2 ) )
153     Записывает в LTP_shp_buf_idx значение ( LTP_shp_buf_idx - 1 ) & LTP_MASK
154     Записывает в LTP_shp_buf[ LTP_shp_buf_idx ] значение (opus_int16)silk_SAT16( silk_RSHIFT_ROUND( sLF_MA_shp_Q12, 12 ) )
156     Записывает в xw_Q3[i] значение silk_RSHIFT_ROUND( silk_SUB32( sLF_MA_shp_Q12, n_LTP_Q12 ), 9 )
159 Иначе
161   Цикл — for( i = 0; i < length; i++ )
163     Записывает в n_LTP_Q12 значение 0
165     Записывает в n_Tilt_Q10 значение silk_SMULWB( sLF_AR_shp_Q12, Tilt_Q14 )
166     Записывает в n_LF_Q10 значение silk_SMLAWB( silk_SMULWT( sLF_AR_shp_Q12, LF_shp_Q14 ), sLF_MA_shp_Q12, LF_shp_Q14 )
168     Записывает в sLF_AR_shp_Q12 значение silk_SUB32( st_res_Q12[ i ], silk_LSHIFT( n_Tilt_Q10, 2 ) )
169     Записывает в sLF_MA_shp_Q12 значение silk_SUB32( sLF_AR_shp_Q12, silk_LSHIFT( n_LF_Q10, 2 ) )
171     Записывает в LTP_shp_buf_idx значение ( LTP_shp_buf_idx - 1 ) & LTP_MASK
172     Записывает в LTP_shp_buf[ LTP_shp_buf_idx ] значение (opus_int16)silk_SAT16( silk_RSHIFT_ROUND( sLF_MA_shp_Q12, 12 ) )
174     Записывает в xw_Q3[i] значение silk_RSHIFT_ROUND( sLF_MA_shp_Q12, 9 )
179 Записывает в P->sLF_AR_shp_Q12 значение sLF_AR_shp_Q12
180 Записывает в P->sLF_MA_shp_Q12 значение sLF_MA_shp_Q12
181 Записывает в P->sLTP_shp_buf_idx значение LTP_shp_buf_idx
```

<a id="sym-2052369"></a>

## silk_warped_autocorrelation_FIX_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/fixed/mips/warped_autocorrelation_FIX_mipsr1.h, строка 45 · function

```
void silk_warped_autocorrelation_FIX_c(opus_int32 * corr,opus_int * scale,const opus_int16 * input,const opus_int warping_Q16,const opus_int length,const opus_int order)
```

AST · строки 45–164

```
54 Объявляет — opus_int n, i, lsh;
55 Объявляет — opus_int32 tmp1_QS=0, tmp2_QS=0, tmp3_QS=0, tmp4_QS=0, tmp5_QS=0, tmp6_QS=0, tmp7_QS=0, tmp8_QS=0, start_1=0, start_2=0, start_3=0;
56 Объявляет — opus_int32 state_QS[ MAX_SHAPE_LPC_ORDER + 1 ] = { 0 };
57 Объявляет — opus_int64 corr_QC[ MAX_SHAPE_LPC_ORDER + 1 ] = { 0 };
58 Объявляет — opus_int64 temp64;
60 Объявляет — opus_int32 val;
61 Записывает в val значение 2 * QS - QC
64 Вызывает silk_assert( ( order & 1 ) == 0 )
65 Вызывает silk_assert( 2 * QS - QC >= 0 )
68 Цикл — for( n = 0; n < length; n=n+4 )
70   Записывает в tmp1_QS значение silk_LSHIFT32( (opus_int32)input[ n ], QS )
71   Записывает в start_1 значение tmp1_QS
72   Записывает в tmp3_QS значение silk_LSHIFT32( (opus_int32)input[ n+1], QS )
73   Записывает в start_2 значение tmp3_QS
74   Записывает в tmp5_QS значение silk_LSHIFT32( (opus_int32)input[ n+2], QS )
75   Записывает в start_3 значение tmp5_QS
76   Записывает в tmp7_QS значение silk_LSHIFT32( (opus_int32)input[ n+3], QS )
79   Цикл — for( i = 0; i < order; i += 2 )
81     Записывает в tmp2_QS значение silk_SMLAWB( state_QS[ i ], state_QS[ i + 1 ] - tmp1_QS, warping_Q16 )
82     Записывает в corr_QC[ i ] значение __builtin_mips_madd( corr_QC[ i ], tmp1_QS, start_1)
84     Записывает в tmp4_QS значение silk_SMLAWB( tmp1_QS, tmp2_QS - tmp3_QS, warping_Q16 )
85     Записывает в corr_QC[ i ] значение __builtin_mips_madd( corr_QC[ i ], tmp3_QS, start_2)
87     Записывает в tmp6_QS значение silk_SMLAWB( tmp3_QS, tmp4_QS - tmp5_QS, warping_Q16 )
88     Записывает в corr_QC[ i ] значение __builtin_mips_madd( corr_QC[ i ], tmp5_QS, start_3)
90     Записывает в tmp8_QS значение silk_SMLAWB( tmp5_QS, tmp6_QS - tmp7_QS, warping_Q16 )
91     Записывает в state_QS[ i ] значение tmp7_QS
92     Записывает в corr_QC[ i ] значение __builtin_mips_madd( corr_QC[ i ], tmp7_QS, state_QS[0])
95     Записывает в tmp1_QS значение silk_SMLAWB( state_QS[ i + 1 ], state_QS[ i + 2 ] - tmp2_QS, warping_Q16 )
96     Записывает в corr_QC[ i+1 ] значение __builtin_mips_madd( corr_QC[ i+1 ], tmp2_QS, start_1)
98     Записывает в tmp3_QS значение silk_SMLAWB( tmp2_QS, tmp1_QS - tmp4_QS, warping_Q16 )
99     Записывает в corr_QC[ i+1 ] значение __builtin_mips_madd( corr_QC[ i+1 ], tmp4_QS, start_2)
101     Записывает в tmp5_QS значение silk_SMLAWB( tmp4_QS, tmp3_QS - tmp6_QS, warping_Q16 )
102     Записывает в corr_QC[ i+1 ] значение __builtin_mips_madd( corr_QC[ i+1 ], tmp6_QS, start_3)
104     Записывает в tmp7_QS значение silk_SMLAWB( tmp6_QS, tmp5_QS - tmp8_QS, warping_Q16 )
105     Записывает в state_QS[ i + 1 ] значение tmp8_QS
106     Записывает в corr_QC[ i+1 ] значение __builtin_mips_madd( corr_QC[ i+1 ], tmp8_QS, state_QS[ 0 ])
109   Записывает в state_QS[ order ] значение tmp7_QS
111   Записывает в corr_QC[ order ] значение __builtin_mips_madd( corr_QC[ order ], tmp1_QS, start_1)
112   Записывает в corr_QC[ order ] значение __builtin_mips_madd( corr_QC[ order ], tmp3_QS, start_2)
113   Записывает в corr_QC[ order ] значение __builtin_mips_madd( corr_QC[ order ], tmp5_QS, start_3)
114   Записывает в corr_QC[ order ] значение __builtin_mips_madd( corr_QC[ order ], tmp7_QS, state_QS[ 0 ])
117 Цикл — for(;n< length; n++ )
119   Записывает в tmp1_QS значение silk_LSHIFT32( (opus_int32)input[ n ], QS )
122   Цикл — for( i = 0; i < order; i += 2 )
125     Записывает в tmp2_QS значение silk_SMLAWB( state_QS[ i ], state_QS[ i + 1 ] - tmp1_QS, warping_Q16 )
126     Записывает в state_QS[ i ] значение tmp1_QS
127     Записывает в corr_QC[ i ] значение __builtin_mips_madd( corr_QC[ i ], tmp1_QS, state_QS[ 0 ])
130     Записывает в tmp1_QS значение silk_SMLAWB( state_QS[ i + 1 ], state_QS[ i + 2 ] - tmp2_QS, warping_Q16 )
131     Записывает в state_QS[ i + 1 ] значение tmp2_QS
132     Записывает в corr_QC[ i+1 ] значение __builtin_mips_madd( corr_QC[ i+1 ], tmp2_QS, state_QS[ 0 ])
134   Записывает в state_QS[ order ] значение tmp1_QS
135   Записывает в corr_QC[ order ] значение __builtin_mips_madd( corr_QC[ order ], tmp1_QS, state_QS[ 0 ])
138 Записывает в temp64 значение corr_QC[ 0 ]
139 Записывает в temp64 значение __builtin_mips_shilo(temp64, val)
141 Записывает в lsh значение silk_CLZ64( temp64 ) - 35
142 Записывает в lsh значение silk_LIMIT( lsh, -12 - QC, 30 - QC )
143 Записывает в *scale значение -( QC + lsh )
144 Вызывает silk_assert( *scale >= -30 && *scale <= 12 )
145 Если ( lsh >= 0 )
146   Цикл — for( i = 0; i < order + 1; i++ )
147     Записывает в temp64 значение corr_QC[ i ]
149     Записывает в temp64 значение (val >= 0) ? (temp64 >> val) : (temp64 << -val)
150     Записывает в corr[ i ] значение (opus_int32)silk_CHECK_FIT32( __builtin_mips_shilo( temp64, -lsh ) )
152 Иначе
153   Цикл — for( i = 0; i < order + 1; i++ )
154     Записывает в temp64 значение corr_QC[ i ]
156     Записывает в temp64 значение (val >= 0) ? (temp64 >> val) : (temp64 << -val)
157     Записывает в corr[ i ] значение (opus_int32)silk_CHECK_FIT32( __builtin_mips_shilo( temp64, -lsh ) )
161 Записывает в corr_QC[ 0 ] значение __builtin_mips_shilo(corr_QC[ 0 ], val)
163 Вызывает silk_assert( corr_QC[ 0 ] >= 0 )
```

<a id="sym-2052370"></a>

## silk_bwexpander_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 45 · prototype

```
void silk_bwexpander_FLP(silk_float * ar,const opus_int d,const silk_float chirp)
```

Комментарий исходника

```
Chirp (bw expand) LP AR filter
```

<a id="sym-2052371"></a>

## silk_LPC_inverse_pred_gain_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 54 · prototype

```
silk_float silk_LPC_inverse_pred_gain_FLP(const silk_float * A,opus_int32 order)
```

Комментарий исходника

```
this code is based on silk_FLP_a2k()
```

<a id="sym-2052372"></a>

## silk_schur_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 59 · prototype

```
silk_float silk_schur_FLP(silk_float refl_coef[],const silk_float auto_corr[],opus_int order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052373"></a>

## silk_k2a_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 65 · prototype

```
void silk_k2a_FLP(silk_float * A,const silk_float * rc,opus_int32 order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052374"></a>

## silk_autocorrelation_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 72 · prototype

```
void silk_autocorrelation_FLP(silk_float * results,const silk_float * inputData,opus_int inputDataSize,opus_int correlationCount)
```

Комментарий исходника

```
compute autocorrelation
```

<a id="sym-2052375"></a>

## silk_pitch_analysis_core_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 79 · prototype

```
opus_int silk_pitch_analysis_core_FLP(const silk_float * frame,opus_int * pitch_out,opus_int16 * lagIndex,opus_int8 * contourIndex,silk_float * LTPCorr,opus_int prevLag,const silk_float search_thres1,const silk_float search_thres2,const opus_int Fs_kHz,const opus_int complexity,const opus_int nb_subfr,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052376"></a>

## silk_insertion_sort_decreasing_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 94 · prototype

```
void silk_insertion_sort_decreasing_FLP(silk_float * a,opus_int * idx,const opus_int L,const opus_int K)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052377"></a>

## silk_burg_modified_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 102 · prototype

```
silk_float silk_burg_modified_FLP(silk_float A[],const silk_float x[],const silk_float minInvGain,const opus_int subfr_length,const opus_int nb_subfr,const opus_int D)
```

Комментарий исходника

```
Compute reflection coefficients from input signal
```

<a id="sym-2052378"></a>

## silk_scale_vector_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 112 · prototype

```
void silk_scale_vector_FLP(silk_float * data1,silk_float gain,opus_int dataSize)
```

Комментарий исходника

```
multiply a vector by a constant
```

<a id="sym-2052379"></a>

## silk_scale_copy_vector_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 119 · prototype

```
void silk_scale_copy_vector_FLP(silk_float * data_out,const silk_float * data_in,silk_float gain,opus_int dataSize)
```

Комментарий исходника

```
copy and multiply a vector by a constant
```

<a id="sym-2052380"></a>

## silk_inner_product_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 127 · prototype

```
double silk_inner_product_FLP(const silk_float * data1,const silk_float * data2,opus_int dataSize)
```

Комментарий исходника

```
inner product of two silk_float arrays, with result as double
```

<a id="sym-2052381"></a>

## silk_energy_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 134 · prototype

```
double silk_energy_FLP(const silk_float * data,opus_int dataSize)
```

Комментарий исходника

```
sum of squares of a silk_float array, with result as double
```

<a id="sym-2052382"></a>

## silk_sigmoid

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 150 · function

```
OPUS_INLINE silk_float silk_sigmoid(silk_float x)
```

AST · строки 150–153

```
152 Возвращает (silk_float)(1.0 / (1.0 + exp(-x)))
```

<a id="sym-2052383"></a>

## silk_float2int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 156 · function

```
OPUS_INLINE opus_int32 silk_float2int(silk_float x)
```

AST · строки 156–159

```
158 Возвращает (opus_int32)float2int( x )
```

<a id="sym-2052384"></a>

## silk_float2short_array

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 162 · function

```
OPUS_INLINE void silk_float2short_array(opus_int16 * out,const silk_float * in,opus_int32 length)
```

AST · строки 162–172

```
168 Объявляет — opus_int32 k;
169 Цикл — for( k = length - 1; k >= 0; k-- )
170   Записывает в out[k] значение silk_SAT16( (opus_int32)float2int( in[k] ) )
```

<a id="sym-2052385"></a>

## silk_short2float_array

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 175 · function

```
OPUS_INLINE void silk_short2float_array(silk_float * out,const opus_int16 * in,opus_int32 length)
```

AST · строки 175–185

```
181 Объявляет — opus_int32 k;
182 Цикл — for( k = length - 1; k >= 0; k-- )
183   Записывает в out[k] значение (silk_float)in[k]
```

<a id="sym-2052386"></a>

## silk_log2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/SigProc_FLP.h, строка 188 · function

```
OPUS_INLINE silk_float silk_log2(double x)
```

AST · строки 188–191

```
190 Возвращает ( silk_float )( 3.32192809488736 * log10( x ) )
```

<a id="sym-2052387"></a>

## silk_HP_variable_cutoff

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 53 · prototype

```
void silk_HP_variable_cutoff(silk_encoder_state_Fxx state_Fxx[])
```

Комментарий исходника

```
High-pass filter with cutoff frequency adaptation based on pitch lag statistics
```

<a id="sym-2052388"></a>

## silk_encode_do_VAD_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 58 · prototype

```
void silk_encode_do_VAD_FLP(silk_encoder_state_FLP * psEnc,opus_int activity)
```

Комментарий исходника

```
Encoder main function
```

<a id="sym-2052389"></a>

## silk_encode_frame_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 64 · prototype

```
opus_int silk_encode_frame_FLP(silk_encoder_state_FLP * psEnc,opus_int32 * pnBytesOut,ec_enc * psRangeEnc,opus_int condCoding,opus_int maxBits,opus_int useCBR)
```

Комментарий исходника

```
Encoder main function
```

<a id="sym-2052390"></a>

## silk_init_encoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 74 · prototype

```
opus_int silk_init_encoder(silk_encoder_state_FLP * psEnc,int arch)
```

Комментарий исходника

```
Initializes the Silk encoder state
```

<a id="sym-2052391"></a>

## silk_control_encoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 80 · prototype

```
opus_int silk_control_encoder(silk_encoder_state_FLP * psEnc,silk_EncControlStruct * encControl,const opus_int allow_bw_switch,const opus_int channelNb,const opus_int force_fs_kHz)
```

Комментарий исходника

```
Control the Silk encoder
```

<a id="sym-2052392"></a>

## silk_noise_shape_analysis_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 92 · prototype

```
void silk_noise_shape_analysis_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,const silk_float * pitch_res,const silk_float * x)
```

Комментарий исходника

```
Compute noise shaping coefficients and initial gain values
```

<a id="sym-2052393"></a>

## silk_warped_autocorrelation_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 100 · prototype

```
void silk_warped_autocorrelation_FLP(silk_float * corr,const silk_float * input,const silk_float warping,const opus_int length,const opus_int order)
```

Комментарий исходника

```
Autocorrelations for a warped frequency axis
```

<a id="sym-2052394"></a>

## silk_LTP_scale_ctrl_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 109 · prototype

```
void silk_LTP_scale_ctrl_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,opus_int condCoding)
```

Комментарий исходника

```
Calculation of LTP state scaling
```

<a id="sym-2052395"></a>

## silk_find_pitch_lags_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 119 · prototype

```
void silk_find_pitch_lags_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,silk_float res[],const silk_float x[],int arch)
```

Комментарий исходника

```
Find pitch lags
```

<a id="sym-2052396"></a>

## silk_find_pred_coefs_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 128 · prototype

```
void silk_find_pred_coefs_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,const silk_float res_pitch[],const silk_float x[],opus_int condCoding)
```

Комментарий исходника

```
Find LPC and LTP coefficients
```

<a id="sym-2052397"></a>

## silk_find_LPC_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 137 · prototype

```
void silk_find_LPC_FLP(silk_encoder_state * psEncC,opus_int16 NLSF_Q15[],const silk_float x[],const silk_float minInvGain)
```

Комментарий исходника

```
LPC analysis
```

<a id="sym-2052398"></a>

## silk_find_LTP_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 145 · prototype

```
void silk_find_LTP_FLP(silk_float XX[MAX_NB_SUBFR * LTP_ORDER * LTP_ORDER],silk_float xX[MAX_NB_SUBFR * LTP_ORDER],const silk_float r_ptr[],const opus_int lag[MAX_NB_SUBFR],const opus_int subfr_length,const opus_int nb_subfr)
```

Комментарий исходника

```
LTP analysis
```

<a id="sym-2052399"></a>

## silk_LTP_analysis_filter_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 154 · prototype

```
void silk_LTP_analysis_filter_FLP(silk_float * LTP_res,const silk_float * x,const silk_float B[LTP_ORDER * MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const silk_float invGains[MAX_NB_SUBFR],const opus_int subfr_length,const opus_int nb_subfr,const opus_int pre_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052400"></a>

## silk_residual_energy_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 167 · prototype

```
void silk_residual_energy_FLP(silk_float nrgs[MAX_NB_SUBFR],const silk_float x[],silk_float a[2][MAX_LPC_ORDER],const silk_float gains[],const opus_int subfr_length,const opus_int nb_subfr,const opus_int LPC_order)
```

Комментарий исходника

```
of preceding samples
```

<a id="sym-2052401"></a>

## silk_LPC_analysis_filter_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 178 · prototype

```
void silk_LPC_analysis_filter_FLP(silk_float r_LPC[],const silk_float PredCoef[],const silk_float s[],const opus_int length,const opus_int Order)
```

Комментарий исходника

```
16th order LPC analysis filter
```

<a id="sym-2052402"></a>

## silk_quant_LTP_gains_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 187 · prototype

```
void silk_quant_LTP_gains_FLP(silk_float B[MAX_NB_SUBFR * LTP_ORDER],opus_int8 cbk_index[MAX_NB_SUBFR],opus_int8 * periodicity_index,opus_int32 * sum_log_gain_Q7,silk_float * pred_gain_dB,const silk_float XX[MAX_NB_SUBFR * LTP_ORDER * LTP_ORDER],const silk_float xX[MAX_NB_SUBFR * LTP_ORDER],const opus_int subfr_len,const opus_int nb_subfr,int arch)
```

Комментарий исходника

```
LTP tap quantizer
```

<a id="sym-2052403"></a>

## silk_residual_energy_covar_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 201 · prototype

```
silk_float silk_residual_energy_covar_FLP(const silk_float * c,silk_float * wXX,const silk_float * wXx,const silk_float wxx,const opus_int D)
```

Комментарий исходника

```
Residual energy: nrg = wxx - 2 * wXx * c + c' * wXX * c
```

<a id="sym-2052404"></a>

## silk_process_gains_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 210 · prototype

```
void silk_process_gains_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,opus_int condCoding)
```

Комментарий исходника

```
Processing of gains
```

<a id="sym-2052405"></a>

## silk_corrMatrix_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 220 · prototype

```
void silk_corrMatrix_FLP(const silk_float * x,const opus_int L,const opus_int Order,silk_float * XX)
```

Комментарий исходника

```
Calculates correlation matrix X'*X
```

<a id="sym-2052406"></a>

## silk_corrVector_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 228 · prototype

```
void silk_corrVector_FLP(const silk_float * x,const silk_float * t,const opus_int L,const opus_int Order,silk_float * Xt)
```

Комментарий исходника

```
Calculates correlation vector X'*t
```

<a id="sym-2052407"></a>

## silk_apply_sine_window_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 240 · prototype

```
void silk_apply_sine_window_FLP(silk_float px_win[],const silk_float px[],const opus_int win_type,const opus_int length)
```

Комментарий исходника

```
2 -> sine window from pi/2 to pi
```

<a id="sym-2052408"></a>

## silk_A2NLSF_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 250 · prototype

```
void silk_A2NLSF_FLP(opus_int16 * NLSF_Q15,const silk_float * pAR,const opus_int LPC_order)
```

Комментарий исходника

```
Convert AR filter coefficients to NLSF parameters
```

<a id="sym-2052409"></a>

## silk_NLSF2A_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 257 · prototype

```
void silk_NLSF2A_FLP(silk_float * pAR,const opus_int16 * NLSF_Q15,const opus_int LPC_order,int arch)
```

Комментарий исходника

```
Convert NLSF parameters to AR prediction filter coefficients
```

<a id="sym-2052410"></a>

## silk_process_NLSFs_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 265 · prototype

```
void silk_process_NLSFs_FLP(silk_encoder_state * psEncC,silk_float PredCoef[2][MAX_LPC_ORDER],opus_int16 NLSF_Q15[MAX_LPC_ORDER],const opus_int16 prev_NLSF_Q15[MAX_LPC_ORDER])
```

Комментарий исходника

```
Limit, stabilize, and quantize NLSFs
```

<a id="sym-2052411"></a>

## silk_NSQ_wrapper_FLP

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/float/main_FLP.h, строка 273 · prototype

```
void silk_NSQ_wrapper_FLP(silk_encoder_state_FLP * psEnc,silk_encoder_control_FLP * psEncCtrl,SideInfoIndices * psIndices,silk_nsq_state * psNSQ,opus_int8 pulses[],const silk_float x[])
```

Комментарий исходника

```
Floating-point Silk NSQ wrapper
```

<a id="sym-2052412"></a>

## silk_CLZ16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/macros.h, строка 113 · function

```
OPUS_INLINE opus_int32 silk_CLZ16(opus_int16 in16)
```

AST · строки 113–116

```
115 Возвращает 32 - EC_ILOG(in16<<16|0x8000)
```

<a id="sym-2052413"></a>

## silk_CLZ32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/macros.h, строка 120 · function

```
OPUS_INLINE opus_int32 silk_CLZ32(opus_int32 in32)
```

AST · строки 120–123

```
122 Возвращает in32 ? 32 - EC_ILOG(in32) : 32
```

<a id="sym-2052414"></a>

## silk_stereo_LR_to_MS

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 50 · prototype

```
void silk_stereo_LR_to_MS(stereo_enc_state * state,opus_int16 x1[],opus_int16 x2[],opus_int8 ix[2][3],opus_int8 * mid_only_flag,opus_int32 mid_side_rates_bps[],opus_int32 total_rate_bps,opus_int prev_speech_act_Q8,opus_int toMono,opus_int fs_kHz,opus_int frame_length)
```

Комментарий исходника

```
Convert Left/Right stereo signal to adaptive Mid/Side representation
```

<a id="sym-2052415"></a>

## silk_stereo_MS_to_LR

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 65 · prototype

```
void silk_stereo_MS_to_LR(stereo_dec_state * state,opus_int16 x1[],opus_int16 x2[],const opus_int32 pred_Q13[],opus_int fs_kHz,opus_int frame_length)
```

Комментарий исходника

```
Convert adaptive Mid/Side representation to Left/Right stereo signal
```

<a id="sym-2052416"></a>

## silk_stereo_find_predictor

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 75 · prototype

```
opus_int32 silk_stereo_find_predictor(opus_int32 * ratio_Q14,const opus_int16 x[],const opus_int16 y[],opus_int32 mid_res_amp_Q0[],opus_int length,opus_int smooth_coef_Q16)
```

Комментарий исходника

```
Find least-squares prediction gain for one signal based on another and quantize it
```

<a id="sym-2052417"></a>

## silk_stereo_quant_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 85 · prototype

```
void silk_stereo_quant_pred(opus_int32 pred_Q13[],opus_int8 ix[2][3])
```

Комментарий исходника

```
Quantize mid/side predictors
```

<a id="sym-2052418"></a>

## silk_stereo_encode_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 91 · prototype

```
void silk_stereo_encode_pred(ec_enc * psRangeEnc,opus_int8 ix[2][3])
```

Комментарий исходника

```
Entropy code the mid/side quantization indices
```

<a id="sym-2052419"></a>

## silk_stereo_encode_mid_only

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 97 · prototype

```
void silk_stereo_encode_mid_only(ec_enc * psRangeEnc,opus_int8 mid_only_flag)
```

Комментарий исходника

```
Entropy code the mid-only flag
```

<a id="sym-2052420"></a>

## silk_stereo_decode_pred

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 103 · prototype

```
void silk_stereo_decode_pred(ec_dec * psRangeDec,opus_int32 pred_Q13[])
```

Комментарий исходника

```
Decode mid/side predictors
```

<a id="sym-2052421"></a>

## silk_stereo_decode_mid_only

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 109 · prototype

```
void silk_stereo_decode_mid_only(ec_dec * psRangeDec,opus_int * decode_only_mid)
```

Комментарий исходника

```
Decode mid-only flag
```

<a id="sym-2052422"></a>

## silk_encode_signs

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 115 · prototype

```
void silk_encode_signs(ec_enc * psRangeEnc,const opus_int8 pulses[],opus_int length,const opus_int signalType,const opus_int quantOffsetType,const opus_int sum_pulses[MAX_NB_SHELL_BLOCKS])
```

Комментарий исходника

```
Encodes signs of excitation
```

<a id="sym-2052423"></a>

## silk_decode_signs

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 125 · prototype

```
void silk_decode_signs(ec_dec * psRangeDec,opus_int16 pulses[],opus_int length,const opus_int signalType,const opus_int quantOffsetType,const opus_int sum_pulses[MAX_NB_SHELL_BLOCKS])
```

Комментарий исходника

```
Decodes signs of excitation
```

<a id="sym-2052424"></a>

## check_control_input

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 135 · prototype

```
opus_int check_control_input(silk_EncControlStruct * encControl)
```

Комментарий исходника

```
Check encoder control struct
```

<a id="sym-2052425"></a>

## silk_control_audio_bandwidth

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 140 · prototype

```
opus_int silk_control_audio_bandwidth(silk_encoder_state * psEncC,silk_EncControlStruct * encControl)
```

Комментарий исходника

```
Control internal sampling rate
```

<a id="sym-2052426"></a>

## silk_control_SNR

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 146 · prototype

```
opus_int silk_control_SNR(silk_encoder_state * psEncC,opus_int32 TargetRate_bps)
```

Комментарий исходника

```
Control SNR of redidual quantizer
```

<a id="sym-2052427"></a>

## silk_encode_pulses

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 156 · prototype

```
void silk_encode_pulses(ec_enc * psRangeEnc,const opus_int signalType,const opus_int quantOffsetType,opus_int8 pulses[],const opus_int frame_length)
```

Комментарий исходника

```
Encode quantization indices of excitation
```

<a id="sym-2052428"></a>

## silk_shell_encoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 165 · prototype

```
void silk_shell_encoder(ec_enc * psRangeEnc,const opus_int * pulses0)
```

Комментарий исходника

```
Shell encoder, operates on one shell code frame of 16 pulses
```

<a id="sym-2052429"></a>

## silk_shell_decoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 171 · prototype

```
void silk_shell_decoder(opus_int16 * pulses0,ec_dec * psRangeDec,const opus_int pulses4)
```

Комментарий исходника

```
Shell decoder, operates on one shell code frame of 16 pulses
```

<a id="sym-2052430"></a>

## silk_gains_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 178 · prototype

```
void silk_gains_quant(opus_int8 ind[MAX_NB_SUBFR],opus_int32 gain_Q16[MAX_NB_SUBFR],opus_int8 * prev_ind,const opus_int conditional,const opus_int nb_subfr)
```

Комментарий исходника

```
Gain scalar quantization with hysteresis, uniform on log scale
```

<a id="sym-2052431"></a>

## silk_gains_dequant

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 187 · prototype

```
void silk_gains_dequant(opus_int32 gain_Q16[MAX_NB_SUBFR],const opus_int8 ind[MAX_NB_SUBFR],opus_int8 * prev_ind,const opus_int conditional,const opus_int nb_subfr)
```

Комментарий исходника

```
Gains scalar dequantization, uniform on log scale
```

<a id="sym-2052432"></a>

## silk_gains_ID

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 196 · prototype

```
opus_int32 silk_gains_ID(const opus_int8 ind[MAX_NB_SUBFR],const opus_int nb_subfr)
```

Комментарий исходника

```
Compute unique identifier of gain indices vector
```

<a id="sym-2052433"></a>

## silk_interpolate

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 202 · prototype

```
void silk_interpolate(opus_int16 xi[MAX_LPC_ORDER],const opus_int16 x0[MAX_LPC_ORDER],const opus_int16 x1[MAX_LPC_ORDER],const opus_int ifact_Q2,const opus_int d)
```

Комментарий исходника

```
Interpolate two vectors
```

<a id="sym-2052434"></a>

## silk_quant_LTP_gains

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 211 · prototype

```
void silk_quant_LTP_gains(opus_int16 B_Q14[MAX_NB_SUBFR * LTP_ORDER],opus_int8 cbk_index[MAX_NB_SUBFR],opus_int8 * periodicity_index,opus_int32 * sum_gain_dB_Q7,opus_int * pred_gain_dB_Q7,const opus_int32 XX_Q17[MAX_NB_SUBFR * LTP_ORDER * LTP_ORDER],const opus_int32 xX_Q17[MAX_NB_SUBFR * LTP_ORDER],const opus_int subfr_len,const opus_int nb_subfr,int arch)
```

Комментарий исходника

```
LTP tap quantizer
```

<a id="sym-2052435"></a>

## silk_VQ_WMat_EC_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 225 · prototype

```
void silk_VQ_WMat_EC_c(opus_int8 * ind,opus_int32 * res_nrg_Q15,opus_int32 * rate_dist_Q8,opus_int * gain_Q7,const opus_int32 * XX_Q17,const opus_int32 * xX_Q17,const opus_int8 * cb_Q7,const opus_uint8 * cb_gain_Q7,const opus_uint8 * cl_Q5,const opus_int subfr_len,const opus_int32 max_gain_Q7,const opus_int L)
```

Комментарий исходника

```
Entropy constrained matrix-weighted VQ, for a single input data vector
```

<a id="sym-2052436"></a>

## silk_NSQ_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 249 · prototype

```
void silk_NSQ_c(const silk_encoder_state * psEncC,silk_nsq_state * NSQ,SideInfoIndices * psIndices,const opus_int16 x16[],opus_int8 pulses[],const opus_int16 PredCoef_Q12[2* MAX_LPC_ORDER],const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int16 AR_Q13[MAX_NB_SUBFR * MAX_SHAPE_LPC_ORDER],const opus_int HarmShapeGain_Q14[MAX_NB_SUBFR],const opus_int Tilt_Q14[MAX_NB_SUBFR],const opus_int32 LF_shp_Q14[MAX_NB_SUBFR],const opus_int32 Gains_Q16[MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int Lambda_Q10,const opus_int LTP_scale_Q14)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052437"></a>

## silk_NSQ_del_dec_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 275 · prototype

```
void silk_NSQ_del_dec_c(const silk_encoder_state * psEncC,silk_nsq_state * NSQ,SideInfoIndices * psIndices,const opus_int16 x16[],opus_int8 pulses[],const opus_int16 PredCoef_Q12[2* MAX_LPC_ORDER],const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int16 AR_Q13[MAX_NB_SUBFR * MAX_SHAPE_LPC_ORDER],const opus_int HarmShapeGain_Q14[MAX_NB_SUBFR],const opus_int Tilt_Q14[MAX_NB_SUBFR],const opus_int32 LF_shp_Q14[MAX_NB_SUBFR],const opus_int32 Gains_Q16[MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int Lambda_Q10,const opus_int LTP_scale_Q14)
```

Комментарий исходника

```
Noise shaping using delayed decision
```

<a id="sym-2052438"></a>

## silk_VAD_Init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 304 · prototype

```
opus_int silk_VAD_Init(silk_VAD_state * psSilk_VAD)
```

Комментарий исходника

```
Initialize the Silk VAD
```

<a id="sym-2052439"></a>

## silk_VAD_GetSA_Q8_c

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 309 · prototype

```
opus_int silk_VAD_GetSA_Q8_c(silk_encoder_state * psEncC,const opus_int16 pIn[])
```

Комментарий исходника

```
Get speech activity level in Q8
```

<a id="sym-2052440"></a>

## silk_LP_variable_cutoff

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 321 · prototype

```
void silk_LP_variable_cutoff(silk_LP_state * psLP,opus_int16 * frame,const opus_int frame_length)
```

Комментарий исходника

```
Start by setting transition_frame_no = 1;
```

<a id="sym-2052441"></a>

## silk_process_NLSFs

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 331 · prototype

```
void silk_process_NLSFs(silk_encoder_state * psEncC,opus_int16 PredCoef_Q12[2][MAX_LPC_ORDER],opus_int16 pNLSF_Q15[MAX_LPC_ORDER],const opus_int16 prev_NLSFq_Q15[MAX_LPC_ORDER])
```

Комментарий исходника

```
Limit, stabilize, convert and quantize NLSFs
```

<a id="sym-2052442"></a>

## silk_NLSF_encode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 338 · prototype

```
opus_int32 silk_NLSF_encode(opus_int8 * NLSFIndices,opus_int16 * pNLSF_Q15,const silk_NLSF_CB_struct * psNLSF_CB,const opus_int16 * pW_QW,const opus_int NLSF_mu_Q20,const opus_int nSurvivors,const opus_int signalType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052443"></a>

## silk_NLSF_VQ

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 349 · prototype

```
void silk_NLSF_VQ(opus_int32 err_Q26[],const opus_int16 in_Q15[],const opus_uint8 pCB_Q8[],const opus_int16 pWght_Q9[],const opus_int K,const opus_int LPC_order)
```

Комментарий исходника

```
Compute quantization errors for an LPC_order element input vector for a VQ codebook
```

<a id="sym-2052444"></a>

## silk_NLSF_del_dec_quant

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 359 · prototype

```
opus_int32 silk_NLSF_del_dec_quant(opus_int8 indices[],const opus_int16 x_Q10[],const opus_int16 w_Q5[],const opus_uint8 pred_coef_Q8[],const opus_int16 ec_ix[],const opus_uint8 ec_rates_Q5[],const opus_int quant_step_size_Q16,const opus_int16 inv_quant_step_size_Q6,const opus_int32 mu_Q20,const opus_int16 order)
```

Комментарий исходника

```
Delayed-decision quantizer for NLSF residuals
```

<a id="sym-2052445"></a>

## silk_NLSF_unpack

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 373 · prototype

```
void silk_NLSF_unpack(opus_int16 ec_ix[],opus_uint8 pred_Q8[],const silk_NLSF_CB_struct * psNLSF_CB,const opus_int CB1_index)
```

Комментарий исходника

```
Unpack predictor values and indices for entropy coding tables
```

<a id="sym-2052446"></a>

## silk_NLSF_decode

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 383 · prototype

```
void silk_NLSF_decode(opus_int16 * pNLSF_Q15,opus_int8 * NLSFIndices,const silk_NLSF_CB_struct * psNLSF_CB)
```

Комментарий исходника

```
********************
```

<a id="sym-2052447"></a>

## silk_init_decoder

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 392 · prototype

```
opus_int silk_init_decoder(silk_decoder_state * psDec)
```

Комментарий исходника

```
*************************************************
```

<a id="sym-2052448"></a>

## silk_decoder_set_fs

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 397 · prototype

```
opus_int silk_decoder_set_fs(silk_decoder_state * psDec,opus_int fs_kHz,opus_int32 fs_API_Hz)
```

Комментарий исходника

```
Set decoder sampling rate
```

<a id="sym-2052449"></a>

## silk_decode_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 406 · prototype

```
opus_int silk_decode_frame(silk_decoder_state * psDec,ec_dec * psRangeDec,opus_int16 pOut[],opus_int32 * pN,opus_int lostFlag,opus_int condCoding,int arch)
```

Комментарий исходника

```
*************
```

<a id="sym-2052450"></a>

## silk_decode_indices

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 417 · prototype

```
void silk_decode_indices(silk_decoder_state * psDec,ec_dec * psRangeDec,opus_int FrameIndex,opus_int decode_LBRR,opus_int condCoding)
```

Комментарий исходника

```
Decode indices from bitstream
```

<a id="sym-2052451"></a>

## silk_decode_parameters

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 426 · prototype

```
void silk_decode_parameters(silk_decoder_state * psDec,silk_decoder_control * psDecCtrl,opus_int condCoding)
```

Комментарий исходника

```
Decode parameters from payload
```

<a id="sym-2052452"></a>

## silk_decode_core

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 433 · prototype

```
void silk_decode_core(silk_decoder_state * psDec,silk_decoder_control * psDecCtrl,opus_int16 xq[],const opus_int16 pulses[MAX_FRAME_LENGTH],int arch)
```

Комментарий исходника

```
Core decoder. Performs inverse NSQ operation LTP + LPC
```

<a id="sym-2052453"></a>

## silk_decode_pulses

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 442 · prototype

```
void silk_decode_pulses(ec_dec * psRangeDec,opus_int16 pulses[],const opus_int signalType,const opus_int quantOffsetType,const opus_int frame_length)
```

Комментарий исходника

```
Decode quantization indices of excitation (Shell coding)
```

<a id="sym-2052454"></a>

## silk_CNG_Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 455 · prototype

```
void silk_CNG_Reset(silk_decoder_state * psDec)
```

Комментарий исходника

```
Reset CNG
```

<a id="sym-2052455"></a>

## silk_CNG

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 460 · prototype

```
void silk_CNG(silk_decoder_state * psDec,silk_decoder_control * psDecCtrl,opus_int16 frame[],opus_int length)
```

Комментарий исходника

```
Updates CNG estimate, and applies the CNG when packet was lost
```

<a id="sym-2052456"></a>

## silk_encode_indices

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/main.h, строка 468 · prototype

```
void silk_encode_indices(silk_encoder_state * psEncC,ec_enc * psRangeEnc,opus_int FrameIndex,opus_int encode_LBRR,opus_int condCoding)
```

Комментарий исходника

```
Encoding of various parameters
```

<a id="sym-2052457"></a>

## silk_noise_shape_quantizer_del_dec

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/NSQ_del_dec_mipsr1.h, строка 39 · function

```
void silk_noise_shape_quantizer_del_dec(silk_nsq_state * NSQ,NSQ_del_dec_struct psDelDec[],opus_int signalType,const opus_int32 x_Q10[],opus_int8 pulses[],opus_int16 xq[],opus_int32 sLTP_Q15[],opus_int32 delayedGain_Q10[],const opus_int16 a_Q12[],const opus_int16 b_Q14[],const opus_int16 AR_shp_Q13[],opus_int lag,opus_int32 HarmShapeFIRPacked_Q14,opus_int Tilt_Q14,opus_int32 LF_shp_Q14,opus_int32 Gain_Q16,opus_int Lambda_Q10,opus_int offset_Q10,opus_int length,opus_int subfr,opus_int shapingLPCOrder,opus_int predictLPCOrder,opus_int warping_Q16,opus_int nStatesDelayedDecision,opus_int * smpl_buf_idx,opus_int decisionDelay,int arch)
```

AST · строки 39–408

```
69 Объявляет — opus_int i, j, k, Winner_ind, RDmin_ind, RDmax_ind, last_smple_idx;
70 Объявляет — opus_int32 Winner_rand_state;
71 Объявляет — opus_int32 LTP_pred_Q14, LPC_pred_Q14, n_AR_Q14, n_LTP_Q14;
72 Объявляет — opus_int32 n_LF_Q14, r_Q10, rr_Q10, rd1_Q10, rd2_Q10, RDmin_Q10, RDmax_Q10;
73 Объявляет — opus_int32 q1_Q0, q1_Q10, q2_Q10, exc_Q14, LPC_exc_Q14, xq_Q14, Gain_Q10;
74 Объявляет — opus_int32 tmp1, tmp2, sLF_AR_shp_Q14;
75 Объявляет — opus_int32 *pred_lag_ptr, *shp_lag_ptr, *psLPC_Q14;
76 Объявляет — NSQ_sample_struct psSampleState[ MAX_DEL_DEC_STATES ][ 2 ];
77 Объявляет — NSQ_del_dec_struct *psDD;
78 Объявляет — NSQ_sample_struct *psSS;
79 Объявляет — opus_int16 b_Q14_0, b_Q14_1, b_Q14_2, b_Q14_3, b_Q14_4;
80 Объявляет — opus_int16 a_Q12_0, a_Q12_1, a_Q12_2, a_Q12_3, a_Q12_4, a_Q12_5, a_Q12_6;
81 Объявляет — opus_int16 a_Q12_7, a_Q12_8, a_Q12_9, a_Q12_10, a_Q12_11, a_Q12_12, a_Q12_13;
82 Объявляет — opus_int16 a_Q12_14, a_Q12_15;
84 Объявляет — opus_int32 cur, prev, next;
87 Операция — (void)arch
90 Записывает в b_Q14_0 значение b_Q14[ 0 ]
91 Записывает в b_Q14_1 значение b_Q14[ 1 ]
92 Записывает в b_Q14_2 значение b_Q14[ 2 ]
93 Записывает в b_Q14_3 значение b_Q14[ 3 ]
94 Записывает в b_Q14_4 значение b_Q14[ 4 ]
97 Записывает в a_Q12_0 значение a_Q12[0]
98 Записывает в a_Q12_1 значение a_Q12[1]
99 Записывает в a_Q12_2 значение a_Q12[2]
100 Записывает в a_Q12_3 значение a_Q12[3]
101 Записывает в a_Q12_4 значение a_Q12[4]
102 Записывает в a_Q12_5 значение a_Q12[5]
103 Записывает в a_Q12_6 значение a_Q12[6]
104 Записывает в a_Q12_7 значение a_Q12[7]
105 Записывает в a_Q12_8 значение a_Q12[8]
106 Записывает в a_Q12_9 значение a_Q12[9]
107 Записывает в a_Q12_10 значение a_Q12[10]
108 Записывает в a_Q12_11 значение a_Q12[11]
109 Записывает в a_Q12_12 значение a_Q12[12]
110 Записывает в a_Q12_13 значение a_Q12[13]
111 Записывает в a_Q12_14 значение a_Q12[14]
112 Записывает в a_Q12_15 значение a_Q12[15]
114 Объявляет — long long temp64;
116 Вызывает silk_assert( nStatesDelayedDecision > 0 )
118 Записывает в shp_lag_ptr значение &NSQ->sLTP_shp_Q14[ NSQ->sLTP_shp_buf_idx - lag + HARM_SHAPE_FIR_TAPS / 2 ]
119 Записывает в pred_lag_ptr значение &sLTP_Q15[ NSQ->sLTP_buf_idx - lag + LTP_ORDER / 2 ]
120 Записывает в Gain_Q10 значение silk_RSHIFT( Gain_Q16, 6 )
122 Цикл — for( i = 0; i < length; i++ )
126   Если ( signalType == TYPE_VOICED )
129     Записывает в temp64 значение __builtin_mips_mult(pred_lag_ptr[ 0 ], b_Q14_0 )
130     Записывает в temp64 значение __builtin_mips_madd( temp64, pred_lag_ptr[ -1 ], b_Q14_1 )
131     Записывает в temp64 значение __builtin_mips_madd( temp64, pred_lag_ptr[ -2 ], b_Q14_2 )
132     Записывает в temp64 значение __builtin_mips_madd( temp64, pred_lag_ptr[ -3 ], b_Q14_3 )
133     Записывает в temp64 значение __builtin_mips_madd( temp64, pred_lag_ptr[ -4 ], b_Q14_4 )
134     Обновляет temp64 операцией += с 32768
135     Записывает в LTP_pred_Q14 значение __builtin_mips_extr_w(temp64, 16)
136     Записывает в LTP_pred_Q14 значение silk_LSHIFT( LTP_pred_Q14, 1 )
137     Операция — pred_lag_ptr++
138   Иначе
139     Записывает в LTP_pred_Q14 значение 0
143   Если ( lag > 0 )
145     Записывает в n_LTP_Q14 значение silk_SMULWB( silk_ADD32( shp_lag_ptr[ 0 ], shp_lag_ptr[ -2 ] ), HarmShapeFIRPacked_Q14 )
146     Записывает в n_LTP_Q14 значение silk_SMLAWT( n_LTP_Q14, shp_lag_ptr[ -1 ], HarmShapeFIRPacked_Q14 )
147     Записывает в n_LTP_Q14 значение silk_SUB_LSHIFT32( LTP_pred_Q14, n_LTP_Q14, 2 )
148     Операция — shp_lag_ptr++
149   Иначе
150     Записывает в n_LTP_Q14 значение 0
153   Цикл — for( k = 0; k < nStatesDelayedDecision; k++ )
155     Записывает в psDD значение &psDelDec[ k ]
158     Записывает в psSS значение psSampleState[ k ]
161     Записывает в psDD->Seed значение silk_RAND( psDD->Seed )
164     Записывает в psLPC_Q14 значение &psDD->sLPC_Q14[ NSQ_LPC_BUF_LENGTH - 1 + i ]
166     Вызывает silk_assert( predictLPCOrder == 10 || predictLPCOrder == 16 )
167     Записывает в temp64 значение __builtin_mips_mult(psLPC_Q14[ 0 ], a_Q12_0 )
168     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -1 ], a_Q12_1 )
169     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -2 ], a_Q12_2 )
170     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -3 ], a_Q12_3 )
171     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -4 ], a_Q12_4 )
172     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -5 ], a_Q12_5 )
173     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -6 ], a_Q12_6 )
174     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -7 ], a_Q12_7 )
175     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -8 ], a_Q12_8 )
176     Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -9 ], a_Q12_9 )
177     Если ( predictLPCOrder == 16 )
178       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -10 ], a_Q12_10 )
179       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -11 ], a_Q12_11 )
180       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -12 ], a_Q12_12 )
181       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -13 ], a_Q12_13 )
182       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -14 ], a_Q12_14 )
183       Записывает в temp64 значение __builtin_mips_madd( temp64, psLPC_Q14[ -15 ], a_Q12_15 )
185     Обновляет temp64 операцией += с 32768
186     Записывает в LPC_pred_Q14 значение __builtin_mips_extr_w(temp64, 16)
188     Записывает в LPC_pred_Q14 значение silk_LSHIFT( LPC_pred_Q14, 4 )
191     Вызывает silk_assert( ( shapingLPCOrder & 1 ) == 0 )
193     Записывает в tmp2 значение silk_SMLAWB( psLPC_Q14[ 0 ], psDD->sAR2_Q14[ 0 ], warping_Q16 )
195     Записывает в tmp1 значение silk_SMLAWB( psDD->sAR2_Q14[ 0 ], psDD->sAR2_Q14[ 1 ] - tmp2, warping_Q16 )
196     Записывает в psDD->sAR2_Q14[ 0 ] значение tmp2
198     Записывает в temp64 значение __builtin_mips_mult(tmp2, AR_shp_Q13[ 0 ] )
200     Записывает в prev значение psDD->sAR2_Q14[ 1 ]
203     Цикл — for( j = 2; j < shapingLPCOrder; j += 2 )
204       Записывает в cur значение psDD->sAR2_Q14[ j ]
205       Записывает в next значение psDD->sAR2_Q14[ j+1 ]
207       Записывает в tmp2 значение silk_SMLAWB( prev, cur - tmp1, warping_Q16 )
208       Записывает в psDD->sAR2_Q14[ j - 1 ] значение tmp1
209       Записывает в temp64 значение __builtin_mips_madd( temp64, tmp1, AR_shp_Q13[ j - 1 ] )
210       Записывает в temp64 значение __builtin_mips_madd( temp64, tmp2, AR_shp_Q13[ j ] )
212       Записывает в tmp1 значение silk_SMLAWB( cur, next - tmp2, warping_Q16 )
213       Записывает в psDD->sAR2_Q14[ j + 0 ] значение tmp2
214       Записывает в prev значение next
216     Записывает в psDD->sAR2_Q14[ shapingLPCOrder - 1 ] значение tmp1
217     Записывает в temp64 значение __builtin_mips_madd( temp64, tmp1, AR_shp_Q13[ shapingLPCOrder - 1 ] )
218     Обновляет temp64 операцией += с 32768
219     Записывает в n_AR_Q14 значение __builtin_mips_extr_w(temp64, 16)
220     Записывает в n_AR_Q14 значение silk_LSHIFT( n_AR_Q14, 1 )
221     Записывает в n_AR_Q14 значение silk_SMLAWB( n_AR_Q14, psDD->LF_AR_Q14, Tilt_Q14 )
222     Записывает в n_AR_Q14 значение silk_LSHIFT( n_AR_Q14, 2 )
224     Записывает в n_LF_Q14 значение silk_SMULWB( psDD->Shape_Q14[ *smpl_buf_idx ], LF_shp_Q14 )
225     Записывает в n_LF_Q14 значение silk_SMLAWT( n_LF_Q14, psDD->LF_AR_Q14, LF_shp_Q14 )
226     Записывает в n_LF_Q14 значение silk_LSHIFT( n_LF_Q14, 2 )
230     Записывает в tmp1 значение silk_ADD32( n_AR_Q14, n_LF_Q14 )
231     Записывает в tmp2 значение silk_ADD32( n_LTP_Q14, LPC_pred_Q14 )
232     Записывает в tmp1 значение silk_SUB32( tmp2, tmp1 )
233     Записывает в tmp1 значение silk_RSHIFT_ROUND( tmp1, 4 )
235     Записывает в r_Q10 значение silk_SUB32( x_Q10[ i ], tmp1 )
238     Если ( psDD->Seed < 0 )
239       Записывает в r_Q10 значение -r_Q10
241     Записывает в r_Q10 значение silk_LIMIT_32( r_Q10, -(31 << 10), 30 << 10 )
244     Записывает в q1_Q10 значение silk_SUB32( r_Q10, offset_Q10 )
245     Записывает в q1_Q0 значение silk_RSHIFT( q1_Q10, 10 )
246     Если ( q1_Q0 > 0 )
247       Записывает в q1_Q10 значение silk_SUB32( silk_LSHIFT( q1_Q0, 10 ), QUANT_LEVEL_ADJUST_Q10 )
248       Записывает в q1_Q10 значение silk_ADD32( q1_Q10, offset_Q10 )
249       Записывает в q2_Q10 значение silk_ADD32( q1_Q10, 1024 )
250       Записывает в rd1_Q10 значение silk_SMULBB( q1_Q10, Lambda_Q10 )
251       Записывает в rd2_Q10 значение silk_SMULBB( q2_Q10, Lambda_Q10 )
252     Иначе
252       Если ( q1_Q0 == 0 )
253         Записывает в q1_Q10 значение offset_Q10
254         Записывает в q2_Q10 значение silk_ADD32( q1_Q10, 1024 - QUANT_LEVEL_ADJUST_Q10 )
255         Записывает в rd1_Q10 значение silk_SMULBB( q1_Q10, Lambda_Q10 )
256         Записывает в rd2_Q10 значение silk_SMULBB( q2_Q10, Lambda_Q10 )
257       Иначе
257         Если ( q1_Q0 == -1 )
258           Записывает в q2_Q10 значение offset_Q10
259           Записывает в q1_Q10 значение silk_SUB32( q2_Q10, 1024 - QUANT_LEVEL_ADJUST_Q10 )
260           Записывает в rd1_Q10 значение silk_SMULBB( -q1_Q10, Lambda_Q10 )
261           Записывает в rd2_Q10 значение silk_SMULBB( q2_Q10, Lambda_Q10 )
262         Иначе
263           Записывает в q1_Q10 значение silk_ADD32( silk_LSHIFT( q1_Q0, 10 ), QUANT_LEVEL_ADJUST_Q10 )
264           Записывает в q1_Q10 значение silk_ADD32( q1_Q10, offset_Q10 )
265           Записывает в q2_Q10 значение silk_ADD32( q1_Q10, 1024 )
266           Записывает в rd1_Q10 значение silk_SMULBB( -q1_Q10, Lambda_Q10 )
267           Записывает в rd2_Q10 значение silk_SMULBB( -q2_Q10, Lambda_Q10 )
269     Записывает в rr_Q10 значение silk_SUB32( r_Q10, q1_Q10 )
270     Записывает в rd1_Q10 значение silk_RSHIFT( silk_SMLABB( rd1_Q10, rr_Q10, rr_Q10 ), 10 )
271     Записывает в rr_Q10 значение silk_SUB32( r_Q10, q2_Q10 )
272     Записывает в rd2_Q10 значение silk_RSHIFT( silk_SMLABB( rd2_Q10, rr_Q10, rr_Q10 ), 10 )
274     Если ( rd1_Q10 < rd2_Q10 )
275       Записывает в psSS[ 0 ].RD_Q10 значение silk_ADD32( psDD->RD_Q10, rd1_Q10 )
276       Записывает в psSS[ 1 ].RD_Q10 значение silk_ADD32( psDD->RD_Q10, rd2_Q10 )
277       Записывает в psSS[ 0 ].Q_Q10 значение q1_Q10
278       Записывает в psSS[ 1 ].Q_Q10 значение q2_Q10
279     Иначе
280       Записывает в psSS[ 0 ].RD_Q10 значение silk_ADD32( psDD->RD_Q10, rd2_Q10 )
281       Записывает в psSS[ 1 ].RD_Q10 значение silk_ADD32( psDD->RD_Q10, rd1_Q10 )
282       Записывает в psSS[ 0 ].Q_Q10 значение q2_Q10
283       Записывает в psSS[ 1 ].Q_Q10 значение q1_Q10
289     Записывает в exc_Q14 значение silk_LSHIFT32( psSS[ 0 ].Q_Q10, 4 )
290     Если ( psDD->Seed < 0 )
291       Записывает в exc_Q14 значение -exc_Q14
295     Записывает в LPC_exc_Q14 значение silk_ADD32( exc_Q14, LTP_pred_Q14 )
296     Записывает в xq_Q14 значение silk_ADD32( LPC_exc_Q14, LPC_pred_Q14 )
299     Записывает в sLF_AR_shp_Q14 значение silk_SUB32( xq_Q14, n_AR_Q14 )
300     Записывает в psSS[ 0 ].sLTP_shp_Q14 значение silk_SUB32( sLF_AR_shp_Q14, n_LF_Q14 )
301     Записывает в psSS[ 0 ].LF_AR_Q14 значение sLF_AR_shp_Q14
302     Записывает в psSS[ 0 ].LPC_exc_Q14 значение LPC_exc_Q14
303     Записывает в psSS[ 0 ].xq_Q14 значение xq_Q14
308     Записывает в exc_Q14 значение silk_LSHIFT32( psSS[ 1 ].Q_Q10, 4 )
309     Если ( psDD->Seed < 0 )
310       Записывает в exc_Q14 значение -exc_Q14
315     Записывает в LPC_exc_Q14 значение silk_ADD32( exc_Q14, LTP_pred_Q14 )
316     Записывает в xq_Q14 значение silk_ADD32( LPC_exc_Q14, LPC_pred_Q14 )
319     Записывает в sLF_AR_shp_Q14 значение silk_SUB32( xq_Q14, n_AR_Q14 )
320     Записывает в psSS[ 1 ].sLTP_shp_Q14 значение silk_SUB32( sLF_AR_shp_Q14, n_LF_Q14 )
321     Записывает в psSS[ 1 ].LF_AR_Q14 значение sLF_AR_shp_Q14
322     Записывает в psSS[ 1 ].LPC_exc_Q14 значение LPC_exc_Q14
323     Записывает в psSS[ 1 ].xq_Q14 значение xq_Q14
326   Записывает в *smpl_buf_idx значение ( *smpl_buf_idx - 1 ) % DECISION_DELAY
327   Если ( *smpl_buf_idx < 0 )
327     Обновляет *smpl_buf_idx операцией += с DECISION_DELAY
328   Записывает в last_smple_idx значение ( *smpl_buf_idx + decisionDelay ) % DECISION_DELAY
331   Записывает в RDmin_Q10 значение psSampleState[ 0 ][ 0 ].RD_Q10
332   Записывает в Winner_ind значение 0
333   Цикл — for( k = 1; k < nStatesDelayedDecision; k++ )
334     Если ( psSampleState[ k ][ 0 ].RD_Q10 < RDmin_Q10 )
335       Записывает в RDmin_Q10 значение psSampleState[ k ][ 0 ].RD_Q10
336       Записывает в Winner_ind значение k
341   Записывает в Winner_rand_state значение psDelDec[ Winner_ind ].RandState[ last_smple_idx ]
342   Цикл — for( k = 0; k < nStatesDelayedDecision; k++ )
343     Если ( psDelDec[ k ].RandState[ last_smple_idx ] != Winner_rand_state )
344       Записывает в psSampleState[ k ][ 0 ].RD_Q10 значение silk_ADD32( psSampleState[ k ][ 0 ].RD_Q10, silk_int32_MAX >> 4 )
345       Записывает в psSampleState[ k ][ 1 ].RD_Q10 значение silk_ADD32( psSampleState[ k ][ 1 ].RD_Q10, silk_int32_MAX >> 4 )
346       Вызывает silk_assert( psSampleState[ k ][ 0 ].RD_Q10 >= 0 )
351   Записывает в RDmax_Q10 значение psSampleState[ 0 ][ 0 ].RD_Q10
352   Записывает в RDmin_Q10 значение psSampleState[ 0 ][ 1 ].RD_Q10
353   Записывает в RDmax_ind значение 0
354   Записывает в RDmin_ind значение 0
355   Цикл — for( k = 1; k < nStatesDelayedDecision; k++ )
357     Если ( psSampleState[ k ][ 0 ].RD_Q10 > RDmax_Q10 )
358       Записывает в RDmax_Q10 значение psSampleState[ k ][ 0 ].RD_Q10
359       Записывает в RDmax_ind значение k
362     Если ( psSampleState[ k ][ 1 ].RD_Q10 < RDmin_Q10 )
363       Записывает в RDmin_Q10 значение psSampleState[ k ][ 1 ].RD_Q10
364       Записывает в RDmin_ind значение k
369   Если ( RDmin_Q10 < RDmax_Q10 )
370     Вызывает silk_memcpy( ( (opus_int32 *)&psDelDec[ RDmax_ind ] ) + i, ( (opus_int32 *)&psDelDec[ RDmin_ind ] ) + i, sizeof( NSQ_del_dec_struct ) - i * sizeof( opus_int32) )
372     Вызывает silk_memcpy( &psSampleState[ RDmax_ind ][ 0 ], &psSampleState[ RDmin_ind ][ 1 ], sizeof( NSQ_sample_struct ) )
376   Записывает в psDD значение &psDelDec[ Winner_ind ]
377   Если ( subfr > 0 || i >= decisionDelay )
378     Записывает в pulses[ i - decisionDelay ] значение (opus_int8)silk_RSHIFT_ROUND( psDD->Q_Q10[ last_smple_idx ], 10 )
379     Записывает в xq[ i - decisionDelay ] значение (opus_int16)silk_SAT16( silk_RSHIFT_ROUND( silk_SMULWW( psDD->Xq_Q14[ last_smple_idx ], delayedGain_Q10[ last_smple_idx ] ), 8 ) )
381     Записывает в NSQ->sLTP_shp_Q14[ NSQ->sLTP_shp_buf_idx - decisionDelay ] значение psDD->Shape_Q14[ last_smple_idx ]
382     Записывает в sLTP_Q15[ NSQ->sLTP_buf_idx - decisionDelay ] значение psDD->Pred_Q15[ last_smple_idx ]
384   Операция — NSQ->sLTP_shp_buf_idx++
385   Операция — NSQ->sLTP_buf_idx++
388   Цикл — for( k = 0; k < nStatesDelayedDecision; k++ )
389     Записывает в psDD значение &psDelDec[ k ]
390     Записывает в psSS значение &psSampleState[ k ][ 0 ]
391     Записывает в psDD->LF_AR_Q14 значение psSS->LF_AR_Q14
392     Записывает в psDD->sLPC_Q14[ NSQ_LPC_BUF_LENGTH + i ] значение psSS->xq_Q14
393     Записывает в psDD->Xq_Q14[ *smpl_buf_idx ] значение psSS->xq_Q14
394     Записывает в psDD->Q_Q10[ *smpl_buf_idx ] значение psSS->Q_Q10
395     Записывает в psDD->Pred_Q15[ *smpl_buf_idx ] значение silk_LSHIFT32( psSS->LPC_exc_Q14, 1 )
396     Записывает в psDD->Shape_Q14[ *smpl_buf_idx ] значение psSS->sLTP_shp_Q14
397     Записывает в psDD->Seed значение silk_ADD32_ovflw( psDD->Seed, silk_RSHIFT_ROUND( psSS->Q_Q10, 10 ) )
398     Записывает в psDD->RandState[ *smpl_buf_idx ] значение psDD->Seed
399     Записывает в psDD->RD_Q10 значение psSS->RD_Q10
401   Записывает в delayedGain_Q10[ *smpl_buf_idx ] значение Gain_Q10
404 Цикл — for( k = 0; k < nStatesDelayedDecision; k++ )
405   Записывает в psDD значение &psDelDec[ k ]
406   Вызывает silk_memcpy( psDD->sLPC_Q14, &psDD->sLPC_Q14[ length ], NSQ_LPC_BUF_LENGTH * sizeof( opus_int32 ) )
```

<a id="sym-2052458"></a>

## silk_SMULWB

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/macros_mipsr1.h, строка 35 · function

```
int silk_SMULWB(int a,int b)
```

AST · строки 35–44

```
37 Объявляет — long long ac;
38 Объявляет — int c;
40 Записывает в ac значение __builtin_mips_mult(a, (opus_int32)(opus_int16)b)
41 Записывает в c значение __builtin_mips_extr_w(ac, 16)
43 Возвращает c
```

<a id="sym-2052459"></a>

## silk_SMULWW

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/macros_mipsr1.h, строка 50 · function

```
int silk_SMULWW(int a,int b)
```

AST · строки 50–59

```
52 Объявляет — long long ac;
53 Объявляет — int c;
55 Записывает в ac значение __builtin_mips_mult(a, b)
56 Записывает в c значение __builtin_mips_extr_w(ac, 16)
58 Возвращает c
```

<a id="sym-2052460"></a>

## silk_SMLAWW

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/macros_mipsr1.h, строка 62 · function

```
int silk_SMLAWW(int a,int b,int c)
```

AST · строки 62–72

```
64 Объявляет — long long ac;
65 Объявляет — int res;
67 Записывает в ac значение __builtin_mips_mult(b, c)
68 Записывает в res значение __builtin_mips_extr_w(ac, 16)
69 Обновляет res операцией += с a
71 Возвращает res
```

<a id="sym-2052461"></a>

## silk_CLZ16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/macros_mipsr1.h, строка 75 · function

```
opus_int32 silk_CLZ16(opus_int16 in16)
```

AST · строки 75–82

```
77 Объявляет — int re32;
78 Объявляет — opus_int32 in32 = (opus_int32 )in16;
79 Записывает в re32 значение mips_clz(in32)
80 Обновляет re32 операцией -= с 16
81 Возвращает re32
```

<a id="sym-2052462"></a>

## silk_CLZ32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/macros_mipsr1.h, строка 85 · function

```
opus_int32 silk_CLZ32(opus_int32 in32)
```

AST · строки 85–90

```
87 Объявляет — int re32;
88 Записывает в re32 значение mips_clz(in32)
89 Возвращает re32
```

<a id="sym-2052463"></a>

## silk_SAT16

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/sigproc_fix_mipsr1.h, строка 32 · function

```
short int silk_SAT16(int a)
```

AST · строки 32–39

```
34 Объявляет — int c;
35 Записывает в c значение __builtin_mips_shll_s_w(a, 16)
36 Записывает в c значение c>>16
38 Возвращает c
```

<a id="sym-2052464"></a>

## silk_LSHIFT_SAT32

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/sigproc_fix_mipsr1.h, строка 42 · function

```
int silk_LSHIFT_SAT32(int a,int shift)
```

AST · строки 42–49

```
44 Объявляет — int r;
46 Записывает в r значение __builtin_mips_shll_s_w(a, shift)
48 Возвращает r
```

<a id="sym-2052465"></a>

## silk_RSHIFT_ROUND

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/mips/sigproc_fix_mipsr1.h, строка 52 · function

```
int silk_RSHIFT_ROUND(int a,int shift)
```

AST · строки 52–58

```
54 Объявляет — int r;
56 Записывает в r значение __builtin_mips_shra_r_w(a, shift)
57 Возвращает r
```

<a id="sym-2052466"></a>

## silk_resampler_private_IIR_FIR

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/resampler_private.h, строка 45 · prototype

```
void silk_resampler_private_IIR_FIR(void * SS,opus_int16 out[],const opus_int16 in[],opus_int32 inLen)
```

Комментарий исходника

```
Description: Hybrid IIR/FIR polyphase implementation of resampling
```

<a id="sym-2052467"></a>

## silk_resampler_private_down_FIR

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/resampler_private.h, строка 53 · prototype

```
void silk_resampler_private_down_FIR(void * SS,opus_int16 out[],const opus_int16 in[],opus_int32 inLen)
```

Комментарий исходника

```
Description: Hybrid IIR/FIR polyphase implementation of resampling
```

<a id="sym-2052468"></a>

## silk_resampler_private_up2_HQ_wrapper

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/resampler_private.h, строка 61 · prototype

```
void silk_resampler_private_up2_HQ_wrapper(void * SS,opus_int16 * out,const opus_int16 * in,opus_int32 len)
```

Комментарий исходника

```
Upsample by a factor 2, high quality
```

<a id="sym-2052469"></a>

## silk_resampler_private_up2_HQ

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/resampler_private.h, строка 69 · prototype

```
void silk_resampler_private_up2_HQ(opus_int32 * S,opus_int16 * out,const opus_int16 * in,opus_int32 len)
```

Комментарий исходника

```
Upsample by a factor 2, high quality
```

<a id="sym-2052470"></a>

## silk_resampler_private_AR2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/resampler_private.h, строка 77 · prototype

```
void silk_resampler_private_AR2(opus_int32 S[],opus_int32 out_Q8[],const opus_int16 in[],const opus_int16 A_Q14[],opus_int32 len)
```

Комментарий исходника

```
Second order AR filter
```

<a id="sym-2052471"></a>

## _silk_fatal

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/typedef.h, строка 67 · function

```
OPUS_INLINE void _silk_fatal(const char * str,const char * file,int line)
```

AST · строки 67–74

```
69 Вызывает fprintf (stderr, "Fatal (internal) error in %s, line %d: %s\n", file, line, str)
70 Ветка препроцессора — #if defined(_MSC_VER)
71   Вызывает _set_abort_behavior( 0, _WRITE_ABORT_MSG)
73 Вызывает abort()
```

<a id="sym-2052472"></a>

## silk_burg_modified_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/SigProc_FIX_sse.h, строка 36 · prototype

```
void silk_burg_modified_sse4_1(opus_int32 * res_nrg,opus_int * res_nrg_Q,opus_int32 A_Q16[],const opus_int16 x[],const opus_int32 minInvGain_Q30,const opus_int subfr_length,const opus_int nb_subfr,const opus_int D,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052473"></a>

## silk_inner_prod16_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/SigProc_FIX_sse.h, строка 73 · prototype

```
opus_int64 silk_inner_prod16_sse4_1(const opus_int16 * inVec1,const opus_int16 * inVec2,const opus_int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052474"></a>

## silk_VQ_WMat_EC_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 37 · prototype

```
void silk_VQ_WMat_EC_sse4_1(opus_int8 * ind,opus_int32 * res_nrg_Q15,opus_int32 * rate_dist_Q8,opus_int * gain_Q7,const opus_int32 * XX_Q17,const opus_int32 * xX_Q17,const opus_int8 * cb_Q7,const opus_uint8 * cb_gain_Q7,const opus_uint8 * cl_Q5,const opus_int subfr_len,const opus_int32 max_gain_Q7,const opus_int L)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052475"></a>

## silk_NSQ_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 85 · prototype

```
void silk_NSQ_sse4_1(const silk_encoder_state * psEncC,silk_nsq_state * NSQ,SideInfoIndices * psIndices,const opus_int16 x16[],opus_int8 pulses[],const opus_int16 PredCoef_Q12[2* MAX_LPC_ORDER],const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int16 AR_Q13[MAX_NB_SUBFR * MAX_SHAPE_LPC_ORDER],const opus_int HarmShapeGain_Q14[MAX_NB_SUBFR],const opus_int Tilt_Q14[MAX_NB_SUBFR],const opus_int32 LF_shp_Q14[MAX_NB_SUBFR],const opus_int32 Gains_Q16[MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int Lambda_Q10,const opus_int LTP_scale_Q14)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052476"></a>

## silk_NSQ_del_dec_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 139 · prototype

```
void silk_NSQ_del_dec_sse4_1(const silk_encoder_state * psEncC,silk_nsq_state * NSQ,SideInfoIndices * psIndices,const opus_int16 x16[],opus_int8 pulses[],const opus_int16 PredCoef_Q12[2* MAX_LPC_ORDER],const opus_int16 LTPCoef_Q14[LTP_ORDER * MAX_NB_SUBFR],const opus_int16 AR_Q13[MAX_NB_SUBFR * MAX_SHAPE_LPC_ORDER],const opus_int HarmShapeGain_Q14[MAX_NB_SUBFR],const opus_int Tilt_Q14[MAX_NB_SUBFR],const opus_int32 LF_shp_Q14[MAX_NB_SUBFR],const opus_int32 Gains_Q16[MAX_NB_SUBFR],const opus_int pitchL[MAX_NB_SUBFR],const opus_int Lambda_Q10,const opus_int LTP_scale_Q14)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052477"></a>

## silk_noise_shape_quantizer

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 193 · prototype

```
void silk_noise_shape_quantizer(silk_nsq_state * NSQ,opus_int signalType,const opus_int32 x_sc_Q10[],opus_int8 pulses[],opus_int16 xq[],opus_int32 sLTP_Q15[],const opus_int16 a_Q12[],const opus_int16 b_Q14[],const opus_int16 AR_shp_Q13[],opus_int lag,opus_int32 HarmShapeFIRPacked_Q14,opus_int Tilt_Q14,opus_int32 LF_shp_Q14,opus_int32 Gain_Q16,opus_int Lambda_Q10,opus_int offset_Q10,opus_int length,opus_int shapingLPCOrder,opus_int predictLPCOrder,int arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052478"></a>

## silk_VAD_GetNoiseLevels

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 219 · prototype

```
void silk_VAD_GetNoiseLevels(const opus_int32 pX[VAD_N_BANDS],silk_VAD_state * psSilk_VAD)
```

Комментарий исходника

```
***********************
```

<a id="sym-2052479"></a>

## silk_VAD_GetSA_Q8_sse4_1

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/silk/x86/main_sse.h, строка 224 · prototype

```
opus_int silk_VAD_GetSA_Q8_sse4_1(silk_encoder_state * psEnC,const opus_int16 pIn[])
```

Реализация для этой записи пока не установлена.

<a id="sym-2052480"></a>

## tonality_analysis_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/analysis.h, строка 89 · prototype

```
void tonality_analysis_init(TonalityAnalysisState * analysis,opus_int32 Fs)
```

Комментарий исходника

```
Initialize a TonalityAnalysisState struct.

This performs some possibly slow initialization steps which should
not be repeated every analysis step. No allocated memory is retained
by the state struct, so no cleanup call is required.
```

<a id="sym-2052481"></a>

## tonality_analysis_reset

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/analysis.h, строка 95 · prototype

```
void tonality_analysis_reset(TonalityAnalysisState * analysis)
```

Комментарий исходника

```
Reset a TonalityAnalysisState stuct.

Call this when there's a discontinuity in the data.
```

<a id="sym-2052482"></a>

## tonality_get_info

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/analysis.h, строка 97 · prototype

```
void tonality_get_info(TonalityAnalysisState * tonal,AnalysisInfo * info_out,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052483"></a>

## run_analysis

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/analysis.h, строка 99 · prototype

```
void run_analysis(TonalityAnalysisState * analysis,const CELTMode * celt_mode,const void * analysis_pcm,int analysis_frame_size,int frame_size,int c1,int c2,int C,opus_int32 Fs,int lsb_depth,downmix_func downmix,AnalysisInfo * analysis_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052484"></a>

## mapping_matrix_get_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 51 · prototype

```
opus_int32 mapping_matrix_get_size(int rows,int cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052485"></a>

## mapping_matrix_get_data

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 53 · prototype

```
opus_int16 * mapping_matrix_get_data(const MappingMatrix * matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052486"></a>

## mapping_matrix_init

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 55 · prototype

```
void mapping_matrix_init(MappingMatrix * const matrix,int rows,int cols,int gain,const opus_int16 * data,opus_int32 data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052487"></a>

## mapping_matrix_multiply_channel_in_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 65 · prototype

```
void mapping_matrix_multiply_channel_in_float(const MappingMatrix * matrix,const float * input,int input_rows,opus_val16 * output,int output_row,int output_rows,int frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052488"></a>

## mapping_matrix_multiply_channel_out_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 75 · prototype

```
void mapping_matrix_multiply_channel_out_float(const MappingMatrix * matrix,const opus_val16 * input,int input_row,int input_rows,float * output,int output_rows,int frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052489"></a>

## mapping_matrix_multiply_channel_in_short

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 86 · prototype

```
void mapping_matrix_multiply_channel_in_short(const MappingMatrix * matrix,const opus_int16 * input,int input_rows,opus_val16 * output,int output_row,int output_rows,int frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052490"></a>

## mapping_matrix_multiply_channel_out_short

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mapping_matrix.h, строка 96 · prototype

```
void mapping_matrix_multiply_channel_out_short(const MappingMatrix * matrix,const opus_val16 * input,int input_row,int input_rows,opus_int16 * output,int output_rows,int frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052491"></a>

## compute_dense

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mlp.h, строка 56 · prototype

```
void compute_dense(const DenseLayer * layer,float * output,const float * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052492"></a>

## compute_gru

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/mlp.h, строка 58 · prototype

```
void compute_gru(const GRULayer * gru,float * state,const float * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052493"></a>

## opus_multistream_encoder_ctl_va_list

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 78 · prototype

```
int opus_multistream_encoder_ctl_va_list(struct OpusMSEncoder * st,int request,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052494"></a>

## opus_multistream_decoder_ctl_va_list

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 80 · prototype

```
int opus_multistream_decoder_ctl_va_list(struct OpusMSDecoder * st,int request,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052495"></a>

## validate_layout

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 83 · prototype

```
int validate_layout(const ChannelLayout * layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052496"></a>

## get_left_channel

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 84 · prototype

```
int get_left_channel(const ChannelLayout * layout,int stream_id,int prev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052497"></a>

## get_right_channel

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 85 · prototype

```
int get_right_channel(const ChannelLayout * layout,int stream_id,int prev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052498"></a>

## get_mono_channel

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 86 · prototype

```
int get_mono_channel(const ChannelLayout * layout,int stream_id,int prev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052499"></a>

## downmix_float

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 136 · prototype

```
void downmix_float(const void * _x,opus_val32 * sub,int subframe,int offset,int c1,int c2,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052500"></a>

## downmix_int

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 137 · prototype

```
void downmix_int(const void * _x,opus_val32 * sub,int subframe,int offset,int c1,int c2,int C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052501"></a>

## is_digital_silence

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 138 · prototype

```
int is_digital_silence(const opus_val16 * pcm,int frame_size,int channels,int lsb_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052502"></a>

## encode_size

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 140 · prototype

```
int encode_size(int size,unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052503"></a>

## frame_size_select

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 142 · prototype

```
opus_int32 frame_size_select(opus_int32 frame_size,int variable_duration,opus_int32 Fs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052504"></a>

## opus_encode_native

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 144 · prototype

```
opus_int32 opus_encode_native(OpusEncoder * st,const opus_val16 * pcm,int frame_size,unsigned char * data,opus_int32 out_data_bytes,int lsb_depth,const void * analysis_pcm,opus_int32 analysis_size,int c1,int c2,int analysis_channels,downmix_func downmix,int float_api)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052505"></a>

## opus_decode_native

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 149 · prototype

```
int opus_decode_native(OpusDecoder * st,const unsigned char * data,opus_int32 len,opus_val16 * pcm,int frame_size,int decode_fec,int self_delimited,opus_int32 * packet_offset,int soft_clip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052506"></a>

## align

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 154 · function

```
OPUS_INLINE int align(int i)
```

AST · строки 154–163

```
156 Операция — struct foo {char c; union { void* p; opus_int32 i; opus_val32 v; } u;}
158 Объявляет — unsigned int alignment = offsetof(struct foo, u);
162 Возвращает ((i + alignment - 1) / alignment) * alignment
```

<a id="sym-2052507"></a>

## opus_packet_parse_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 165 · prototype

```
int opus_packet_parse_impl(const unsigned char * data,opus_int32 len,int self_delimited,unsigned char * out_toc,const unsigned char * frames[48],opus_int16 size[48],int * payload_offset,opus_int32 * packet_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052508"></a>

## opus_repacketizer_out_range_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 170 · prototype

```
opus_int32 opus_repacketizer_out_range_impl(OpusRepacketizer * rp,int begin,int end,unsigned char * data,opus_int32 maxlen,int self_delimited,int pad)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052509"></a>

## pad_frame

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 173 · prototype

```
int pad_frame(unsigned char * data,opus_int32 len,opus_int32 new_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052510"></a>

## opus_multistream_encode_native

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 175 · prototype

```
int opus_multistream_encode_native(struct OpusMSEncoder * st,opus_copy_channel_in_func copy_channel_in,const void * pcm,int analysis_frame_size,unsigned char * data,opus_int32 max_data_bytes,int lsb_depth,downmix_func downmix,int float_api,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052511"></a>

## opus_multistream_decode_native

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/src/opus_private.h, строка 189 · prototype

```
int opus_multistream_decode_native(struct OpusMSDecoder * st,const unsigned char * data,opus_int32 len,void * pcm,opus_copy_channel_out_func copy_channel_out,int frame_size,int decode_fec,int soft_clip,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052512"></a>

## deb2_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/tests/test_opus_common.h, строка 28 · function

```
OPUS_INLINE void deb2_impl(unsigned char * _t,unsigned char ** _p,int _k,int _x,int _y)
```

AST · строки 28–41

```
30 Объявляет — int i;
31 Если (_x>2)
32   Если (_y<3)
32     Цикл — for(i=0;i<_y;i++)
32       Записывает в *(--*_p) значение _t[i+1]
33 Иначе
34   Записывает в _t[_x] значение _t[_x-_y]
35   Вызывает deb2_impl(_t,_p,_k,_x+1,_y)
36   Цикл — for(i=_t[_x-_y]+1;i<_k;i++)
37     Записывает в _t[_x] значение i
38     Вызывает deb2_impl(_t,_p,_k,_x+1,_x)
```

<a id="sym-2052513"></a>

## debruijn2

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/tests/test_opus_common.h, строка 44 · function

```
OPUS_INLINE void debruijn2(int _k,unsigned char * _res)
```

AST · строки 44–53

```
46 Объявляет — unsigned char *p;
47 Объявляет — unsigned char *t;
48 Записывает в t значение malloc(sizeof(unsigned char)*_k*2)
49 Вызывает memset(t,0,sizeof(unsigned char)*_k*2)
50 Записывает в p значение &_res[_k*_k]
51 Вызывает deb2_impl(t,&p,_k,1,1)
52 Вызывает free(t)
```

<a id="sym-2052514"></a>

## fast_rand

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/tests/test_opus_common.h, строка 57 · function

```
OPUS_INLINE opus_uint32 fast_rand(void)
```

AST · строки 57–62

```
59 Записывает в Rz значение 36969*(Rz&65535)+(Rz>>16)
60 Записывает в Rw значение 18000*(Rw&65535)+(Rw>>16)
61 Возвращает (Rz<<16)+Rw
```

<a id="sym-2052515"></a>

## _test_failed

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/tests/test_opus_common.h, строка 70 · function

```
OPUS_INLINE void _test_failed(const char * file,int line)
```

AST · строки 70–82

```
72 Вызывает fprintf(stderr,"\n ***************************************************\n")
73 Вызывает fprintf(stderr," ***         A fatal error was detected.         ***\n")
74 Вызывает fprintf(stderr," ***************************************************\n")
75 Вызывает fprintf(stderr,"Please report this failure and include\n")
76 Вызывает fprintf(stderr,"'make check SEED=%u fails %s at line %d for %s'\n",iseed,file,line,opus_get_version_string())
77 Вызывает fprintf(stderr,"and any relevant details about your system.\n\n")
78 Ветка препроцессора — #if defined(_MSC_VER)
79   Вызывает _set_abort_behavior( 0, _WRITE_ABORT_MSG)
81 Вызывает abort()
```

<a id="sym-2052516"></a>

## regression_test

Source/ThirdParty/WebRTC/5414/Include/third_party/opus/src/tests/test_opus_common.h, строка 85 · prototype

```
void regression_test(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052517"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::LibyuvFrameBufferUtils

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 33 · prototype

```
tflite::task::vision::LibyuvFrameBufferUtils::LibyuvFrameBufferUtils()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052518"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::~LibyuvFrameBufferUtils

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 34 · prototype

```
tflite::task::vision::LibyuvFrameBufferUtils::~LibyuvFrameBufferUtils()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052519"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::Crop

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 44 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::Crop(const FrameBuffer & buffer,int x0,int y0,int x1,int y1,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Crops input `buffer` to the specified subregions and resizes the cropped
region to the target image resolution defined by the `output_buffer`.

(x0, y0) represents the top-left point of the buffer.
(x1, y1) represents the bottom-right point of the buffer.

Crop region dimensions must be equal or smaller than input `buffer`
dimensions.
```

<a id="sym-2052520"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::Resize

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 53 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::Resize(const FrameBuffer & buffer,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Resizes `buffer` to the size of the given `output_buffer` using bilinear
interpolation.
```

<a id="sym-2052521"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::ResizeNearestNeighbor

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 58 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::ResizeNearestNeighbor(const FrameBuffer & buffer,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Resizes `buffer` to the size of the given `output_buffer` using
nearest-neighbor interpolation.
```

<a id="sym-2052522"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 64 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::Rotate(const FrameBuffer & buffer,int angle_deg,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Rotates `buffer` counter-clockwise by the given `angle_deg` (in degrees).

The given angle must be a multiple of 90 degrees.
```

<a id="sym-2052523"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::FlipHorizontally

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 69 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::FlipHorizontally(const FrameBuffer & buffer,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Flips `buffer` horizontally.
```

<a id="sym-2052524"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::FlipVertically

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 73 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::FlipVertically(const FrameBuffer & buffer,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Flips `buffer` vertically.
```

<a id="sym-2052525"></a>

## tflite::task::vision::LibyuvFrameBufferUtils::Convert

Source/ThirdParty/WebRTC/5414/Include/third_party/tflite_support/src/tensorflow_lite_support/cc/task/vision/utils/libyuv_frame_buffer_utils.h, строка 79 · prototype

```
absl::Status tflite::task::vision::LibyuvFrameBufferUtils::Convert(const FrameBuffer & buffer,FrameBuffer * output_buffer)
```

Комментарий исходника

```
Converts `buffer`'s format to the format of the given `output_buffer`.

Grayscale format cannot be converted to other formats.
```

<a id="sym-2052526"></a>

## webrtc::BalancedConstraint::BalancedConstraint

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/balanced_constraint.h, строка 28 · prototype

```
webrtc::BalancedConstraint::BalancedConstraint(DegradationPreferenceProvider * degradation_preference_provider,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052527"></a>

## webrtc::BalancedConstraint::~BalancedConstraint

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/balanced_constraint.h, строка 31 · prototype

```
webrtc::BalancedConstraint::~BalancedConstraint()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052528"></a>

## webrtc::BalancedConstraint::OnEncoderTargetBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/balanced_constraint.h, строка 33 · prototype

```
void webrtc::BalancedConstraint::OnEncoderTargetBitrateUpdated(absl::optional<uint32_t> encoder_target_bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052529"></a>

## webrtc::BalancedConstraint::Name

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/balanced_constraint.h, строка 37 · function

```
std::string webrtc::BalancedConstraint::Name() const
```

AST · строки 37–37

```
37 Возвращает "BalancedConstraint"
```

<a id="sym-2052530"></a>

## webrtc::BalancedConstraint::IsAdaptationUpAllowed

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/balanced_constraint.h, строка 38 · prototype

```
bool webrtc::BalancedConstraint::IsAdaptationUpAllowed(const VideoStreamInputState & input_state,const VideoSourceRestrictions & restrictions_before,const VideoSourceRestrictions & restrictions_after) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052531"></a>

## webrtc::BandwidthQualityScalerResource::Create

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 35 · prototype

```
rtc::scoped_refptr<BandwidthQualityScalerResource> webrtc::BandwidthQualityScalerResource::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052532"></a>

## webrtc::BandwidthQualityScalerResource::BandwidthQualityScalerResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 37 · prototype

```
webrtc::BandwidthQualityScalerResource::BandwidthQualityScalerResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052533"></a>

## webrtc::BandwidthQualityScalerResource::is_started

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 40 · prototype

```
bool webrtc::BandwidthQualityScalerResource::is_started() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052534"></a>

## webrtc::BandwidthQualityScalerResource::OnEncodeCompleted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 42 · prototype

```
void webrtc::BandwidthQualityScalerResource::OnEncodeCompleted(const EncodedImage & encoded_image,int64_t time_sent_in_us,int64_t encoded_image_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052535"></a>

## webrtc::BandwidthQualityScalerResource::StartCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 46 · prototype

```
void webrtc::BandwidthQualityScalerResource::StartCheckForOveruse(const std::vector<VideoEncoder::ResolutionBitrateLimits> & resolution_bitrate_limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052536"></a>

## webrtc::BandwidthQualityScalerResource::StopCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 49 · prototype

```
void webrtc::BandwidthQualityScalerResource::StopCheckForOveruse()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052537"></a>

## webrtc::BandwidthQualityScalerResource::OnReportUsageBandwidthHigh

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 52 · prototype

```
void webrtc::BandwidthQualityScalerResource::OnReportUsageBandwidthHigh()
```

Комментарий исходника

```
BandwidthScalerQpUsageHandlerInterface implementation.
```

<a id="sym-2052538"></a>

## webrtc::BandwidthQualityScalerResource::OnReportUsageBandwidthLow

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 53 · prototype

```
void webrtc::BandwidthQualityScalerResource::OnReportUsageBandwidthLow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052539"></a>

## webrtc::BandwidthQualityScalerResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bandwidth_quality_scaler_resource.h, строка 57 · prototype

```
std::unique_ptr<BandwidthQualityScaler> bandwidth_quality_scaler_ webrtc::BandwidthQualityScalerResource::RTC_GUARDED_BY(encoder_queue ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052540"></a>

## webrtc::BitrateConstraint::BitrateConstraint

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 28 · prototype

```
webrtc::BitrateConstraint::BitrateConstraint()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052541"></a>

## webrtc::BitrateConstraint::~BitrateConstraint

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 29 · prototype

```
webrtc::BitrateConstraint::~BitrateConstraint()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052542"></a>

## webrtc::BitrateConstraint::OnEncoderSettingsUpdated

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 31 · prototype

```
void webrtc::BitrateConstraint::OnEncoderSettingsUpdated(absl::optional<EncoderSettings> encoder_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052543"></a>

## webrtc::BitrateConstraint::OnEncoderTargetBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 33 · prototype

```
void webrtc::BitrateConstraint::OnEncoderTargetBitrateUpdated(absl::optional<uint32_t> encoder_target_bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052544"></a>

## webrtc::BitrateConstraint::Name

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 37 · function

```
std::string webrtc::BitrateConstraint::Name() const
```

AST · строки 37–37

```
37 Возвращает "BitrateConstraint"
```

<a id="sym-2052545"></a>

## webrtc::BitrateConstraint::IsAdaptationUpAllowed

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/bitrate_constraint.h, строка 38 · prototype

```
bool webrtc::BitrateConstraint::IsAdaptationUpAllowed(const VideoStreamInputState & input_state,const VideoSourceRestrictions & restrictions_before,const VideoSourceRestrictions & restrictions_after) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052546"></a>

## webrtc::EncodeUsageResource::Create

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 33 · prototype

```
rtc::scoped_refptr<EncodeUsageResource> webrtc::EncodeUsageResource::Create(std::unique_ptr<OveruseFrameDetector> overuse_detector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052547"></a>

## webrtc::EncodeUsageResource::EncodeUsageResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 36 · prototype

```
webrtc::EncodeUsageResource::EncodeUsageResource(std::unique_ptr<OveruseFrameDetector> overuse_detector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052548"></a>

## webrtc::EncodeUsageResource::is_started

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 40 · prototype

```
bool webrtc::EncodeUsageResource::is_started() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052549"></a>

## webrtc::EncodeUsageResource::StartCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 42 · prototype

```
void webrtc::EncodeUsageResource::StartCheckForOveruse(CpuOveruseOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052550"></a>

## webrtc::EncodeUsageResource::StopCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 43 · prototype

```
void webrtc::EncodeUsageResource::StopCheckForOveruse()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052551"></a>

## webrtc::EncodeUsageResource::SetTargetFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 45 · prototype

```
void webrtc::EncodeUsageResource::SetTargetFrameRate(absl::optional<double> target_frame_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052552"></a>

## webrtc::EncodeUsageResource::OnEncodeStarted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 46 · prototype

```
void webrtc::EncodeUsageResource::OnEncodeStarted(const VideoFrame & cropped_frame,int64_t time_when_first_seen_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052553"></a>

## webrtc::EncodeUsageResource::OnEncodeCompleted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 48 · prototype

```
void webrtc::EncodeUsageResource::OnEncodeCompleted(uint32_t timestamp,int64_t time_sent_in_us,int64_t capture_time_us,absl::optional<int> encode_duration_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052554"></a>

## webrtc::EncodeUsageResource::AdaptUp

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 54 · prototype

```
void webrtc::EncodeUsageResource::AdaptUp()
```

Комментарий исходника

```
OveruseFrameDetectorObserverInterface implementation.
```

<a id="sym-2052555"></a>

## webrtc::EncodeUsageResource::AdaptDown

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 55 · prototype

```
void webrtc::EncodeUsageResource::AdaptDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052556"></a>

## webrtc::EncodeUsageResource::TargetFrameRateAsInt

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 58 · prototype

```
int webrtc::EncodeUsageResource::TargetFrameRateAsInt()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052557"></a>

## webrtc::EncodeUsageResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 61 · prototype

```
const std::unique_ptr<OveruseFrameDetector> overuse_detector_ webrtc::EncodeUsageResource::RTC_GUARDED_BY(encoder_queue ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052558"></a>

## webrtc::EncodeUsageResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 62 · prototype

```
bool is_started_ webrtc::EncodeUsageResource::RTC_GUARDED_BY(encoder_queue ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052559"></a>

## webrtc::EncodeUsageResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/encode_usage_resource.h, строка 63 · prototype

```
absl::optional<double> target_frame_rate_ webrtc::EncodeUsageResource::RTC_GUARDED_BY(encoder_queue ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052560"></a>

## webrtc::CpuOveruseOptions::CpuOveruseOptions

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 33 · prototype

```
webrtc::CpuOveruseOptions::CpuOveruseOptions(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052561"></a>

## webrtc::OveruseFrameDetectorObserverInterface::AdaptUp

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 53 · prototype

```
void webrtc::OveruseFrameDetectorObserverInterface::AdaptUp()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052562"></a>

## webrtc::OveruseFrameDetectorObserverInterface::AdaptDown

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 55 · prototype

```
void webrtc::OveruseFrameDetectorObserverInterface::AdaptDown()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052563"></a>

## webrtc::OveruseFrameDetectorObserverInterface::~OveruseFrameDetectorObserverInterface

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 58 · function

```
webrtc::OveruseFrameDetectorObserverInterface::~OveruseFrameDetectorObserverInterface()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-2052564"></a>

## webrtc::OveruseFrameDetector::OveruseFrameDetector

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 68 · prototype

```
webrtc::OveruseFrameDetector::OveruseFrameDetector(CpuOveruseMetricsObserver * metrics_observer,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052565"></a>

## webrtc::OveruseFrameDetector::~OveruseFrameDetector

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 70 · prototype

```
webrtc::OveruseFrameDetector::~OveruseFrameDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052566"></a>

## webrtc::OveruseFrameDetector::OveruseFrameDetector

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 72 · prototype

```
webrtc::OveruseFrameDetector::OveruseFrameDetector(const OveruseFrameDetector &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052567"></a>

## webrtc::OveruseFrameDetector::operator =

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 73 · prototype

```
OveruseFrameDetector & webrtc::OveruseFrameDetector::operator =(const OveruseFrameDetector &)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052568"></a>

## webrtc::OveruseFrameDetector::StartCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 76 · prototype

```
void webrtc::OveruseFrameDetector::StartCheckForOveruse(TaskQueueBase * task_queue_base,const CpuOveruseOptions & options,OveruseFrameDetectorObserverInterface * overuse_observer)
```

Комментарий исходника

```
Start to periodically check for overuse.
```

<a id="sym-2052569"></a>

## webrtc::OveruseFrameDetector::StopCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 83 · prototype

```
void webrtc::OveruseFrameDetector::StopCheckForOveruse()
```

Комментарий исходника

```
StopCheckForOveruse must be called before destruction if
StartCheckForOveruse has been called.
```

<a id="sym-2052570"></a>

## webrtc::OveruseFrameDetector::OnTargetFramerateUpdated

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 90 · prototype

```
void webrtc::OveruseFrameDetector::OnTargetFramerateUpdated(int framerate_fps)
```

Комментарий исходника

```
Defines the current maximum framerate targeted by the capturer. This is
used to make sure the encode usage percent doesn't drop unduly if the
capturer has quiet periods (for instance caused by screen capturers with
variable capture rate depending on content updates), otherwise we might
experience adaptation toggling.
```

<a id="sym-2052571"></a>

## webrtc::OveruseFrameDetector::FrameCaptured

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 93 · prototype

```
void webrtc::OveruseFrameDetector::FrameCaptured(const VideoFrame & frame,int64_t time_when_first_seen_us)
```

Комментарий исходника

```
Called for each captured frame.
```

<a id="sym-2052572"></a>

## webrtc::OveruseFrameDetector::FrameSent

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 96 · prototype

```
void webrtc::OveruseFrameDetector::FrameSent(uint32_t timestamp,int64_t time_sent_in_us,int64_t capture_time_us,absl::optional<int> encode_duration_us)
```

Комментарий исходника

```
Called for each sent frame.
```

<a id="sym-2052573"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::Reset

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 104 · prototype

```
void webrtc::OveruseFrameDetector::ProcessingUsage::Reset()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052574"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::SetMaxSampleDiffMs

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 105 · prototype

```
void webrtc::OveruseFrameDetector::ProcessingUsage::SetMaxSampleDiffMs(float diff_ms)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052575"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::FrameCaptured

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 106 · prototype

```
void webrtc::OveruseFrameDetector::ProcessingUsage::FrameCaptured(const VideoFrame & frame,int64_t time_when_first_seen_us,int64_t last_capture_time_us)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052576"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::FrameSent

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 110 · prototype

```
absl::optional<int> webrtc::OveruseFrameDetector::ProcessingUsage::FrameSent(uint32_t timestamp,int64_t time_sent_in_us,int64_t capture_time_us,absl::optional<int> encode_duration_us)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052577"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::Value

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 118 · prototype

```
int webrtc::OveruseFrameDetector::ProcessingUsage::Value()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052578"></a>

## webrtc::OveruseFrameDetector::ProcessingUsage::~ProcessingUsage

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 119 · prototype

```
webrtc::OveruseFrameDetector::ProcessingUsage::~ProcessingUsage()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052579"></a>

## webrtc::OveruseFrameDetector::CheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 124 · prototype

```
void webrtc::OveruseFrameDetector::CheckForOveruse(OveruseFrameDetectorObserverInterface * overuse_observer)
```

Комментарий исходника

```
Protected for test purposes.
```

<a id="sym-2052580"></a>

## webrtc::OveruseFrameDetector::SetOptions

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 125 · prototype

```
void webrtc::OveruseFrameDetector::SetOptions(const CpuOveruseOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052581"></a>

## webrtc::OveruseFrameDetector::EncodedFrameTimeMeasured

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 130 · prototype

```
void webrtc::OveruseFrameDetector::EncodedFrameTimeMeasured(int encode_duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052582"></a>

## webrtc::OveruseFrameDetector::IsOverusing

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 131 · prototype

```
bool webrtc::OveruseFrameDetector::IsOverusing(int encode_usage_percent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052583"></a>

## webrtc::OveruseFrameDetector::IsUnderusing

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 132 · prototype

```
bool webrtc::OveruseFrameDetector::IsUnderusing(int encode_usage_percent,int64_t time_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052584"></a>

## webrtc::OveruseFrameDetector::FrameTimeoutDetected

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 134 · prototype

```
bool webrtc::OveruseFrameDetector::FrameTimeoutDetected(int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052585"></a>

## webrtc::OveruseFrameDetector::FrameSizeChanged

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 135 · prototype

```
bool webrtc::OveruseFrameDetector::FrameSizeChanged(int num_pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052586"></a>

## webrtc::OveruseFrameDetector::ResetAll

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 137 · prototype

```
void webrtc::OveruseFrameDetector::ResetAll(int num_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052587"></a>

## webrtc::OveruseFrameDetector::CreateProcessingUsage

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 139 · prototype

```
std::unique_ptr<ProcessingUsage> webrtc::OveruseFrameDetector::CreateProcessingUsage(const CpuOveruseOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052588"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 144 · prototype

```
RepeatingTaskHandle check_overuse_task_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Owned by the task queue from where StartCheckForOveruse is called.
```

<a id="sym-2052589"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 148 · prototype

```
absl::optional<int> encode_usage_percent_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052590"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 150 · prototype

```
int64_t num_process_times_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052591"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 152 · prototype

```
int64_t last_capture_time_us_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052592"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 155 · prototype

```
int num_pixels_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Number of pixels of last captured frame.
```

<a id="sym-2052593"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 156 · prototype

```
int max_framerate_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052594"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 157 · prototype

```
int64_t last_overuse_time_ms_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052595"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 158 · prototype

```
int checks_above_threshold_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052596"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 159 · prototype

```
int num_overuse_detections_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052597"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 160 · prototype

```
int64_t last_rampup_time_ms_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052598"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 161 · prototype

```
bool in_quick_rampup_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052599"></a>

## webrtc::OveruseFrameDetector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 162 · prototype

```
int current_rampup_delay_ms_ webrtc::OveruseFrameDetector::RTC_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052600"></a>

## webrtc::OveruseFrameDetector::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/overuse_frame_detector.h, строка 164 · prototype

```
std::unique_ptr<ProcessingUsage> usage_ webrtc::OveruseFrameDetector::RTC_PT_GUARDED_BY(task_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1754)

<a id="sym-2052601"></a>

## webrtc::PixelLimitResource::Create

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 36 · prototype

```
rtc::scoped_refptr<PixelLimitResource> webrtc::PixelLimitResource::Create(TaskQueueBase * task_queue,VideoStreamInputStateProvider * input_state_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052602"></a>

## webrtc::PixelLimitResource::PixelLimitResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 40 · prototype

```
webrtc::PixelLimitResource::PixelLimitResource(TaskQueueBase * task_queue,VideoStreamInputStateProvider * input_state_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052603"></a>

## webrtc::PixelLimitResource::SetMaxPixels

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 44 · prototype

```
void webrtc::PixelLimitResource::SetMaxPixels(int max_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052604"></a>

## webrtc::PixelLimitResource::Name

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 47 · function

```
std::string webrtc::PixelLimitResource::Name() const
```

AST · строки 47–47

```
47 Возвращает "PixelLimitResource"
```

<a id="sym-2052605"></a>

## webrtc::PixelLimitResource::SetResourceListener

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 48 · prototype

```
void webrtc::PixelLimitResource::SetResourceListener(ResourceListener * listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052606"></a>

## webrtc::PixelLimitResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 53 · prototype

```
absl::optional<int> max_pixels_ webrtc::PixelLimitResource::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052607"></a>

## webrtc::PixelLimitResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 54 · prototype

```
webrtc::ResourceListener * listener_ webrtc::PixelLimitResource::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052608"></a>

## webrtc::PixelLimitResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/pixel_limit_resource.h, строка 55 · prototype

```
RepeatingTaskHandle repeating_task_ webrtc::PixelLimitResource::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052609"></a>

## webrtc::QualityRampUpExperimentListener::~QualityRampUpExperimentListener

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 26 · prototype

```
webrtc::QualityRampUpExperimentListener::~QualityRampUpExperimentListener()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052610"></a>

## webrtc::QualityRampUpExperimentListener::OnQualityRampUp

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 27 · prototype

```
void webrtc::QualityRampUpExperimentListener::OnQualityRampUp()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052611"></a>

## webrtc::QualityRampUpExperimentHelper::CreateIfEnabled

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 36 · prototype

```
std::unique_ptr<QualityRampUpExperimentHelper> webrtc::QualityRampUpExperimentHelper::CreateIfEnabled(QualityRampUpExperimentListener * experiment_listener,Clock * clock)
```

Комментарий исходника

```
Returns a QualityRampUpExperimentHelper if the experiment is enabled,
an nullptr otherwise.
```

<a id="sym-2052612"></a>

## webrtc::QualityRampUpExperimentHelper::QualityRampUpExperimentHelper

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 40 · prototype

```
webrtc::QualityRampUpExperimentHelper::QualityRampUpExperimentHelper(const QualityRampUpExperimentHelper &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052613"></a>

## webrtc::QualityRampUpExperimentHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 41 · prototype

```
QualityRampUpExperimentHelper & webrtc::QualityRampUpExperimentHelper::operator =(const QualityRampUpExperimentHelper &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052614"></a>

## webrtc::QualityRampUpExperimentHelper::cpu_adapted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 44 · prototype

```
void webrtc::QualityRampUpExperimentHelper::cpu_adapted(bool cpu_adapted)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052615"></a>

## webrtc::QualityRampUpExperimentHelper::qp_resolution_adaptations

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 45 · prototype

```
void webrtc::QualityRampUpExperimentHelper::qp_resolution_adaptations(int qp_adaptations)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052616"></a>

## webrtc::QualityRampUpExperimentHelper::ConfigureQualityRampupExperiment

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 47 · prototype

```
void webrtc::QualityRampUpExperimentHelper::ConfigureQualityRampupExperiment(bool reset,absl::optional<uint32_t> pixels,absl::optional<DataRate> max_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052617"></a>

## webrtc::QualityRampUpExperimentHelper::PerformQualityRampupExperiment

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 51 · prototype

```
void webrtc::QualityRampUpExperimentHelper::PerformQualityRampupExperiment(rtc::scoped_refptr<QualityScalerResource> quality_scaler_resource,DataRate bandwidth,DataRate encoder_target_bitrate,absl::optional<DataRate> max_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052618"></a>

## webrtc::QualityRampUpExperimentHelper::QualityRampUpExperimentHelper

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_rampup_experiment_helper.h, строка 58 · prototype

```
webrtc::QualityRampUpExperimentHelper::QualityRampUpExperimentHelper(QualityRampUpExperimentListener * experiment_listener,Clock * clock,QualityRampupExperiment experiment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052619"></a>

## webrtc::QualityScalerResource::Create

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 33 · prototype

```
rtc::scoped_refptr<QualityScalerResource> webrtc::QualityScalerResource::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052620"></a>

## webrtc::QualityScalerResource::QualityScalerResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 35 · prototype

```
webrtc::QualityScalerResource::QualityScalerResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052621"></a>

## webrtc::QualityScalerResource::is_started

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 38 · prototype

```
bool webrtc::QualityScalerResource::is_started() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052622"></a>

## webrtc::QualityScalerResource::StartCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 40 · prototype

```
void webrtc::QualityScalerResource::StartCheckForOveruse(VideoEncoder::QpThresholds qp_thresholds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052623"></a>

## webrtc::QualityScalerResource::StopCheckForOveruse

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 41 · prototype

```
void webrtc::QualityScalerResource::StopCheckForOveruse()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052624"></a>

## webrtc::QualityScalerResource::SetQpThresholds

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 42 · prototype

```
void webrtc::QualityScalerResource::SetQpThresholds(VideoEncoder::QpThresholds qp_thresholds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052625"></a>

## webrtc::QualityScalerResource::QpFastFilterLow

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 43 · prototype

```
bool webrtc::QualityScalerResource::QpFastFilterLow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052626"></a>

## webrtc::QualityScalerResource::OnEncodeCompleted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 44 · prototype

```
void webrtc::QualityScalerResource::OnEncodeCompleted(const EncodedImage & encoded_image,int64_t time_sent_in_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052627"></a>

## webrtc::QualityScalerResource::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 46 · prototype

```
void webrtc::QualityScalerResource::OnFrameDropped(EncodedImageCallback::DropReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052628"></a>

## webrtc::QualityScalerResource::OnReportQpUsageHigh

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 49 · prototype

```
void webrtc::QualityScalerResource::OnReportQpUsageHigh()
```

Комментарий исходника

```
QualityScalerQpUsageHandlerInterface implementation.
```

<a id="sym-2052629"></a>

## webrtc::QualityScalerResource::OnReportQpUsageLow

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 50 · prototype

```
void webrtc::QualityScalerResource::OnReportQpUsageLow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052630"></a>

## webrtc::QualityScalerResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/quality_scaler_resource.h, строка 54 · prototype

```
std::unique_ptr<QualityScaler> quality_scaler_ webrtc::QualityScalerResource::RTC_GUARDED_BY(encoder_queue ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052631"></a>

## webrtc::VideoStreamEncoderResource::RegisterEncoderTaskQueue

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 31 · prototype

```
void webrtc::VideoStreamEncoderResource::RegisterEncoderTaskQueue(TaskQueueBase * encoder_queue)
```

Комментарий исходника

```
Registering task queues must be performed as part of initialization.
```

<a id="sym-2052632"></a>

## webrtc::VideoStreamEncoderResource::Name

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 34 · prototype

```
std::string webrtc::VideoStreamEncoderResource::Name() const
```

Комментарий исходника

```
Resource implementation.
```

<a id="sym-2052633"></a>

## webrtc::VideoStreamEncoderResource::SetResourceListener

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 35 · prototype

```
void webrtc::VideoStreamEncoderResource::SetResourceListener(ResourceListener * listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052634"></a>

## webrtc::VideoStreamEncoderResource::VideoStreamEncoderResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 38 · prototype

```
webrtc::VideoStreamEncoderResource::VideoStreamEncoderResource(std::string name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052635"></a>

## webrtc::VideoStreamEncoderResource::OnResourceUsageStateMeasured

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 40 · prototype

```
void webrtc::VideoStreamEncoderResource::OnResourceUsageStateMeasured(ResourceUsageState usage_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052636"></a>

## webrtc::VideoStreamEncoderResource::encoder_queue

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 43 · prototype

```
TaskQueueBase * webrtc::VideoStreamEncoderResource::encoder_queue() const
```

Комментарий исходника

```
The caller is responsible for ensuring the task queue is still valid.
```

<a id="sym-2052637"></a>

## webrtc::VideoStreamEncoderResource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource.h, строка 50 · prototype

```
ResourceListener * listener_ webrtc::VideoStreamEncoderResource::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052638"></a>

## webrtc::VideoStreamEncoderResourceManager::VideoStreamEncoderResourceManager

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 76 · prototype

```
webrtc::VideoStreamEncoderResourceManager::VideoStreamEncoderResourceManager(VideoStreamInputStateProvider * input_state_provider,VideoStreamEncoderObserver * encoder_stats_observer,Clock * clock,bool experiment_cpu_load_estimator,std::unique_ptr<OveruseFrameDetector> overuse_detector,DegradationPreferenceProvider * degradation_preference_provider,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052639"></a>

## webrtc::VideoStreamEncoderResourceManager::Initialize

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 86 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::Initialize(TaskQueueBase * encoder_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052640"></a>

## webrtc::VideoStreamEncoderResourceManager::SetAdaptationProcessor

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 87 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetAdaptationProcessor(ResourceAdaptationProcessorInterface * adaptation_processor,VideoStreamAdapter * stream_adapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052641"></a>

## webrtc::VideoStreamEncoderResourceManager::SetDegradationPreferences

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 94 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetDegradationPreferences(DegradationPreference degradation_preference)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/11563): The degradation preference is a
setting of the Processor, it does not belong to the Manager - can we get
rid of this?
```

<a id="sym-2052642"></a>

## webrtc::VideoStreamEncoderResourceManager::degradation_preference

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 95 · prototype

```
DegradationPreference webrtc::VideoStreamEncoderResourceManager::degradation_preference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052643"></a>

## webrtc::VideoStreamEncoderResourceManager::ConfigureEncodeUsageResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 97 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::ConfigureEncodeUsageResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052644"></a>

## webrtc::VideoStreamEncoderResourceManager::MaybeInitializePixelLimitResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 100 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::MaybeInitializePixelLimitResource()
```

Комментарий исходника

```
Initializes the pixel limit resource if the "WebRTC-PixelLimitResource"
field trial is enabled. This can be used for testing.
```

<a id="sym-2052645"></a>

## webrtc::VideoStreamEncoderResourceManager::StopManagedResources

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 103 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::StopManagedResources()
```

Комментарий исходника

```
Stops the encode usage and quality scaler resources if not already stopped.
If the pixel limit resource was created it is also stopped and nulled.
```

<a id="sym-2052646"></a>

## webrtc::VideoStreamEncoderResourceManager::SetEncoderSettings

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 106 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetEncoderSettings(EncoderSettings encoder_settings)
```

Комментарий исходника

```
Settings that affect the VideoStreamEncoder-specific resources.
```

<a id="sym-2052647"></a>

## webrtc::VideoStreamEncoderResourceManager::SetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 107 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetStartBitrate(DataRate start_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052648"></a>

## webrtc::VideoStreamEncoderResourceManager::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 108 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetTargetBitrate(DataRate target_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052649"></a>

## webrtc::VideoStreamEncoderResourceManager::SetEncoderRates

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 109 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::SetEncoderRates(const VideoEncoder::RateControlParameters & encoder_rates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052650"></a>

## webrtc::VideoStreamEncoderResourceManager::ConfigureQualityScaler

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 113 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::ConfigureQualityScaler(const VideoEncoder::EncoderInfo & encoder_info)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/11338): This can be made private if we
configure on SetDegredationPreference and SetEncoderSettings.
```

<a id="sym-2052651"></a>

## webrtc::VideoStreamEncoderResourceManager::ConfigureBandwidthQualityScaler

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 114 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::ConfigureBandwidthQualityScaler(const VideoEncoder::EncoderInfo & encoder_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052652"></a>

## webrtc::VideoStreamEncoderResourceManager::OnFrameDroppedDueToSize

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 118 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnFrameDroppedDueToSize()
```

Комментарий исходника

```
Methods corresponding to different points in the encoding pipeline.
```

<a id="sym-2052653"></a>

## webrtc::VideoStreamEncoderResourceManager::OnMaybeEncodeFrame

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 119 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnMaybeEncodeFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052654"></a>

## webrtc::VideoStreamEncoderResourceManager::OnEncodeStarted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 120 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnEncodeStarted(const VideoFrame & cropped_frame,int64_t time_when_first_seen_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052655"></a>

## webrtc::VideoStreamEncoderResourceManager::OnEncodeCompleted

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 122 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnEncodeCompleted(const EncodedImage & encoded_image,int64_t time_sent_in_us,absl::optional<int> encode_duration_us,DataSize frame_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052656"></a>

## webrtc::VideoStreamEncoderResourceManager::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 126 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnFrameDropped(EncodedImageCallback::DropReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052657"></a>

## webrtc::VideoStreamEncoderResourceManager::AddResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 130 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::AddResource(rtc::scoped_refptr<Resource> resource,VideoAdaptationReason reason)
```

Комментарий исходника

```
Resources need to be mapped to an AdaptReason (kCpu or kQuality) in order
to update legacy getStats().
```

<a id="sym-2052658"></a>

## webrtc::VideoStreamEncoderResourceManager::RemoveResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 132 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::RemoveResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052659"></a>

## webrtc::VideoStreamEncoderResourceManager::AdaptationConstraints

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 133 · prototype

```
std::vector<AdaptationConstraint * > webrtc::VideoStreamEncoderResourceManager::AdaptationConstraints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052660"></a>

## webrtc::VideoStreamEncoderResourceManager::DropInitialFrames

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 136 · prototype

```
bool webrtc::VideoStreamEncoderResourceManager::DropInitialFrames() const
```

Комментарий исходника

```
If true, the VideoStreamEncoder should execute its logic to maybe drop
frames based on size and bitrate.
```

<a id="sym-2052661"></a>

## webrtc::VideoStreamEncoderResourceManager::SingleActiveStreamPixels

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 137 · prototype

```
absl::optional<uint32_t> webrtc::VideoStreamEncoderResourceManager::SingleActiveStreamPixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052662"></a>

## webrtc::VideoStreamEncoderResourceManager::UseBandwidthAllocationBps

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 138 · prototype

```
absl::optional<uint32_t> webrtc::VideoStreamEncoderResourceManager::UseBandwidthAllocationBps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052663"></a>

## webrtc::VideoStreamEncoderResourceManager::OnVideoSourceRestrictionsUpdated

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 142 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnVideoSourceRestrictionsUpdated(VideoSourceRestrictions restrictions,const VideoAdaptationCounters & adaptation_counters,rtc::scoped_refptr<Resource> reason,const VideoSourceRestrictions & unfiltered_restrictions)
```

Комментарий исходника

```
VideoSourceRestrictionsListener implementation.
Updates `video_source_restrictions_`.
```

<a id="sym-2052664"></a>

## webrtc::VideoStreamEncoderResourceManager::OnResourceLimitationChanged

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 147 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnResourceLimitationChanged(rtc::scoped_refptr<Resource> resource,const std::map<rtc::scoped_refptr<Resource>,VideoAdaptationCounters> & resource_limitations)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052665"></a>

## webrtc::VideoStreamEncoderResourceManager::OnQualityRampUp

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 153 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::OnQualityRampUp()
```

Комментарий исходника

```
QualityRampUpExperimentListener implementation.
```

<a id="sym-2052666"></a>

## webrtc::VideoStreamEncoderResourceManager::IsSimulcastOrMultipleSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 155 · prototype

```
bool webrtc::VideoStreamEncoderResourceManager::IsSimulcastOrMultipleSpatialLayers(const VideoEncoderConfig & encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052667"></a>

## webrtc::VideoStreamEncoderResourceManager::GetReasonFromResource

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 161 · prototype

```
VideoAdaptationReason webrtc::VideoStreamEncoderResourceManager::GetReasonFromResource(rtc::scoped_refptr<Resource> resource) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052668"></a>

## webrtc::VideoStreamEncoderResourceManager::GetCpuOveruseOptions

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 164 · prototype

```
CpuOveruseOptions webrtc::VideoStreamEncoderResourceManager::GetCpuOveruseOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052669"></a>

## webrtc::VideoStreamEncoderResourceManager::LastFrameSizeOrDefault

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 165 · prototype

```
int webrtc::VideoStreamEncoderResourceManager::LastFrameSizeOrDefault() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052670"></a>

## webrtc::VideoStreamEncoderResourceManager::MaybeUpdateTargetFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 169 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::MaybeUpdateTargetFrameRate()
```

Комментарий исходника

```
Calculates an up-to-date value of the target frame rate and informs the
`encode_usage_resource_` of the new value.
```

<a id="sym-2052671"></a>

## webrtc::VideoStreamEncoderResourceManager::UpdateQualityScalerSettings

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 172 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::UpdateQualityScalerSettings(absl::optional<VideoEncoder::QpThresholds> qp_thresholds)
```

Комментарий исходника

```
Use nullopt to disable quality scaling.
```

<a id="sym-2052672"></a>

## webrtc::VideoStreamEncoderResourceManager::UpdateBandwidthQualityScalerSettings

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 175 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::UpdateBandwidthQualityScalerSettings(bool bandwidth_quality_scaling_allowed,const std::vector<VideoEncoder::ResolutionBitrateLimits> & resolution_bitrate_limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052673"></a>

## webrtc::VideoStreamEncoderResourceManager::UpdateStatsAdaptationSettings

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 180 · prototype

```
void webrtc::VideoStreamEncoderResourceManager::UpdateStatsAdaptationSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052674"></a>

## webrtc::VideoStreamEncoderResourceManager::ActiveCountsToString

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 182 · prototype

```
std::string webrtc::VideoStreamEncoderResourceManager::ActiveCountsToString(const std::map<VideoAdaptationReason,VideoAdaptationCounters> & active_counts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052675"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 189 · prototype

```
std::unique_ptr<BitrateConstraint> bitrate_constraint_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052676"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 191 · prototype

```
const std::unique_ptr<BalancedConstraint> balanced_constraint_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052677"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 200 · prototype

```
VideoStreamInputStateProvider * const input_state_provider_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052678"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 202 · prototype

```
VideoStreamAdapter * stream_adapter_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052679"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 206 · prototype

```
DegradationPreference degradation_preference_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052680"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 208 · prototype

```
VideoSourceRestrictions video_source_restrictions_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052681"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 211 · prototype

```
VideoAdaptationCounters current_adaptation_counters_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052682"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 214 · prototype

```
Clock * clock_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052683"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 215 · prototype

```
const bool experiment_cpu_load_estimator_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052684"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 217 · prototype

```
const std::unique_ptr<InitialFrameDropper> initial_frame_dropper_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052685"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 218 · prototype

```
const bool quality_scaling_experiment_enabled_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052686"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 220 · prototype

```
const bool pixel_limit_resource_experiment_enabled_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052687"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 222 · prototype

```
absl::optional<uint32_t> encoder_target_bitrate_bps_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052688"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 224 · prototype

```
absl::optional<VideoEncoder::RateControlParameters> encoder_rates_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052689"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 226 · prototype

```
std::unique_ptr<QualityRampUpExperimentHelper> quality_rampup_experiment_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052690"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 228 · prototype

```
absl::optional<EncoderSettings> encoder_settings_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052691"></a>

## webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/adaptation/video_stream_encoder_resource_manager.h, строка 233 · prototype

```
std::map<rtc::scoped_refptr<Resource>,VideoAdaptationReason> resources_ webrtc::VideoStreamEncoderResourceManager::RTC_GUARDED_BY(encoder_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052692"></a>

## webrtc::AlignmentAdjuster::GetAlignmentAndMaybeAdjustScaleFactors

Source/ThirdParty/WebRTC/5414/Include/video/alignment_adjuster.h, строка 34 · prototype

```
int webrtc::AlignmentAdjuster::GetAlignmentAndMaybeAdjustScaleFactors(const VideoEncoder::EncoderInfo & info,VideoEncoderConfig * config,absl::optional<size_t> max_layers)
```

Комментарий исходника

```
Note: `max_layers` currently only taken into account when using default
scale factors.
```

<a id="sym-2052693"></a>

## webrtc::OnDecryptedFrameCallback::~OnDecryptedFrameCallback

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 29 · prototype

```
webrtc::OnDecryptedFrameCallback::~OnDecryptedFrameCallback()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052694"></a>

## webrtc::OnDecryptedFrameCallback::OnDecryptedFrame

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 31 · prototype

```
void webrtc::OnDecryptedFrameCallback::OnDecryptedFrame(std::unique_ptr<RtpFrameObject> frame)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052695"></a>

## webrtc::OnDecryptionStatusChangeCallback::~OnDecryptionStatusChangeCallback

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 39 · prototype

```
webrtc::OnDecryptionStatusChangeCallback::~OnDecryptionStatusChangeCallback()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052696"></a>

## webrtc::OnDecryptionStatusChangeCallback::OnDecryptionStatusChange

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 44 · prototype

```
void webrtc::OnDecryptionStatusChangeCallback::OnDecryptionStatusChange(FrameDecryptorInterface::Status status)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052697"></a>

## webrtc::BufferedFrameDecryptor::BufferedFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 59 · prototype

```
webrtc::BufferedFrameDecryptor::BufferedFrameDecryptor(OnDecryptedFrameCallback * decrypted_frame_callback,OnDecryptionStatusChangeCallback * decryption_status_change_callback,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Constructs a new BufferedFrameDecryptor that can hold
```

<a id="sym-2052698"></a>

## webrtc::BufferedFrameDecryptor::~BufferedFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 64 · prototype

```
webrtc::BufferedFrameDecryptor::~BufferedFrameDecryptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052699"></a>

## webrtc::BufferedFrameDecryptor::BufferedFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 66 · prototype

```
webrtc::BufferedFrameDecryptor::BufferedFrameDecryptor(const BufferedFrameDecryptor &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052700"></a>

## webrtc::BufferedFrameDecryptor::operator =

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 67 · prototype

```
BufferedFrameDecryptor & webrtc::BufferedFrameDecryptor::operator =(const BufferedFrameDecryptor &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052701"></a>

## webrtc::BufferedFrameDecryptor::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 72 · prototype

```
void webrtc::BufferedFrameDecryptor::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
Sets a new frame decryptor as the decryptor for the buffered frame
decryptor. This allows the decryptor to be switched out without resetting
the video stream.
```

<a id="sym-2052702"></a>

## webrtc::BufferedFrameDecryptor::ManageEncryptedFrame

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 77 · prototype

```
void webrtc::BufferedFrameDecryptor::ManageEncryptedFrame(std::unique_ptr<RtpFrameObject> encrypted_frame)
```

Комментарий исходника

```
Determines whether the frame should be stashed, dropped or handed off to
the OnDecryptedFrameCallback.
```

<a id="sym-2052703"></a>

## webrtc::BufferedFrameDecryptor::DecryptFrame

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 86 · prototype

```
FrameDecision webrtc::BufferedFrameDecryptor::DecryptFrame(RtpFrameObject * frame)
```

Комментарий исходника

```
Attempts to decrypt the frame, if it fails and no prior frames have been
decrypted it will return kStash. Otherwise fail to decrypts will return
kDrop. Successful decryptions will always return kDecrypted.
```

<a id="sym-2052704"></a>

## webrtc::BufferedFrameDecryptor::RetryStashedFrames

Source/ThirdParty/WebRTC/5414/Include/video/buffered_frame_decryptor.h, строка 89 · prototype

```
void webrtc::BufferedFrameDecryptor::RetryStashedFrames()
```

Комментарий исходника

```
Retries all the stashed frames this is triggered each time a kDecrypted
event occurs.
```

<a id="sym-2052705"></a>

## webrtc::internal::CallStats::CallStats

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 34 · prototype

```
webrtc::internal::CallStats::CallStats(Clock * clock,TaskQueueBase * task_queue)
```

Комментарий исходника

```
Must be created and destroyed on the same task_queue.
```

<a id="sym-2052706"></a>

## webrtc::internal::CallStats::~CallStats

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 35 · prototype

```
webrtc::internal::CallStats::~CallStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052707"></a>

## webrtc::internal::CallStats::CallStats

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 37 · prototype

```
webrtc::internal::CallStats::CallStats(const CallStats &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052708"></a>

## webrtc::internal::CallStats::operator =

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 38 · prototype

```
CallStats & webrtc::internal::CallStats::operator =(const CallStats &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052709"></a>

## webrtc::internal::CallStats::EnsureStarted

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 41 · prototype

```
void webrtc::internal::CallStats::EnsureStarted()
```

Комментарий исходника

```
Ensure that necessary repeating tasks are started.
```

<a id="sym-2052710"></a>

## webrtc::internal::CallStats::AsRtcpRttStats

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 48 · function

```
RtcpRttStats * webrtc::internal::CallStats::AsRtcpRttStats()
```

Применяет унарный оператор & к rtcp_rtt_stats_impl_ и возвращает результат.

AST · строки 48–48

```
48 Возвращает &rtcp_rtt_stats_impl_
```

<a id="sym-2052711"></a>

## webrtc::internal::CallStats::RegisterStatsObserver

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 52 · prototype

```
void webrtc::internal::CallStats::RegisterStatsObserver(CallStatsObserver * observer)
```

Комментарий исходника

```
Registers/deregisters a new observer to receive statistics updates.
Must be called from the construction thread.
```

<a id="sym-2052712"></a>

## webrtc::internal::CallStats::DeregisterStatsObserver

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 53 · prototype

```
void webrtc::internal::CallStats::DeregisterStatsObserver(CallStatsObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052713"></a>

## webrtc::internal::CallStats::LastProcessedRtt

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 57 · prototype

```
int64_t webrtc::internal::CallStats::LastProcessedRtt() const
```

Комментарий исходника

```
Expose `LastProcessedRtt()` from RtcpRttStats to the public interface, as
it is the part of the API that is needed by direct users of CallStats.
```

<a id="sym-2052714"></a>

## webrtc::internal::CallStats::UpdateHistogramsForTest

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 60 · function

```
void webrtc::internal::CallStats::UpdateHistogramsForTest()
```

Передаёт управление UpdateHistograms без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает UpdateHistograms()
```

<a id="sym-2052715"></a>

## webrtc::internal::CallStats::RttTime::RttTime

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 64 · function

```
webrtc::internal::CallStats::RttTime::RttTime(int64_t new_rtt,int64_t rtt_time)
```

AST · строки 64–64

```
64 Инициализирует — : rtt(new_rtt), time(rtt_time)
64 Пустое тело функции.
```

<a id="sym-2052716"></a>

## webrtc::internal::CallStats::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 71 · prototype

```
void webrtc::internal::CallStats::OnRttUpdate(int64_t rtt)
```

Комментарий исходника

```
Part of the RtcpRttStats implementation. Called by RtcpRttStatsImpl.
```

<a id="sym-2052717"></a>

## webrtc::internal::CallStats::UpdateAndReport

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 73 · prototype

```
void webrtc::internal::CallStats::UpdateAndReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052718"></a>

## webrtc::internal::CallStats::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 77 · prototype

```
void webrtc::internal::CallStats::UpdateHistograms()
```

Комментарий исходника

```
This method must only be called when the process thread is not
running, and from the construction thread.
```

<a id="sym-2052719"></a>

## webrtc::internal::CallStats::RtcpRttStatsImpl::RtcpRttStatsImpl

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 81 · function

```
webrtc::internal::CallStats::RtcpRttStatsImpl::RtcpRttStatsImpl(CallStats * owner)
```

AST · строки 81–81

```
81 Инициализирует — : owner_(owner)
81 Пустое тело функции.
```

<a id="sym-2052720"></a>

## webrtc::internal::CallStats::RtcpRttStatsImpl::~RtcpRttStatsImpl

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 82 · prototype

```
webrtc::internal::CallStats::RtcpRttStatsImpl::~RtcpRttStatsImpl()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052721"></a>

## webrtc::internal::CallStats::RtcpRttStatsImpl::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 85 · function

```
void webrtc::internal::CallStats::RtcpRttStatsImpl::OnRttUpdate(int64_t rtt)
```

Передаёт управление owner_->OnRttUpdate с аргументами rtt. Сам вызов записан как отдельная инструкция.

AST · строки 85–91

```
90 Вызывает owner_->OnRttUpdate(rtt)
```

<a id="sym-2052722"></a>

## webrtc::internal::CallStats::RtcpRttStatsImpl::LastProcessedRtt

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 93 · function

```
int64_t webrtc::internal::CallStats::RtcpRttStatsImpl::LastProcessedRtt() const
```

AST · строки 93–100

```
98 Операция — RTC_DCHECK_NOTREACHED() << "Legacy call path"
99 Возвращает 0
```

<a id="sym-2052723"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 108 · prototype

```
RepeatingTaskHandle repeating_task_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Used to regularly call UpdateAndReport().
```

<a id="sym-2052724"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 111 · prototype

```
int64_t max_rtt_ms_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The last RTT in the statistics update (zero if there is no valid estimate).
```

<a id="sym-2052725"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 114 · prototype

```
int64_t avg_rtt_ms_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Last reported average RTT value.
```

<a id="sym-2052726"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 116 · prototype

```
int64_t sum_avg_rtt_ms_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052727"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 117 · prototype

```
int64_t num_avg_rtt_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052728"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 118 · prototype

```
int64_t time_of_first_rtt_ms_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052729"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 121 · prototype

```
std::list<RttTime> reports_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
All Rtt reports within valid time interval, oldest first.
```

<a id="sym-2052730"></a>

## webrtc::internal::CallStats::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/call_stats2.h, строка 124 · prototype

```
std::list<CallStatsObserver * > observers_ webrtc::internal::CallStats::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Observers getting stats reports.
```

<a id="sym-2052731"></a>

## cricket::EncoderStreamFactory::EncoderStreamFactory

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 28 · prototype

```
cricket::EncoderStreamFactory::EncoderStreamFactory(std::string codec_name,int max_qp,bool is_screenshare,bool conference_mode)
```

Комментарий исходника

```
Note: this constructor is used by testcase in downstream.
```

<a id="sym-2052732"></a>

## cricket::EncoderStreamFactory::EncoderStreamFactory

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 33 · prototype

```
cricket::EncoderStreamFactory::EncoderStreamFactory(std::string codec_name,int max_qp,bool is_screenshare,bool conference_mode,const webrtc::VideoEncoder::EncoderInfo & encoder_info,absl::optional<webrtc::VideoSourceRestrictions> restrictions=absl::nullopt,const webrtc::FieldTrialsView * trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052733"></a>

## cricket::EncoderStreamFactory::CreateEncoderStreams

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 42 · prototype

```
std::vector<webrtc::VideoStream> cricket::EncoderStreamFactory::CreateEncoderStreams(int width,int height,const webrtc::VideoEncoderConfig & encoder_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052734"></a>

## cricket::EncoderStreamFactory::CreateDefaultVideoStreams

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 48 · prototype

```
std::vector<webrtc::VideoStream> cricket::EncoderStreamFactory::CreateDefaultVideoStreams(int width,int height,const webrtc::VideoEncoderConfig & encoder_config,const absl::optional<webrtc::DataRate> & experimental_min_bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052735"></a>

## cricket::EncoderStreamFactory::CreateSimulcastOrConferenceModeScreenshareStreams

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 55 · prototype

```
std::vector<webrtc::VideoStream> cricket::EncoderStreamFactory::CreateSimulcastOrConferenceModeScreenshareStreams(int width,int height,const webrtc::VideoEncoderConfig & encoder_config,const absl::optional<webrtc::DataRate> & experimental_min_bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052736"></a>

## cricket::EncoderStreamFactory::GetLayerResolutionFromRequestedResolution

Source/ThirdParty/WebRTC/5414/Include/video/config/encoder_stream_factory.h, строка 61 · prototype

```
webrtc::Resolution cricket::EncoderStreamFactory::GetLayerResolutionFromRequestedResolution(int in_frame_width,int in_frame_height,webrtc::Resolution requested_resolution) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052737"></a>

## cricket::GetTotalMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 25 · prototype

```
webrtc::DataRate cricket::GetTotalMaxBitrate(const std::vector<webrtc::VideoStream> & streams)
```

Комментарий исходника

```
Gets the total maximum bitrate for the `streams`.
```

<a id="sym-2052738"></a>

## cricket::BoostMaxSimulcastLayer

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 30 · prototype

```
void cricket::BoostMaxSimulcastLayer(webrtc::DataRate max_bitrate,std::vector<webrtc::VideoStream> * layers)
```

Комментарий исходника

```
Adds any bitrate of `max_bitrate` that is above the total maximum bitrate for
the `layers` to the highest quality layer.
```

<a id="sym-2052739"></a>

## cricket::NormalizeSimulcastSize

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 34 · prototype

```
int cricket::NormalizeSimulcastSize(int size,size_t simulcast_layers)
```

Комментарий исходника

```
Round size to nearest simulcast-friendly size
```

<a id="sym-2052740"></a>

## cricket::GetSimulcastConfig

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 37 · prototype

```
std::vector<webrtc::VideoStream> cricket::GetSimulcastConfig(size_t min_layers,size_t max_layers,int width,int height,double bitrate_priority,int max_qp,bool is_screenshare_with_conference_mode,bool temporal_layers_supported,const webrtc::FieldTrialsView & trials)
```

Комментарий исходника

```
Gets simulcast settings.
```

<a id="sym-2052741"></a>

## cricket::GetNormalSimulcastLayers

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 49 · prototype

```
std::vector<webrtc::VideoStream> cricket::GetNormalSimulcastLayers(size_t max_layers,int width,int height,double bitrate_priority,int max_qp,bool temporal_layers_supported,bool base_heavy_tl3_rate_alloc,const webrtc::FieldTrialsView & trials)
```

Комментарий исходника

```
Gets the simulcast config layers for a non-screensharing case.
```

<a id="sym-2052742"></a>

## cricket::GetScreenshareLayers

Source/ThirdParty/WebRTC/5414/Include/video/config/simulcast.h, строка 60 · prototype

```
std::vector<webrtc::VideoStream> cricket::GetScreenshareLayers(size_t max_layers,int width,int height,double bitrate_priority,int max_qp,bool temporal_layers_supported,bool base_heavy_tl3_rate_alloc,const webrtc::FieldTrialsView & trials)
```

Комментарий исходника

```
Gets simulcast config layers for screenshare settings.
```

<a id="sym-2052743"></a>

## webrtc::VideoStream::VideoStream

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 31 · prototype

```
webrtc::VideoStream::VideoStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052744"></a>

## webrtc::VideoStream::~VideoStream

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 32 · prototype

```
webrtc::VideoStream::~VideoStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052745"></a>

## webrtc::VideoStream::VideoStream

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 33 · prototype

```
webrtc::VideoStream::VideoStream(const VideoStream & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052746"></a>

## webrtc::VideoStream::ToString

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 34 · prototype

```
std::string webrtc::VideoStream::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052747"></a>

## webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillEncoderSpecificSettings

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 98 · prototype

```
void webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillEncoderSpecificSettings(VideoCodec * codec_struct) const
```

Комментарий исходника

```
TODO(pbos): Remove FillEncoderSpecificSettings as soon as VideoCodec is
not in use and encoder implementations ask for codec-specific structs
directly.
```

<a id="sym-2052748"></a>

## webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillVideoCodecVp8

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 100 · prototype

```
void webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillVideoCodecVp8(VideoCodecVP8 * vp8_settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052749"></a>

## webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillVideoCodecVp9

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 101 · prototype

```
void webrtc::VideoEncoderConfig::EncoderSpecificSettings::FillVideoCodecVp9(VideoCodecVP9 * vp9_settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052750"></a>

## webrtc::VideoEncoderConfig::EncoderSpecificSettings::~EncoderSpecificSettings

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 104 · function

```
webrtc::VideoEncoderConfig::EncoderSpecificSettings::~EncoderSpecificSettings()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-2052751"></a>

## webrtc::VideoEncoderConfig::Vp8EncoderSpecificSettings::Vp8EncoderSpecificSettings

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 110 · prototype

```
webrtc::VideoEncoderConfig::Vp8EncoderSpecificSettings::Vp8EncoderSpecificSettings(const VideoCodecVP8 & specifics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052752"></a>

## webrtc::VideoEncoderConfig::Vp8EncoderSpecificSettings::FillVideoCodecVp8

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 111 · prototype

```
void webrtc::VideoEncoderConfig::Vp8EncoderSpecificSettings::FillVideoCodecVp8(VideoCodecVP8 * vp8_settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052753"></a>

## webrtc::VideoEncoderConfig::Vp9EncoderSpecificSettings::Vp9EncoderSpecificSettings

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 119 · prototype

```
webrtc::VideoEncoderConfig::Vp9EncoderSpecificSettings::Vp9EncoderSpecificSettings(const VideoCodecVP9 & specifics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052754"></a>

## webrtc::VideoEncoderConfig::Vp9EncoderSpecificSettings::FillVideoCodecVp9

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 120 · prototype

```
void webrtc::VideoEncoderConfig::Vp9EncoderSpecificSettings::FillVideoCodecVp9(VideoCodecVP9 * vp9_settings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052755"></a>

## webrtc::VideoEncoderConfig::VideoStreamFactoryInterface::CreateEncoderStreams

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 137 · prototype

```
std::vector<VideoStream> webrtc::VideoEncoderConfig::VideoStreamFactoryInterface::CreateEncoderStreams(int frame_width,int frame_height,const VideoEncoderConfig & encoder_config)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052756"></a>

## webrtc::VideoEncoderConfig::VideoStreamFactoryInterface::~VideoStreamFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 143 · function

```
webrtc::VideoEncoderConfig::VideoStreamFactoryInterface::~VideoStreamFactoryInterface()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-2052757"></a>

## webrtc::VideoEncoderConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 146 · prototype

```
VideoEncoderConfig & webrtc::VideoEncoderConfig::operator =(VideoEncoderConfig &&)
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2052758"></a>

## webrtc::VideoEncoderConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 147 · prototype

```
VideoEncoderConfig & webrtc::VideoEncoderConfig::operator =(const VideoEncoderConfig &)
```

Явное объявление · строки 147–147

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052759"></a>

## webrtc::VideoEncoderConfig::Copy

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 150 · function

```
VideoEncoderConfig webrtc::VideoEncoderConfig::Copy() const
```

Возвращает результат VideoEncoderConfig с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает VideoEncoderConfig(*this)
```

<a id="sym-2052760"></a>

## webrtc::VideoEncoderConfig::VideoEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 152 · prototype

```
webrtc::VideoEncoderConfig::VideoEncoderConfig()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 150](symbols-2053.md#sym-2052759)

<a id="sym-2052761"></a>

## webrtc::VideoEncoderConfig::VideoEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 153 · prototype

```
webrtc::VideoEncoderConfig::VideoEncoderConfig(VideoEncoderConfig &&)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 150](symbols-2053.md#sym-2052759)

<a id="sym-2052762"></a>

## webrtc::VideoEncoderConfig::~VideoEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 154 · prototype

```
webrtc::VideoEncoderConfig::~VideoEncoderConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052763"></a>

## webrtc::VideoEncoderConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 155 · prototype

```
std::string webrtc::VideoEncoderConfig::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052764"></a>

## webrtc::VideoEncoderConfig::VideoEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/video/config/video_encoder_config.h, строка 203 · prototype

```
webrtc::VideoEncoderConfig::VideoEncoderConfig(const VideoEncoderConfig &)
```

Употребления имени в той же области · [строка 150](symbols-2053.md#sym-2052759)

Комментарий исходника

```
Access to the copy constructor is private to force use of the Copy()
method for those exceptional cases where we do use it.
```

<a id="sym-2052765"></a>

## webrtc::DecodeSynchronizer::DecodeSynchronizer

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 58 · prototype

```
webrtc::DecodeSynchronizer::DecodeSynchronizer(Clock * clock,Metronome * metronome,TaskQueueBase * worker_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052766"></a>

## webrtc::DecodeSynchronizer::~DecodeSynchronizer

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 61 · prototype

```
webrtc::DecodeSynchronizer::~DecodeSynchronizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052767"></a>

## webrtc::DecodeSynchronizer::DecodeSynchronizer

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 62 · prototype

```
webrtc::DecodeSynchronizer::DecodeSynchronizer(const DecodeSynchronizer &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052768"></a>

## webrtc::DecodeSynchronizer::operator =

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 63 · prototype

```
DecodeSynchronizer & webrtc::DecodeSynchronizer::operator =(const DecodeSynchronizer &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052769"></a>

## webrtc::DecodeSynchronizer::CreateSynchronizedFrameScheduler

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 65 · prototype

```
std::unique_ptr<FrameDecodeScheduler> webrtc::DecodeSynchronizer::CreateSynchronizedFrameScheduler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052770"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 70 · prototype

```
webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame(uint32_t rtp_timestamp,FrameDecodeTiming::FrameSchedule schedule,FrameDecodeScheduler::FrameReleaseCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052771"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 75 · prototype

```
webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame(const ScheduledFrame &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052772"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 76 · prototype

```
ScheduledFrame & webrtc::DecodeSynchronizer::ScheduledFrame::operator =(const ScheduledFrame &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052773"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 77 · prototype

```
webrtc::DecodeSynchronizer::ScheduledFrame::ScheduledFrame(ScheduledFrame &&)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052774"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 78 · prototype

```
ScheduledFrame & webrtc::DecodeSynchronizer::ScheduledFrame::operator =(ScheduledFrame &&)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2052775"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::RunFrameReleaseCallback

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 81 · prototype

```
void webrtc::DecodeSynchronizer::ScheduledFrame::RunFrameReleaseCallback()
```

Комментарий исходника

```
Executes `callback_`.
```

<a id="sym-2052776"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 83 · function

```
uint32_t webrtc::DecodeSynchronizer::ScheduledFrame::rtp_timestamp() const
```

AST · строки 83–83

```
83 Возвращает rtp_timestamp_
```

<a id="sym-2052777"></a>

## webrtc::DecodeSynchronizer::ScheduledFrame::LatestDecodeTime

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 84 · prototype

```
Timestamp webrtc::DecodeSynchronizer::ScheduledFrame::LatestDecodeTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052778"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::SynchronizedFrameDecodeScheduler

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 94 · prototype

```
webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::SynchronizedFrameDecodeScheduler(DecodeSynchronizer * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052779"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ReleaseNextFrame

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 99 · prototype

```
ScheduledFrame webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ReleaseNextFrame()
```

Комментарий исходника

```
Releases the outstanding frame for decoding. This invalidates
`next_frame_`. There must be a frame scheduled.
```

<a id="sym-2052780"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::LatestDecodeTime

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 103 · prototype

```
Timestamp webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::LatestDecodeTime()
```

Комментарий исходника

```
Returns `next_frame_.schedule.max_decode_time`. There must be a frame
scheduled when this is called.
```

<a id="sym-2052781"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ScheduledRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 106 · prototype

```
absl::optional<uint32_t> webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ScheduledRtpTimestamp()
```

Комментарий исходника

```
FrameDecodeScheduler implementation.
```

<a id="sym-2052782"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ScheduleFrame

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 107 · prototype

```
void webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::ScheduleFrame(uint32_t rtp,FrameDecodeTiming::FrameSchedule schedule,FrameReleaseCallback cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052783"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::CancelOutstanding

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 110 · prototype

```
void webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::CancelOutstanding()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052784"></a>

## webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::Stop

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 111 · prototype

```
void webrtc::DecodeSynchronizer::SynchronizedFrameDecodeScheduler::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052785"></a>

## webrtc::DecodeSynchronizer::OnFrameScheduled

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 119 · prototype

```
void webrtc::DecodeSynchronizer::OnFrameScheduled(SynchronizedFrameDecodeScheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052786"></a>

## webrtc::DecodeSynchronizer::RemoveFrameScheduler

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 120 · prototype

```
void webrtc::DecodeSynchronizer::RemoveFrameScheduler(SynchronizedFrameDecodeScheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052787"></a>

## webrtc::DecodeSynchronizer::ScheduleNextTick

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 122 · prototype

```
void webrtc::DecodeSynchronizer::ScheduleNextTick()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052788"></a>

## webrtc::DecodeSynchronizer::OnTick

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 123 · prototype

```
void webrtc::DecodeSynchronizer::OnTick()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052789"></a>

## webrtc::DecodeSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/decode_synchronizer.h, строка 131 · prototype

```
std::set<SynchronizedFrameDecodeScheduler * > schedulers_ webrtc::DecodeSynchronizer::RTC_GUARDED_BY(worker_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052790"></a>

## webrtc::EncoderBitrateAdjuster::EncoderBitrateAdjuster

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 37 · prototype

```
webrtc::EncoderBitrateAdjuster::EncoderBitrateAdjuster(const VideoCodec & codec_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052791"></a>

## webrtc::EncoderBitrateAdjuster::~EncoderBitrateAdjuster

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 38 · prototype

```
webrtc::EncoderBitrateAdjuster::~EncoderBitrateAdjuster()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052792"></a>

## webrtc::EncoderBitrateAdjuster::AdjustRateAllocation

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 42 · prototype

```
VideoBitrateAllocation webrtc::EncoderBitrateAdjuster::AdjustRateAllocation(const VideoEncoder::RateControlParameters & rates)
```

Комментарий исходника

```
Adjusts the given rate allocation to make it paceable within the target
rates.
```

<a id="sym-2052793"></a>

## webrtc::EncoderBitrateAdjuster::OnEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 47 · prototype

```
void webrtc::EncoderBitrateAdjuster::OnEncoderInfo(const VideoEncoder::EncoderInfo & encoder_info)
```

Комментарий исходника

```
Updated overuse detectors with data about the encoder, specifically about
the temporal layer frame rate allocation.
```

<a id="sym-2052794"></a>

## webrtc::EncoderBitrateAdjuster::OnEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 50 · prototype

```
void webrtc::EncoderBitrateAdjuster::OnEncodedFrame(DataSize size,int spatial_index,int temporal_index)
```

Комментарий исходника

```
Updates the overuse detectors according to the encoded image size.
```

<a id="sym-2052795"></a>

## webrtc::EncoderBitrateAdjuster::Reset

Source/ThirdParty/WebRTC/5414/Include/video/encoder_bitrate_adjuster.h, строка 52 · prototype

```
void webrtc::EncoderBitrateAdjuster::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052796"></a>

## webrtc::EncoderOvershootDetector::EncoderOvershootDetector

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 23 · prototype

```
webrtc::EncoderOvershootDetector::EncoderOvershootDetector(int64_t window_size_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052797"></a>

## webrtc::EncoderOvershootDetector::~EncoderOvershootDetector

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 24 · prototype

```
webrtc::EncoderOvershootDetector::~EncoderOvershootDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052798"></a>

## webrtc::EncoderOvershootDetector::SetTargetRate

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 26 · prototype

```
void webrtc::EncoderOvershootDetector::SetTargetRate(DataRate target_bitrate,double target_framerate_fps,int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052799"></a>

## webrtc::EncoderOvershootDetector::OnEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 30 · prototype

```
void webrtc::EncoderOvershootDetector::OnEncodedFrame(size_t bytes,int64_t time_ms)
```

Комментарий исходника

```
A frame has been encoded or dropped. `bytes` == 0 indicates a drop.
```

<a id="sym-2052800"></a>

## webrtc::EncoderOvershootDetector::GetNetworkRateUtilizationFactor

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 34 · prototype

```
absl::optional<double> webrtc::EncoderOvershootDetector::GetNetworkRateUtilizationFactor(int64_t time_ms)
```

Комментарий исходника

```
This utilization factor reaches 1.0 only if the encoder produces encoded
frame in such a way that they can be sent onto the network at
`target_bitrate` without building growing queues.
```

<a id="sym-2052801"></a>

## webrtc::EncoderOvershootDetector::GetMediaRateUtilizationFactor

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 38 · prototype

```
absl::optional<double> webrtc::EncoderOvershootDetector::GetMediaRateUtilizationFactor(int64_t time_ms)
```

Комментарий исходника

```
This utilization factor is based just on actual encoded frame sizes in
relation to ideal sizes. An undershoot may be compensated by an
overshoot so that the average over time is close to `target_bitrate`.
```

<a id="sym-2052802"></a>

## webrtc::EncoderOvershootDetector::Reset

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 39 · prototype

```
void webrtc::EncoderOvershootDetector::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052803"></a>

## webrtc::EncoderOvershootDetector::IdealFrameSizeBits

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 42 · prototype

```
int64_t webrtc::EncoderOvershootDetector::IdealFrameSizeBits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052804"></a>

## webrtc::EncoderOvershootDetector::LeakBits

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 43 · prototype

```
void webrtc::EncoderOvershootDetector::LeakBits(int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052805"></a>

## webrtc::EncoderOvershootDetector::CullOldUpdates

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 44 · prototype

```
void webrtc::EncoderOvershootDetector::CullOldUpdates(int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052806"></a>

## webrtc::EncoderOvershootDetector::HandleEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 47 · prototype

```
double webrtc::EncoderOvershootDetector::HandleEncodedFrame(size_t frame_size_bits,int64_t ideal_frame_size_bits,int64_t time_ms,int64_t * buffer_level_bits) const
```

Комментарий исходника

```
Updates provided buffer and checks if overuse ensues, returns
the calculated utilization factor for this frame.
```

<a id="sym-2052807"></a>

## webrtc::EncoderOvershootDetector::BitrateUpdate::BitrateUpdate

Source/ThirdParty/WebRTC/5414/Include/video/encoder_overshoot_detector.h, строка 55 · function

```
webrtc::EncoderOvershootDetector::BitrateUpdate::BitrateUpdate(double network_utilization_factor,double media_utilization_factor,int64_t update_time_ms)
```

AST · строки 55–60

```
58 Инициализирует — : network_utilization_factor(network_utilization_factor), media_utilization_factor(media_utilization_factor), update_time_ms(update_time_ms)
60 Пустое тело функции.
```

<a id="sym-2052808"></a>

## webrtc::EncoderRtcpFeedback::EncoderRtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/video/encoder_rtcp_feedback.h, строка 34 · prototype

```
webrtc::EncoderRtcpFeedback::EncoderRtcpFeedback(Clock * clock,const std::vector<uint32_t> & ssrcs,VideoStreamEncoderInterface * encoder,std::function<std::vector<RtpSequenceNumberMap::Info> (uint32_t ssrc,const std::vector<uint16_t> & seq_nums)> get_packet_infos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052809"></a>

## webrtc::EncoderRtcpFeedback::~EncoderRtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/video/encoder_rtcp_feedback.h, строка 41 · prototype

```
webrtc::EncoderRtcpFeedback::~EncoderRtcpFeedback()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052810"></a>

## webrtc::EncoderRtcpFeedback::OnReceivedIntraFrameRequest

Source/ThirdParty/WebRTC/5414/Include/video/encoder_rtcp_feedback.h, строка 43 · prototype

```
void webrtc::EncoderRtcpFeedback::OnReceivedIntraFrameRequest(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052811"></a>

## webrtc::EncoderRtcpFeedback::OnReceivedLossNotification

Source/ThirdParty/WebRTC/5414/Include/video/encoder_rtcp_feedback.h, строка 46 · prototype

```
void webrtc::EncoderRtcpFeedback::OnReceivedLossNotification(uint32_t ssrc,uint16_t seq_num_of_last_decodable,uint16_t seq_num_of_last_received,bool decodability_flag)
```

Комментарий исходника

```
Implements RtcpLossNotificationObserver.
```

<a id="sym-2052812"></a>

## webrtc::EncoderRtcpFeedback::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/encoder_rtcp_feedback.h, строка 62 · prototype

```
Timestamp time_last_packet_delivery_queue_ webrtc::EncoderRtcpFeedback::RTC_GUARDED_BY(packet_delivery_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052813"></a>

## webrtc::MultiStreamTester::MultiStreamTester

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 38 · prototype

```
webrtc::MultiStreamTester::MultiStreamTester()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052814"></a>

## webrtc::MultiStreamTester::~MultiStreamTester

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 40 · prototype

```
webrtc::MultiStreamTester::~MultiStreamTester()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052815"></a>

## webrtc::MultiStreamTester::RunTest

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 42 · prototype

```
void webrtc::MultiStreamTester::RunTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052816"></a>

## webrtc::MultiStreamTester::Wait

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 45 · prototype

```
void webrtc::MultiStreamTester::Wait()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052817"></a>

## webrtc::MultiStreamTester::UpdateSendConfig

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 49 · prototype

```
void webrtc::MultiStreamTester::UpdateSendConfig(size_t stream_index,VideoSendStream::Config * send_config,VideoEncoderConfig * encoder_config,test::FrameGeneratorCapturer ** frame_generator)
```

Комментарий исходника

```
Note: frame_generator is a point-to-pointer, since the actual instance
hasn't been created at the time of this call. Only when packets/frames
start flowing should this be dereferenced.
```

<a id="sym-2052818"></a>

## webrtc::MultiStreamTester::UpdateReceiveConfig

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 53 · prototype

```
void webrtc::MultiStreamTester::UpdateReceiveConfig(size_t stream_index,VideoReceiveStreamInterface::Config * receive_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052819"></a>

## webrtc::MultiStreamTester::CreateSendTransport

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 56 · prototype

```
std::unique_ptr<test::DirectTransport> webrtc::MultiStreamTester::CreateSendTransport(TaskQueueBase * task_queue,Call * sender_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052820"></a>

## webrtc::MultiStreamTester::CreateReceiveTransport

Source/ThirdParty/WebRTC/5414/Include/video/end_to_end_tests/multi_stream_tester.h, строка 59 · prototype

```
std::unique_ptr<test::DirectTransport> webrtc::MultiStreamTester::CreateReceiveTransport(TaskQueueBase * task_queue,Call * receiver_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052821"></a>

## webrtc::FrameCadenceAdapterInterface::Callback::~Callback

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 56 · prototype

```
webrtc::FrameCadenceAdapterInterface::Callback::~Callback()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052822"></a>

## webrtc::FrameCadenceAdapterInterface::Callback::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 69 · prototype

```
void webrtc::FrameCadenceAdapterInterface::Callback::OnFrame(Timestamp post_time,int frames_scheduled_for_processing,const VideoFrame & frame)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052823"></a>

## webrtc::FrameCadenceAdapterInterface::Callback::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 74 · prototype

```
void webrtc::FrameCadenceAdapterInterface::Callback::OnDiscardedFrame()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052824"></a>

## webrtc::FrameCadenceAdapterInterface::Callback::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 77 · prototype

```
void webrtc::FrameCadenceAdapterInterface::Callback::RequestRefreshFrame()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052825"></a>

## webrtc::FrameCadenceAdapterInterface::Create

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 84 · prototype

```
std::unique_ptr<FrameCadenceAdapterInterface> webrtc::FrameCadenceAdapterInterface::Create(Clock * clock,TaskQueueBase * queue,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Factory function creating a production instance. Deletion of the returned
instance needs to happen on the same sequence that Create() was called on.
Frames arriving in FrameCadenceAdapterInterface::OnFrame are posted to
Callback::OnFrame on the |queue|.
```

<a id="sym-2052826"></a>

## webrtc::FrameCadenceAdapterInterface::Initialize

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 90 · prototype

```
void webrtc::FrameCadenceAdapterInterface::Initialize(Callback * callback)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052827"></a>

## webrtc::FrameCadenceAdapterInterface::SetZeroHertzModeEnabled

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 95 · prototype

```
void webrtc::FrameCadenceAdapterInterface::SetZeroHertzModeEnabled(absl::optional<ZeroHertzModeParams> params)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052828"></a>

## webrtc::FrameCadenceAdapterInterface::GetInputFrameRateFps

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 100 · prototype

```
absl::optional<uint32_t> webrtc::FrameCadenceAdapterInterface::GetInputFrameRateFps()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052829"></a>

## webrtc::FrameCadenceAdapterInterface::UpdateFrameRate

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 104 · prototype

```
void webrtc::FrameCadenceAdapterInterface::UpdateFrameRate()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052830"></a>

## webrtc::FrameCadenceAdapterInterface::UpdateLayerQualityConvergence

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 109 · prototype

```
void webrtc::FrameCadenceAdapterInterface::UpdateLayerQualityConvergence(size_t spatial_index,bool converged)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052831"></a>

## webrtc::FrameCadenceAdapterInterface::UpdateLayerStatus

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 113 · prototype

```
void webrtc::FrameCadenceAdapterInterface::UpdateLayerStatus(size_t spatial_index,bool enabled)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052832"></a>

## webrtc::FrameCadenceAdapterInterface::ProcessKeyFrameRequest

Source/ThirdParty/WebRTC/5414/Include/video/frame_cadence_adapter.h, строка 117 · prototype

```
void webrtc::FrameCadenceAdapterInterface::ProcessKeyFrameRequest()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052833"></a>

## webrtc::FrameDecodeScheduler::~FrameDecodeScheduler

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_scheduler.h, строка 30 · prototype

```
webrtc::FrameDecodeScheduler::~FrameDecodeScheduler()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052834"></a>

## webrtc::FrameDecodeScheduler::ScheduledRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_scheduler.h, строка 34 · prototype

```
absl::optional<uint32_t> webrtc::FrameDecodeScheduler::ScheduledRtpTimestamp()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052835"></a>

## webrtc::FrameDecodeScheduler::ScheduleFrame

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_scheduler.h, строка 39 · prototype

```
void webrtc::FrameDecodeScheduler::ScheduleFrame(uint32_t rtp,FrameDecodeTiming::FrameSchedule schedule,FrameReleaseCallback callback)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052836"></a>

## webrtc::FrameDecodeScheduler::CancelOutstanding

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_scheduler.h, строка 44 · prototype

```
void webrtc::FrameDecodeScheduler::CancelOutstanding()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052837"></a>

## webrtc::FrameDecodeScheduler::Stop

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_scheduler.h, строка 47 · prototype

```
void webrtc::FrameDecodeScheduler::Stop()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052838"></a>

## webrtc::FrameDecodeTiming::FrameDecodeTiming

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_timing.h, строка 27 · prototype

```
webrtc::FrameDecodeTiming::FrameDecodeTiming(Clock * clock,webrtc::VCMTiming const * timing)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052839"></a>

## webrtc::FrameDecodeTiming::~FrameDecodeTiming

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_timing.h, строка 28 · prototype

```
webrtc::FrameDecodeTiming::~FrameDecodeTiming()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052840"></a>

## webrtc::FrameDecodeTiming::FrameDecodeTiming

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_timing.h, строка 29 · prototype

```
webrtc::FrameDecodeTiming::FrameDecodeTiming(const FrameDecodeTiming &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052841"></a>

## webrtc::FrameDecodeTiming::operator =

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_timing.h, строка 30 · prototype

```
FrameDecodeTiming & webrtc::FrameDecodeTiming::operator =(const FrameDecodeTiming &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2052842"></a>

## webrtc::FrameDecodeTiming::OnFrameBufferUpdated

Source/ThirdParty/WebRTC/5414/Include/video/frame_decode_timing.h, строка 41 · prototype

```
absl::optional<FrameSchedule> webrtc::FrameDecodeTiming::OnFrameBufferUpdated(uint32_t next_temporal_unit_rtp,uint32_t last_temporal_unit_rtp,TimeDelta max_wait_for_frame,bool too_many_frames_queued)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052843"></a>

## webrtc::CreateFrameDumpingDecoderWrapper

Source/ThirdParty/WebRTC/5414/Include/video/frame_dumping_decoder.h, строка 22 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::CreateFrameDumpingDecoderWrapper(std::unique_ptr<VideoDecoder> decoder,FileWrapper file)
```

Комментарий исходника

```
Creates a decoder wrapper that writes the encoded frames to an IVF file.
```

<a id="sym-2052844"></a>

## webrtc::FrameEncodeMetadataWriter::FrameEncodeMetadataWriter

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 28 · prototype

```
webrtc::FrameEncodeMetadataWriter::FrameEncodeMetadataWriter(EncodedImageCallback * frame_drop_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052845"></a>

## webrtc::FrameEncodeMetadataWriter::~FrameEncodeMetadataWriter

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 29 · prototype

```
webrtc::FrameEncodeMetadataWriter::~FrameEncodeMetadataWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052846"></a>

## webrtc::FrameEncodeMetadataWriter::OnEncoderInit

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 31 · prototype

```
void webrtc::FrameEncodeMetadataWriter::OnEncoderInit(const VideoCodec & codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052847"></a>

## webrtc::FrameEncodeMetadataWriter::OnSetRates

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 32 · prototype

```
void webrtc::FrameEncodeMetadataWriter::OnSetRates(const VideoBitrateAllocation & bitrate_allocation,uint32_t framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052848"></a>

## webrtc::FrameEncodeMetadataWriter::OnEncodeStarted

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 35 · prototype

```
void webrtc::FrameEncodeMetadataWriter::OnEncodeStarted(const VideoFrame & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052849"></a>

## webrtc::FrameEncodeMetadataWriter::FillTimingInfo

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 37 · prototype

```
void webrtc::FrameEncodeMetadataWriter::FillTimingInfo(size_t simulcast_svc_idx,EncodedImage * encoded_image)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052850"></a>

## webrtc::FrameEncodeMetadataWriter::UpdateBitstream

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 39 · prototype

```
void webrtc::FrameEncodeMetadataWriter::UpdateBitstream(const CodecSpecificInfo * codec_specific_info,EncodedImage * encoded_image)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052851"></a>

## webrtc::FrameEncodeMetadataWriter::Reset

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 42 · prototype

```
void webrtc::FrameEncodeMetadataWriter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052852"></a>

## webrtc::FrameEncodeMetadataWriter::ExtractEncodeStartTimeAndFillMetadata

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 47 · prototype

```
absl::optional<int64_t> webrtc::FrameEncodeMetadataWriter::ExtractEncodeStartTimeAndFillMetadata(size_t simulcast_svc_idx,EncodedImage * encoded_image)
```

Комментарий исходника

```
For non-internal-source encoders, returns encode started time and fixes
capture timestamp for the frame, if corrupted by the encoder.
```

<a id="sym-2052853"></a>

## webrtc::FrameEncodeMetadataWriter::TimingFramesLayerInfo::TimingFramesLayerInfo

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 61 · prototype

```
webrtc::FrameEncodeMetadataWriter::TimingFramesLayerInfo::TimingFramesLayerInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052854"></a>

## webrtc::FrameEncodeMetadataWriter::TimingFramesLayerInfo::~TimingFramesLayerInfo

Source/ThirdParty/WebRTC/5414/Include/video/frame_encode_metadata_writer.h, строка 62 · prototype

```
webrtc::FrameEncodeMetadataWriter::TimingFramesLayerInfo::~TimingFramesLayerInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052855"></a>

## webrtc::QualityLimitationReasonTracker::QualityLimitationReasonTracker

Source/ThirdParty/WebRTC/5414/Include/video/quality_limitation_reason_tracker.h, строка 38 · prototype

```
webrtc::QualityLimitationReasonTracker::QualityLimitationReasonTracker(Clock * clock)
```

Комментарий исходника

```
The caller is responsible for making sure `clock` outlives the tracker.
```

<a id="sym-2052856"></a>

## webrtc::QualityLimitationReasonTracker::current_reason

Source/ThirdParty/WebRTC/5414/Include/video/quality_limitation_reason_tracker.h, строка 41 · prototype

```
QualityLimitationReason webrtc::QualityLimitationReasonTracker::current_reason() const
```

Комментарий исходника

```
The current reason defaults to QualityLimitationReason::kNone.
```

<a id="sym-2052857"></a>

## webrtc::QualityLimitationReasonTracker::SetReason

Source/ThirdParty/WebRTC/5414/Include/video/quality_limitation_reason_tracker.h, строка 42 · prototype

```
void webrtc::QualityLimitationReasonTracker::SetReason(QualityLimitationReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052858"></a>

## webrtc::QualityLimitationReasonTracker::DurationsMs

Source/ThirdParty/WebRTC/5414/Include/video/quality_limitation_reason_tracker.h, строка 43 · prototype

```
std::map<QualityLimitationReason,int64_t> webrtc::QualityLimitationReasonTracker::DurationsMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052859"></a>

## webrtc::QualityThreshold::QualityThreshold

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 24 · prototype

```
webrtc::QualityThreshold::QualityThreshold(int low_threshold,int high_threshold,float fraction,int max_measurements)
```

Комментарий исходника

```
Both thresholds are inclusive, i.e. measurement >= high signifies a high
state, while measurement <= low signifies a low state.
```

<a id="sym-2052860"></a>

## webrtc::QualityThreshold::~QualityThreshold

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 28 · prototype

```
webrtc::QualityThreshold::~QualityThreshold()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052861"></a>

## webrtc::QualityThreshold::AddMeasurement

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 30 · prototype

```
void webrtc::QualityThreshold::AddMeasurement(int measurement)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052862"></a>

## webrtc::QualityThreshold::IsHigh

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 31 · prototype

```
absl::optional<bool> webrtc::QualityThreshold::IsHigh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052863"></a>

## webrtc::QualityThreshold::CalculateVariance

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 32 · prototype

```
absl::optional<double> webrtc::QualityThreshold::CalculateVariance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052864"></a>

## webrtc::QualityThreshold::FractionHigh

Source/ThirdParty/WebRTC/5414/Include/video/quality_threshold.h, строка 33 · prototype

```
absl::optional<double> webrtc::QualityThreshold::FractionHigh(int min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052865"></a>

## webrtc::internal::ReceiveStatisticsProxy::ReceiveStatisticsProxy

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 52 · prototype

```
webrtc::internal::ReceiveStatisticsProxy::ReceiveStatisticsProxy(uint32_t remote_ssrc,Clock * clock,TaskQueueBase * worker_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052866"></a>

## webrtc::internal::ReceiveStatisticsProxy::GetStats

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 57 · prototype

```
VideoReceiveStreamInterface::Stats webrtc::internal::ReceiveStatisticsProxy::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052867"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 59 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnDecodedFrame(const VideoFrame & frame,absl::optional<uint8_t> qp,TimeDelta decode_time,VideoContentType content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052868"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 67 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnDecodedFrame(const VideoFrameMetaData & frame_meta,absl::optional<uint8_t> qp,TimeDelta decode_time,TimeDelta processing_delay,TimeDelta assembly_time,VideoContentType content_type)
```

Комментарий исходника

```
Called asyncronously on the worker thread as a result of a call to the
above OnDecodedFrame method, which is called back on the thread where
the actual decoding happens.
```

<a id="sym-2052869"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnSyncOffsetUpdated

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 74 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnSyncOffsetUpdated(int64_t video_playout_ntp_ms,int64_t sync_offset_ms,double estimated_freq_khz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052870"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnRenderedFrame

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 77 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnRenderedFrame(const VideoFrameMetaData & frame_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052871"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnIncomingPayloadType

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 78 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnIncomingPayloadType(int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052872"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 79 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnDecoderInfo(const VideoDecoder::DecoderInfo & decoder_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052873"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnPreDecode

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 81 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnPreDecode(VideoCodecType codec_type,int qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052874"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnUniqueFramesCounted

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 83 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnUniqueFramesCounted(int num_unique_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052875"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnStreamInactive

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 86 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnStreamInactive()
```

Комментарий исходника

```
Indicates video stream has been paused (no incoming packets).
```

<a id="sym-2052876"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnCompleteFrame

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 89 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnCompleteFrame(bool is_keyframe,size_t size_bytes,VideoContentType content_type)
```

Комментарий исходника

```
Overrides VCMReceiveStatisticsCallback.
```

<a id="sym-2052877"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 92 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnDroppedFrames(uint32_t frames_dropped)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052878"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnFrameBufferTimingsUpdated

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 93 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnFrameBufferTimingsUpdated(int max_decode_ms,int current_delay_ms,int target_delay_ms,int jitter_buffer_ms,int min_playout_delay_ms,int render_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052879"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnTimingFrameInfoUpdated

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 100 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnTimingFrameInfoUpdated(const TimingFrameInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052880"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnCname

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 103 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnCname(uint32_t ssrc,absl::string_view cname)
```

Комментарий исходника

```
Overrides RtcpCnameCallback.
```

<a id="sym-2052881"></a>

## webrtc::internal::ReceiveStatisticsProxy::RtcpPacketTypesCounterUpdated

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 106 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::RtcpPacketTypesCounterUpdated(uint32_t ssrc,const RtcpPacketTypeCounter & packet_counter)
```

Комментарий исходника

```
Overrides RtcpPacketTypeCounterObserver.
```

<a id="sym-2052882"></a>

## webrtc::internal::ReceiveStatisticsProxy::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 110 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::OnRttUpdate(int64_t avg_rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052883"></a>

## webrtc::internal::ReceiveStatisticsProxy::DecoderThreadStarting

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 114 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::DecoderThreadStarting()
```

Комментарий исходника

```
Notification methods that are used to check our internal state and validate
threading assumptions. These are called by VideoReceiveStreamInterface.
```

<a id="sym-2052884"></a>

## webrtc::internal::ReceiveStatisticsProxy::DecoderThreadStopped

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 115 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::DecoderThreadStopped()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052885"></a>

## webrtc::internal::ReceiveStatisticsProxy::UpdateHistograms

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 119 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::UpdateHistograms(absl::optional<int> fraction_lost,const StreamDataCounters & rtp_stats,const StreamDataCounters * rtx_stats)
```

Комментарий исходника

```
Produce histograms. Must be called after DecoderThreadStopped(), typically
at the end of the call.
```

<a id="sym-2052886"></a>

## webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::ContentSpecificStats

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 129 · prototype

```
webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::ContentSpecificStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052887"></a>

## webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::~ContentSpecificStats

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 130 · prototype

```
webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::~ContentSpecificStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052888"></a>

## webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::Add

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 132 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::ContentSpecificStats::Add(const ContentSpecificStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052889"></a>

## webrtc::internal::ReceiveStatisticsProxy::QualitySample

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 145 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::QualitySample(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052890"></a>

## webrtc::internal::ReceiveStatisticsProxy::UpdateFramerate

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 148 · prototype

```
void webrtc::internal::ReceiveStatisticsProxy::UpdateFramerate(int64_t now_ms) const
```

Комментарий исходника

```
Removes info about old frames and then updates the framerate.
```

<a id="sym-2052891"></a>

## webrtc::internal::ReceiveStatisticsProxy::GetCurrentEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 150 · prototype

```
absl::optional<int64_t> webrtc::internal::ReceiveStatisticsProxy::GetCurrentEstimatedPlayoutNtpTimestampMs(int64_t now_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052892"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 156 · prototype

```
int64_t last_sample_time_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052893"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 158 · prototype

```
QualityThreshold fps_threshold_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052894"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 159 · prototype

```
QualityThreshold qp_threshold_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052895"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 160 · prototype

```
QualityThreshold variance_threshold_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052896"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 161 · prototype

```
rtc::SampleCounter qp_sample_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052897"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 162 · prototype

```
int num_bad_states_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052898"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 163 · prototype

```
int num_certain_states_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052899"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 166 · prototype

```
VideoReceiveStreamInterface::Stats stats_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052900"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 169 · prototype

```
RateStatistics decode_fps_estimator_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052901"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 170 · prototype

```
RateStatistics renders_fps_estimator_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052902"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 171 · prototype

```
rtc::RateTracker render_fps_tracker_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052903"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 172 · prototype

```
rtc::RateTracker render_pixel_tracker_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052904"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 173 · prototype

```
rtc::SampleCounter sync_offset_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052905"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 174 · prototype

```
rtc::SampleCounter decode_time_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052906"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 175 · prototype

```
rtc::SampleCounter jitter_buffer_delay_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052907"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 176 · prototype

```
rtc::SampleCounter target_delay_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052908"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 177 · prototype

```
rtc::SampleCounter current_delay_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052909"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 178 · prototype

```
rtc::SampleCounter delay_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052910"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 180 · prototype

```
std::unique_ptr<VideoQualityObserver> video_quality_observer_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052911"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 182 · prototype

```
rtc::MovingMaxCounter<int> interframe_delay_max_moving_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052912"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 184 · prototype

```
std::map<VideoContentType,ContentSpecificStats> content_specific_stats_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052913"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 185 · prototype

```
MaxCounter freq_offset_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052914"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 186 · prototype

```
QpCounters qp_counters_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052915"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 187 · prototype

```
int64_t avg_rtt_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052916"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 188 · prototype

```
std::map<int64_t,size_t> frame_window_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052917"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 190 · prototype

```
VideoCodecType last_codec_type_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052918"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 192 · prototype

```
absl::optional<int64_t> first_frame_received_time_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052919"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 194 · prototype

```
absl::optional<int64_t> first_decoded_frame_time_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052920"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 196 · prototype

```
absl::optional<int64_t> last_decoded_frame_time_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052921"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 197 · prototype

```
size_t num_delayed_frames_rendered_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052922"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 198 · prototype

```
int64_t sum_missed_render_deadline_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052923"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 202 · prototype

```
rtc::MovingMaxCounter<TimingFrameInfo> timing_frame_info_counter_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052924"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 203 · prototype

```
absl::optional<int> num_unique_frames_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052925"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 205 · prototype

```
absl::optional<int64_t> last_estimated_playout_ntp_timestamp_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052926"></a>

## webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/receive_statistics_proxy2.h, строка 207 · prototype

```
absl::optional<int64_t> last_estimated_playout_time_ms_ webrtc::internal::ReceiveStatisticsProxy::RTC_GUARDED_BY(main_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052927"></a>

## webrtc::IncomingVideoStream::IncomingVideoStream

Source/ThirdParty/WebRTC/5414/Include/video/render/incoming_video_stream.h, строка 29 · prototype

```
webrtc::IncomingVideoStream::IncomingVideoStream(TaskQueueFactory * task_queue_factory,int32_t delay_ms,rtc::VideoSinkInterface<VideoFrame> * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052928"></a>

## webrtc::IncomingVideoStream::OnFrame

Source/ThirdParty/WebRTC/5414/Include/video/render/incoming_video_stream.h, строка 35 · prototype

```
void webrtc::IncomingVideoStream::OnFrame(const VideoFrame & video_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052929"></a>

## webrtc::IncomingVideoStream::Dequeue

Source/ThirdParty/WebRTC/5414/Include/video/render/incoming_video_stream.h, строка 36 · prototype

```
void webrtc::IncomingVideoStream::Dequeue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052930"></a>

## webrtc::VideoRenderFrames::VideoRenderFrames

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 27 · prototype

```
webrtc::VideoRenderFrames::VideoRenderFrames(uint32_t render_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052931"></a>

## webrtc::VideoRenderFrames::VideoRenderFrames

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 28 · prototype

```
webrtc::VideoRenderFrames::VideoRenderFrames(const VideoRenderFrames &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2052932"></a>

## webrtc::VideoRenderFrames::~VideoRenderFrames

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 29 · prototype

```
webrtc::VideoRenderFrames::~VideoRenderFrames()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052933"></a>

## webrtc::VideoRenderFrames::AddFrame

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 32 · prototype

```
int32_t webrtc::VideoRenderFrames::AddFrame(VideoFrame && new_frame)
```

Комментарий исходника

```
Add a frame to the render queue
```

<a id="sym-2052934"></a>

## webrtc::VideoRenderFrames::FrameToRender

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 35 · prototype

```
absl::optional<VideoFrame> webrtc::VideoRenderFrames::FrameToRender()
```

Комментарий исходника

```
Get a frame for rendering, or false if it's not time to render.
```

<a id="sym-2052935"></a>

## webrtc::VideoRenderFrames::TimeToNextFrameRelease

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 38 · prototype

```
uint32_t webrtc::VideoRenderFrames::TimeToNextFrameRelease()
```

Комментарий исходника

```
Returns the number of ms to next frame to render
```

<a id="sym-2052936"></a>

## webrtc::VideoRenderFrames::HasPendingFrames

Source/ThirdParty/WebRTC/5414/Include/video/render/video_render_frames.h, строка 40 · prototype

```
bool webrtc::VideoRenderFrames::HasPendingFrames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052937"></a>

## webrtc::ReportBlockStats::ReportBlockStats

Source/ThirdParty/WebRTC/5414/Include/video/report_block_stats.h, строка 29 · prototype

```
webrtc::ReportBlockStats::ReportBlockStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052938"></a>

## webrtc::ReportBlockStats::~ReportBlockStats

Source/ThirdParty/WebRTC/5414/Include/video/report_block_stats.h, строка 30 · prototype

```
webrtc::ReportBlockStats::~ReportBlockStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052939"></a>

## webrtc::ReportBlockStats::Store

Source/ThirdParty/WebRTC/5414/Include/video/report_block_stats.h, строка 33 · prototype

```
void webrtc::ReportBlockStats::Store(uint32_t ssrc,int packets_lost,uint32_t extended_highest_sequence_number)
```

Комментарий исходника

```
Updates stats and stores report block.
```

<a id="sym-2052940"></a>

## webrtc::ReportBlockStats::FractionLostInPercent

Source/ThirdParty/WebRTC/5414/Include/video/report_block_stats.h, строка 39 · prototype

```
int webrtc::ReportBlockStats::FractionLostInPercent() const
```

Комментарий исходника

```
Returns the total fraction of lost packets (or -1 if less than two report
blocks have been stored).
```

<a id="sym-2052941"></a>

## webrtc::internal::RtpStreamsSynchronizer::RtpStreamsSynchronizer

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 32 · prototype

```
webrtc::internal::RtpStreamsSynchronizer::RtpStreamsSynchronizer(TaskQueueBase * main_queue,Syncable * syncable_video)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052942"></a>

## webrtc::internal::RtpStreamsSynchronizer::~RtpStreamsSynchronizer

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 33 · prototype

```
webrtc::internal::RtpStreamsSynchronizer::~RtpStreamsSynchronizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052943"></a>

## webrtc::internal::RtpStreamsSynchronizer::ConfigureSync

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 35 · prototype

```
void webrtc::internal::RtpStreamsSynchronizer::ConfigureSync(Syncable * syncable_audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052944"></a>

## webrtc::internal::RtpStreamsSynchronizer::GetStreamSyncOffsetInMs

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 42 · prototype

```
bool webrtc::internal::RtpStreamsSynchronizer::GetStreamSyncOffsetInMs(uint32_t rtp_timestamp,int64_t render_time_ms,int64_t * video_playout_ntp_ms,int64_t * stream_offset_ms,double * estimated_freq_khz) const
```

Комментарий исходника

```
Gets the estimated playout NTP timestamp for the video frame with
`rtp_timestamp` and the sync offset between the current played out audio
frame and the video frame. Returns true on success, false otherwise.
The `estimated_freq_khz` is the frequency used in the RTP to NTP timestamp
conversion.
```

<a id="sym-2052945"></a>

## webrtc::internal::RtpStreamsSynchronizer::UpdateDelay

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 49 · prototype

```
void webrtc::internal::RtpStreamsSynchronizer::UpdateDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052946"></a>

## webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 62 · prototype

```
Syncable * syncable_audio_ webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052947"></a>

## webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 63 · prototype

```
std::unique_ptr<StreamSynchronization> sync_ webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052948"></a>

## webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 65 · prototype

```
StreamSynchronization::Measurements audio_measurement_ webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052949"></a>

## webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 67 · prototype

```
StreamSynchronization::Measurements video_measurement_ webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052950"></a>

## webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_streams_synchronizer2.h, строка 68 · prototype

```
RepeatingTaskHandle repeating_task_ webrtc::internal::RtpStreamsSynchronizer::RTC_GUARDED_BY(main_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2052951"></a>

## webrtc::RtpVideoStreamReceiver2::OnCompleteFrameCallback::~OnCompleteFrameCallback

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 76 · function

```
webrtc::RtpVideoStreamReceiver2::OnCompleteFrameCallback::~OnCompleteFrameCallback()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2052952"></a>

## webrtc::RtpVideoStreamReceiver2::OnCompleteFrameCallback::OnCompleteFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 77 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnCompleteFrameCallback::OnCompleteFrame(std::unique_ptr<EncodedFrame> frame)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2052953"></a>

## webrtc::RtpVideoStreamReceiver2::RtpVideoStreamReceiver2

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 80 · prototype

```
webrtc::RtpVideoStreamReceiver2::RtpVideoStreamReceiver2(TaskQueueBase * current_queue,Clock * clock,Transport * transport,RtcpRttStats * rtt_stats,PacketRouter * packet_router,const VideoReceiveStreamInterface::Config * config,ReceiveStatistics * rtp_receive_statistics,RtcpPacketTypeCounterObserver * rtcp_packet_type_counter_observer,RtcpCnameCallback * rtcp_cname_callback,NackPeriodicProcessor * nack_periodic_processor,OnCompleteFrameCallback * complete_frame_callback,rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor,rtc::scoped_refptr<FrameTransformerInterface> frame_transformer,const FieldTrialsView & field_trials,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052954"></a>

## webrtc::RtpVideoStreamReceiver2::AddReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 103 · prototype

```
void webrtc::RtpVideoStreamReceiver2::AddReceiveCodec(uint8_t payload_type,VideoCodecType video_codec,const std::map<std::string,std::string> & codec_params,bool raw_payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052955"></a>

## webrtc::RtpVideoStreamReceiver2::RemoveReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 107 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RemoveReceiveCodec(uint8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052956"></a>

## webrtc::RtpVideoStreamReceiver2::RemoveReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 110 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RemoveReceiveCodecs()
```

Комментарий исходника

```
Clears state for all receive codecs added via `AddReceiveCodec`.
```

<a id="sym-2052957"></a>

## webrtc::RtpVideoStreamReceiver2::StartReceive

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 112 · prototype

```
void webrtc::RtpVideoStreamReceiver2::StartReceive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052958"></a>

## webrtc::RtpVideoStreamReceiver2::StopReceive

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 113 · prototype

```
void webrtc::RtpVideoStreamReceiver2::StopReceive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052959"></a>

## webrtc::RtpVideoStreamReceiver2::GetSyncInfo

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 116 · prototype

```
absl::optional<Syncable::Info> webrtc::RtpVideoStreamReceiver2::GetSyncInfo() const
```

Комментарий исходника

```
Produces the transport-related timestamps; current_delay_ms is left unset.
```

<a id="sym-2052960"></a>

## webrtc::RtpVideoStreamReceiver2::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 118 · prototype

```
bool webrtc::RtpVideoStreamReceiver2::DeliverRtcp(const uint8_t * rtcp_packet,size_t rtcp_packet_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052961"></a>

## webrtc::RtpVideoStreamReceiver2::FrameContinuous

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 120 · prototype

```
void webrtc::RtpVideoStreamReceiver2::FrameContinuous(int64_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052962"></a>

## webrtc::RtpVideoStreamReceiver2::FrameDecoded

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 122 · prototype

```
void webrtc::RtpVideoStreamReceiver2::FrameDecoded(int64_t seq_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052963"></a>

## webrtc::RtpVideoStreamReceiver2::SignalNetworkState

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 124 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SignalNetworkState(NetworkState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052964"></a>

## webrtc::RtpVideoStreamReceiver2::GetUniqueFramesSeen

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 127 · function

```
int webrtc::RtpVideoStreamReceiver2::GetUniqueFramesSeen() const
```

AST · строки 127–130

```
128 Вызывает RTC_DCHECK_RUN_ON(&packet_sequence_checker_)
129 Возвращает frame_counter_.GetUniqueSeen()
```

<a id="sym-2052965"></a>

## webrtc::RtpVideoStreamReceiver2::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 133 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Implements RtpPacketSinkInterface.
```

<a id="sym-2052966"></a>

## webrtc::RtpVideoStreamReceiver2::OnReceivedPayloadData

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 136 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnReceivedPayloadData(rtc::CopyOnWriteBuffer codec_payload,const RtpPacketReceived & rtp_packet,const RTPVideoHeader & video)
```

Комментарий исходника

```
Public only for tests.
```

<a id="sym-2052967"></a>

## webrtc::RtpVideoStreamReceiver2::OnRecoveredPacket

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 141 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnRecoveredPacket(const uint8_t * packet,size_t packet_length)
```

Комментарий исходника

```
Implements RecoveredPacketReceiver.
```

<a id="sym-2052968"></a>

## webrtc::RtpVideoStreamReceiver2::RequestKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 144 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RequestKeyFrame()
```

Комментарий исходника

```
Send an RTCP keyframe request.
```

<a id="sym-2052969"></a>

## webrtc::RtpVideoStreamReceiver2::SendNack

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 147 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SendNack(const std::vector<uint16_t> & sequence_numbers,bool buffering_allowed)
```

Комментарий исходника

```
Implements NackSender.
```

<a id="sym-2052970"></a>

## webrtc::RtpVideoStreamReceiver2::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 151 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Комментарий исходника

```
Implements LossNotificationSender.
```

<a id="sym-2052971"></a>

## webrtc::RtpVideoStreamReceiver2::IsDecryptable

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 159 · prototype

```
bool webrtc::RtpVideoStreamReceiver2::IsDecryptable() const
```

Комментарий исходника

```
Returns true if a decryptor is attached and frames can be decrypted.
Updated by OnDecryptionStatusChangeCallback. Note this refers to Frame
Decryption not SRTP.
```

<a id="sym-2052972"></a>

## webrtc::RtpVideoStreamReceiver2::OnDecryptedFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 162 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnDecryptedFrame(std::unique_ptr<RtpFrameObject> frame)
```

Комментарий исходника

```
Implements OnDecryptedFrameCallback.
```

<a id="sym-2052973"></a>

## webrtc::RtpVideoStreamReceiver2::OnDecryptionStatusChange

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 165 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnDecryptionStatusChange(FrameDecryptorInterface::Status status)
```

Комментарий исходника

```
Implements OnDecryptionStatusChangeCallback.
```

<a id="sym-2052974"></a>

## webrtc::RtpVideoStreamReceiver2::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 170 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Комментарий исходника

```
Optionally set a frame decryptor after a stream has started. This will not
reset the decoder state.
```

<a id="sym-2052975"></a>

## webrtc::RtpVideoStreamReceiver2::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 175 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Комментарий исходника

```
Sets a frame transformer after a stream has started, if no transformer
has previously been set. Does not reset the decoder state.
```

<a id="sym-2052976"></a>

## webrtc::RtpVideoStreamReceiver2::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 180 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetRtpExtensions(const std::vector<RtpExtension> & extensions)
```

Комментарий исходника

```
Updates the rtp header extensions at runtime. Must be called on the
`packet_sequence_checker_` thread.
```

<a id="sym-2052977"></a>

## webrtc::RtpVideoStreamReceiver2::GetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 181 · prototype

```
const RtpHeaderExtensionMap & webrtc::RtpVideoStreamReceiver2::GetRtpExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052978"></a>

## webrtc::RtpVideoStreamReceiver2::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 184 · prototype

```
void webrtc::RtpVideoStreamReceiver2::UpdateRtt(int64_t max_rtt_ms)
```

Комментарий исходника

```
Called by VideoReceiveStreamInterface when stats are updated.
```

<a id="sym-2052979"></a>

## webrtc::RtpVideoStreamReceiver2::OnLocalSsrcChange

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 187 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnLocalSsrcChange(uint32_t local_ssrc)
```

Комментарий исходника

```
Called when the local_ssrc is changed to match with a sender.
```

<a id="sym-2052980"></a>

## webrtc::RtpVideoStreamReceiver2::SetRtcpMode

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 190 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetRtcpMode(RtcpMode mode)
```

Комментарий исходника

```
Forwards the call to set rtcp_sender_ to the RTCP mode of the rtcp sender.
```

<a id="sym-2052981"></a>

## webrtc::RtpVideoStreamReceiver2::SetReferenceTimeReport

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 192 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetReferenceTimeReport(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052982"></a>

## webrtc::RtpVideoStreamReceiver2::SetPacketSink

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 199 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetPacketSink(RtpPacketSinkInterface * packet_sink)
```

Комментарий исходника

```
Sets or clears the callback sink that gets called for RTP packets. Used for
packet handlers such as FlexFec. Must be called on the packet delivery
thread (same context as `OnRtpPacket` is called on).
TODO(bugs.webrtc.org/11993): Packet delivery thread today means `worker
thread` but will be `network thread`.
```

<a id="sym-2052983"></a>

## webrtc::RtpVideoStreamReceiver2::SetLossNotificationEnabled

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 203 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetLossNotificationEnabled(bool enabled)
```

Комментарий исходника

```
Turns on/off loss notifications. Must be called on the packet delivery
thread.
```

<a id="sym-2052984"></a>

## webrtc::RtpVideoStreamReceiver2::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 205 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetNackHistory(TimeDelta history)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052985"></a>

## webrtc::RtpVideoStreamReceiver2::ulpfec_payload_type

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 207 · prototype

```
int webrtc::RtpVideoStreamReceiver2::ulpfec_payload_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052986"></a>

## webrtc::RtpVideoStreamReceiver2::red_payload_type

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 208 · prototype

```
int webrtc::RtpVideoStreamReceiver2::red_payload_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052987"></a>

## webrtc::RtpVideoStreamReceiver2::SetProtectionPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 209 · prototype

```
void webrtc::RtpVideoStreamReceiver2::SetProtectionPayloadTypes(int red_payload_type,int ulpfec_payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052988"></a>

## webrtc::RtpVideoStreamReceiver2::LastReceivedPacketMs

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 211 · prototype

```
absl::optional<int64_t> webrtc::RtpVideoStreamReceiver2::LastReceivedPacketMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052989"></a>

## webrtc::RtpVideoStreamReceiver2::LastReceivedKeyframePacketMs

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 212 · prototype

```
absl::optional<int64_t> webrtc::RtpVideoStreamReceiver2::LastReceivedKeyframePacketMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2052990"></a>

## webrtc::RtpVideoStreamReceiver2::ManageFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 216 · prototype

```
void webrtc::RtpVideoStreamReceiver2::ManageFrame(std::unique_ptr<RtpFrameObject> frame)
```

Комментарий исходника

```
Implements RtpVideoFrameReceiver.
```

<a id="sym-2052991"></a>

## webrtc::RtpVideoStreamReceiver2::OnCompleteFrames

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 218 · prototype

```
void webrtc::RtpVideoStreamReceiver2::OnCompleteFrames(RtpFrameReferenceFinder::ReturnVector frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052992"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RtcpFeedbackBuffer

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 231 · prototype

```
webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RtcpFeedbackBuffer(KeyFrameRequestSender * key_frame_request_sender,NackSender * nack_sender,LossNotificationSender * loss_notification_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2052993"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::~RtcpFeedbackBuffer

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 235 · prototype

```
webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::~RtcpFeedbackBuffer()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2052994"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RequestKeyFrame

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 238 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RequestKeyFrame()
```

Комментарий исходника

```
KeyFrameRequestSender implementation.
```

<a id="sym-2052995"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendNack

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 241 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendNack(const std::vector<uint16_t> & sequence_numbers,bool buffering_allowed)
```

Комментарий исходника

```
NackSender implementation.
```

<a id="sym-2052996"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 245 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Комментарий исходника

```
LossNotificationSender implementation.
```

<a id="sym-2052997"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendBufferedRtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 251 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::SendBufferedRtcpFeedback()
```

Комментарий исходника

```
Send all RTCP feedback messages buffered thus far.
```

<a id="sym-2052998"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::ClearLossNotificationState

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 253 · prototype

```
void webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::ClearLossNotificationState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2052999"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::LossNotificationState::LossNotificationState

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 258 · function

```
webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::LossNotificationState::LossNotificationState(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag)
```

AST · строки 258–263

```
261 Инициализирует — : last_decoded_seq_num(last_decoded_seq_num), last_received_seq_num(last_received_seq_num), decodability_flag(decodability_flag)
263 Пустое тело функции.
```

<a id="sym-2053000"></a>

## webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/video/rtp_video_stream_receiver2.h, строка 276 · prototype

```
bool request_key_frame_ webrtc::RtpVideoStreamReceiver2::RtcpFeedbackBuffer::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Key-frame-request-related state.
```

