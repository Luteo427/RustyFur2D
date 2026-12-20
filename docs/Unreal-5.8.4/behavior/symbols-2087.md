# Записи 2086001–2087000

[По модулям](README.md) · [Предыдущий том](symbols-2086.md) · [Следующий том](symbols-2088.md)

<a id="sym-2086001"></a>

## opus_encode

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 263 · prototype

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

<a id="sym-2086002"></a>

## opus_encode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 304 · prototype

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

<a id="sym-2086003"></a>

## opus_encoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 315 · prototype

```
OPUS_EXPORT void opus_encoder_destroy(OpusEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusEncoder</code> allocated by opus_encoder_create().
@param[in] st <tt>OpusEncoder*</tt>: State to be freed.
```

<a id="sym-2086004"></a>

## opus_encoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 328 · prototype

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

<a id="sym-2086005"></a>

## opus_decoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 406 · prototype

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

<a id="sym-2086006"></a>

## opus_decoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 423 · prototype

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

<a id="sym-2086007"></a>

## opus_decoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 440 · prototype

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

<a id="sym-2086008"></a>

## opus_decode

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 462 · prototype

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

<a id="sym-2086009"></a>

## opus_decode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 487 · prototype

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

<a id="sym-2086010"></a>

## opus_decoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 507 · prototype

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

<a id="sym-2086011"></a>

## opus_decoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 512 · prototype

```
OPUS_EXPORT void opus_decoder_destroy(OpusDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusDecoder</code> allocated by opus_decoder_create().
@param[in] st <tt>OpusDecoder*</tt>: State to be freed.
```

<a id="sym-2086012"></a>

## opus_packet_parse

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 527 · prototype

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

<a id="sym-2086013"></a>

## opus_packet_get_bandwidth

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 545 · prototype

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

<a id="sym-2086014"></a>

## opus_packet_get_samples_per_frame

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 556 · prototype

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

<a id="sym-2086015"></a>

## opus_packet_get_nb_channels

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 563 · prototype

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

<a id="sym-2086016"></a>

## opus_packet_get_nb_frames

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 572 · prototype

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

<a id="sym-2086017"></a>

## opus_packet_get_nb_samples

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 584 · prototype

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

<a id="sym-2086018"></a>

## opus_decoder_get_nb_samples

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 594 · prototype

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

<a id="sym-2086019"></a>

## opus_pcm_soft_clip

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 606 · prototype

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

<a id="sym-2086020"></a>

## opus_repacketizer_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 756 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_repacketizer_get_size(void)
```

Комментарий исходника

```
Gets the size of an <code>OpusRepacketizer</code> structure.
@returns The size in bytes.
```

<a id="sym-2086021"></a>

## opus_repacketizer_init

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 775 · prototype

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

<a id="sym-2086022"></a>

## opus_repacketizer_create

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 780 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusRepacketizer * opus_repacketizer_create(void)
```

Комментарий исходника

```
Allocates memory and initializes the new repacketizer with
opus_repacketizer_init().
```

<a id="sym-2086023"></a>

## opus_repacketizer_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 786 · prototype

```
OPUS_EXPORT void opus_repacketizer_destroy(OpusRepacketizer * rp)
```

Комментарий исходника

```
Frees an <code>OpusRepacketizer</code> allocated by
opus_repacketizer_create().
@param[in] rp <tt>OpusRepacketizer*</tt>: State to be freed.
```

<a id="sym-2086024"></a>

## opus_repacketizer_cat

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 835 · prototype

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

<a id="sym-2086025"></a>

## opus_repacketizer_out_range

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 869 · prototype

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

<a id="sym-2086026"></a>

## opus_repacketizer_get_nb_frames

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 881 · prototype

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

<a id="sym-2086027"></a>

## opus_repacketizer_out

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 912 · prototype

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

<a id="sym-2086028"></a>

## opus_packet_pad

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 926 · prototype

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

<a id="sym-2086029"></a>

## opus_packet_unpad

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 939 · prototype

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

<a id="sym-2086030"></a>

## opus_multistream_packet_pad

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 955 · prototype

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

<a id="sym-2086031"></a>

## opus_multistream_packet_unpad

Source/ThirdParty/libOpus/opus-1.1/include/opus.h, строка 970 · prototype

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

<a id="sym-2086032"></a>

## opus_custom_mode_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 121 · prototype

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

<a id="sym-2086033"></a>

## opus_custom_mode_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 127 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_mode_destroy(OpusCustomMode * mode)
```

Комментарий исходника

```
Destroys a mode struct. Only call this after all encoders and
decoders using this mode are destroyed as well.
@param [in] mode <tt>OpusCustomMode*</tt>: Mode to be freed.
```

<a id="sym-2086034"></a>

## opus_custom_encoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 138 · prototype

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

<a id="sym-2086035"></a>

## opus_custom_encoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 156 · prototype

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

<a id="sym-2086036"></a>

## opus_custom_encoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 174 · prototype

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

<a id="sym-2086037"></a>

## opus_custom_encoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 184 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_encoder_destroy(OpusCustomEncoder * st)
```

Комментарий исходника

```
Destroys a an encoder state.
@param[in] st <tt>OpusCustomEncoder*</tt>: State to be freed.
```

<a id="sym-2086038"></a>

## opus_custom_encode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 203 · prototype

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

<a id="sym-2086039"></a>

## opus_custom_encode

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 224 · prototype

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

<a id="sym-2086040"></a>

## opus_custom_encoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 238 · prototype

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

<a id="sym-2086041"></a>

## opus_custom_decoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 249 · prototype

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

<a id="sym-2086042"></a>

## opus_custom_decoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 266 · prototype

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

<a id="sym-2086043"></a>

## opus_custom_decoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 283 · prototype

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

<a id="sym-2086044"></a>

## opus_custom_decoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 292 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_decoder_destroy(OpusCustomDecoder * st)
```

Комментарий исходника

```
Destroys a an decoder state.
@param[in] st <tt>OpusCustomDecoder*</tt>: State to be freed.
```

<a id="sym-2086045"></a>

## opus_custom_decode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 303 · prototype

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

<a id="sym-2086046"></a>

## opus_custom_decode

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 320 · prototype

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

<a id="sym-2086047"></a>

## opus_custom_decoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus_custom.h, строка 334 · prototype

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

<a id="sym-2086048"></a>

## opus_strerror

Source/ThirdParty/libOpus/opus-1.1/include/opus_defines.h, строка 713 · prototype

```
OPUS_EXPORT const char * opus_strerror(int error)
```

Комментарий исходника

```
Converts an opus error code into a human readable string.

@param[in] error <tt>int</tt>: Error number
@returns Error string
```

<a id="sym-2086049"></a>

## opus_get_version_string

Source/ThirdParty/libOpus/opus-1.1/include/opus_defines.h, строка 719 · prototype

```
OPUS_EXPORT const char * opus_get_version_string(void)
```

Комментарий исходника

```
Gets the libopus version string.

@returns Version string
```

<a id="sym-2086050"></a>

## opus_multistream_encoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 203 · prototype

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

<a id="sym-2086051"></a>

## opus_multistream_surround_encoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 208 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_surround_encoder_get_size(int channels,int mapping_family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086052"></a>

## opus_multistream_encoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 257 · prototype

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

<a id="sym-2086053"></a>

## opus_multistream_surround_encoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 267 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusMSEncoder * opus_multistream_surround_encoder_create(opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086054"></a>

## opus_multistream_encoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 326 · prototype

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

<a id="sym-2086055"></a>

## opus_multistream_surround_encoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 336 · prototype

```
OPUS_EXPORT int opus_multistream_surround_encoder_init(OpusMSEncoder * st,opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086056"></a>

## opus_multistream_encode

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 377 · prototype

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

<a id="sym-2086057"></a>

## opus_multistream_encode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 422 · prototype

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

<a id="sym-2086058"></a>

## opus_multistream_encoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 434 · prototype

```
OPUS_EXPORT void opus_multistream_encoder_destroy(OpusMSEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSEncoder</code> allocated by
opus_multistream_encoder_create().
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state to be freed.
```

<a id="sym-2086059"></a>

## opus_multistream_encoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 448 · prototype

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

<a id="sym-2086060"></a>

## opus_multistream_decoder_get_size

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 470 · prototype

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

<a id="sym-2086061"></a>

## opus_multistream_decoder_create

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 504 · prototype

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

<a id="sym-2086062"></a>

## opus_multistream_decoder_init

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 547 · prototype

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

<a id="sym-2086063"></a>

## opus_multistream_decode

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 585 · prototype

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

<a id="sym-2086064"></a>

## opus_multistream_decode_float

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 623 · prototype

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

<a id="sym-2086065"></a>

## opus_multistream_decoder_ctl

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 644 · prototype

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

<a id="sym-2086066"></a>

## opus_multistream_decoder_destroy

Source/ThirdParty/libOpus/opus-1.1/include/opus_multistream.h, строка 650 · prototype

```
OPUS_EXPORT void opus_multistream_decoder_destroy(OpusMSDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSDecoder</code> allocated by
opus_multistream_decoder_create().
@param st <tt>OpusMSDecoder</tt>: Multistream decoder state to be freed.
```

<a id="sym-2086067"></a>

## speex_resampler_init

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 133 · prototype

```
SpeexResamplerState * speex_resampler_init(spx_uint32_t nb_channels,spx_uint32_t in_rate,spx_uint32_t out_rate,int quality,int * err)
```

Комментарий исходника

```
Create a new resampler with integer input and output rates.
@param nb_channels Number of channels to be processed
@param in_rate Input sampling rate (integer number of Hz).
@param out_rate Output sampling rate (integer number of Hz).
@param quality Resampling quality between 0 and 10, where 0 has poor quality
and 10 has very high quality.
@return Newly created resampler state
@retval NULL Error: not enough memory
```

<a id="sym-2086068"></a>

## speex_resampler_init_frac

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 152 · prototype

```
SpeexResamplerState * speex_resampler_init_frac(spx_uint32_t nb_channels,spx_uint32_t ratio_num,spx_uint32_t ratio_den,spx_uint32_t in_rate,spx_uint32_t out_rate,int quality,int * err)
```

Комментарий исходника

```
Create a new resampler with fractional input/output rates. The sampling 
rate ratio is an arbitrary rational number with both the numerator and 
denominator being 32-bit integers.
@param nb_channels Number of channels to be processed
@param ratio_num Numerator of the sampling rate ratio
@param ratio_den Denominator of the sampling rate ratio
@param in_rate Input sampling rate rounded to the nearest integer (in Hz).
@param out_rate Output sampling rate rounded to the nearest integer (in Hz).
@param quality Resampling quality between 0 and 10, where 0 has poor quality
and 10 has very high quality.
@return Newly created resampler state
@retval NULL Error: not enough memory
```

<a id="sym-2086069"></a>

## speex_resampler_destroy

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 163 · prototype

```
void speex_resampler_destroy(SpeexResamplerState * st)
```

Комментарий исходника

```
Destroy a resampler state.
@param st Resampler state
```

<a id="sym-2086070"></a>

## speex_resampler_process_float

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 175 · prototype

```
int speex_resampler_process_float(SpeexResamplerState * st,spx_uint32_t channel_index,const float * in,spx_uint32_t * in_len,float * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample a float array. The input and output buffers must *not* overlap.
@param st Resampler state
@param channel_index Index of the channel to process for the multi-channel 
base (0 otherwise)
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the 
number of samples processed
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written
```

<a id="sym-2086071"></a>

## speex_resampler_process_int

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 192 · prototype

```
int speex_resampler_process_int(SpeexResamplerState * st,spx_uint32_t channel_index,const spx_int16_t * in,spx_uint32_t * in_len,spx_int16_t * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an int array. The input and output buffers must *not* overlap.
@param st Resampler state
@param channel_index Index of the channel to process for the multi-channel 
base (0 otherwise)
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written
```

<a id="sym-2086072"></a>

## speex_resampler_process_interleaved_float

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 208 · prototype

```
int speex_resampler_process_interleaved_float(SpeexResamplerState * st,const float * in,spx_uint32_t * in_len,float * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an interleaved float array. The input and output buffers must *not* overlap.
@param st Resampler state
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed. This is all per-channel.
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written.
This is all per-channel.
```

<a id="sym-2086073"></a>

## speex_resampler_process_interleaved_int

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 223 · prototype

```
int speex_resampler_process_interleaved_int(SpeexResamplerState * st,const spx_int16_t * in,spx_uint32_t * in_len,spx_int16_t * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an interleaved int array. The input and output buffers must *not* overlap.
@param st Resampler state
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed. This is all per-channel.
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written.
This is all per-channel.
```

<a id="sym-2086074"></a>

## speex_resampler_set_rate

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 234 · prototype

```
int speex_resampler_set_rate(SpeexResamplerState * st,spx_uint32_t in_rate,spx_uint32_t out_rate)
```

Комментарий исходника

```
Set (change) the input/output sampling rates (integer value).
@param st Resampler state
@param in_rate Input sampling rate (integer number of Hz).
@param out_rate Output sampling rate (integer number of Hz).
```

<a id="sym-2086075"></a>

## speex_resampler_get_rate

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 243 · prototype

```
void speex_resampler_get_rate(SpeexResamplerState * st,spx_uint32_t * in_rate,spx_uint32_t * out_rate)
```

Комментарий исходника

```
Get the current input/output sampling rates (integer value).
@param st Resampler state
@param in_rate Input sampling rate (integer number of Hz) copied.
@param out_rate Output sampling rate (integer number of Hz) copied.
```

<a id="sym-2086076"></a>

## speex_resampler_set_rate_frac

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 255 · prototype

```
int speex_resampler_set_rate_frac(SpeexResamplerState * st,spx_uint32_t ratio_num,spx_uint32_t ratio_den,spx_uint32_t in_rate,spx_uint32_t out_rate)
```

Комментарий исходника

```
Set (change) the input/output sampling rates and resampling ratio 
(fractional values in Hz supported).
@param st Resampler state
@param ratio_num Numerator of the sampling rate ratio
@param ratio_den Denominator of the sampling rate ratio
@param in_rate Input sampling rate rounded to the nearest integer (in Hz).
@param out_rate Output sampling rate rounded to the nearest integer (in Hz).
```

<a id="sym-2086077"></a>

## speex_resampler_get_ratio

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 267 · prototype

```
void speex_resampler_get_ratio(SpeexResamplerState * st,spx_uint32_t * ratio_num,spx_uint32_t * ratio_den)
```

Комментарий исходника

```
Get the current resampling ratio. This will be reduced to the least
common denominator.
@param st Resampler state
@param ratio_num Numerator of the sampling rate ratio copied
@param ratio_den Denominator of the sampling rate ratio copied
```

<a id="sym-2086078"></a>

## speex_resampler_set_quality

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 276 · prototype

```
int speex_resampler_set_quality(SpeexResamplerState * st,int quality)
```

Комментарий исходника

```
Set (change) the conversion quality.
@param st Resampler state
@param quality Resampling quality between 0 and 10, where 0 has poor 
quality and 10 has very high quality.
```

<a id="sym-2086079"></a>

## speex_resampler_get_quality

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 284 · prototype

```
void speex_resampler_get_quality(SpeexResamplerState * st,int * quality)
```

Комментарий исходника

```
Get the conversion quality.
@param st Resampler state
@param quality Resampling quality between 0 and 10, where 0 has poor 
quality and 10 has very high quality.
```

<a id="sym-2086080"></a>

## speex_resampler_set_input_stride

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 291 · prototype

```
void speex_resampler_set_input_stride(SpeexResamplerState * st,spx_uint32_t stride)
```

Комментарий исходника

```
Set (change) the input stride.
@param st Resampler state
@param stride Input stride
```

<a id="sym-2086081"></a>

## speex_resampler_get_input_stride

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 298 · prototype

```
void speex_resampler_get_input_stride(SpeexResamplerState * st,spx_uint32_t * stride)
```

Комментарий исходника

```
Get the input stride.
@param st Resampler state
@param stride Input stride copied
```

<a id="sym-2086082"></a>

## speex_resampler_set_output_stride

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 305 · prototype

```
void speex_resampler_set_output_stride(SpeexResamplerState * st,spx_uint32_t stride)
```

Комментарий исходника

```
Set (change) the output stride.
@param st Resampler state
@param stride Output stride
```

<a id="sym-2086083"></a>

## speex_resampler_get_output_stride

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 312 · prototype

```
void speex_resampler_get_output_stride(SpeexResamplerState * st,spx_uint32_t * stride)
```

Комментарий исходника

```
Get the output stride.
@param st Resampler state copied
@param stride Output stride
```

<a id="sym-2086084"></a>

## speex_resampler_get_input_latency

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 318 · prototype

```
int speex_resampler_get_input_latency(SpeexResamplerState * st)
```

Комментарий исходника

```
Get the latency introduced by the resampler measured in input samples.
@param st Resampler state
```

<a id="sym-2086085"></a>

## speex_resampler_get_output_latency

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 323 · prototype

```
int speex_resampler_get_output_latency(SpeexResamplerState * st)
```

Комментарий исходника

```
Get the latency introduced by the resampler measured in output samples.
@param st Resampler state
```

<a id="sym-2086086"></a>

## speex_resampler_skip_zeros

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 333 · prototype

```
int speex_resampler_skip_zeros(SpeexResamplerState * st)
```

Комментарий исходника

```
Make sure that the first samples to go out of the resamplers don't have 
leading zeros. This is only useful before starting to use a newly created 
resampler. It is recommended to use that when resampling an audio file, as
it will generate a file with the same length. For real-time processing,
it is probably easier not to use this call (so that the output duration
is the same for the first frame).
@param st Resampler state
```

<a id="sym-2086087"></a>

## speex_resampler_reset_mem

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 338 · prototype

```
int speex_resampler_reset_mem(SpeexResamplerState * st)
```

Комментарий исходника

```
Reset a resampler so a new (unrelated) stream can be processed.
@param st Resampler state
```

<a id="sym-2086088"></a>

## speex_resampler_strerror

Source/ThirdParty/libOpus/opus-1.1/include/speex_resampler.h, строка 344 · prototype

```
const char * speex_resampler_strerror(int err)
```

Комментарий исходника

```
Returns the English meaning for an error code
@param err Error code
@return English string
```

<a id="sym-2086089"></a>

## opus_encoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 171 · prototype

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

<a id="sym-2086090"></a>

## opus_encoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 208 · prototype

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
@param [in] application <tt>int</tt>: Coding mode (@ref OPUS_APPLICATION_VOIP/@ref OPUS_APPLICATION_AUDIO/@ref OPUS_APPLICATION_RESTRICTED_LOWDELAY)
@param [out] error <tt>int*</tt>: @ref opus_errorcodes
@note Regardless of the sampling rate and number channels selected, the Opus encoder
can switch to a lower audio bandwidth or number of channels if the bitrate
selected is too low. This also means that it is safe to always use 48 kHz stereo input
and let the encoder optimize the encoding.
```

<a id="sym-2086091"></a>

## opus_encoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 228 · prototype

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
@param [in] application <tt>int</tt>: Coding mode (OPUS_APPLICATION_VOIP/OPUS_APPLICATION_AUDIO/OPUS_APPLICATION_RESTRICTED_LOWDELAY)
@retval #OPUS_OK Success or @ref opus_errorcodes
```

<a id="sym-2086092"></a>

## opus_encode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 263 · prototype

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

<a id="sym-2086093"></a>

## opus_encode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 304 · prototype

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

<a id="sym-2086094"></a>

## opus_encoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 315 · prototype

```
OPUS_EXPORT void opus_encoder_destroy(OpusEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusEncoder</code> allocated by opus_encoder_create().
@param[in] st <tt>OpusEncoder*</tt>: State to be freed.
```

<a id="sym-2086095"></a>

## opus_encoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 328 · prototype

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

<a id="sym-2086096"></a>

## opus_decoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 406 · prototype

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

<a id="sym-2086097"></a>

## opus_decoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 423 · prototype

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

<a id="sym-2086098"></a>

## opus_decoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 440 · prototype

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

<a id="sym-2086099"></a>

## opus_decode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 462 · prototype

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

<a id="sym-2086100"></a>

## opus_decode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 487 · prototype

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

<a id="sym-2086101"></a>

## opus_decoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 507 · prototype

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

<a id="sym-2086102"></a>

## opus_decoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 512 · prototype

```
OPUS_EXPORT void opus_decoder_destroy(OpusDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusDecoder</code> allocated by opus_decoder_create().
@param[in] st <tt>OpusDecoder*</tt>: State to be freed.
```

<a id="sym-2086103"></a>

## opus_packet_parse

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 527 · prototype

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

<a id="sym-2086104"></a>

## opus_packet_get_bandwidth

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 545 · prototype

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

<a id="sym-2086105"></a>

## opus_packet_get_samples_per_frame

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 556 · prototype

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

<a id="sym-2086106"></a>

## opus_packet_get_nb_channels

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 563 · prototype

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

<a id="sym-2086107"></a>

## opus_packet_get_nb_frames

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 572 · prototype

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

<a id="sym-2086108"></a>

## opus_packet_get_nb_samples

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 584 · prototype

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

<a id="sym-2086109"></a>

## opus_decoder_get_nb_samples

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 594 · prototype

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

<a id="sym-2086110"></a>

## opus_pcm_soft_clip

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 606 · prototype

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

<a id="sym-2086111"></a>

## opus_repacketizer_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 759 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT int opus_repacketizer_get_size(void)
```

Комментарий исходника

```
Gets the size of an <code>OpusRepacketizer</code> structure.
@returns The size in bytes.
```

<a id="sym-2086112"></a>

## opus_repacketizer_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 778 · prototype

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

<a id="sym-2086113"></a>

## opus_repacketizer_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 783 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusRepacketizer * opus_repacketizer_create(void)
```

Комментарий исходника

```
Allocates memory and initializes the new repacketizer with
opus_repacketizer_init().
```

<a id="sym-2086114"></a>

## opus_repacketizer_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 789 · prototype

```
OPUS_EXPORT void opus_repacketizer_destroy(OpusRepacketizer * rp)
```

Комментарий исходника

```
Frees an <code>OpusRepacketizer</code> allocated by
opus_repacketizer_create().
@param[in] rp <tt>OpusRepacketizer*</tt>: State to be freed.
```

<a id="sym-2086115"></a>

## opus_repacketizer_cat

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 838 · prototype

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

<a id="sym-2086116"></a>

## opus_repacketizer_out_range

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 872 · prototype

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

<a id="sym-2086117"></a>

## opus_repacketizer_get_nb_frames

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 884 · prototype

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

<a id="sym-2086118"></a>

## opus_repacketizer_out

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 915 · prototype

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

<a id="sym-2086119"></a>

## opus_packet_pad

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 929 · prototype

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

<a id="sym-2086120"></a>

## opus_packet_unpad

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 942 · prototype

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

<a id="sym-2086121"></a>

## opus_multistream_packet_pad

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 958 · prototype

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

<a id="sym-2086122"></a>

## opus_multistream_packet_unpad

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus.h, строка 973 · prototype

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

<a id="sym-2086123"></a>

## opus_custom_mode_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 121 · prototype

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

<a id="sym-2086124"></a>

## opus_custom_mode_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 127 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_mode_destroy(OpusCustomMode * mode)
```

Комментарий исходника

```
Destroys a mode struct. Only call this after all encoders and
decoders using this mode are destroyed as well.
@param [in] mode <tt>OpusCustomMode*</tt>: Mode to be freed.
```

<a id="sym-2086125"></a>

## opus_custom_encoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 138 · prototype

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

<a id="sym-2086126"></a>

## opus_custom_encoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 156 · prototype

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

<a id="sym-2086127"></a>

## opus_custom_encoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 174 · prototype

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

<a id="sym-2086128"></a>

## opus_custom_encoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 184 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_encoder_destroy(OpusCustomEncoder * st)
```

Комментарий исходника

```
Destroys a an encoder state.
@param[in] st <tt>OpusCustomEncoder*</tt>: State to be freed.
```

<a id="sym-2086129"></a>

## opus_custom_encode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 203 · prototype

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

<a id="sym-2086130"></a>

## opus_custom_encode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 224 · prototype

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

<a id="sym-2086131"></a>

## opus_custom_encoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 238 · prototype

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

<a id="sym-2086132"></a>

## opus_custom_decoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 249 · prototype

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

<a id="sym-2086133"></a>

## opus_custom_decoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 266 · prototype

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

<a id="sym-2086134"></a>

## opus_custom_decoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 283 · prototype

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

<a id="sym-2086135"></a>

## opus_custom_decoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 292 · prototype

```
OPUS_CUSTOM_EXPORT void opus_custom_decoder_destroy(OpusCustomDecoder * st)
```

Комментарий исходника

```
Destroys a an decoder state.
@param[in] st <tt>OpusCustomDecoder*</tt>: State to be freed.
```

<a id="sym-2086136"></a>

## opus_custom_decode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 303 · prototype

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

<a id="sym-2086137"></a>

## opus_custom_decode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 320 · prototype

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

<a id="sym-2086138"></a>

## opus_custom_decoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_custom.h, строка 334 · prototype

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

<a id="sym-2086139"></a>

## opus_strerror

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_defines.h, строка 782 · prototype

```
OPUS_EXPORT const char * opus_strerror(int error)
```

Комментарий исходника

```
Converts an opus error code into a human readable string.

@param[in] error <tt>int</tt>: Error number
@returns Error string
```

<a id="sym-2086140"></a>

## opus_get_version_string

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_defines.h, строка 792 · prototype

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

<a id="sym-2086141"></a>

## opus_multistream_encoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 203 · prototype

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

<a id="sym-2086142"></a>

## opus_multistream_surround_encoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 208 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT opus_int32 opus_multistream_surround_encoder_get_size(int channels,int mapping_family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086143"></a>

## opus_multistream_encoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 257 · prototype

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

<a id="sym-2086144"></a>

## opus_multistream_surround_encoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 267 · prototype

```
OPUS_EXPORT OPUS_WARN_UNUSED_RESULT OpusMSEncoder * opus_multistream_surround_encoder_create(opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086145"></a>

## opus_multistream_encoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 326 · prototype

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

<a id="sym-2086146"></a>

## opus_multistream_surround_encoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 336 · prototype

```
OPUS_EXPORT int opus_multistream_surround_encoder_init(OpusMSEncoder * st,opus_int32 Fs,int channels,int mapping_family,int * streams,int * coupled_streams,unsigned char * mapping,int application)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086147"></a>

## opus_multistream_encode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 377 · prototype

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

<a id="sym-2086148"></a>

## opus_multistream_encode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 422 · prototype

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

<a id="sym-2086149"></a>

## opus_multistream_encoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 434 · prototype

```
OPUS_EXPORT void opus_multistream_encoder_destroy(OpusMSEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSEncoder</code> allocated by
opus_multistream_encoder_create().
@param st <tt>OpusMSEncoder*</tt>: Multistream encoder state to be freed.
```

<a id="sym-2086150"></a>

## opus_multistream_encoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 448 · prototype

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

<a id="sym-2086151"></a>

## opus_multistream_decoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 470 · prototype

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

<a id="sym-2086152"></a>

## opus_multistream_decoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 504 · prototype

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

<a id="sym-2086153"></a>

## opus_multistream_decoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 547 · prototype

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

<a id="sym-2086154"></a>

## opus_multistream_decode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 585 · prototype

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

<a id="sym-2086155"></a>

## opus_multistream_decode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 623 · prototype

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

<a id="sym-2086156"></a>

## opus_multistream_decoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 644 · prototype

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

<a id="sym-2086157"></a>

## opus_multistream_decoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_multistream.h, строка 650 · prototype

```
OPUS_EXPORT void opus_multistream_decoder_destroy(OpusMSDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusMSDecoder</code> allocated by
opus_multistream_decoder_create().
@param st <tt>OpusMSDecoder</tt>: Multistream decoder state to be freed.
```

<a id="sym-2086158"></a>

## opus_projection_ambisonics_encoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 123 · prototype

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

<a id="sym-2086159"></a>

## opus_projection_ambisonics_encoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 161 · prototype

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

<a id="sym-2086160"></a>

## opus_projection_ambisonics_encoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 214 · prototype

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

<a id="sym-2086161"></a>

## opus_projection_encode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 255 · prototype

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

<a id="sym-2086162"></a>

## opus_projection_encode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 301 · prototype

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

<a id="sym-2086163"></a>

## opus_projection_encoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 314 · prototype

```
OPUS_EXPORT void opus_projection_encoder_destroy(OpusProjectionEncoder * st)
```

Комментарий исходника

```
Frees an <code>OpusProjectionEncoder</code> allocated by
opus_projection_ambisonics_encoder_create().
@param st <tt>OpusProjectionEncoder*</tt>: Projection encoder state to be freed.
```

<a id="sym-2086164"></a>

## opus_projection_encoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 331 · prototype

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

<a id="sym-2086165"></a>

## opus_projection_decoder_get_size

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 356 · prototype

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

<a id="sym-2086166"></a>

## opus_projection_decoder_create

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 397 · prototype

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

<a id="sym-2086167"></a>

## opus_projection_decoder_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 447 · prototype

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

<a id="sym-2086168"></a>

## opus_projection_decode

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 487 · prototype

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

<a id="sym-2086169"></a>

## opus_projection_decode_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 526 · prototype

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

<a id="sym-2086170"></a>

## opus_projection_decoder_ctl

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 550 · prototype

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

<a id="sym-2086171"></a>

## opus_projection_decoder_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/opus_projection.h, строка 557 · prototype

```
OPUS_EXPORT void opus_projection_decoder_destroy(OpusProjectionDecoder * st)
```

Комментарий исходника

```
Frees an <code>OpusProjectionDecoder</code> allocated by
opus_projection_decoder_create().
@param st <tt>OpusProjectionDecoder</tt>: Projection decoder state to be freed.
```

<a id="sym-2086172"></a>

## speex_resampler_init

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 133 · prototype

```
SpeexResamplerState * speex_resampler_init(spx_uint32_t nb_channels,spx_uint32_t in_rate,spx_uint32_t out_rate,int quality,int * err)
```

Комментарий исходника

```
Create a new resampler with integer input and output rates.
@param nb_channels Number of channels to be processed
@param in_rate Input sampling rate (integer number of Hz).
@param out_rate Output sampling rate (integer number of Hz).
@param quality Resampling quality between 0 and 10, where 0 has poor quality
and 10 has very high quality.
@return Newly created resampler state
@retval NULL Error: not enough memory
```

<a id="sym-2086173"></a>

## speex_resampler_init_frac

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 152 · prototype

```
SpeexResamplerState * speex_resampler_init_frac(spx_uint32_t nb_channels,spx_uint32_t ratio_num,spx_uint32_t ratio_den,spx_uint32_t in_rate,spx_uint32_t out_rate,int quality,int * err)
```

Комментарий исходника

```
Create a new resampler with fractional input/output rates. The sampling 
rate ratio is an arbitrary rational number with both the numerator and 
denominator being 32-bit integers.
@param nb_channels Number of channels to be processed
@param ratio_num Numerator of the sampling rate ratio
@param ratio_den Denominator of the sampling rate ratio
@param in_rate Input sampling rate rounded to the nearest integer (in Hz).
@param out_rate Output sampling rate rounded to the nearest integer (in Hz).
@param quality Resampling quality between 0 and 10, where 0 has poor quality
and 10 has very high quality.
@return Newly created resampler state
@retval NULL Error: not enough memory
```

<a id="sym-2086174"></a>

## speex_resampler_destroy

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 163 · prototype

```
void speex_resampler_destroy(SpeexResamplerState * st)
```

Комментарий исходника

```
Destroy a resampler state.
@param st Resampler state
```

<a id="sym-2086175"></a>

## speex_resampler_process_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 175 · prototype

```
int speex_resampler_process_float(SpeexResamplerState * st,spx_uint32_t channel_index,const float * in,spx_uint32_t * in_len,float * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample a float array. The input and output buffers must *not* overlap.
@param st Resampler state
@param channel_index Index of the channel to process for the multi-channel 
base (0 otherwise)
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the 
number of samples processed
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written
```

<a id="sym-2086176"></a>

## speex_resampler_process_int

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 192 · prototype

```
int speex_resampler_process_int(SpeexResamplerState * st,spx_uint32_t channel_index,const spx_int16_t * in,spx_uint32_t * in_len,spx_int16_t * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an int array. The input and output buffers must *not* overlap.
@param st Resampler state
@param channel_index Index of the channel to process for the multi-channel 
base (0 otherwise)
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written
```

<a id="sym-2086177"></a>

## speex_resampler_process_interleaved_float

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 208 · prototype

```
int speex_resampler_process_interleaved_float(SpeexResamplerState * st,const float * in,spx_uint32_t * in_len,float * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an interleaved float array. The input and output buffers must *not* overlap.
@param st Resampler state
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed. This is all per-channel.
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written.
This is all per-channel.
```

<a id="sym-2086178"></a>

## speex_resampler_process_interleaved_int

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 223 · prototype

```
int speex_resampler_process_interleaved_int(SpeexResamplerState * st,const spx_int16_t * in,spx_uint32_t * in_len,spx_int16_t * out,spx_uint32_t * out_len)
```

Комментарий исходника

```
Resample an interleaved int array. The input and output buffers must *not* overlap.
@param st Resampler state
@param in Input buffer
@param in_len Number of input samples in the input buffer. Returns the number
of samples processed. This is all per-channel.
@param out Output buffer
@param out_len Size of the output buffer. Returns the number of samples written.
This is all per-channel.
```

<a id="sym-2086179"></a>

## speex_resampler_set_rate

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 234 · prototype

```
int speex_resampler_set_rate(SpeexResamplerState * st,spx_uint32_t in_rate,spx_uint32_t out_rate)
```

Комментарий исходника

```
Set (change) the input/output sampling rates (integer value).
@param st Resampler state
@param in_rate Input sampling rate (integer number of Hz).
@param out_rate Output sampling rate (integer number of Hz).
```

<a id="sym-2086180"></a>

## speex_resampler_get_rate

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 243 · prototype

```
void speex_resampler_get_rate(SpeexResamplerState * st,spx_uint32_t * in_rate,spx_uint32_t * out_rate)
```

Комментарий исходника

```
Get the current input/output sampling rates (integer value).
@param st Resampler state
@param in_rate Input sampling rate (integer number of Hz) copied.
@param out_rate Output sampling rate (integer number of Hz) copied.
```

<a id="sym-2086181"></a>

## speex_resampler_set_rate_frac

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 255 · prototype

```
int speex_resampler_set_rate_frac(SpeexResamplerState * st,spx_uint32_t ratio_num,spx_uint32_t ratio_den,spx_uint32_t in_rate,spx_uint32_t out_rate)
```

Комментарий исходника

```
Set (change) the input/output sampling rates and resampling ratio 
(fractional values in Hz supported).
@param st Resampler state
@param ratio_num Numerator of the sampling rate ratio
@param ratio_den Denominator of the sampling rate ratio
@param in_rate Input sampling rate rounded to the nearest integer (in Hz).
@param out_rate Output sampling rate rounded to the nearest integer (in Hz).
```

<a id="sym-2086182"></a>

## speex_resampler_get_ratio

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 267 · prototype

```
void speex_resampler_get_ratio(SpeexResamplerState * st,spx_uint32_t * ratio_num,spx_uint32_t * ratio_den)
```

Комментарий исходника

```
Get the current resampling ratio. This will be reduced to the least
common denominator.
@param st Resampler state
@param ratio_num Numerator of the sampling rate ratio copied
@param ratio_den Denominator of the sampling rate ratio copied
```

<a id="sym-2086183"></a>

## speex_resampler_set_quality

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 276 · prototype

```
int speex_resampler_set_quality(SpeexResamplerState * st,int quality)
```

Комментарий исходника

```
Set (change) the conversion quality.
@param st Resampler state
@param quality Resampling quality between 0 and 10, where 0 has poor 
quality and 10 has very high quality.
```

<a id="sym-2086184"></a>

## speex_resampler_get_quality

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 284 · prototype

```
void speex_resampler_get_quality(SpeexResamplerState * st,int * quality)
```

Комментарий исходника

```
Get the conversion quality.
@param st Resampler state
@param quality Resampling quality between 0 and 10, where 0 has poor 
quality and 10 has very high quality.
```

<a id="sym-2086185"></a>

## speex_resampler_set_input_stride

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 291 · prototype

```
void speex_resampler_set_input_stride(SpeexResamplerState * st,spx_uint32_t stride)
```

Комментарий исходника

```
Set (change) the input stride.
@param st Resampler state
@param stride Input stride
```

<a id="sym-2086186"></a>

## speex_resampler_get_input_stride

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 298 · prototype

```
void speex_resampler_get_input_stride(SpeexResamplerState * st,spx_uint32_t * stride)
```

Комментарий исходника

```
Get the input stride.
@param st Resampler state
@param stride Input stride copied
```

<a id="sym-2086187"></a>

## speex_resampler_set_output_stride

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 305 · prototype

```
void speex_resampler_set_output_stride(SpeexResamplerState * st,spx_uint32_t stride)
```

Комментарий исходника

```
Set (change) the output stride.
@param st Resampler state
@param stride Output stride
```

<a id="sym-2086188"></a>

## speex_resampler_get_output_stride

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 312 · prototype

```
void speex_resampler_get_output_stride(SpeexResamplerState * st,spx_uint32_t * stride)
```

Комментарий исходника

```
Get the output stride.
@param st Resampler state copied
@param stride Output stride
```

<a id="sym-2086189"></a>

## speex_resampler_get_input_latency

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 318 · prototype

```
int speex_resampler_get_input_latency(SpeexResamplerState * st)
```

Комментарий исходника

```
Get the latency introduced by the resampler measured in input samples.
@param st Resampler state
```

<a id="sym-2086190"></a>

## speex_resampler_get_output_latency

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 323 · prototype

```
int speex_resampler_get_output_latency(SpeexResamplerState * st)
```

Комментарий исходника

```
Get the latency introduced by the resampler measured in output samples.
@param st Resampler state
```

<a id="sym-2086191"></a>

## speex_resampler_skip_zeros

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 333 · prototype

```
int speex_resampler_skip_zeros(SpeexResamplerState * st)
```

Комментарий исходника

```
Make sure that the first samples to go out of the resamplers don't have 
leading zeros. This is only useful before starting to use a newly created 
resampler. It is recommended to use that when resampling an audio file, as
it will generate a file with the same length. For real-time processing,
it is probably easier not to use this call (so that the output duration
is the same for the first frame).
@param st Resampler state
```

<a id="sym-2086192"></a>

## speex_resampler_reset_mem

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 338 · prototype

```
int speex_resampler_reset_mem(SpeexResamplerState * st)
```

Комментарий исходника

```
Reset a resampler so a new (unrelated) stream can be processed.
@param st Resampler state
```

<a id="sym-2086193"></a>

## speex_resampler_strerror

Source/ThirdParty/libOpus/opus-1.3.1-12/include/speex_resampler.h, строка 344 · prototype

```
const char * speex_resampler_strerror(int err)
```

Комментарий исходника

```
Returns the English meaning for an error code
@param err Error code
@return English string
```

<a id="sym-2086194"></a>

## readpng_version_info

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng.h, строка 79 · prototype

```
void readpng_version_info(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086195"></a>

## readpng_init

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng.h, строка 81 · prototype

```
int readpng_init(FILE * infile,ulg * pWidth,ulg * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086196"></a>

## readpng_get_bgcolor

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng.h, строка 83 · prototype

```
int readpng_get_bgcolor(uch * bg_red,uch * bg_green,uch * bg_blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086197"></a>

## readpng_get_image

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng.h, строка 85 · prototype

```
uch * readpng_get_image(double display_exponent,int * pChannels,ulg * pRowbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086198"></a>

## readpng_cleanup

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng.h, строка 88 · prototype

```
void readpng_cleanup(int free_image_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086199"></a>

## readpng2_version_info

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng2.h, строка 108 · prototype

```
void readpng2_version_info(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086200"></a>

## readpng2_check_sig

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng2.h, строка 110 · prototype

```
int readpng2_check_sig(uch * sig,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086201"></a>

## readpng2_init

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng2.h, строка 112 · prototype

```
int readpng2_init(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086202"></a>

## readpng2_decode_data

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng2.h, строка 114 · prototype

```
int readpng2_decode_data(mainprog_info * mainprog_ptr,uch * rawbuf,ulg length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086203"></a>

## readpng2_cleanup

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/readpng2.h, строка 116 · prototype

```
void readpng2_cleanup(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086204"></a>

## writepng_version_info

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 123 · prototype

```
void writepng_version_info(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086205"></a>

## writepng_init

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 125 · prototype

```
int writepng_init(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086206"></a>

## writepng_encode_image

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 127 · prototype

```
int writepng_encode_image(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086207"></a>

## writepng_encode_row

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 129 · prototype

```
int writepng_encode_row(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086208"></a>

## writepng_encode_finish

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 131 · prototype

```
int writepng_encode_finish(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086209"></a>

## writepng_cleanup

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/gregbook/writepng.h, строка 133 · prototype

```
void writepng_cleanup(mainprog_info * mainprog_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086210"></a>

## sRGB_from_linear

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/tools/sRGB.h, строка 18 · function

```
double sRGB_from_linear(double l)
```

AST · строки 18–27

```
20 Если (l <= 0.0031308)
21   Обновляет l операцией *= с 12.92
23 Иначе
24   Записывает в l значение 1.055 * pow(l, 1/2.4) - 0.055
26 Возвращает l
```

<a id="sym-2086211"></a>

## linear_from_sRGB

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/tools/sRGB.h, строка 30 · function

```
double linear_from_sRGB(double s)
```

AST · строки 30–37

```
32 Если (s <= 0.04045)
33   Возвращает s / 12.92
35 Иначе
36   Возвращает pow((s+0.055)/1.055, 2.4)
```

<a id="sym-2086212"></a>

## YfromRGB

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/tools/sRGB.h, строка 40 · function

```
double YfromRGB(double r,double g,double b)
```

AST · строки 40–46

```
45 Возвращает 0.2126 * r + 0.7152 * g + 0.0722 * b
```

<a id="sym-2086213"></a>

## PngFileInitialize

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 16 · prototype

```
void PngFileInitialize(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086214"></a>

## PngFileOpenDlg

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 17 · prototype

```
BOOL PngFileOpenDlg(HWND hwnd,PTSTR pstrFileName,PTSTR pstrTitleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086215"></a>

## PngFileSaveDlg

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 18 · prototype

```
BOOL PngFileSaveDlg(HWND hwnd,PTSTR pstrFileName,PTSTR pstrTitleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086216"></a>

## PngLoadImage

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 20 · prototype

```
BOOL PngLoadImage(PTSTR pstrFileName,png_byte ** ppbImageData,int * piWidth,int * piHeight,int * piChannels,png_color * pBkgColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086217"></a>

## PngSaveImage

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 22 · prototype

```
BOOL PngSaveImage(PTSTR pstrFileName,png_byte * pDiData,int iWidth,int iHeight,png_color BkgColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086218"></a>

## png_read_data

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 26 · prototype

```
void png_read_data(png_structp png_ptr,png_bytep data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086219"></a>

## png_write_data

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 27 · prototype

```
void png_write_data(png_structp png_ptr,png_bytep data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086220"></a>

## png_flush

Source/ThirdParty/libPNG/libPNG-1.6.44/contrib/visupng/PngFile.h, строка 28 · prototype

```
void png_flush(png_structp png_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086221"></a>

## iplCreateContext

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 113 · prototype

```
IPLAPI IPLerror iplCreateContext(IPLLogFunction logCallback,IPLAllocateFunction allocateCallback,IPLFreeFunction freeCallback,IPLhandle * context)
```

Комментарий исходника

```
Creates a Context object. A Context object must be created before creating any other API objects.

 \param  logCallback         Callback for logging messages. Can be NULL.
 \param  allocateCallback    Callback for allocating memory. Can be NULL.
 \param  freeCallback        Callback for freeing memory. Can be NULL.
 \param  context             [out] Handle to the created Context object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086222"></a>

## iplDestroyContext

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 123 · prototype

```
IPLAPI IPLvoid iplDestroyContext(IPLhandle * context)
```

Комментарий исходника

```
Destroys a Context object. If any other API objects are still referencing the Context object, it will not be
 destroyed; destruction occurs when the Context object's reference count reaches zero.

 \param  context             [in, out] Address of a handle to the Context object to destroy.
```

<a id="sym-2086223"></a>

## iplCleanup

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 128 · prototype

```
IPLAPI IPLvoid iplCleanup()
```

Комментарий исходника

```
Performs last-minute cleanup and finalization. This function must be the last API function to be called before
 your application exits.
```

<a id="sym-2086224"></a>

## iplCalculateRelativeDirection

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 178 · prototype

```
IPLAPI IPLVector3 iplCalculateRelativeDirection(IPLVector3 sourcePosition,IPLVector3 listenerPosition,IPLVector3 listenerAhead,IPLVector3 listenerUp)
```

Комментарий исходника

```
Calculates the relative direction from the listener to a sound source. The returned direction
 vector is expressed in the listener's coordinate system.

 \param  sourcePosition      World-space coordinates of the source.
 \param  listenerPosition    World-space coordinates of the listener.
 \param  listenerAhead       World-space unit-length vector pointing ahead relative to the listener.
 \param  listenerUp          World-space unit-length vector pointing up relative to the listener.

 \return A unit-length vector in the listener's coordinate space, pointing from the listener to the source.
```

<a id="sym-2086225"></a>

## iplCreateComputeDevice

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 265 · prototype

```
IPLAPI IPLerror iplCreateComputeDevice(IPLhandle context,IPLComputeDeviceFilter deviceFilter,IPLhandle * device)
```

Комментарий исходника

```
Creates a Compute Device object. The same Compute Device must be used by the game engine and audio engine
 parts of the Phonon integration. Depending on the OpenCL driver and device, this function may take some
 time to execute, so do not call it from performance-sensitive code.

 \param  context         The Context object used by the game engine.
\param	deviceFilter    Constraints on the type of device to create.
 \param  device          [out] Handle to the created Compute Device object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086226"></a>

## iplDestroyComputeDevice

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 272 · prototype

```
IPLAPI IPLvoid iplDestroyComputeDevice(IPLhandle * device)
```

Комментарий исходника

```
Destroys a Compute Device object. If any other API objects are still referencing the Compute Device object,
 it will not be destroyed; destruction occurs when the object's reference count reaches zero.

 \param  device  [in, out] Address of a handle to the Compute Device object to destroy.
```

<a id="sym-2086227"></a>

## iplCreateScene

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 593 · prototype

```
IPLAPI IPLerror iplCreateScene(IPLhandle context,IPLhandle computeDevice,IPLSimulationSettings simulationSettings,IPLint32 numMaterials,IPLMaterial * materials,IPLClosestHitCallback closestHitCallback,IPLAnyHitCallback anyHitCallback,IPLBatchedClosestHitCallback batchedClosestHitCallback,IPLBatchedAnyHitCallback batchedAnyHitCallback,IPLvoid * userData,IPLhandle * scene)
```

Комментарий исходника

```
Creates a Scene object. A Scene object does not store any geometry information on its own; for that you
 need to create one or more Static Mesh objects and add them to the Scene object. The Scene object
 does contain an array of materials; all triangles in all Static Mesh objects refer to this array in order
 to specify their material properties.

 \param  context             The Context object used by the game engine.
 \param  computeDevice       Handle to a Compute Device object. Only required if using Radeon Rays for
                             ray tracing, may be \c NULL otherwise.
 \param  simulationSettings  The settings to use for simulation.
 \param  numMaterials        The number of materials that are used to describe the various surfaces in
                             the scene. Materials may not be added or removed once the Scene object is
                             created.
 \param  materials           Array containing all the materials in the Scene object. The number of
                             \c IPLMaterial objects in the array must be equal to the value of \c numMaterials
                             passed to \c ::iplCreateScene.
 \param  closestHitCallback          Pointer to a function that returns the closest hit along a ray.
 \param  anyHitCallback              Pointer to a function that returns whether a ray hits anything.
 \param  batchedClosestHitCallback   Pointer to a function that returns the closests hits along each ray in a
                                     batch of rays. Can be \c NULL. If not \c NULL, then this function is used
                                     instead of \c closestHitCallback.
 \param  batchedAnyHitCallback       Pointer to a function that returns, for each ray in a batch of rays,
                                     whether the ray hits anything. Can be \c NULL. If not \c NULL, then this
                                     function is used instead of \c anyHitCallback.
 \param  userData                    Pointer to a block of memory containing arbitrary data for use
                                     by the closest hit and any hit callbacks.
 \param  scene               [out] Handle to the created Scene object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086228"></a>

## iplDestroyScene

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 606 · prototype

```
IPLAPI IPLvoid iplDestroyScene(IPLhandle * scene)
```

Комментарий исходника

```
Destroys a Scene object. If any other API objects are still referencing the Scene object, it will not be
 destroyed; destruction occurs when the object's reference count reaches zero.

 \param  scene               [in, out] Address of a handle to the Scene object to destroy.
```

<a id="sym-2086229"></a>

## iplCreateStaticMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 630 · prototype

```
IPLAPI IPLerror iplCreateStaticMesh(IPLhandle scene,IPLint32 numVertices,IPLint32 numTriangles,IPLVector3 * vertices,IPLTriangle * triangles,IPLint32 * materialIndices,IPLhandle * staticMesh)
```

Комментарий исходника

```
Creates a Static Mesh object. A Static Mesh object represents a triangle mesh that does not change after it
 is created. A Static Mesh object also contains a mapping between each of its triangles and their acoustic
 material properties. Static Mesh objects should be used for scene geometry that is guaranteed to never change,
 such as rooms, buildings, or triangulated terrain. A Scene object may contain multiple Static Mesh objects,
 although typically one is sufficient.

 \param  scene               Handle to the Scene object to which to add the Static Mesh object.
 \param  numVertices         Number of vertices in the triangle mesh.
 \param  numTriangles        Number of triangles in the triangle mesh.
 \param  vertices            Array containing the coordinates of all vertices in the Static Mesh object.
                             The number of \c IPLVector3 objects in the array must be equal to the value of
                             \c numVertices passed to \c ::iplCreateStaticMesh.
 \param  triangles           Array containing all triangles in the Static Mesh object. The number of
                             \c IPLTriangle objects in the array must be equal to the value of
                             \c numTriangles passed to \c ::iplCreateStaticMesh.
 \param  materialIndices     Array containing material indices for all triangles in the Static Mesh object.
                             The number of material indices in the array must be equal to the value of
                             \c numTriangles passed to \c ::iplCreateStaticMesh.
 \param  staticMesh          [out] Handle to the created Static Mesh object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086230"></a>

## iplDestroyStaticMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 641 · prototype

```
IPLAPI IPLvoid iplDestroyStaticMesh(IPLhandle * staticMesh)
```

Комментарий исходника

```
Destroys a Static Mesh object. If any other API objects are still referencing the Static Mesh object, it will
 not be destroyed; destruction occurs when the object's reference count reaches zero. Since the Scene object
 maintains an internal reference to the Static Mesh object, you may call this function at any point after
 fully specifying the Static Mesh object using \c ::iplCreateStaticMesh.

 \param  staticMesh          [in, out] Address of a handle to the Static Mesh object to destroy.
```

<a id="sym-2086231"></a>

## iplSaveScene

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 653 · prototype

```
IPLAPI IPLint32 iplSaveScene(IPLhandle scene,IPLbyte * data)
```

Комментарий исходника

```
Serializes a Scene object to a byte array. This function can only be called on a Scene object that
 has been created using the Phonon built-in ray tracer.

 \param  scene               Handle to the Scene object.
 \param  data                [out] Byte array into which the Scene object will be serialized. It is the
                             caller's responsibility to manage memory for this array. The array must be large
                             enough to hold all the data in the Scene object. May be \c NULL, in which case
                             no data is returned; this is useful when finding out the size of the data stored
                             in the Scene object.
```

<a id="sym-2086232"></a>

## iplLoadScene

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 674 · prototype

```
IPLAPI IPLerror iplLoadScene(IPLhandle context,IPLSimulationSettings simulationSettings,IPLbyte * data,IPLint32 size,IPLhandle computeDevice,IPLLoadSceneProgressCallback progressCallback,IPLhandle * scene)
```

Комментарий исходника

```
Creates a Scene object based on data stored in a byte array.

 \param  context             The Context object used by the game engine.
 \param  simulationSettings  The settings to use for the simulation. This must exactly match the settings
                             that were used to create the original Scene object that was passed to
                             \c ::iplSaveScene, except for the \c sceneType and \c simulationType
                             data members. This allows you to use the same file to create a Scene object
                             that uses any ray tracer you prefer.
 \param  data                Byte array containing the serialized representation of the Scene object. Must
                             not be \c NULL.
 \param  size                Size (in bytes) of the serialized data.
 \param  computeDevice       Handle to a Compute Device object. Only required if using Radeon Rays for
                             ray tracing, may be \c NULL otherwise.
 \param  progressCallback    Pointer to a function that reports the percentage of this function's work
                             that has been completed. May be \c NULL.
 \param  scene               [out] Handle to the created Scene object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086233"></a>

## iplSaveSceneAsObj

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 685 · prototype

```
IPLAPI IPLvoid iplSaveSceneAsObj(IPLhandle scene,IPLstring fileBaseName)
```

Комментарий исходника

```
Saves a Scene object to an OBJ file. An OBJ file is a widely-supported 3D model file format, that can be
 displayed using a variety of software on most PC platforms. The OBJ file generated by this function can be
 useful for detecting problems that occur when exporting scene data from the game engine to Phonon. 
 This function can only be called on a Scene object that has been created using the Phonon built-in ray tracer.

 \param  scene               Handle to the Scene object.
 \param  fileBaseName        Absolute or relative path to the OBJ file to generate.
```

<a id="sym-2086234"></a>

## iplCreateInstancedMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 710 · prototype

```
IPLAPI IPLerror iplCreateInstancedMesh(IPLhandle scene,IPLhandle instancedScene,IPLMatrix4x4 transform,IPLhandle * instancedMesh)
```

Комментарий исходника

```
Creates an Instanced Mesh object. An Instanced Mesh takes one scene and positions it within another scene.
 This is useful if you have the same object, like a pillar, that you want to instantiate multiple times within
 the same scene. A scene can be instantiated multiple times within another scene, without incurring any significant
 memory overhead. The Instanced Mesh can be moved, rotated, and scaled freely at any time, providing an easy way to
 implement dynamic objects whose motion can be described purely in terms of rigid-body transformations.

 \param  scene               The scene in which to instantiate another scene.
 \param  instancedScene      The scene to instantiate.
 \param  transform           A transform matrix that maps from the coordinate space of \c instancedScene to the
                             coordinate space of \c scene. This is used to position and orient \c instancedScene
                             within \c scene. This parameter specifies the initial value of the transform; it can be
                             freely changed once the Instanced Mesh is created, using 
                             \c iplUpdateInstancedMeshTransform.
 \param  instancedMesh       [out] Handle to the created Instanced Mesh object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086235"></a>

## iplDestroyInstancedMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 720 · prototype

```
IPLAPI void iplDestroyInstancedMesh(IPLhandle * instancedMesh)
```

Комментарий исходника

```
Destroys an Instanced Mesh object. If any other API objects are still referencing the Instanced Mesh object,
 it will not be destroyed; destruction occurs when the object's reference count reaches zero.

 \param  instancedMesh       [in, out] Address of a handle to the Instanced Mesh object to destroy.
```

<a id="sym-2086236"></a>

## iplAddInstancedMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 731 · prototype

```
IPLAPI void iplAddInstancedMesh(IPLhandle scene,IPLhandle instancedMesh)
```

Комментарий исходника

```
Adds an Instanced Mesh object to a Scene object. This function should be called after \c iplCreateInstancedMesh, or
 at any point after calling \c iplRemoveInstancedMesh, for the Instanced Mesh to start affecting sound
 propagation.

 \param  scene               The Scene to which to add the Instanced Mesh. This must be the Scene which was passed
                             as the \c scene parameter when calling \c iplCreateInstancedMesh to create the
                             Instanced Mesh.
 \param  instancedMesh       The Instanced Mesh to add to the Scene.
```

<a id="sym-2086237"></a>

## iplRemoveInstancedMesh

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 740 · prototype

```
IPLAPI void iplRemoveInstancedMesh(IPLhandle scene,IPLhandle instancedMesh)
```

Комментарий исходника

```
Removes an Instanced Mesh object from a Scene object. After this function is called, the Instanced Mesh will stop
 affecting sound propagation, until a subsequent call to \c iplAddInstancedMesh.

 \param  scene               The Scene from which to remove the Instanced Mesh.
 \param  instancedMesh       The Instanced Mesh to remove from the Scene.
```

<a id="sym-2086238"></a>

## iplUpdateInstancedMeshTransform

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 750 · prototype

```
IPLAPI void iplUpdateInstancedMeshTransform(IPLhandle instancedMesh,IPLMatrix4x4 transform)
```

Комментарий исходника

```
Updates the local-to-world transform of an Instanced Mesh within a Scene. This function allows the Instanced
 Mesh to be moved, rotated, and scaled dynamically. After calling this function, you must call
 \c iplCommitScene for the changes to take effect.

 \param  instancedMesh       The Instanced Mesh whose transform is to be updated.
 \param  transform           The new 4x4 transform matrix.
```

<a id="sym-2086239"></a>

## iplCommitScene

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 759 · prototype

```
IPLAPI void iplCommitScene(IPLhandle scene)
```

Комментарий исходника

```
Commits a series of changes to Instanced Meshes in a Scene. This function should be called after any calls to
 \c iplUpdateInstancedMeshTransform for the changes to take effect. For best performance, call this function after
 all transforms have been updated for a given frame.

 \param  scene               The Scene to commit changes to.
```

<a id="sym-2086240"></a>

## iplCreateEnvironment

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 796 · prototype

```
IPLAPI IPLerror iplCreateEnvironment(IPLhandle context,IPLhandle computeDevice,IPLSimulationSettings simulationSettings,IPLhandle scene,IPLhandle probeManager,IPLhandle * environment)
```

Комментарий исходника

```
Creates an Environment object. It is necessary to call this function even if you are not using the sound
 propagation features of Phonon.

 \param  context             The Context object used by the game engine.
 \param  computeDevice       Handle to a Compute Device object. Only required if using Radeon Rays for
                             ray tracing, or if using TrueAudio Next for convolution, may be \c NULL otherwise.
 \param  simulationSettings  The settings to use for simulation. This must be the same settings passed to
                             \c ::iplCreateScene or \c ::iplLoadScene, whichever was used to create
                             the Scene object passed in the \c scene parameter to this function.
 \param  scene               The Scene object. May be \c NULL, in which case only direct sound will be 
                             simulated, without occlusion or any other indirect sound propagation.
 \param  probeManager        The Probe Manager object. May be \c NULL if not using baked data.
 \param  environment         [out] Handle to the created Environment object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086241"></a>

## iplDestroyEnvironment

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 804 · prototype

```
IPLAPI IPLvoid iplDestroyEnvironment(IPLhandle * environment)
```

Комментарий исходника

```
Destroys an Environment object. If any other API objects are still referencing the Environment object, it will
 not be destroyed; destruction occurs when the object's reference count reaches zero.

 \param  environment         [in, out] Address of a handle to the Environment object to destroy.
```

<a id="sym-2086242"></a>

## iplSetNumBounces

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 813 · prototype

```
IPLAPI IPLvoid iplSetNumBounces(IPLhandle environment,IPLint32 numBounces)
```

Комментарий исходника

```
Sets the number of bounces to use for real-time simulations that use an Environment object. Calling this
 function overrides the value of \c bounces set on the \c IPLSimulationSettings structure passed when
 calling \c ::iplCreateEnvironment to create this Environment object.

 \param  environment         Handle to an Environment object.
 \param  numBounces          The number of bounces to use for all subsequent simulations in the Environment.
```

<a id="sym-2086243"></a>

## iplMixAudioBuffers

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1019 · prototype

```
IPLAPI IPLvoid iplMixAudioBuffers(IPLint32 numBuffers,IPLAudioBuffer * inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Mixes a set of audio buffers.  This is primarily useful for mixing the output of multiple Panning Effect
 objects, before passing them to a single Virtual Surround Effect or a single Ambisonics Binaural Effect. This
 way, applications can significantly accelerate 3D audio rendering for large numbers of sources.

 \param  numBuffers          The number of input buffers to mix. Must be greater than 0.
 \param  inputAudio          Array of audio buffers to mix. All of these audio buffers must have identical
                             formats.
 \param  outputAudio         Audio buffer that will contain the mixed audio data. The format of this buffer
                             must be identical to all buffers contained in \c inputAudio.
```

<a id="sym-2086244"></a>

## iplInterleaveAudioBuffer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1027 · prototype

```
IPLAPI IPLvoid iplInterleaveAudioBuffer(IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Interleaves a deinterleaved audio buffer. The formats of \c inputAudio and \c outputAudio must be identical
 except for the \c channelOrder field.

 \param  inputAudio          The input audio buffer. This audio buffer must be deinterleaved.
 \param  outputAudio         The output audio buffer. This audio buffer must be interleaved.
```

<a id="sym-2086245"></a>

## iplDeinterleaveAudioBuffer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1035 · prototype

```
IPLAPI IPLvoid iplDeinterleaveAudioBuffer(IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Deinterleaves an interleaved audio buffer. The formats of \c inputAudio and \c outputAudio must be identical
 except for the \c channelOrder field.

 \param  inputAudio          The input audio buffer. This audio buffer must be interleaved.
 \param  outputAudio         The output audio buffer. This audio buffer must be deinterleaved.
```

<a id="sym-2086246"></a>

## iplConvertAudioBufferFormat

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1048 · prototype

```
IPLAPI IPLvoid iplConvertAudioBufferFormat(IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Converts the format of an audio buffer into the format of the output audio buffer. This is primarily useful
 for 360 video and audio authoring workflows. The following format conversions are supported:

 - mono to multi-channel speaker-based formats (stereo, quadraphonic, 5.1, 7.1)
 - multi-channel speaker-based (stereo, quadraphonic, 5.1, 7.1) to mono
 - stereo to 5.1 or 7.1
 - Ambisonics to multi-channel speaker-based (mono, stereo, quadraphonic, 5.1, 7.1)

 \param  inputAudio          The input audio buffer.
 \param  outputAudio         The output audio buffer.
```

<a id="sym-2086247"></a>

## iplCreateAmbisonicsRotator

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1069 · prototype

```
IPLAPI IPLerror iplCreateAmbisonicsRotator(IPLhandle context,IPLint32 order,IPLhandle * rotator)
```

Комментарий исходника

```
Creates an Ambisonics Rotator object. An Ambisonics Rotator object is used to apply an arbitrary rotation to
 audio data encoded in Ambisonics. This is primarily useful in the following situations:

 - If you have an Ambisonics audio buffer whose coefficients are defined relative to world space coordinates,
   you can convert them to listener space using an Ambisonics Rotator object. This is necessary when using a
   Convolution Effect object, since its output is defined in world space, and will not change if the listener
   looks around.

 - If your final mix is encoded in Ambisonics, and the user is using headphones with head tracking, you can use
   the Ambisonics Rotator object to make the sound field stay "in place" as the user looks around in the real
   world. This is achieved by using the Ambisonics Rotator object to apply the inverse of the user's rotation
   to the final mix.

 \param  context             The Context object used by the audio engine.
 \param  order               The order of the Ambisonics data to rotate.
 \param  rotator             [out] Handle to the created Ambisonics Rotator object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086248"></a>

## iplDestroyAmbisonicsRotator

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1075 · prototype

```
IPLAPI IPLvoid iplDestroyAmbisonicsRotator(IPLhandle * rotator)
```

Комментарий исходника

```
Destroys an Ambisonics Rotator object.

 \param  rotator             [in, out] Address of a handle to the Ambisonics Rotator object to destroy.
```

<a id="sym-2086249"></a>

## iplSetAmbisonicsRotation

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1084 · prototype

```
IPLAPI IPLvoid iplSetAmbisonicsRotation(IPLhandle rotator,IPLVector3 listenerAhead,IPLVector3 listenerUp)
```

Комментарий исходника

```
Specifies a rotation value. This function must be called before using \c ::iplRotateAmbisonicsAudioBuffer to
 rotate an Ambisonics-encoded audio buffer, or the resulting audio will be incorrect.

 \param  rotator             Handle to an Ambisonics Rotator object.
 \param  listenerAhead       Unit vector pointing in the direction in which the listener is looking.
 \param  listenerUp          Unit vector pointing upwards from the listener.
```

<a id="sym-2086250"></a>

## iplRotateAmbisonicsAudioBuffer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1096 · prototype

```
IPLAPI IPLvoid iplRotateAmbisonicsAudioBuffer(IPLhandle rotator,IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Rotates an Ambisonics-encoded audio buffer. The \c ::iplSetAmbisonicsRotation function must have been called
 prior to calling this function, or the resulting audio will be incorrect. It is possible to pass the same
 value for \c inputAudio and \c outputAudio. This results in in-place rotation of the Ambisonics data.

 \param  rotator             Handle to an Ambisonics Rotator object.
 \param  inputAudio          Audio buffer containing the Ambisonics-encoded data that is to be rotated. The
                             format of this buffer must be Ambisonics.
 \param  outputAudio         Audio buffer containing the rotated Ambisonics-encoded data. The format of this
                             buffer must be Ambisonics.
```

<a id="sym-2086251"></a>

## iplCreateBinauralRenderer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1151 · prototype

```
IPLAPI IPLerror iplCreateBinauralRenderer(IPLhandle context,IPLRenderingSettings renderingSettings,IPLHrtfParams params,IPLhandle * renderer)
```

Комментарий исходника

```
Creates a Binaural Renderer object. This function must be called before creating any Panning Effect objects,
 Object-Based Binaural Effect objects, Virtual Surround Effect objects, or Ambisonics Binaural Effect objects.
 Calling this function for the first time is somewhat expensive; avoid creating Binaural Renderer objects in
 your audio thread if at all possible. **This function is not thread-safe. It cannot be simultaneously called
 from multiple threads.**

 \param  context             The Context object used by the audio engine.
 \param  renderingSettings   An \c IPLRenderingSettings object describing the audio pipeline's DSP processing
                             parameters. These properties must remain constant throughout the lifetime of your
                             application.
 \param  params              Parameters describing the type of HRTF data you wish to use (built-in HRTF data or
                             your own custom HRTF data).
 \param  renderer            [out] Handle to the created Binaural Renderer object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086252"></a>

## iplDestroyBinauralRenderer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1159 · prototype

```
IPLAPI IPLvoid iplDestroyBinauralRenderer(IPLhandle * renderer)
```

Комментарий исходника

```
Destroys a Binaural Renderer object. If any other API objects are still referencing the Binaural Renderer
 object, it will not be destroyed; destruction occurs when the object's reference count reaches zero.

 \param  renderer            [in, out] Address of a handle to the Binaural Renderer object to destroy.
```

<a id="sym-2086253"></a>

## iplCreatePanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1191 · prototype

```
IPLAPI IPLerror iplCreatePanningEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates a Panning Effect object. This can be used to render a point source on surround speakers, or using
 Ambisonics.

 \param  renderer            Handle to a Binaural Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyPanningEffect for this effect object must use
                             \c IPLAudioBuffer objects with the same format as specified here. The input format
                             must not be Ambisonics.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from
                             this effect. All subsequent calls to \c ::iplApplyPanningEffect for this effect
                             object must use \c IPLAudioBuffer objects with the same format as specified here.
                             Any valid audio format may be specified as the output format.
 \param  effect              [out] Handle to the created Panning Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086254"></a>

## iplDestroyPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1198 · prototype

```
IPLAPI IPLvoid iplDestroyPanningEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys a Panning Effect object.

 \param  effect              [in, out] Address of a handle to the Panning Effect object to destroy.
```

<a id="sym-2086255"></a>

## iplApplyPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1214 · prototype

```
IPLAPI IPLvoid iplApplyPanningEffect(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLVector3 direction,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies 3D panning to a buffer of audio data, using the configuration of a Panning Effect object. The input
 audio is treated as emanating from a single point. If the input audio buffer contains more than one channel,
 it will automatically be downmixed to mono.

 \param  effect              Handle to a Panning Effect object.
 \param  binauralRenderer    Handle to a Binaural Renderer object that should be used to apply the panning
                             effect.
 \param  inputAudio          Audio buffer containing the data to render using 3D panning. The format of this
                             buffer must match the \c inputFormat parameter passed to \c ::iplCreatePanningEffect.
 \param  direction           Unit vector from the listener to the point source, relative to the listener's
                             coordinate system.
 \param  outputAudio         Audio buffer that should contain the rendered audio data. The format of this buffer
                             must match the \c outputFormat parameter passed to \c ::iplCreatePanningEffect.
```

<a id="sym-2086256"></a>

## iplFlushPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1223 · prototype

```
IPLAPI IPLvoid iplFlushPanningEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by a Panning Effect object. This is useful if the Panning Effect object
 is going to be disabled/unused for a few frames; resetting the internal state will prevent an audible glitch
 when the Panning Effect object is re-enabled at a later time.

 \param  effect              Handle to a Panning Effect object.
```

<a id="sym-2086257"></a>

## iplCreateBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1266 · prototype

```
IPLAPI IPLerror iplCreateBinauralEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates an Object-Based Binaural Effect object. This can be used to render a point source using HRTF-based
 binaural rendering.

 \param  renderer            Handle to a Binaural Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyBinauralEffect for this effect object must use
                             \c IPLAudioBuffer objects with the same format as specified here. The input format
                             must not be Ambisonics.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from this
                             effect. All subsequent calls to \c ::iplApplyBinauralEffect for this effect object
                             must use \c IPLAudioBuffer objects with the same format as specified here. The
                             output format must be stereo (2 channels).
 \param  effect              [out] Handle to the created Object-Based Binaural Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086258"></a>

## iplDestroyBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1274 · prototype

```
IPLAPI IPLvoid iplDestroyBinauralEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys an Object-Based Binaural Effect object.

 \param  effect              [in, out] Address of a handle to the Object-Based Binaural Effect object to
                             destroy.
```

<a id="sym-2086259"></a>

## iplApplyBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1300 · prototype

```
IPLAPI IPLvoid iplApplyBinauralEffect(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLVector3 direction,IPLHrtfInterpolation interpolation,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies HRTF-based binaural rendering to a buffer of audio data. The input audio is treated as emanating from
 a single point. If the input audio buffer contains more than one channel, it will automatically be downmixed to
 mono. Using bilinear interpolation (by setting \c interpolation to \c ::IPL_HRTFINTERPOLATION_BILINEAR) can
 incur a relatively high CPU cost. Use it only on sources where nearest-neighbor filtering
 (\c ::IPL_HRTFINTERPOLATION_NEAREST) produces suboptimal results. Typically, bilinear filtering is most useful
 for wide-band noise-like sounds, such as radio static, mechanical noise, fire, etc.

 \param  effect              Handle to an Object-Based Binaural Effect object.
 \param  binauralRenderer    Handle to a Binaural Renderer object that should be used to apply the binaural
                             effect. Each Binaural Renderer corresponds to an HRTF (which may be loaded from
                             SOFA files); the value of this parameter determines which HRTF is used to
                             spatialize the input audio.
 \param  inputAudio          Audio buffer containing the data to render using binaural rendering. The format of
                             this buffer must match the \c inputFormat parameter passed to
                             \c ::iplCreateBinauralEffect.
 \param  direction           Unit vector from the listener to the point source, relative to the listener's
                             coordinate system.
 \param  interpolation       The interpolation technique to use when rendering a point source at a location
                             that is not contained in the measured HRTF data used by Phonon. **If using a custom
                             HRTF database, this value must be set to IPL_HRTFINTERPOLATION_BILINEAR.**
 \param  outputAudio         Audio buffer that should contain the rendered audio data. The format of this
                             buffer must match the \c outputFormat parameter passed to
                             \c ::iplCreateBinauralEffect.
```

<a id="sym-2086260"></a>

## iplApplyBinauralEffectWithParameters

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1303 · prototype

```
IPLAPI IPLvoid iplApplyBinauralEffectWithParameters(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLVector3 direction,IPLHrtfInterpolation interpolation,IPLAudioBuffer outputAudio,IPLfloat32 * leftDelay,IPLfloat32 * rightDelay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086261"></a>

## iplFlushBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1314 · prototype

```
IPLAPI IPLvoid iplFlushBinauralEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by an Object-Based Binaural Effect object. This is useful if the 
 Object-Based Binaural Effect object is going to be disabled/unused for a few frames; resetting the internal 
 state will prevent an audible glitch when the Object-Based Binaural Effect object is re-enabled at a later 
 time.

 \param  effect              Handle to an Object-Based Binaural Effect object.
```

<a id="sym-2086262"></a>

## iplCreateVirtualSurroundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1352 · prototype

```
IPLAPI IPLerror iplCreateVirtualSurroundEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates a Virtual Surround Effect object. This can be used to render a multichannel surround sound data using
 HRTF-based binaural rendering.

 \param  renderer            Handle to a Binaural Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyVirtualSurroundEffect for this effect object must
                             use \c IPLAudioBuffer objects with the same format as specified here. The input
                             format must not be Ambisonics.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from this
                             effect. All subsequent calls to \c ::iplApplyVirtualSurroundEffect for this effect
                             object must use \c IPLAudioBuffer objects with the same format as specified here.
                             The output format must be stereo (2 channels).
 \param  effect              [out] Handle to the created Virtual Surround Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086263"></a>

## iplDestroyVirtualSurroundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1359 · prototype

```
IPLAPI IPLvoid iplDestroyVirtualSurroundEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys a Virtual Surround Effect object.

 \param  effect              [in, out] Address of a handle to the Virtual Surround Effect object to destroy.
```

<a id="sym-2086264"></a>

## iplApplyVirtualSurroundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1377 · prototype

```
IPLAPI IPLvoid iplApplyVirtualSurroundEffect(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies HRTF-based binaural rendering to a buffer of multichannel audio data.

 \param  effect              Handle to a Virtual Surround Effect.
 \param  binauralRenderer    Handle to a Binaural Renderer object that should be used to apply the virtual surround
                             effect. Each Binaural Renderer corresponds to an HRTF (which may be loaded from
                             SOFA files); the value of this parameter determines which HRTF is used to
                             spatialize the input audio.
 \param  inputAudio          Audio buffer containing the data to render using binaural rendering. The format of
                             this buffer must match the \c inputFormat parameter passed to
                             \c ::iplCreateVirtualSurroundEffect.
 \param  outputAudio         Audio buffer that should contain the rendered audio data. The format of this buffer
                             must match the \c outputFormat parameter passed to
                             \c ::iplCreateVirtualSurroundEffect.

 \remark When using a custom HRTF database, calling this function is not supported.
```

<a id="sym-2086265"></a>

## iplFlushVirtualSurroundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1386 · prototype

```
IPLAPI IPLvoid iplFlushVirtualSurroundEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by a Virtual Surround Effect object. This is useful if the Virtual 
 Surround Effect object is going to be disabled/unused for a few frames; resetting the internal state will 
 prevent an audible glitch when the Virtual Surround Effect object is re-enabled at a later time.

 \param  effect              Handle to a Virtual Surround Effect object.
```

<a id="sym-2086266"></a>

## iplCreateAmbisonicsPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1427 · prototype

```
IPLAPI IPLerror iplCreateAmbisonicsPanningEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates an Ambisonics Panning Effect object. This can be used to render higher-order Ambisonics data using
 standard panning algorithms.

 \param  renderer            Handle to a Binaural Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyAmbisonicsPanningEffect for this effect object must
                             use \c IPLAudioBuffer objects with the same format as specified here. The input
                             format must be Ambisonics.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from this
                             effect. All subsequent calls to \c ::iplApplyAmbisonicsPanningEffect for this
                             effect object must use \c IPLAudioBuffer objects with the same format as specified
                             here.
 \param  effect              [out] Handle to the created Ambisonics Panning Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086267"></a>

## iplDestroyAmbisonicsPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1434 · prototype

```
IPLAPI IPLvoid iplDestroyAmbisonicsPanningEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys an Ambisonics Panning Effect object.

 \param  effect              [in, out] Address of a handle to the Ambisonics Panning Effect object to destroy.
```

<a id="sym-2086268"></a>

## iplApplyAmbisonicsPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1451 · prototype

```
IPLAPI IPLvoid iplApplyAmbisonicsPanningEffect(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies a panning-based rendering algorithm to a buffer of Ambisonics audio data. Ambisonics encoders and decoders
 use many different conventions to store the multiple Ambisonics channels, as well as different normalization
 schemes. Make sure that you correctly specify these settings when creating the Ambisonics Panning Effect
 object, otherwise the rendered audio will be incorrect.

 \param  effect              Handle to an Ambisonics Panning Effect object.
 \param  binauralRenderer    Handle to a Binaural Renderer object that should be used to apply the ambisonics panning
                             effect.
 \param  inputAudio          Audio buffer containing the data to render. The format of
                             this buffer must match the \c inputFormat parameter passed to
                             \c ::iplCreateAmbisonicsPanningEffect.
 \param  outputAudio         Audio buffer that should contain the rendered audio data. The format of this buffer
                             must match the \c outputFormat parameter passed to
                             \c ::iplCreateAmbisonicsPanningEffect.
```

<a id="sym-2086269"></a>

## iplFlushAmbisonicsPanningEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1460 · prototype

```
IPLAPI IPLvoid iplFlushAmbisonicsPanningEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by an Ambisonics Panning Effect object. This is useful if the Ambisonics 
 Panning Effect object is going to be disabled/unused for a few frames; resetting the internal state will 
 prevent an audible glitch when the Ambisonics Panning Effect object is re-enabled at a later time.

 \param  effect              Handle to an Ambisonics Panning Effect object.
```

<a id="sym-2086270"></a>

## iplCreateAmbisonicsBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1502 · prototype

```
IPLAPI IPLerror iplCreateAmbisonicsBinauralEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates an Ambisonics Binaural Effect object. This can be used to render higher-order Ambisonics data using
 HRTF-based binaural rendering.

 \param  renderer            Handle to a Binaural Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyAmbisonicsBinauralEffect for this effect object must
                             use \c IPLAudioBuffer objects with the same format as specified here. The input
                             format must be Ambisonics.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from this
                             effect. All subsequent calls to \c ::iplApplyAmbisonicsBinauralEffect for this
                             effect object must use \c IPLAudioBuffer objects with the same format as specified
                             here. The output format must be stereo (2 channels).
 \param  effect              [out] Handle to the created Ambisonics Binaural Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086271"></a>

## iplDestroyAmbisonicsBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1509 · prototype

```
IPLAPI IPLvoid iplDestroyAmbisonicsBinauralEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys an Ambisonics Binaural Effect object.

 \param  effect              [in, out] Address of a handle to the Ambisonics Binaural Effect object to destroy.
```

<a id="sym-2086272"></a>

## iplApplyAmbisonicsBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1530 · prototype

```
IPLAPI IPLvoid iplApplyAmbisonicsBinauralEffect(IPLhandle effect,IPLhandle binauralRenderer,IPLAudioBuffer inputAudio,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies HRTF-based binaural rendering to a buffer of Ambisonics audio data. Ambisonics encoders and decoders
 use many different conventions to store the multiple Ambisonics channels, as well as different normalization
 schemes. Make sure that you correctly specify these settings when creating the Ambisonics Binaural Effect
 object, otherwise the rendered audio will be incorrect.

 \param  effect              Handle to an Ambisonics Binaural Effect object.
 \param  binauralRenderer    Handle to a Binaural Renderer object that should be used to apply the ambisonics binaural
                             effect. Each Binaural Renderer corresponds to an HRTF (which may be loaded from
                             SOFA files); the value of this parameter determines which HRTF is used to
                             spatialize the input audio.
 \param  inputAudio          Audio buffer containing the data to render using binaural rendering. The format of
                             this buffer must match the \c inputFormat parameter passed to
                             \c ::iplCreateAmbisonicsBinauralEffect.
 \param  outputAudio         Audio buffer that should contain the rendered audio data. The format of this buffer
                             must match the \c outputFormat parameter passed to
                             \c ::iplCreateAmbisonicsBinauralEffect.

 \remark When using a custom HRTF database, calling this function is not supported.
```

<a id="sym-2086273"></a>

## iplFlushAmbisonicsBinauralEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1539 · prototype

```
IPLAPI IPLvoid iplFlushAmbisonicsBinauralEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by an Ambisonics Binaural Effect object. This is useful if the Ambisonics 
 Binaural Effect object is going to be disabled/unused for a few frames; resetting the internal state will 
 prevent an audible glitch when the Ambisonics Binaural Effect object is re-enabled at a later time.

 \param  effect              Handle to an Ambisonics Binaural Effect object.
```

<a id="sym-2086274"></a>

## iplCreateEnvironmentalRenderer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1583 · prototype

```
IPLAPI IPLerror iplCreateEnvironmentalRenderer(IPLhandle context,IPLhandle environment,IPLRenderingSettings renderingSettings,IPLAudioFormat outputFormat,IPLSimulationThreadCreateCallback threadCreateCallback,IPLSimulationThreadDestroyCallback threadDestroyCallback,IPLhandle * renderer)
```

Комментарий исходника

```
Creates an Environmental Renderer object.

 \param  context             The Context object used by the audio engine.
 \param  environment         Handle to an Environment object provided by the game engine. It is up to your
                             application to pass this handle from the game engine to the audio engine.
 \param  renderingSettings   An \c IPLRenderingSettings object describing the audio pipeline's DSP processing
                             parameters. These properties must remain constant throughout the lifetime of your
                             application.
 \param  outputFormat        The audio format of the output buffers passed to any subsequent call to
                             \c ::iplGetMixedEnvironmentalAudio. This format must not be changed once it is set
                             during the call to this function.
 \param  threadCreateCallback    Pointer to a function that will be called when the internal simulation thread
                                 is created. May be NULL.
 \param  threadDestroyCallback   Pointer to a function that will be called when the internal simulation thread
                                 is destroyed. May be NULL.
 \param  renderer            [out] Handle to the created Environmental Renderer object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086275"></a>

## iplDestroyEnvironmentalRenderer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1594 · prototype

```
IPLAPI IPLvoid iplDestroyEnvironmentalRenderer(IPLhandle * renderer)
```

Комментарий исходника

```
Destroys an Environmental Renderer object. If any other API objects are still referencing the Environmental
 Renderer object, the object will not be destroyed; it will only be destroyed once its reference count reaches
 zero.

 \param  renderer            [in, out] Address of a handle to the Environmental Renderer object to destroy.
```

<a id="sym-2086276"></a>

## iplGetEnvironmentForRenderer

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1596 · prototype

```
IPLAPI IPLhandle iplGetEnvironmentForRenderer(IPLhandle renderer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086277"></a>

## iplGetDirectSoundPath

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1726 · prototype

```
IPLAPI IPLDirectSoundPath iplGetDirectSoundPath(IPLhandle environment,IPLVector3 listenerPosition,IPLVector3 listenerAhead,IPLVector3 listenerUp,IPLSource source,IPLfloat32 sourceRadius,IPLDirectOcclusionMode occlusionMode,IPLDirectOcclusionMethod occlusionMethod)
```

Комментарий исходника

```
Calculates direct sound path parameters for a single source. It is up to the audio engine to perform audio
 processing that uses the information returned by this function.

 \param  environment         Handle to an Environment object.
 \param  listenerPosition    World-space position of the listener.
 \param  listenerAhead       Unit vector pointing in the direction in which the listener is looking.
 \param  listenerUp          Unit vector pointing upwards from the listener.
 \param  source              Position, orientation, and directivity of the source.
 \param  sourceRadius        Radius of the sphere defined around the source, for use with
                             \c ::IPL_DIRECTOCCLUSION_VOLUMETRIC only.
 \param  occlusionMode       Confuguring the occlusion mode for direct path.
 \param  occlusionMethod     Algorithm to use for checking for direct path occlusion.

 \return Parameters of the direct path from the source to the listener.
```

<a id="sym-2086278"></a>

## iplCreateDirectSoundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1767 · prototype

```
IPLAPI IPLerror iplCreateDirectSoundEffect(IPLhandle renderer,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates a Direct Sound Effect object.

 \param  renderer            Handle to an Environmental Renderer object.
 \param  inputFormat         The format of the audio buffers that will be passed as input to this effect. All
                             subsequent calls to \c ::iplApplyDirectSoundEffect for this effect object must use
                             \c IPLAudioBuffer objects with the same format as specified here.
 \param  outputFormat        The format of the audio buffers which will be used to retrieve the output from this
                             effect. All subsequent calls to \c ::iplApplyDirectSoundEffect for this effect 
                             object must use \c IPLAudioBuffer objects with the same format as specified here.
 \param  effect              [out] Handle to the created Direct Sound Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086279"></a>

## iplDestroyDirectSoundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1774 · prototype

```
IPLAPI IPLvoid iplDestroyDirectSoundEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys a Direct Sound Effect object.

 \param  effect              [in, out] Address of a handle to the Direct Sound Effect object to destroy.
```

<a id="sym-2086280"></a>

## iplApplyDirectSoundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1787 · prototype

```
IPLAPI IPLvoid iplApplyDirectSoundEffect(IPLhandle effect,IPLAudioBuffer inputAudio,IPLDirectSoundPath directSoundPath,IPLDirectSoundEffectOptions options,IPLAudioBuffer outputAudio)
```

Комментарий исходника

```
Applies various parameters in \c IPLDirectSoundPath to a buffer of audio data.

 \param  effect              Handle to a Direct Sound Effect object.
 \param  inputAudio          Audio buffer containing the dry audio data. The format of this buffer must match the
                             \c inputFormat parameter passed to \c ::iplCreateDirectSoundEffect.
 \param  directSoundPath     Parameters of the direct path from the source to the listener.
 \param  options             Specifies which parameters from \c IPLDirectSoundPath should be processed by
                             the Direct Sound Effect.
 \param  outputAudio         Audio buffer that should contain the wet audio data. The format of this buffer must
                             match the \c outputFormat parameter passed to \c ::iplCreateDirectSoundEffect.
```

<a id="sym-2086281"></a>

## iplFlushDirectSoundEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1797 · prototype

```
IPLAPI IPLvoid iplFlushDirectSoundEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by a Direct Sound Effect object. This is useful if the
 Direct Sound Effect object is going to be disabled/unused for a few frames; resetting the internal
 state will prevent an audible glitch when the Direct Sound Effect object is re-enabled at a later
 time.

 \param  effect              Handle to a Direct Sound Effect object.
```

<a id="sym-2086282"></a>

## iplCreateConvolutionEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1846 · prototype

```
IPLAPI IPLerror iplCreateConvolutionEffect(IPLhandle renderer,IPLBakedDataIdentifier identifier,IPLSimulationType simulationType,IPLAudioFormat inputFormat,IPLAudioFormat outputFormat,IPLhandle * effect)
```

Комментарий исходника

```
Creates a Convolution Effect object.

 \param  renderer            Handle to an Environmental Renderer object.
 \param  identifier          Unique identifier of the corresponding source, as defined in the baked data 
                             exported by the game engine. Each Convolution Effect object may have an identifier,
                             which is used only if the Environment object provided by the game engine uses baked
                             data for sound propagation. If so, the identifier of the Convolution Effect is used
                             to look up the appropriate information from the baked data. Multiple Convolution
                             Effect objects may be created with the same identifier; in that case they will use
                             the same baked data.
 \param  simulationType      Whether this Convolution Effect object should use baked data or real-time simulation.
 \param  inputFormat         Format of all audio buffers passed as input to
                             \c ::iplSetDryAudioForConvolutionEffect.
 \param  outputFormat        Format of all output audio buffers passed to \c ::iplGetWetAudioForConvolutionEffect.
 \param  effect              [out] Handle to the created Convolution Effect object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086283"></a>

## iplDestroyConvolutionEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1853 · prototype

```
IPLAPI IPLvoid iplDestroyConvolutionEffect(IPLhandle * effect)
```

Комментарий исходника

```
Destroys a Convolution Effect object.

 \param  effect              [in, out] Address of a handle to the Convolution Effect object to destroy.
```

<a id="sym-2086284"></a>

## iplSetConvolutionEffectIdentifier

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1862 · prototype

```
IPLAPI IPLvoid iplSetConvolutionEffectIdentifier(IPLhandle effect,IPLBakedDataIdentifier identifier)
```

Комментарий исходника

```
Changes the identifier associated with a Convolution Effect object. This is useful when using a static listener
 bake, where you may want to teleport the listener between two or more locations for which baked data has
 been generated.

 \param  effect              Handle to a Convolution Effect object.
 \param  identifier          The new identifier of the Convolution Effect object.
```

<a id="sym-2086285"></a>

## iplSetDryAudioForConvolutionEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1871 · prototype

```
IPLAPI IPLvoid iplSetDryAudioForConvolutionEffect(IPLhandle effect,IPLSource source,IPLAudioBuffer dryAudio)
```

Комментарий исходника

```
Specifies a frame of dry audio for a Convolution Effect object. This is the audio data to which sound
 propagation effects should be applied.

 \param  effect              Handle to a Convolution Effect object.
 \param  source              Position, orientation, and directivity of the sound source emitting the dry audio.
 \param  dryAudio            Audio buffer containing the dry audio data.
```

<a id="sym-2086286"></a>

## iplGetWetAudioForConvolutionEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1883 · prototype

```
IPLAPI IPLvoid iplGetWetAudioForConvolutionEffect(IPLhandle effect,IPLVector3 listenerPosition,IPLVector3 listenerAhead,IPLVector3 listenerUp,IPLAudioBuffer wetAudio)
```

Комментарий исходника

```
Retrieves a frame of wet audio from a Convolution Effect object. This is the result of applying sound
 propagation effects to the dry audio previously specified using \c ::iplSetDryAudioForConvolutionEffect.

 \param  effect              Handle to a Convolution Effect object.
 \param  listenerPosition    World-space position of the listener.
 \param  listenerAhead       Unit vector in the direction in which the listener is looking.
 \param  listenerUp          Unit vector pointing upwards from the listener.
 \param  wetAudio            Audio buffer which will be populated with the wet audio data.
```

<a id="sym-2086287"></a>

## iplGetMixedEnvironmentalAudio

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1898 · prototype

```
IPLAPI IPLvoid iplGetMixedEnvironmentalAudio(IPLhandle renderer,IPLVector3 listenerPosition,IPLVector3 listenerAhead,IPLVector3 listenerUp,IPLAudioBuffer mixedWetAudio)
```

Комментарий исходника

```
Retrieves a mixed frame of wet audio. This is the sum of all wet audio data from all Convolution Effect
 objects that were created using the given Environmental Renderer object. Unless using TrueAudio Next for
 convolution, this is likely to provide a significant performance boost to the audio thread as compared to
 calling \c ::iplGetWetAudioForConvolutionEffect for each Convolution Effect separately. On the other hand, doing
 so makes it impossible to apply additional DSP effects for specific sources before mixing.

 \param  renderer            Handle to an Environmental Renderer object.
 \param  listenerPosition    World-space position of the listener.
 \param  listenerAhead       Unit vector in the direction in which the listener is looking.
 \param  listenerUp          Unit vector pointing upwards from the listener.
 \param  mixedWetAudio       Audio buffer which will be populated with the wet audio data.
```

<a id="sym-2086288"></a>

## iplFlushConvolutionEffect

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1907 · prototype

```
IPLAPI IPLvoid iplFlushConvolutionEffect(IPLhandle effect)
```

Комментарий исходника

```
Resets any internal state maintained by a Convolution Effect object. This is useful if the Convolution Effect 
 object is going to be disabled/unused for a few frames; resetting the internal state will prevent an audible 
 glitch when the Convolution Effect object is re-enabled at a later time.

 \param  effect              Handle to a Convolution Effect object.
```

<a id="sym-2086289"></a>

## iplCreateProbeBox

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1985 · prototype

```
IPLAPI IPLerror iplCreateProbeBox(IPLhandle context,IPLhandle scene,IPLfloat32 * boxLocalToWorldTransform,IPLProbePlacementParams placementParams,IPLProbePlacementProgressCallback progressCallback,IPLhandle * probeBox)
```

Комментарий исходника

```
Generates probes within a box. This function should typically be called from the game engine's editor, in
 response to the user indicating that they want to generate probes in the scene.

 \param  context                     Handle to the Context object used by the game engine.
 \param  scene                       Handle to the Scene object.
 \param  boxLocalToWorldTransform    4x4 local to world transform matrix laid out in column-major format.
 \param  placementParams             Parameters specifying how probes should be generated.
 \param  progressCallback            Pointer to a function that reports the percentage of this function's 
                                     work that has been completed. May be \c NULL.
 \param  probeBox                    [out] Handle to the created Probe Box object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086290"></a>

## iplDestroyProbeBox

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 1993 · prototype

```
IPLAPI IPLvoid iplDestroyProbeBox(IPLhandle * probeBox)
```

Комментарий исходника

```
Destroys a Probe Box object.

 \param  probeBox            [in, out] Address of a handle to the Probe Box object to destroy.
```

<a id="sym-2086291"></a>

## iplGetProbeSpheres

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2008 · prototype

```
IPLAPI IPLint32 iplGetProbeSpheres(IPLhandle probeBox,IPLSphere * probeSpheres)
```

Комментарий исходника

```
Retrieves spheres describing the positions and influence radii of all probes in the Probe Box object. This
 function should typically be called from the game engine's editor, and the retrieved spheres should be used
 for visualization.

 \param  probeBox            Handle to a Probe Box object.
 \param  probeSpheres        [out] Array into which information about the probe spheres is returned. It is the
                             the caller's responsibility to manage memory for this array. The array must be
                             large enough to hold all the spheres in the Probe Box object. May be \c NULL, in
                             which case no spheres are returned; this is useful when finding out the number of
                             probes in the Probe Box object.

 \return The number of probes in the Probe Box object.
```

<a id="sym-2086292"></a>

## iplSaveProbeBox

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2022 · prototype

```
IPLAPI IPLint32 iplSaveProbeBox(IPLhandle probeBox,IPLbyte * data)
```

Комментарий исходника

```
Serializes a Probe Box object to a byte array. This is typically called by the game engine's editor in order
 to save the Probe Box object's data to disk.

 \param  probeBox            Handle to a Probe Box object.
 \param  data                [out] Byte array into which the Probe Box object will be serialized. It is the
                             caller's responsibility to manage memory for this array. The array must be large
                             enough to hold all the data in the Probe Box object. May be \c NULL, in which case
                             no data is returned; this is useful when finding out the size of the data stored
                             in the Probe Box object.

 \return Size (in bytes) of the serialized data.
```

<a id="sym-2086293"></a>

## iplLoadProbeBox

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2035 · prototype

```
IPLAPI IPLerror iplLoadProbeBox(IPLhandle context,IPLbyte * data,IPLint32 size,IPLhandle * probeBox)
```

Комментарий исходника

```
Deserializes a Probe Box object from a byte array. This is typically called by the game engine's editor when
 loading a Probe Box object from disk.

 \param  context             Handle to the Context object used by the game engine.
 \param  data                Byte array containing the serialized representation of the Probe Box object. Must
                             not be \c NULL.
 \param  size                Size (in bytes) of the serialized data.
 \param  probeBox            [out] Handle to the created Probe Box object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086294"></a>

## iplCreateProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2053 · prototype

```
IPLAPI IPLerror iplCreateProbeBatch(IPLhandle context,IPLhandle * probeBatch)
```

Комментарий исходника

```
Creates a Probe Batch object. A Probe Batch object represents a set of probes that are loaded and unloaded
 from memory as a unit when the game is played. A Probe Batch may contain probes from multiple Probe Boxes;
 multiple Probe Batches may contain probes from the same Probe Box. At run-time, Phonon does not use Probe
 Boxes, it only needs Probe Batches. The typical workflow is as follows:

 1.  Using the editor, the designer creates Probe Boxes to sample the scene.
 2.  Using the editor, the designer specifies Probe Batches, and decides which probes are part of each Probe
     Batch.
 3.  The editor saves the Probe Batches along with the rest of the scene data for use at run-time.
 4.  At run-time, Phonon uses the Probe Batches to retrieve baked data.

 \param  context             Handle to the Context object used by the game engine.
 \param  probeBatch          [out] Handle to the created Probe Batch object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086295"></a>

## iplDestroyProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2059 · prototype

```
IPLAPI IPLvoid iplDestroyProbeBatch(IPLhandle * probeBatch)
```

Комментарий исходника

```
Destroys a Probe Batch object.

 \param  probeBatch          [in, out] Address of a handle to the Probe Batch object to destroy.
```

<a id="sym-2086296"></a>

## iplAddProbeToBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2070 · prototype

```
IPLAPI IPLvoid iplAddProbeToBatch(IPLhandle probeBatch,IPLhandle probeBox,IPLint32 probeIndex)
```

Комментарий исходника

```
Adds a specific probe from a Probe Box to a Probe Batch. Once all probes in a Probe Box have been assigned to
 their respective Probe Batches, you can destroy the Probe Box object; the baked data for the probes will
 be retained by the Probe Batch.

 \param  probeBatch          Handle to a Probe Batch object into which the probe should be added.
 \param  probeBox            Handle to a Probe Box object from which the probe should be added.
 \param  probeIndex          Index of the probe to add. The index is defined relative to the array of probes
                             returned by \c ::iplGetProbeSpheres.
```

<a id="sym-2086297"></a>

## iplFinalizeProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2079 · prototype

```
IPLAPI IPLvoid iplFinalizeProbeBatch(IPLhandle probeBatch)
```

Комментарий исходника

```
Finalizes the set of probes that comprise a Probe Batch. Calling this function builds internal data
 structures that are used to rapidly determine which probes influence any given point in 3D space. You may
 not call \c ::iplAddProbeToBatch after calling this function. You must call this function before calling
 \c ::iplAddProbeBatch to add this Probe Batch object to a Probe Manager object.

 \param  probeBatch          Handle to a ProbeBatch object.
```

<a id="sym-2086298"></a>

## iplSaveProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2093 · prototype

```
IPLAPI IPLint32 iplSaveProbeBatch(IPLhandle probeBatch,IPLbyte * data)
```

Комментарий исходника

```
Serializes a Probe Batch object to a byte array. This is typically called by the game engine's editor in order
 to save the Probe Batch object's data to disk.

 \param  probeBatch          Handle to a Probe Batch object.
 \param  data                [out] Byte array into which the Probe Batch object will be serialized. It is the
                             caller's responsibility to manage memory for this array. The array must be large
                             enough to hold all the data in the Probe Batch object. May be \c NULL, in which
                             case no data is returned; this is useful when finding out the size of the data
                             stored in the Probe Batch object.

 \return Size (in bytes) of the serialized data.
```

<a id="sym-2086299"></a>

## iplLoadProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2107 · prototype

```
IPLAPI IPLerror iplLoadProbeBatch(IPLhandle context,IPLbyte * data,IPLint32 size,IPLhandle * probeBatch)
```

Комментарий исходника

```
Deserializes a Probe Batch object from a byte array. This is typically called by the game engine's editor when
 loading a Probe Batch object from disk. Calling this function implicitly calls \c ::iplFinalizeProbeBatch, so
 you do not need to call it explicitly.

 \param  context             Handle to the Context object used by the game engine.
 \param  data                Byte array containing the serialized representation of the Probe Batch object. Must
                             not be \c NULL.
 \param  size                Size (in bytes) of the serialized data.
 \param  probeBatch          [out] Handle to the created Probe Batch object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086300"></a>

## iplCreateProbeManager

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2118 · prototype

```
IPLAPI IPLerror iplCreateProbeManager(IPLhandle context,IPLhandle * probeManager)
```

Комментарий исходника

```
Creates a Probe Manager object. A Probe Manager object manages a set of Probe Batch objects are runtime.
 It is typically exported from the game engine to the audio engine via an Environment object. Probe Batch
 objects can be dynamically added to or removed from a Probe Manager object.

 \param  context             Handle to the Context object used by the game engine.
 \param  probeManager        [out] Handle to the created Probe Manager object.

 \return Status code indicating whether or not the operation succeeded.
```

<a id="sym-2086301"></a>

## iplDestroyProbeManager

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2124 · prototype

```
IPLAPI IPLvoid iplDestroyProbeManager(IPLhandle * probeManager)
```

Комментарий исходника

```
Destroys a Probe Manager object.

 \param  probeManager        [in, out] Address of a handle to the Probe Manager object to destroy.
```

<a id="sym-2086302"></a>

## iplAddProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2132 · prototype

```
IPLAPI IPLvoid iplAddProbeBatch(IPLhandle probeManager,IPLhandle probeBatch)
```

Комментарий исходника

```
Adds a Probe Batch to a Probe Manager object. Once this function returns, probes in the Probe Batch will be
 used to calculate sound propagation effects.

 \param  probeManager        Handle to a Probe Manager object.
 \param  probeBatch          Handle to the Probe Batch object to add.
```

<a id="sym-2086303"></a>

## iplRemoveProbeBatch

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2140 · prototype

```
IPLAPI IPLvoid iplRemoveProbeBatch(IPLhandle probeManager,IPLhandle probeBatch)
```

Комментарий исходника

```
Removes a Probe Batch from a Probe Manager object. Once this function returns, probes in the Probe Batch will
 no longer be used to calculate sound propagation effects.

 \param  probeManager        Handle to a Probe Manager object.
 \param  probeBatch          Handle to the Probe Batch object to remove.
```

<a id="sym-2086304"></a>

## iplBakeReverb

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2190 · prototype

```
IPLAPI IPLvoid iplBakeReverb(IPLhandle environment,IPLhandle probeBox,IPLBakingSettings bakingSettings,IPLBakeProgressCallback progressCallback)
```

Комментарий исходника

```
Bakes reverb at all probes in a Probe Box. Phonon defines reverb as the indirect sound received at a probe
 when a source is placed at the probe's location. This is a time-consuming operation, and should typically be
 called from the game engine's editor. The \c numThreads set on the \c IPLSimulationSettings structure passed 
 when calling \c ::iplCreateEnvironment to create the Environment object are used for multi-threaded baking.

 \param  environment         Handle to an Environment object.
 \param  probeBox            Handle to the Probe Box containing the probes for which to bake reverb.
 \param  bakingSettings      The kind of acoustic responses to bake.
 \param  progressCallback    Pointer to a function that reports the percentage of this function's work that
                             has been completed. May be \c NULL.
```

<a id="sym-2086305"></a>

## iplBakePropagation

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2209 · prototype

```
IPLAPI IPLvoid iplBakePropagation(IPLhandle environment,IPLhandle probeBox,IPLSphere sourceInfluence,IPLBakedDataIdentifier sourceIdentifier,IPLBakingSettings bakingSettings,IPLBakeProgressCallback progressCallback)
```

Комментарий исходника

```
Bakes propagation effects from a specified source to all probes in a Probe Box. Sources are defined in terms
 of a position and a sphere of influence; all probes in the Probe Box that lie within the sphere of influence
 are processed by this function. This is a time-consuming operation, and should typically be called from the
 game engine's editor. The \c numThreads set on the \c IPLSimulationSettings structure passed when calling 
 \c ::iplCreateEnvironment to create the Environment object are used for multi-threaded baking.

 \param  environment         Handle to an Environment object.
 \param  probeBox            Handle to the Probe Box containing the probes for which to bake reverb.
 \param  sourceInfluence     Sphere defined by the source position (at its center) and its radius of
                             influence.
 \param  sourceIdentifier    Identifier of the source. At run-time, a Convolution Effect object can use this
                             identifier to look up the correct impulse response information.
 \param  bakingSettings      The kind of acoustic responses to bake.
 \param  progressCallback    Pointer to a function that reports the percentage of this function's work that
                             has been completed. May be \c NULL.
```

<a id="sym-2086306"></a>

## iplBakeStaticListener

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2227 · prototype

```
IPLAPI IPLvoid iplBakeStaticListener(IPLhandle environment,IPLhandle probeBox,IPLSphere listenerInfluence,IPLBakedDataIdentifier listenerIdentifier,IPLBakingSettings bakingSettings,IPLBakeProgressCallback progressCallback)
```

Комментарий исходника

```
Bakes propagation effects from all probes in a Probe Box to a specified listener. Listeners are defined
 solely by their position; their orientation may freely change at run-time. This is a time-consuming
 operation, and should typically be called from the game engine's editor. The \c numThreads set on the 
 \c IPLSimulationSettings structure passed when calling \c ::iplCreateEnvironment to create the Environment 
 object are used for multi-threaded baking.

 \param  environment         Handle to an Environment object.
 \param  probeBox            Handle to the Probe Box containing the probes for which to bake reverb.
 \param  listenerInfluence   Position and influence radius of the listener.
 \param  listenerIdentifier  Identifier of the listener. At run-time, a Convolution Effect object can use this
                             identifier to look up the correct impulse response information.
 \param  bakingSettings      The kind of acoustic responses to bake.
 \param  progressCallback    Pointer to a function that reports the percentage of this function's work that
                             has been completed. May be \c NULL.
```

<a id="sym-2086307"></a>

## iplCancelBake

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2235 · prototype

```
IPLAPI IPLvoid iplCancelBake()
```

Комментарий исходника

```
Cancels any bake operations that may be in progress. Typically, an application will call \c ::iplBakeReverb
 or \c ::iplBakePropagation in a separate thread from the editor's GUI thread, to keep the GUI responsive.
 This function can be called from the GUI thread to safely and prematurely terminate execution of any
 of these functions.
```

<a id="sym-2086308"></a>

## iplDeleteBakedDataByIdentifier

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2243 · prototype

```
IPLAPI IPLvoid iplDeleteBakedDataByIdentifier(IPLhandle probeBox,IPLBakedDataIdentifier identifier)
```

Комментарий исходника

```
Deletes all baked data in a Probe Box that is associated with a given source. If no such baked data
 exists, this function does nothing.

 \param  probeBox            Handle to a Probe Box object.
 \param  identifier          Identifier of the source whose baked data is to be deleted.
```

<a id="sym-2086309"></a>

## iplGetBakedDataSizeByIdentifier

Source/ThirdParty/libPhonon/phonon_api/include/phonon.h, строка 2253 · prototype

```
IPLAPI IPLint32 iplGetBakedDataSizeByIdentifier(IPLhandle probeBox,IPLBakedDataIdentifier identifier)
```

Комментарий исходника

```
Returns the size (in bytes) of the baked data stored in a Probe Box corresponding to a given source.
 This is useful for displaying statistics in the editor's GUI.

 \param  probeBox            Handle to a Probe Box object.
 \param  identifier          Identifier of the source whose baked data size is to be returned.

 \return Size (in bytes) of the baked data stored in the Probe Box corresponding to the source.
```

<a id="sym-2086310"></a>

## FLibSampleRateModule::StartupModule

Source/ThirdParty/libSampleRate/Private/LibSampleRateModule.cpp, строка 10 · function

```
void FLibSampleRateModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-2086311"></a>

## IMPLEMENT_MODULE

Source/ThirdParty/libSampleRate/Private/LibSampleRateModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FLibSampleRateModule,UELibSampleRate)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-2086312"></a>

## sinc_get_name

Source/ThirdParty/libSampleRate/Private/common.h, строка 131 · prototype

```
const char * sinc_get_name(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086368)

Комментарий исходника

```
In src_sinc.c
```

<a id="sym-2086313"></a>

## sinc_get_description

Source/ThirdParty/libSampleRate/Private/common.h, строка 132 · prototype

```
const char * sinc_get_description(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086369)

<a id="sym-2086314"></a>

## sinc_set_converter

Source/ThirdParty/libSampleRate/Private/common.h, строка 134 · prototype

```
enum:SRC_ERR sinc_set_converter(SRC_STATE * state,int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086370)

<a id="sym-2086315"></a>

## linear_get_name

Source/ThirdParty/libSampleRate/Private/common.h, строка 139 · prototype

```
const char * linear_get_name(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086349)

Комментарий исходника

```
In src_linear.c
```

<a id="sym-2086316"></a>

## linear_get_description

Source/ThirdParty/libSampleRate/Private/common.h, строка 140 · prototype

```
const char * linear_get_description(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086350)

<a id="sym-2086317"></a>

## linear_set_converter

Source/ThirdParty/libSampleRate/Private/common.h, строка 142 · prototype

```
enum:SRC_ERR linear_set_converter(SRC_STATE * state,int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086351)

<a id="sym-2086318"></a>

## zoh_get_name

Source/ThirdParty/libSampleRate/Private/common.h, строка 147 · prototype

```
const char * zoh_get_name(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086388)

Комментарий исходника

```
In src_zoh.c
```

<a id="sym-2086319"></a>

## zoh_get_description

Source/ThirdParty/libSampleRate/Private/common.h, строка 148 · prototype

```
const char * zoh_get_description(int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086389)

<a id="sym-2086320"></a>

## zoh_set_converter

Source/ThirdParty/libSampleRate/Private/common.h, строка 150 · prototype

```
enum:SRC_ERR zoh_set_converter(SRC_STATE * state,int src_enum)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086390)

<a id="sym-2086321"></a>

## fmod_one

Source/ThirdParty/libSampleRate/Private/common.h, строка 157 · function

```
double fmod_one(double x)
```

AST · строки 157–165

```
158 Объявляет — double res ;
160 Записывает в res значение x - lrint (x)
161 Если (res < 0.0)
162   Возвращает res + 1.0
164 Возвращает res
```

<a id="sym-2086322"></a>

## is_bad_src_ratio

Source/ThirdParty/libSampleRate/Private/common.h, строка 168 · function

```
int is_bad_src_ratio(double ratio)
```

AST · строки 168–170

```
169 Возвращает (ratio < (1.0 / SRC_MAX_RATIO) || ratio > (1.0 * SRC_MAX_RATIO))
```

<a id="sym-2086323"></a>

## psrc_set_converter

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 18 · prototype

```
int psrc_set_converter(SRC_STATE * state,int converter_type)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086344)

<a id="sym-2086324"></a>

## src_new

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 22 · function

```
SRC_STATE * src_new(int converter_type,int channels,int * error)
```

AST · строки 22–55

```
24 Если (error)
25   Записывает в *error значение SRC_ERR_NO_ERROR
27 Если (channels < 1)
28   Если (error)
29     Записывает в *error значение SRC_ERR_BAD_CHANNEL_COUNT
30   Возвращает NULL
31 Операция — ;
33 Объявляет — SRC_STATE *state = (SRC_STATE*)FMemory::Malloc(sizeof(SRC_STATE));
34 Если (state == NULL)
35   Если (error)
36     Записывает в *error значение SRC_ERR_MALLOC_FAILED
37   Возвращает NULL
38 Операция — ;
40 Вызывает FMemory::Memset(state, 0, sizeof(SRC_STATE))
42 Записывает в state->channels значение channels
43 Записывает в state->mode значение SRC_MODE_PROCESS
45 Если (psrc_set_converter (state, converter_type) != SRC_ERR_NO_ERROR)
46   Если (error)
47     Записывает в *error значение SRC_ERR_BAD_CONVERTER
48   Вызывает FMemory::Free (state)
49   Записывает в state значение NULL
50 Операция — ;
52 Вызывает src_reset (state)
54 Возвращает state
```

<a id="sym-2086325"></a>

## src_clone

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 58 · function

```
SRC_STATE * src_clone(SRC_STATE * orig,int * error)
```

AST · строки 58–84

```
60 Объявляет — SRC_STATE *state ;
61 Объявляет — int copy_error ;
63 Если (error)
64   Записывает в *error значение SRC_ERR_NO_ERROR
66 Записывает в state значение (SRC_STATE*)FMemory::Malloc(sizeof(SRC_STATE))
67 Если (state == NULL)
68   Если (error)
69     Записывает в *error значение SRC_ERR_MALLOC_FAILED
70   Возвращает NULL
71 Операция — ;
73 Объявляет — SRC_STATE *orig_state = orig ;
74 Вызывает FMemory::Memcpy (state, orig_state, sizeof (SRC_STATE))
76 Если ((copy_error = orig_state->copy (orig_state, state)) != SRC_ERR_NO_ERROR)
77   Если (error)
78     Записывает в *error значение copy_error
79   Вызывает FMemory::Free (state)
80   Записывает в state значение NULL
81 Операция — ;
83 Возвращает state
```

<a id="sym-2086326"></a>

## src_callback_new

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 87 · function

```
SRC_STATE * src_callback_new(src_callback_t func,int converter_type,int channels,int * error,void * cb_data)
```

AST · строки 87–109

```
88 Объявляет — SRC_STATE *state ;
90 Если (func == NULL)
91   Если (error)
92     Записывает в *error значение SRC_ERR_BAD_CALLBACK
93   Возвращает NULL
94 Операция — ;
96 Если (error != NULL)
97   Записывает в *error значение 0
99 Если ((state = src_new (converter_type, channels, error)) == NULL)
100   Возвращает NULL
102 Вызывает src_reset (state)
104 Записывает в state->mode значение SRC_MODE_CALLBACK
105 Записывает в state->callback_func значение func
106 Записывает в state->user_callback_data значение cb_data
108 Возвращает state
```

<a id="sym-2086327"></a>

## src_delete

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 112 · function

```
SRC_STATE * src_delete(SRC_STATE * state)
```

AST · строки 112–122

```
114 Если (state)
115   Если (state->private_data)
116     Вызывает FMemory::Free (state->private_data)
117   Вызывает FMemory::Memset (state, 0, sizeof (SRC_STATE))
118   Вызывает FMemory::Free (state)
119 Операция — ;
121 Возвращает NULL
```

<a id="sym-2086328"></a>

## src_process

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 125 · function

```
int src_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 125–185

```
127 Объявляет — int error ;
129 Если (state == NULL)
130   Возвращает SRC_ERR_BAD_STATE
131 Если (state->vari_process == NULL || state->const_process == NULL)
132   Возвращает SRC_ERR_BAD_PROC_PTR
134 Если (state->mode != SRC_MODE_PROCESS)
135   Возвращает SRC_ERR_BAD_MODE
138 Если (data == NULL)
139   Возвращает SRC_ERR_BAD_DATA
142 Если ((data->data_in == NULL && data->input_frames > 0) || (data->data_out == NULL && data->output_frames > 0))
144   Возвращает SRC_ERR_BAD_DATA_PTR
147 Если (is_bad_src_ratio (data->src_ratio))
148   Возвращает SRC_ERR_BAD_SRC_RATIO
150 Если (data->input_frames < 0)
151   Записывает в data->input_frames значение 0
152 Если (data->output_frames < 0)
153   Записывает в data->output_frames значение 0
155 Если (data->data_in < data->data_out)
156   Если (data->data_in + data->input_frames * state->channels > data->data_out)
159     Возвращает SRC_ERR_DATA_OVERLAP
162 Иначе
162   Если (data->data_out + data->output_frames * state->channels > data->data_in)
167     Возвращает SRC_ERR_DATA_OVERLAP
171 Записывает в data->input_frames_used значение 0
172 Записывает в data->output_frames_gen значение 0
175 Если (state->last_ratio < (1.0 / SRC_MAX_RATIO))
176   Записывает в state->last_ratio значение data->src_ratio
179 Если (fabs (state->last_ratio - data->src_ratio) < 1e-15)
180   Записывает в error значение state->const_process (state, data)
181 Иначе
182   Записывает в error значение state->vari_process (state, data)
184 Возвращает error
```

<a id="sym-2086329"></a>

## src_callback_read

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 188 · function

```
long src_callback_read(SRC_STATE * state,double src_ratio,long frames,float * data)
```

AST · строки 188–277

```
190 Объявляет — SRC_DATA src_data ;
192 Объявляет — long output_frames_gen ;
193 Объявляет — enum SRC_ERR error = SRC_ERR_NO_ERROR;
195 Если (state == NULL)
196   Возвращает 0
198 Если (frames <= 0)
199   Возвращает 0
201 Если (state->mode != SRC_MODE_CALLBACK)
202   Записывает в state->error значение SRC_ERR_BAD_MODE
203   Возвращает 0
204 Операция — ;
206 Если (state->callback_func == NULL)
207   Записывает в state->error значение SRC_ERR_NULL_CALLBACK
208   Возвращает 0
209 Операция — ;
211 Вызывает FMemory::Memset (&src_data, 0, sizeof (src_data))
214 Если (is_bad_src_ratio (src_ratio))
215   Записывает в state->error значение SRC_ERR_BAD_SRC_RATIO
216   Возвращает 0
217 Операция — ;
220 Записывает в src_data.src_ratio значение src_ratio
221 Записывает в src_data.data_out значение data
222 Записывает в src_data.output_frames значение frames
224 Записывает в src_data.data_in значение state->saved_data
225 Записывает в src_data.input_frames значение state->saved_frames
227 Записывает в output_frames_gen значение 0
228 Цикл с условием — while (output_frames_gen < frames)
232   Объявляет — float dummy [1] ;
234   Если (src_data.input_frames == 0)
235     Объявляет — float *ptr = dummy ;
237     Записывает в src_data.input_frames значение state->callback_func (state->user_callback_data, &ptr)
238     Записывает в src_data.data_in значение ptr
240     Если (src_data.input_frames == 0)
241       Записывает в src_data.end_of_input значение 1
242   Операция — ;
249   Записывает в state->mode значение SRC_MODE_PROCESS
250   Записывает в error значение (SRC_ERR)src_process (state, &src_data)
251   Записывает в state->mode значение SRC_MODE_CALLBACK
253   Если (error != 0)
254     Выходит из ближайшего цикла или switch — break ;
256   Обновляет src_data.data_in операцией += с src_data.input_frames_used * state->channels
257   Обновляет src_data.input_frames операцией -= с src_data.input_frames_used
259   Обновляет src_data.data_out операцией += с src_data.output_frames_gen * state->channels
260   Обновляет src_data.output_frames операцией -= с src_data.output_frames_gen
262   Обновляет output_frames_gen операцией += с src_data.output_frames_gen
264   Если (src_data.end_of_input == SRC_TRUE && src_data.output_frames_gen == 0)
265     Выходит из ближайшего цикла или switch — break ;
266 Операция — ;
268 Записывает в state->saved_data значение src_data.data_in
269 Записывает в state->saved_frames значение src_data.input_frames
271 Если (error != 0)
272   Записывает в state->error значение error
273   Возвращает 0
274 Операция — ;
276 Возвращает output_frames_gen
```

<a id="sym-2086330"></a>

## src_set_ratio

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 283 · function

```
int src_set_ratio(SRC_STATE * state,double new_ratio)
```

AST · строки 283–296

```
285 Если (state == NULL)
286   Возвращает SRC_ERR_BAD_STATE
287 Если (state->vari_process == NULL || state->const_process == NULL)
288   Возвращает SRC_ERR_BAD_PROC_PTR
290 Если (is_bad_src_ratio (new_ratio))
291   Возвращает SRC_ERR_BAD_SRC_RATIO
293 Записывает в state->last_ratio значение new_ratio
295 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086331"></a>

## src_get_channels

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 299 · function

```
int src_get_channels(SRC_STATE * state)
```

AST · строки 299–307

```
301 Если (state == NULL)
302   Возвращает -SRC_ERR_BAD_STATE
303 Если (state->vari_process == NULL || state->const_process == NULL)
304   Возвращает -SRC_ERR_BAD_PROC_PTR
306 Возвращает state->channels
```

<a id="sym-2086332"></a>

## src_reset

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 310 · function

```
int src_reset(SRC_STATE * state)
```

AST · строки 310–327

```
312 Если (state == NULL)
313   Возвращает SRC_ERR_BAD_STATE
315 Если (state->reset != NULL)
316   Вызывает state->reset (state)
318 Записывает в state->last_position значение 0.0
319 Записывает в state->last_ratio значение 0.0
321 Записывает в state->saved_data значение NULL
322 Записывает в state->saved_frames значение 0
324 Записывает в state->error значение SRC_ERR_NO_ERROR
326 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086333"></a>

## src_get_name

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 334 · function

```
const char * src_get_name(int converter_type)
```

AST · строки 334–350

```
335 Объявляет — const char *desc = NULL;
337 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_SINC
338   Если ((desc = sinc_get_name (converter_type)) != NULL)
339     Возвращает desc
341 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_ZERO_ORDER_HOLD
342   Если ((desc = zoh_get_name (converter_type)) != NULL)
343     Возвращает desc
345 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_LINEAR
346   Если ((desc = linear_get_name (converter_type)) != NULL)
347     Возвращает desc
349 Возвращает desc
```

<a id="sym-2086334"></a>

## src_get_description

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 353 · function

```
const char * src_get_description(int converter_type)
```

AST · строки 353–369

```
354 Объявляет — const char *desc = NULL;
356 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_SINC
357   Если ((desc = sinc_get_description (converter_type)) != NULL)
358     Возвращает desc
360 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_ZERO_ORDER_HOLD
361   Если ((desc = zoh_get_description (converter_type)) != NULL)
362     Возвращает desc
364 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_LINEAR
365   Если ((desc = linear_get_description (converter_type)) != NULL)
366     Возвращает desc
368 Возвращает desc
```

<a id="sym-2086335"></a>

## src_get_version

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 372 · function

```
const char * src_get_version(void)
```

AST · строки 372–374

```
373 Возвращает PACKAGE "-" VERSION " (c) 2002-2008 Erik de Castro Lopo"
```

<a id="sym-2086336"></a>

## src_is_valid_ratio

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 377 · function

```
int src_is_valid_ratio(double ratio)
```

AST · строки 377–383

```
379 Если (is_bad_src_ratio (ratio))
380   Возвращает SRC_FALSE
382 Возвращает SRC_TRUE
```

<a id="sym-2086337"></a>

## src_error

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 390 · function

```
int src_error(SRC_STATE * state)
```

AST · строки 390–394

```
391 Если (state)
392   Возвращает state->error
393 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086338"></a>

## src_strerror

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 397 · function

```
const char * src_strerror(int error)
```

AST с фрагментами · строки 397–456

```
399 Выбор ветви — switch (error)
400   Ветка SRC_ERR_NO_ERROR
401     Возвращает "No error."
402   Ветка SRC_ERR_MALLOC_FAILED
403     Возвращает "Malloc failed."
404   Ветка SRC_ERR_BAD_STATE
405     Возвращает "SRC_STATE pointer is NULL."
406   Ветка SRC_ERR_BAD_DATA
407     Возвращает "SRC_DATA pointer is NULL."
408   Ветка SRC_ERR_BAD_DATA_PTR
409     Возвращает "SRC_DATA->data_out or SRC_DATA->data_in is NULL."
410   Ветка SRC_ERR_NO_PRIVATE
411     Возвращает "Internal error. No private data."
413   Ветка SRC_ERR_BAD_SRC_RATIO
414     Возвращает "SRC ratio outside [1/"
414     Операция — SRC_MAX_RATIO_STR ", " SRC_MAX_RATIO_STR "] range."
416   Ветка SRC_ERR_BAD_SINC_STATE
417     Возвращает "src_process() called without reset after end_of_input."
418   Ветка SRC_ERR_BAD_PROC_PTR
419     Возвращает "Internal error. No process pointer."
420   Ветка SRC_ERR_SHIFT_BITS
421     Возвращает "Internal error. SHIFT_BITS too large."
422   Ветка SRC_ERR_FILTER_LEN
423     Возвращает "Internal error. Filter length too large."
424   Ветка SRC_ERR_BAD_CONVERTER
425     Возвращает "Bad converter number."
426   Ветка SRC_ERR_BAD_CHANNEL_COUNT
427     Возвращает "Channel count must be >= 1."
428   Ветка SRC_ERR_SINC_BAD_BUFFER_LEN
429     Возвращает "Internal error. Bad buffer length. Please report this."
430   Ветка SRC_ERR_SIZE_INCOMPATIBILITY
431     Возвращает "Internal error. Input data / internal buffer size difference. Please report this."
432   Ветка SRC_ERR_BAD_PRIV_PTR
433     Возвращает "Internal error. Private pointer is NULL. Please report this."
434   Ветка SRC_ERR_DATA_OVERLAP
435     Возвращает "Input and output data arrays overlap."
436   Ветка SRC_ERR_BAD_CALLBACK
437     Возвращает "Supplied callback function pointer is NULL."
438   Ветка SRC_ERR_BAD_MODE
439     Возвращает "Calling mode differs from initialisation mode (ie process v callback)."
440   Ветка SRC_ERR_NULL_CALLBACK
441     Возвращает "Callback function pointer is NULL in src_callback_read ()."
442   Ветка SRC_ERR_NO_VARIABLE_RATIO
443     Возвращает "This converter only allows constant conversion ratios."
444   Ветка SRC_ERR_SINC_PREPARE_DATA_BAD_LEN
445     Возвращает "Internal error : Bad length in prepare_data ()."
446   Ветка SRC_ERR_BAD_INTERNAL_STATE
447     Возвращает "Error : Someone is trampling on my internal state."
449   Ветка SRC_ERR_MAX_ERROR
450     Возвращает "Placeholder. No error defined for this error number."
452   Ветка default
452     Выходит из ближайшего цикла или switch — break ;
455 Возвращает NULL
```

<a id="sym-2086339"></a>

## src_simple

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 464 · function

```
int src_simple(SRC_DATA * src_data,int converter,int channels)
```

AST · строки 464–478

```
465 Объявляет — SRC_STATE *src_state ;
466 Объявляет — int error ;
468 Если ((src_state = src_new (converter, channels, &error)) == NULL)
469   Возвращает error
471 Записывает в src_data->end_of_input значение 1
473 Записывает в error значение src_process (src_state, src_data)
475 Вызывает src_delete (src_state)
477 Возвращает error
```

<a id="sym-2086340"></a>

## src_short_to_float_array

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 481 · function

```
void src_short_to_float_array(const short * in,float * out,int len)
```

AST · строки 481–489

```
483 Цикл с условием — while (len)
484   Операция — len --
485   Записывает в out [len] значение (float) (in [len] / (1.0 * 0x8000))
486 Операция — ;
488 Завершает вызов без значения
```

<a id="sym-2086341"></a>

## src_float_to_short_array

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 492 · function

```
void src_float_to_short_array(const float * in,short * out,int len)
```

AST · строки 492–505

```
494 Цикл с условием — while (len)
495   Объявляет — float scaled_value ;
496   Операция — len --
497   Записывает в scaled_value значение in [len] * 32768.f
498   Если (scaled_value >= 32767.f)
499     Записывает в out [len] значение 32767
500   Иначе
500     Если (scaled_value <= -32768.f)
501       Записывает в out [len] значение -32768
502     Иначе
503       Записывает в out [len] значение (short) (lrintf (scaled_value))
```

<a id="sym-2086342"></a>

## src_int_to_float_array

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 508 · function

```
void src_int_to_float_array(const int * in,float * out,int len)
```

AST · строки 508–516

```
510 Цикл с условием — while (len)
511   Операция — len --
512   Записывает в out [len] значение (float) (in [len] / (8.0 * 0x10000000))
513 Операция — ;
515 Завершает вызов без значения
```

<a id="sym-2086343"></a>

## src_float_to_int_array

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 519 · function

```
void src_float_to_int_array(const float * in,int * out,int len)
```

AST · строки 519–543

```
520 Объявляет — double scaled_value ;
522 Цикл с условием — while (len)
523   Операция — len --
525   Записывает в scaled_value значение in [len] * (8.0 * 0x10000000)
526   Ветка препроцессора — #if !CPU_CLIPS_POSITIVE
527     Если (scaled_value >= (1.0 * 0x7FFFFFFF))
528       Записывает в out [len] значение 0x7fffffff
529       Переходит к следующей итерации — continue ;
530     Операция — ;
533   Ветка препроцессора — #if !CPU_CLIPS_NEGATIVE
534     Если (scaled_value <= (-8.0 * 0x10000000))
535       Записывает в out [len] значение -1 - 0x7fffffff
536       Переходит к следующей итерации — continue ;
537     Операция — ;
540   Записывает в out [len] значение (int) lrint (scaled_value)
541 Операция — ;
```

<a id="sym-2086344"></a>

## psrc_set_converter

Source/ThirdParty/libSampleRate/Private/samplerate.cpp, строка 550 · function

```
int psrc_set_converter(SRC_STATE * state,int converter_type)
```

AST · строки 550–565

```
552 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_SINC
553   Если (sinc_set_converter (state, converter_type) == SRC_ERR_NO_ERROR)
554     Возвращает SRC_ERR_NO_ERROR
556 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_ZERO_ORDER_HOLD
557   Если (zoh_set_converter (state, converter_type) == SRC_ERR_NO_ERROR)
558     Возвращает SRC_ERR_NO_ERROR
560 Ветка препроцессора — #ifndef LIBSAMPLERATE_WITHOUT_LINEAR
561   Если (linear_set_converter (state, converter_type) == SRC_ERR_NO_ERROR)
562     Возвращает SRC_ERR_NO_ERROR
564 Возвращает SRC_ERR_BAD_CONVERTER
```

<a id="sym-2086345"></a>

## linear_vari_process

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 20 · prototype

```
enum:SRC_ERR linear_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086348)

<a id="sym-2086346"></a>

## linear_reset

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 21 · prototype

```
void linear_reset(SRC_STATE * state)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086352)

<a id="sym-2086347"></a>

## linear_copy

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 22 · prototype

```
enum:SRC_ERR linear_copy(SRC_STATE * from,SRC_STATE * to)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086353)

<a id="sym-2086348"></a>

## linear_vari_process

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 43 · function

```
enum:SRC_ERR linear_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 43–140

```
44 Объявляет — LINEAR_DATA *priv ;
45 Объявляет — double src_ratio, input_index, rem ;
46 Объявляет — int ch ;
48 Если (data->input_frames <= 0)
49   Возвращает SRC_ERR_NO_ERROR
51 Если (state->private_data == NULL)
52   Возвращает SRC_ERR_NO_PRIVATE
54 Записывает в priv значение (LINEAR_DATA*) state->private_data
56 Если (!priv->dirty)
58   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
59     Записывает в priv->last_value [ch] значение data->data_in [ch]
60   Записывает в priv->dirty значение true
61 Операция — ;
63 Записывает в priv->in_count значение data->input_frames * state->channels
64 Записывает в priv->out_count значение data->output_frames * state->channels
65 Записывает в priv->in_used значение priv->out_gen = 0
67 Записывает в src_ratio значение state->last_ratio
69 Если (is_bad_src_ratio (src_ratio))
70   Возвращает SRC_ERR_BAD_INTERNAL_STATE
72 Записывает в input_index значение state->last_position
75 Цикл с условием — while (input_index < 1.0 && priv->out_gen < priv->out_count)
77   Если (priv->in_used + state->channels * (1.0 + input_index) > priv->in_count)
78     Выходит из ближайшего цикла или switch — break ;
80   Если (priv->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > SRC_MIN_RATIO_DIFF)
81     Записывает в src_ratio значение state->last_ratio + priv->out_gen * (data->src_ratio - state->last_ratio) / priv->out_count
83   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
84     Записывает в data->data_out [priv->out_gen] значение (float) (priv->last_value [ch] + input_index * (data->data_in [ch] - priv->last_value [ch]))
86     Операция — priv->out_gen ++
87   Операция — ;
90   Обновляет input_index операцией += с 1.0 / src_ratio
91 Операция — ;
93 Записывает в rem значение fmod_one (input_index)
94 Обновляет priv->in_used операцией += с state->channels * lrint (input_index - rem)
95 Записывает в input_index значение rem
98 Цикл с условием — while (priv->out_gen < priv->out_count && priv->in_used + state->channels * input_index < priv->in_count)
100   Если (priv->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > SRC_MIN_RATIO_DIFF)
101     Записывает в src_ratio значение state->last_ratio + priv->out_gen * (data->src_ratio - state->last_ratio) / priv->out_count
103   Если (SRC_DEBUG && priv->in_used < state->channels && input_index < 1.0)
104     Вызывает printf ("Whoops!!!!   in_used : %ld     channels : %d     input_index : %f\n", priv->in_used, state->channels, input_index)
105     Вызывает exit (1)
106   Операция — ;
108   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
109     Записывает в data->data_out [priv->out_gen] значение (float) (data->data_in [priv->in_used - state->channels + ch] + input_index * (data->data_in [priv->in_used + ch] - data->data_in [priv->in_used - state->channels + ch]))
111     Операция — priv->out_gen ++
112   Операция — ;
115   Обновляет input_index операцией += с 1.0 / src_ratio
116   Записывает в rem значение fmod_one (input_index)
118   Обновляет priv->in_used операцией += с state->channels * lrint (input_index - rem)
119   Записывает в input_index значение rem
120 Операция — ;
122 Если (priv->in_used > priv->in_count)
123   Обновляет input_index операцией += с (priv->in_used - priv->in_count) / state->channels
124   Записывает в priv->in_used значение priv->in_count
125 Операция — ;
127 Записывает в state->last_position значение input_index
129 Если (priv->in_used > 0)
130   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
131     Записывает в priv->last_value [ch] значение data->data_in [priv->in_used - state->channels + ch]
134 Записывает в state->last_ratio значение src_ratio
136 Записывает в data->input_frames_used значение priv->in_used / state->channels
137 Записывает в data->output_frames_gen значение priv->out_gen / state->channels
139 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086349"></a>

## linear_get_name

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 146 · function

```
const char * linear_get_name(int src_enum)
```

AST · строки 146–152

```
148 Если (src_enum == SRC_LINEAR)
149   Возвращает "Linear Interpolator"
151 Возвращает NULL
```

<a id="sym-2086350"></a>

## linear_get_description

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 155 · function

```
const char * linear_get_description(int src_enum)
```

AST · строки 155–161

```
157 Если (src_enum == SRC_LINEAR)
158   Возвращает "Linear interpolator, very fast, poor quality."
160 Возвращает NULL
```

<a id="sym-2086351"></a>

## linear_set_converter

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 164 · function

```
enum:SRC_ERR linear_set_converter(SRC_STATE * state,int src_enum)
```

AST · строки 164–194

```
165 Объявляет — LINEAR_DATA *priv = NULL ;
167 Если (src_enum != SRC_LINEAR)
168   Возвращает SRC_ERR_BAD_CONVERTER
170 Если (state->private_data != NULL)
171   Вызывает FMemory::Free (state->private_data)
172   Записывает в state->private_data значение NULL
173 Операция — ;
175 Если (state->private_data == NULL)
177   Записывает в priv значение (LINEAR_DATA*)FMemory::Malloc(sizeof(LINEAR_DATA) + state->channels * sizeof(float))
178   Записывает в state->private_data значение priv
179 Операция — ;
181 Если (priv == NULL)
182   Возвращает SRC_ERR_MALLOC_FAILED
184 Записывает в priv->linear_magic_marker значение LINEAR_MAGIC_MARKER
186 Записывает в state->const_process значение linear_vari_process
187 Записывает в state->vari_process значение linear_vari_process
188 Записывает в state->reset значение linear_reset
189 Записывает в state->copy значение linear_copy
191 Вызывает linear_reset (state)
193 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086352"></a>

## linear_reset

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 200 · function

```
void linear_reset(SRC_STATE * state)
```

AST · строки 200–211

```
201 Объявляет — LINEAR_DATA *priv = NULL ;
203 Записывает в priv значение (LINEAR_DATA*) state->private_data
204 Если (priv == NULL)
205   Завершает вызов без значения
207 Записывает в priv->dirty значение false
208 Вызывает FMemory::Memset(priv->last_value, 0, sizeof (priv->last_value [0]) * state->channels)
210 Завершает вызов без значения
```

<a id="sym-2086353"></a>

## linear_copy

Source/ThirdParty/libSampleRate/Private/src_linear.cpp, строка 214 · function

```
enum:SRC_ERR linear_copy(SRC_STATE * from,SRC_STATE * to)
```

AST · строки 214–231

```
216 Если (from->private_data == NULL)
217   Возвращает SRC_ERR_NO_PRIVATE
219 Объявляет — LINEAR_DATA *to_priv = NULL ;
220 Объявляет — LINEAR_DATA* from_priv = (LINEAR_DATA*) from->private_data ;
221 Объявляет — size_t private_size = sizeof (*to_priv) + from->channels * sizeof (float) ;
223 Записывает в to_priv значение (LINEAR_DATA*)FMemory::Malloc(private_size)
224 Если (to_priv == NULL)
225   Возвращает SRC_ERR_MALLOC_FAILED
227 Вызывает FMemory::Memcpy (to_priv, from_priv, private_size)
228 Записывает в to->private_data значение to_priv
230 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086354"></a>

## sinc_multichan_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 63 · prototype

```
enum:SRC_ERR sinc_multichan_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086382)

<a id="sym-2086355"></a>

## sinc_hex_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 64 · prototype

```
enum:SRC_ERR sinc_hex_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086380)

<a id="sym-2086356"></a>

## sinc_quad_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 65 · prototype

```
enum:SRC_ERR sinc_quad_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086378)

<a id="sym-2086357"></a>

## sinc_stereo_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 66 · prototype

```
enum:SRC_ERR sinc_stereo_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086376)

<a id="sym-2086358"></a>

## sinc_mono_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 67 · prototype

```
enum:SRC_ERR sinc_mono_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086374)

<a id="sym-2086359"></a>

## prepare_data

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 69 · prototype

```
int prepare_data(SINC_FILTER * filter,int channels,SRC_DATA * data,int half_filter_chan_len)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086383)

<a id="sym-2086360"></a>

## sinc_reset

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 71 · prototype

```
void sinc_reset(SRC_STATE * state)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086371)

<a id="sym-2086361"></a>

## sinc_copy

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 72 · prototype

```
enum:SRC_ERR sinc_copy(SRC_STATE * from,SRC_STATE * to)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086372)

<a id="sym-2086362"></a>

## double_to_fp

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 75 · function

```
increment_t double_to_fp(double x)
```

AST · строки 75–77

```
76 Возвращает (increment_t) (lrint ((x) * FP_ONE))
```

<a id="sym-2086363"></a>

## int_to_fp

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 80 · function

```
increment_t int_to_fp(int x)
```

AST · строки 80–82

```
81 Возвращает (((increment_t) (x)) << SHIFT_BITS)
```

<a id="sym-2086364"></a>

## fp_to_int

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 85 · function

```
int fp_to_int(increment_t x)
```

AST · строки 85–87

```
86 Возвращает (((x) >> SHIFT_BITS))
```

<a id="sym-2086365"></a>

## fp_fraction_part

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 90 · function

```
increment_t fp_fraction_part(increment_t x)
```

AST · строки 90–92

```
91 Возвращает ((x) & ((((increment_t) 1) << SHIFT_BITS) - 1))
```

<a id="sym-2086366"></a>

## fp_to_double

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 95 · function

```
double fp_to_double(increment_t x)
```

AST · строки 95–97

```
96 Возвращает fp_fraction_part (x) * INV_FP_ONE
```

<a id="sym-2086367"></a>

## int_div_ceil

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 100 · function

```
int int_div_ceil(int divident,int divisor)
```

AST · строки 100–103

```
101 Вызывает assert (divident >= 0 && divisor > 0)
102 Возвращает (divident + (divisor - 1)) / divisor
```

<a id="sym-2086368"></a>

## sinc_get_name

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 109 · function

```
const char * sinc_get_name(int src_enum)
```

AST · строки 109–125

```
111 Выбор ветви — switch (src_enum)
112   Ветка SRC_SINC_BEST_QUALITY
113     Возвращает "Best Sinc Interpolator"
115   Ветка SRC_SINC_MEDIUM_QUALITY
116     Возвращает "Medium Sinc Interpolator"
118   Ветка SRC_SINC_FASTEST
119     Возвращает "Fastest Sinc Interpolator"
121   Ветка default
121     Выходит из ближайшего цикла или switch — break ;
122 Операция — ;
124 Возвращает NULL
```

<a id="sym-2086369"></a>

## sinc_get_description

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 128 · function

```
const char * sinc_get_description(int src_enum)
```

AST · строки 128–145

```
130 Выбор ветви — switch (src_enum)
131   Ветка SRC_SINC_FASTEST
132     Возвращает "Band limited sinc interpolation, fastest, 97dB SNR, 80% BW."
134   Ветка SRC_SINC_MEDIUM_QUALITY
135     Возвращает "Band limited sinc interpolation, medium quality, 121dB SNR, 90% BW."
137   Ветка SRC_SINC_BEST_QUALITY
138     Возвращает "Band limited sinc interpolation, best quality, 144dB SNR, 96% BW."
140   Ветка default
141     Выходит из ближайшего цикла или switch — break ;
142 Операция — ;
144 Возвращает NULL
```

<a id="sym-2086370"></a>

## sinc_set_converter

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 148 · function

```
enum:SRC_ERR sinc_set_converter(SRC_STATE * state,int src_enum)
```

AST · строки 148–245

```
149 Объявляет — SINC_FILTER *filter, temp_filter ;
150 Объявляет — increment_t count ;
151 Объявляет — uint32_t bits ;
154 Если (SHIFT_BITS >= sizeof (increment_t) * 8 - 1)
155   Возвращает SRC_ERR_SHIFT_BITS
157 Если (state->private_data != NULL)
158   Вызывает FMemory::Free (state->private_data)
159   Записывает в state->private_data значение NULL
160 Операция — ;
162 Вызывает FMemory::Memset (&temp_filter, 0, sizeof (temp_filter))
164 Записывает в temp_filter.sinc_magic_marker значение SINC_MAGIC_MARKER
166 Если (state->channels > ARRAY_LEN (temp_filter.left_calc))
167   Возвращает SRC_ERR_BAD_CHANNEL_COUNT
168 Иначе
168   Если (state->channels == 1)
169     Записывает в state->const_process значение sinc_mono_vari_process
170     Записывает в state->vari_process значение sinc_mono_vari_process
172   Иначе
173     Если (state->channels == 2)
174       Записывает в state->const_process значение sinc_stereo_vari_process
175       Записывает в state->vari_process значение sinc_stereo_vari_process
177     Иначе
178       Если (state->channels == 4)
179         Записывает в state->const_process значение sinc_quad_vari_process
180         Записывает в state->vari_process значение sinc_quad_vari_process
182       Иначе
183         Если (state->channels == 6)
184           Записывает в state->const_process значение sinc_hex_vari_process
185           Записывает в state->vari_process значение sinc_hex_vari_process
187         Иначе
188           Записывает в state->const_process значение sinc_multichan_vari_process
189           Записывает в state->vari_process значение sinc_multichan_vari_process
190 Операция — ;
191 Записывает в state->reset значение sinc_reset
192 Записывает в state->copy значение sinc_copy
194 Выбор ветви — switch (src_enum)
195   Ветка SRC_SINC_FASTEST
196     Записывает в temp_filter.coeffs значение fastest_coeffs.coeffs
197     Записывает в temp_filter.coeff_half_len значение ARRAY_LEN (fastest_coeffs.coeffs) - 2
198     Записывает в temp_filter.index_inc значение fastest_coeffs.increment
199     Выходит из ближайшего цикла или switch — break ;
201   Ветка SRC_SINC_MEDIUM_QUALITY
202     Записывает в temp_filter.coeffs значение slow_mid_qual_coeffs.coeffs
203     Записывает в temp_filter.coeff_half_len значение ARRAY_LEN (slow_mid_qual_coeffs.coeffs) - 2
204     Записывает в temp_filter.index_inc значение slow_mid_qual_coeffs.increment
205     Выходит из ближайшего цикла или switch — break ;
207   Ветка SRC_SINC_BEST_QUALITY
208     Записывает в temp_filter.coeffs значение slow_high_qual_coeffs.coeffs
209     Записывает в temp_filter.coeff_half_len значение ARRAY_LEN (slow_high_qual_coeffs.coeffs) - 2
210     Записывает в temp_filter.index_inc значение slow_high_qual_coeffs.increment
211     Выходит из ближайшего цикла или switch — break ;
213   Ветка default
214     Возвращает SRC_ERR_BAD_CONVERTER
215 Операция — ;
222 Записывает в temp_filter.b_len значение 3 * (int) lrint ((temp_filter.coeff_half_len + 2.0) / temp_filter.index_inc * SRC_MAX_RATIO + 1)
223 Записывает в temp_filter.b_len значение MAX (temp_filter.b_len, 4096)
224 Обновляет temp_filter.b_len операцией *= с state->channels
225 Обновляет temp_filter.b_len операцией += с 1
227 Если ((filter = (SINC_FILTER*)FMemory::Malloc(sizeof(SINC_FILTER) + sizeof(filter->buffer[0]) * (temp_filter.b_len + state->channels))) == NULL)
228   Возвращает SRC_ERR_MALLOC_FAILED
230 Записывает в *filter значение temp_filter
231 Вызывает FMemory::Memset (&temp_filter, 0xEE, sizeof (temp_filter))
233 Записывает в state->private_data значение filter
235 Вызывает sinc_reset (state)
237 Записывает в count значение filter->coeff_half_len
238 Цикл — for (bits = 0 ; (MAKE_INCREMENT_T (1) << bits) < count ; bits++)
239   Обновляет count операцией |= с (MAKE_INCREMENT_T (1) << bits)
241 Если (bits + SHIFT_BITS - 1 >= (int) (sizeof (increment_t) * 8))
242   Возвращает SRC_ERR_FILTER_LEN
244 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086371"></a>

## sinc_reset

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 248 · function

```
void sinc_reset(SRC_STATE * state)
```

AST · строки 248–264

```
249 Объявляет — SINC_FILTER *filter ;
251 Записывает в filter значение (SINC_FILTER*) state->private_data
252 Если (filter == NULL)
253   Завершает вызов без значения
255 Записывает в filter->b_current значение filter->b_end = 0
256 Записывает в filter->b_real_end значение -1
258 Записывает в filter->src_ratio значение filter->input_index = 0.0
260 Вызывает FMemory::Memset (filter->buffer, 0, filter->b_len * sizeof (filter->buffer [0]))
263 Вызывает FMemory::Memset (filter->buffer + filter->b_len, 0xAA, state->channels * sizeof (filter->buffer [0]))
```

<a id="sym-2086372"></a>

## sinc_copy

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 267 · function

```
enum:SRC_ERR sinc_copy(SRC_STATE * from,SRC_STATE * to)
```

AST · строки 267–284

```
269 Если (from->private_data == NULL)
270   Возвращает SRC_ERR_NO_PRIVATE
272 Объявляет — SINC_FILTER *to_filter = NULL ;
273 Объявляет — SINC_FILTER* from_filter = (SINC_FILTER*) from->private_data ;
274 Объявляет — size_t private_length = sizeof (SINC_FILTER) + sizeof (from_filter->buffer [0]) * (from_filter->b_len + from->channels) ;
276 Записывает в to_filter значение (SINC_FILTER*)FMemory::Malloc(private_length)
277 Если (to_filter == NULL)
278   Возвращает SRC_ERR_MALLOC_FAILED
280 Вызывает FMemory::Memcpy (to_filter, from_filter, private_length)
281 Записывает в to->private_data значение to_filter
283 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086373"></a>

## calc_output_single

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 291 · function

```
double calc_output_single(SINC_FILTER * filter,increment_t increment,increment_t start_filter_index)
```

AST · строки 291–348

```
292 Объявляет — double fraction, left, right, icoeff ;
293 Объявляет — increment_t filter_index, max_filter_index ;
294 Объявляет — int data_index, coeff_count, indx ;
297 Записывает в max_filter_index значение int_to_fp (filter->coeff_half_len)
300 Записывает в filter_index значение start_filter_index
301 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
302 Записывает в filter_index значение filter_index + coeff_count * increment
303 Записывает в data_index значение filter->b_current - coeff_count
305 Если (data_index < 0)
306   Объявляет — int steps = -data_index ;
308   Вызывает assert (steps <= int_div_ceil (filter_index, increment))
309   Обновляет filter_index операцией -= с increment * steps
310   Обновляет data_index операцией += с steps
312 Записывает в left значение 0.0
313 Цикл с условием — while (filter_index >= MAKE_INCREMENT_T (0))
314   Записывает в fraction значение fp_to_double (filter_index)
315   Записывает в indx значение fp_to_int (filter_index)
316   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
317   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
318   Вызывает assert (data_index >= 0 && data_index < filter->b_len)
319   Вызывает assert (data_index < filter->b_end)
320   Обновляет left операцией += с icoeff * filter->buffer [data_index]
322   Обновляет filter_index операцией -= с increment
323   Записывает в data_index значение data_index + 1
324 Операция — ;
327 Записывает в filter_index значение increment - start_filter_index
328 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
329 Записывает в filter_index значение filter_index + coeff_count * increment
330 Записывает в data_index значение filter->b_current + 1 + coeff_count
332 Записывает в right значение 0.0
333 Тело цикла — do
334   Записывает в fraction значение fp_to_double (filter_index)
335   Записывает в indx значение fp_to_int (filter_index)
336   Вызывает assert (indx < filter->coeff_half_len + 2)
337   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
338   Вызывает assert (data_index >= 0 && data_index < filter->b_len)
339   Вызывает assert (data_index < filter->b_end)
340   Обновляет right операцией += с icoeff * filter->buffer [data_index]
342   Обновляет filter_index операцией -= с increment
343   Записывает в data_index значение data_index - 1
333 Условие продолжения — (filter_index > MAKE_INCREMENT_T (0))
347 Возвращает (left + right)
```

<a id="sym-2086374"></a>

## sinc_mono_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 351 · function

```
enum:SRC_ERR sinc_mono_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 351–441

```
352 Объявляет — SINC_FILTER *filter ;
353 Объявляет — double input_index, src_ratio, count, float_increment, terminate, rem ;
354 Объявляет — increment_t increment, start_filter_index ;
355 Объявляет — int half_filter_chan_len, samples_in_hand ;
357 Если (state->private_data == NULL)
358   Возвращает SRC_ERR_NO_PRIVATE
360 Записывает в filter значение (SINC_FILTER*) state->private_data
363 Если (sizeof (filter->buffer [0]) != sizeof (data->data_in [0]))
364   Возвращает SRC_ERR_SIZE_INCOMPATIBILITY
366 Записывает в filter->in_count значение data->input_frames * state->channels
367 Записывает в filter->out_count значение data->output_frames * state->channels
368 Записывает в filter->in_used значение filter->out_gen = 0
370 Записывает в src_ratio значение state->last_ratio
372 Если (is_bad_src_ratio (src_ratio))
373   Возвращает SRC_ERR_BAD_INTERNAL_STATE
376 Записывает в count значение (filter->coeff_half_len + 2.0) / filter->index_inc
377 Если (MIN (state->last_ratio, data->src_ratio) < 1.0)
378   Обновляет count операцией /= с MIN (state->last_ratio, data->src_ratio)
381 Записывает в half_filter_chan_len значение state->channels * (int) (lrint (count) + 1)
383 Записывает в input_index значение state->last_position
385 Записывает в rem значение fmod_one (input_index)
386 Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
387 Записывает в input_index значение rem
389 Записывает в terminate значение 1.0 / src_ratio + 1e-20
392 Цикл с условием — while (filter->out_gen < filter->out_count)
395   Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
397   Если (samples_in_hand <= half_filter_chan_len)
398     Если ((state->error = (SRC_ERR)prepare_data (filter, state->channels, data, half_filter_chan_len)) != 0)
399       Возвращает state->error
401     Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
402     Если (samples_in_hand <= half_filter_chan_len)
403       Выходит из ближайшего цикла или switch — break ;
404   Операция — ;
407   Если (filter->b_real_end >= 0)
408     Если (filter->b_current + input_index + terminate > filter->b_real_end)
409       Выходит из ближайшего цикла или switch — break ;
410   Операция — ;
412   Если (filter->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > 1e-10)
413     Записывает в src_ratio значение state->last_ratio + filter->out_gen * (data->src_ratio - state->last_ratio) / filter->out_count
415   Записывает в float_increment значение filter->index_inc * (src_ratio < 1.0 ? src_ratio : 1.0)
416   Записывает в increment значение double_to_fp (float_increment)
418   Записывает в start_filter_index значение double_to_fp (input_index * float_increment)
420   Записывает в data->data_out [filter->out_gen] значение (float) ((float_increment / filter->index_inc) * calc_output_single (filter, increment, start_filter_index))
422   Операция — filter->out_gen ++
425   Обновляет input_index операцией += с 1.0 / src_ratio
426   Записывает в rem значение fmod_one (input_index)
428   Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
429   Записывает в input_index значение rem
430 Операция — ;
432 Записывает в state->last_position значение input_index
435 Записывает в state->last_ratio значение src_ratio
437 Записывает в data->input_frames_used значение filter->in_used / state->channels
438 Записывает в data->output_frames_gen значение filter->out_gen / state->channels
440 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086375"></a>

## calc_output_stereo

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 444 · function

```
void calc_output_stereo(SINC_FILTER * filter,int channels,increment_t increment,increment_t start_filter_index,double scale,float * output)
```

AST · строки 444–504

```
445 Объявляет — double fraction, left [2], right [2], icoeff ;
446 Объявляет — increment_t filter_index, max_filter_index ;
447 Объявляет — int data_index, coeff_count, indx ;
450 Записывает в max_filter_index значение int_to_fp (filter->coeff_half_len)
453 Записывает в filter_index значение start_filter_index
454 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
455 Записывает в filter_index значение filter_index + coeff_count * increment
456 Записывает в data_index значение filter->b_current - channels * coeff_count
458 Если (data_index < 0)
459   Объявляет — int steps = int_div_ceil (-data_index, 2) ;
461   Вызывает assert (steps <= int_div_ceil (filter_index, increment))
462   Обновляет filter_index операцией -= с increment * steps
463   Обновляет data_index операцией += с steps * 2
465 Записывает в left [0] значение left [1] = 0.0
466 Цикл с условием — while (filter_index >= MAKE_INCREMENT_T (0))
467   Записывает в fraction значение fp_to_double (filter_index)
468   Записывает в indx значение fp_to_int (filter_index)
469   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
470   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
471   Вызывает assert (data_index >= 0 && data_index + 1 < filter->b_len)
472   Вызывает assert (data_index + 1 < filter->b_end)
473   Цикл — for (int ch = 0; ch < 2; ch++)
474     Обновляет left [ch] операцией += с icoeff * filter->buffer [data_index + ch]
476   Обновляет filter_index операцией -= с increment
477   Записывает в data_index значение data_index + 2
478 Операция — ;
481 Записывает в filter_index значение increment - start_filter_index
482 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
483 Записывает в filter_index значение filter_index + coeff_count * increment
484 Записывает в data_index значение filter->b_current + channels * (1 + coeff_count)
486 Записывает в right [0] значение right [1] = 0.0
487 Тело цикла — do
488   Записывает в fraction значение fp_to_double (filter_index)
489   Записывает в indx значение fp_to_int (filter_index)
490   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
491   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
492   Вызывает assert (data_index >= 0 && data_index + 1 < filter->b_len)
493   Вызывает assert (data_index + 1 < filter->b_end)
494   Цикл — for (int ch = 0; ch < 2; ch++)
495     Обновляет right [ch] операцией += с icoeff * filter->buffer [data_index + ch]
497   Обновляет filter_index операцией -= с increment
498   Записывает в data_index значение data_index - 2
487 Условие продолжения — (filter_index > MAKE_INCREMENT_T (0))
502 Цикл — for (int ch = 0; ch < 2; ch++)
503   Записывает в output [ch] значение (float) (scale * (left [ch] + right [ch]))
```

<a id="sym-2086376"></a>

## sinc_stereo_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 507 · function

```
enum:SRC_ERR sinc_stereo_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 507–596

```
508 Объявляет — SINC_FILTER *filter ;
509 Объявляет — double input_index, src_ratio, count, float_increment, terminate, rem ;
510 Объявляет — increment_t increment, start_filter_index ;
511 Объявляет — int half_filter_chan_len, samples_in_hand ;
513 Если (state->private_data == NULL)
514   Возвращает SRC_ERR_NO_PRIVATE
516 Записывает в filter значение (SINC_FILTER*) state->private_data
519 Если (sizeof (filter->buffer [0]) != sizeof (data->data_in [0]))
520   Возвращает SRC_ERR_SIZE_INCOMPATIBILITY
522 Записывает в filter->in_count значение data->input_frames * state->channels
523 Записывает в filter->out_count значение data->output_frames * state->channels
524 Записывает в filter->in_used значение filter->out_gen = 0
526 Записывает в src_ratio значение state->last_ratio
528 Если (is_bad_src_ratio (src_ratio))
529   Возвращает SRC_ERR_BAD_INTERNAL_STATE
532 Записывает в count значение (filter->coeff_half_len + 2.0) / filter->index_inc
533 Если (MIN (state->last_ratio, data->src_ratio) < 1.0)
534   Обновляет count операцией /= с MIN (state->last_ratio, data->src_ratio)
537 Записывает в half_filter_chan_len значение state->channels * (int) (lrint (count) + 1)
539 Записывает в input_index значение state->last_position
541 Записывает в rem значение fmod_one (input_index)
542 Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
543 Записывает в input_index значение rem
545 Записывает в terminate значение 1.0 / src_ratio + 1e-20
548 Цикл с условием — while (filter->out_gen < filter->out_count)
551   Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
553   Если (samples_in_hand <= half_filter_chan_len)
554     Если ((state->error = (SRC_ERR)prepare_data (filter, state->channels, data, half_filter_chan_len)) != 0)
555       Возвращает state->error
557     Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
558     Если (samples_in_hand <= half_filter_chan_len)
559       Выходит из ближайшего цикла или switch — break ;
560   Операция — ;
563   Если (filter->b_real_end >= 0)
564     Если (filter->b_current + input_index + terminate >= filter->b_real_end)
565       Выходит из ближайшего цикла или switch — break ;
566   Операция — ;
568   Если (filter->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > 1e-10)
569     Записывает в src_ratio значение state->last_ratio + filter->out_gen * (data->src_ratio - state->last_ratio) / filter->out_count
571   Записывает в float_increment значение filter->index_inc * (src_ratio < 1.0 ? src_ratio : 1.0)
572   Записывает в increment значение double_to_fp (float_increment)
574   Записывает в start_filter_index значение double_to_fp (input_index * float_increment)
576   Вызывает calc_output_stereo (filter, state->channels, increment, start_filter_index, float_increment / filter->index_inc, data->data_out + filter->out_gen)
577   Обновляет filter->out_gen операцией += с 2
580   Обновляет input_index операцией += с 1.0 / src_ratio
581   Записывает в rem значение fmod_one (input_index)
583   Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
584   Записывает в input_index значение rem
585 Операция — ;
587 Записывает в state->last_position значение input_index
590 Записывает в state->last_ratio значение src_ratio
592 Записывает в data->input_frames_used значение filter->in_used / state->channels
593 Записывает в data->output_frames_gen значение filter->out_gen / state->channels
595 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086377"></a>

## calc_output_quad

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 599 · function

```
void calc_output_quad(SINC_FILTER * filter,int channels,increment_t increment,increment_t start_filter_index,double scale,float * output)
```

AST · строки 599–660

```
600 Объявляет — double fraction, left [4], right [4], icoeff ;
601 Объявляет — increment_t filter_index, max_filter_index ;
602 Объявляет — int data_index, coeff_count, indx ;
605 Записывает в max_filter_index значение int_to_fp (filter->coeff_half_len)
608 Записывает в filter_index значение start_filter_index
609 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
610 Записывает в filter_index значение filter_index + coeff_count * increment
611 Записывает в data_index значение filter->b_current - channels * coeff_count
613 Если (data_index < 0)
614   Объявляет — int steps = int_div_ceil (-data_index, 4) ;
616   Вызывает assert (steps <= int_div_ceil (filter_index, increment))
617   Обновляет filter_index операцией -= с increment * steps
618   Обновляет data_index операцией += с steps * 4
620 Записывает в left [0] значение left [1] = left [2] = left [3] = 0.0
621 Цикл с условием — while (filter_index >= MAKE_INCREMENT_T (0))
622   Записывает в fraction значение fp_to_double (filter_index)
623   Записывает в indx значение fp_to_int (filter_index)
624   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
625   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
626   Вызывает assert (data_index >= 0 && data_index + 3 < filter->b_len)
627   Вызывает assert (data_index + 3 < filter->b_end)
628   Цикл — for (int ch = 0; ch < 4; ch++)
629     Обновляет left [ch] операцией += с icoeff * filter->buffer [data_index + ch]
631   Обновляет filter_index операцией -= с increment
632   Записывает в data_index значение data_index + 4
633 Операция — ;
636 Записывает в filter_index значение increment - start_filter_index
637 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
638 Записывает в filter_index значение filter_index + coeff_count * increment
639 Записывает в data_index значение filter->b_current + channels * (1 + coeff_count)
641 Записывает в right [0] значение right [1] = right [2] = right [3] = 0.0
642 Тело цикла — do
643   Записывает в fraction значение fp_to_double (filter_index)
644   Записывает в indx значение fp_to_int (filter_index)
645   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
646   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
647   Вызывает assert (data_index >= 0 && data_index + 3 < filter->b_len)
648   Вызывает assert (data_index + 3 < filter->b_end)
649   Цикл — for (int ch = 0; ch < 4; ch++)
650     Обновляет right [ch] операцией += с icoeff * filter->buffer [data_index + ch]
653   Обновляет filter_index операцией -= с increment
654   Записывает в data_index значение data_index - 4
642 Условие продолжения — (filter_index > MAKE_INCREMENT_T (0))
658 Цикл — for (int ch = 0; ch < 4; ch++)
659   Записывает в output [ch] значение (float) (scale * (left [ch] + right [ch]))
```

<a id="sym-2086378"></a>

## sinc_quad_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 663 · function

```
enum:SRC_ERR sinc_quad_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 663–752

```
664 Объявляет — SINC_FILTER *filter ;
665 Объявляет — double input_index, src_ratio, count, float_increment, terminate, rem ;
666 Объявляет — increment_t increment, start_filter_index ;
667 Объявляет — int half_filter_chan_len, samples_in_hand ;
669 Если (state->private_data == NULL)
670   Возвращает SRC_ERR_NO_PRIVATE
672 Записывает в filter значение (SINC_FILTER*) state->private_data
675 Если (sizeof (filter->buffer [0]) != sizeof (data->data_in [0]))
676   Возвращает SRC_ERR_SIZE_INCOMPATIBILITY
678 Записывает в filter->in_count значение data->input_frames * state->channels
679 Записывает в filter->out_count значение data->output_frames * state->channels
680 Записывает в filter->in_used значение filter->out_gen = 0
682 Записывает в src_ratio значение state->last_ratio
684 Если (is_bad_src_ratio (src_ratio))
685   Возвращает SRC_ERR_BAD_INTERNAL_STATE
688 Записывает в count значение (filter->coeff_half_len + 2.0) / filter->index_inc
689 Если (MIN (state->last_ratio, data->src_ratio) < 1.0)
690   Обновляет count операцией /= с MIN (state->last_ratio, data->src_ratio)
693 Записывает в half_filter_chan_len значение state->channels * (int) (lrint (count) + 1)
695 Записывает в input_index значение state->last_position
697 Записывает в rem значение fmod_one (input_index)
698 Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
699 Записывает в input_index значение rem
701 Записывает в terminate значение 1.0 / src_ratio + 1e-20
704 Цикл с условием — while (filter->out_gen < filter->out_count)
707   Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
709   Если (samples_in_hand <= half_filter_chan_len)
710     Если ((state->error = (SRC_ERR)prepare_data (filter, state->channels, data, half_filter_chan_len)) != 0)
711       Возвращает state->error
713     Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
714     Если (samples_in_hand <= half_filter_chan_len)
715       Выходит из ближайшего цикла или switch — break ;
716   Операция — ;
719   Если (filter->b_real_end >= 0)
720     Если (filter->b_current + input_index + terminate >= filter->b_real_end)
721       Выходит из ближайшего цикла или switch — break ;
722   Операция — ;
724   Если (filter->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > 1e-10)
725     Записывает в src_ratio значение state->last_ratio + filter->out_gen * (data->src_ratio - state->last_ratio) / filter->out_count
727   Записывает в float_increment значение filter->index_inc * (src_ratio < 1.0 ? src_ratio : 1.0)
728   Записывает в increment значение double_to_fp (float_increment)
730   Записывает в start_filter_index значение double_to_fp (input_index * float_increment)
732   Вызывает calc_output_quad (filter, state->channels, increment, start_filter_index, float_increment / filter->index_inc, data->data_out + filter->out_gen)
733   Обновляет filter->out_gen операцией += с 4
736   Обновляет input_index операцией += с 1.0 / src_ratio
737   Записывает в rem значение fmod_one (input_index)
739   Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
740   Записывает в input_index значение rem
741 Операция — ;
743 Записывает в state->last_position значение input_index
746 Записывает в state->last_ratio значение src_ratio
748 Записывает в data->input_frames_used значение filter->in_used / state->channels
749 Записывает в data->output_frames_gen значение filter->out_gen / state->channels
751 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086379"></a>

## calc_output_hex

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 755 · function

```
void calc_output_hex(SINC_FILTER * filter,int channels,increment_t increment,increment_t start_filter_index,double scale,float * output)
```

AST · строки 755–815

```
756 Объявляет — double fraction, left [6], right [6], icoeff ;
757 Объявляет — increment_t filter_index, max_filter_index ;
758 Объявляет — int data_index, coeff_count, indx ;
761 Записывает в max_filter_index значение int_to_fp (filter->coeff_half_len)
764 Записывает в filter_index значение start_filter_index
765 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
766 Записывает в filter_index значение filter_index + coeff_count * increment
767 Записывает в data_index значение filter->b_current - channels * coeff_count
769 Если (data_index < 0)
770   Объявляет — int steps = int_div_ceil (-data_index, 6) ;
772   Вызывает assert (steps <= int_div_ceil (filter_index, increment))
773   Обновляет filter_index операцией -= с increment * steps
774   Обновляет data_index операцией += с steps * 6
776 Записывает в left [0] значение left [1] = left [2] = left [3] = left [4] = left [5] = 0.0
777 Цикл с условием — while (filter_index >= MAKE_INCREMENT_T (0))
778   Записывает в fraction значение fp_to_double (filter_index)
779   Записывает в indx значение fp_to_int (filter_index)
780   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
781   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
782   Вызывает assert (data_index >= 0 && data_index + 5 < filter->b_len)
783   Вызывает assert (data_index + 5 < filter->b_end)
784   Цикл — for (int ch = 0; ch < 6; ch++)
785     Обновляет left [ch] операцией += с icoeff * filter->buffer [data_index + ch]
787   Обновляет filter_index операцией -= с increment
788   Записывает в data_index значение data_index + 6
789 Операция — ;
792 Записывает в filter_index значение increment - start_filter_index
793 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
794 Записывает в filter_index значение filter_index + coeff_count * increment
795 Записывает в data_index значение filter->b_current + channels * (1 + coeff_count)
797 Записывает в right [0] значение right [1] = right [2] = right [3] = right [4] = right [5] = 0.0
798 Тело цикла — do
799   Записывает в fraction значение fp_to_double (filter_index)
800   Записывает в indx значение fp_to_int (filter_index)
801   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
802   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
803   Вызывает assert (data_index >= 0 && data_index + 5 < filter->b_len)
804   Вызывает assert (data_index + 5 < filter->b_end)
805   Цикл — for (int ch = 0; ch < 6; ch++)
806     Обновляет right [ch] операцией += с icoeff * filter->buffer [data_index + ch]
808   Обновляет filter_index операцией -= с increment
809   Записывает в data_index значение data_index - 6
798 Условие продолжения — (filter_index > MAKE_INCREMENT_T (0))
813 Цикл — for (int ch = 0; ch < 6; ch++)
814   Записывает в output [ch] значение (float) (scale * (left [ch] + right [ch]))
```

<a id="sym-2086380"></a>

## sinc_hex_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 818 · function

```
enum:SRC_ERR sinc_hex_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 818–907

```
819 Объявляет — SINC_FILTER *filter ;
820 Объявляет — double input_index, src_ratio, count, float_increment, terminate, rem ;
821 Объявляет — increment_t increment, start_filter_index ;
822 Объявляет — int half_filter_chan_len, samples_in_hand ;
824 Если (state->private_data == NULL)
825   Возвращает SRC_ERR_NO_PRIVATE
827 Записывает в filter значение (SINC_FILTER*) state->private_data
830 Если (sizeof (filter->buffer [0]) != sizeof (data->data_in [0]))
831   Возвращает SRC_ERR_SIZE_INCOMPATIBILITY
833 Записывает в filter->in_count значение data->input_frames * state->channels
834 Записывает в filter->out_count значение data->output_frames * state->channels
835 Записывает в filter->in_used значение filter->out_gen = 0
837 Записывает в src_ratio значение state->last_ratio
839 Если (is_bad_src_ratio (src_ratio))
840   Возвращает SRC_ERR_BAD_INTERNAL_STATE
843 Записывает в count значение (filter->coeff_half_len + 2.0) / filter->index_inc
844 Если (MIN (state->last_ratio, data->src_ratio) < 1.0)
845   Обновляет count операцией /= с MIN (state->last_ratio, data->src_ratio)
848 Записывает в half_filter_chan_len значение state->channels * (int) (lrint (count) + 1)
850 Записывает в input_index значение state->last_position
852 Записывает в rem значение fmod_one (input_index)
853 Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
854 Записывает в input_index значение rem
856 Записывает в terminate значение 1.0 / src_ratio + 1e-20
859 Цикл с условием — while (filter->out_gen < filter->out_count)
862   Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
864   Если (samples_in_hand <= half_filter_chan_len)
865     Если ((state->error = (SRC_ERR)prepare_data (filter, state->channels, data, half_filter_chan_len)) != 0)
866       Возвращает state->error
868     Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
869     Если (samples_in_hand <= half_filter_chan_len)
870       Выходит из ближайшего цикла или switch — break ;
871   Операция — ;
874   Если (filter->b_real_end >= 0)
875     Если (filter->b_current + input_index + terminate >= filter->b_real_end)
876       Выходит из ближайшего цикла или switch — break ;
877   Операция — ;
879   Если (filter->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > 1e-10)
880     Записывает в src_ratio значение state->last_ratio + filter->out_gen * (data->src_ratio - state->last_ratio) / filter->out_count
882   Записывает в float_increment значение filter->index_inc * (src_ratio < 1.0 ? src_ratio : 1.0)
883   Записывает в increment значение double_to_fp (float_increment)
885   Записывает в start_filter_index значение double_to_fp (input_index * float_increment)
887   Вызывает calc_output_hex (filter, state->channels, increment, start_filter_index, float_increment / filter->index_inc, data->data_out + filter->out_gen)
888   Обновляет filter->out_gen операцией += с 6
891   Обновляет input_index операцией += с 1.0 / src_ratio
892   Записывает в rem значение fmod_one (input_index)
894   Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
895   Записывает в input_index значение rem
896 Операция — ;
898 Записывает в state->last_position значение input_index
901 Записывает в state->last_ratio значение src_ratio
903 Записывает в data->input_frames_used значение filter->in_used / state->channels
904 Записывает в data->output_frames_gen значение filter->out_gen / state->channels
906 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086381"></a>

## calc_output_multi

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 910 · function

```
void calc_output_multi(SINC_FILTER * filter,increment_t increment,increment_t start_filter_index,int channels,double scale,float * output)
```

AST · строки 910–980

```
911 Объявляет — double fraction, icoeff ;
913 Объявляет — double *left, *right ;
914 Объявляет — increment_t filter_index, max_filter_index ;
915 Объявляет — int data_index, coeff_count, indx ;
917 Записывает в left значение filter->left_calc
918 Записывает в right значение filter->right_calc
921 Записывает в max_filter_index значение int_to_fp (filter->coeff_half_len)
924 Записывает в filter_index значение start_filter_index
925 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
926 Записывает в filter_index значение filter_index + coeff_count * increment
927 Записывает в data_index значение filter->b_current - channels * coeff_count
929 Если (data_index < 0)
930   Объявляет — int steps = int_div_ceil (-data_index, channels) ;
932   Вызывает assert (steps <= int_div_ceil (filter_index, increment))
933   Обновляет filter_index операцией -= с increment * steps
934   Обновляет data_index операцией += с steps * channels
937 Вызывает FMemory::Memset (left, 0, sizeof (left [0]) * channels)
939 Цикл с условием — while (filter_index >= MAKE_INCREMENT_T (0))
940   Записывает в fraction значение fp_to_double (filter_index)
941   Записывает в indx значение fp_to_int (filter_index)
942   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
943   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
945   Вызывает assert (data_index >= 0 && data_index + channels - 1 < filter->b_len)
946   Вызывает assert (data_index + channels - 1 < filter->b_end)
947   Цикл — for (int ch = 0; ch < channels; ch++)
948     Обновляет left [ch] операцией += с icoeff * filter->buffer [data_index + ch]
950   Обновляет filter_index операцией -= с increment
951   Записывает в data_index значение data_index + channels
952 Операция — ;
955 Записывает в filter_index значение increment - start_filter_index
956 Записывает в coeff_count значение (max_filter_index - filter_index) / increment
957 Записывает в filter_index значение filter_index + coeff_count * increment
958 Записывает в data_index значение filter->b_current + channels * (1 + coeff_count)
960 Вызывает FMemory::Memset (right, 0, sizeof (right [0]) * channels)
961 Тело цикла — do
962   Записывает в fraction значение fp_to_double (filter_index)
963   Записывает в indx значение fp_to_int (filter_index)
964   Вызывает assert (indx >= 0 && indx + 1 < filter->coeff_half_len + 2)
965   Записывает в icoeff значение filter->coeffs [indx] + fraction * (filter->coeffs [indx + 1] - filter->coeffs [indx])
966   Вызывает assert (data_index >= 0 && data_index + channels - 1 < filter->b_len)
967   Вызывает assert (data_index + channels - 1 < filter->b_end)
968   Цикл — for (int ch = 0; ch < channels; ch++)
969     Обновляет right [ch] операцией += с icoeff * filter->buffer [data_index + ch]
971   Обновляет filter_index операцией -= с increment
972   Записывает в data_index значение data_index - channels
961 Условие продолжения — (filter_index > MAKE_INCREMENT_T (0))
976 Цикл — for(int ch = 0; ch < channels; ch++)
977   Записывает в output [ch] значение (float) (scale * (left [ch] + right [ch]))
979 Завершает вызов без значения
```

<a id="sym-2086382"></a>

## sinc_multichan_vari_process

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 983 · function

```
enum:SRC_ERR sinc_multichan_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 983–1072

```
984 Объявляет — SINC_FILTER *filter ;
985 Объявляет — double input_index, src_ratio, count, float_increment, terminate, rem ;
986 Объявляет — increment_t increment, start_filter_index ;
987 Объявляет — int half_filter_chan_len, samples_in_hand ;
989 Если (state->private_data == NULL)
990   Возвращает SRC_ERR_NO_PRIVATE
992 Записывает в filter значение (SINC_FILTER*) state->private_data
995 Если (sizeof (filter->buffer [0]) != sizeof (data->data_in [0]))
996   Возвращает SRC_ERR_SIZE_INCOMPATIBILITY
998 Записывает в filter->in_count значение data->input_frames * state->channels
999 Записывает в filter->out_count значение data->output_frames * state->channels
1000 Записывает в filter->in_used значение filter->out_gen = 0
1002 Записывает в src_ratio значение state->last_ratio
1004 Если (is_bad_src_ratio (src_ratio))
1005   Возвращает SRC_ERR_BAD_INTERNAL_STATE
1008 Записывает в count значение (filter->coeff_half_len + 2.0) / filter->index_inc
1009 Если (MIN (state->last_ratio, data->src_ratio) < 1.0)
1010   Обновляет count операцией /= с MIN (state->last_ratio, data->src_ratio)
1013 Записывает в half_filter_chan_len значение state->channels * (int) (lrint (count) + 1)
1015 Записывает в input_index значение state->last_position
1017 Записывает в rem значение fmod_one (input_index)
1018 Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
1019 Записывает в input_index значение rem
1021 Записывает в terminate значение 1.0 / src_ratio + 1e-20
1024 Цикл с условием — while (filter->out_gen < filter->out_count)
1027   Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
1029   Если (samples_in_hand <= half_filter_chan_len)
1030     Если ((state->error = (SRC_ERR)prepare_data (filter, state->channels, data, half_filter_chan_len)) != 0)
1031       Возвращает state->error
1033     Записывает в samples_in_hand значение (filter->b_end - filter->b_current + filter->b_len) % filter->b_len
1034     Если (samples_in_hand <= half_filter_chan_len)
1035       Выходит из ближайшего цикла или switch — break ;
1036   Операция — ;
1039   Если (filter->b_real_end >= 0)
1040     Если (filter->b_current + input_index + terminate >= filter->b_real_end)
1041       Выходит из ближайшего цикла или switch — break ;
1042   Операция — ;
1044   Если (filter->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > 1e-10)
1045     Записывает в src_ratio значение state->last_ratio + filter->out_gen * (data->src_ratio - state->last_ratio) / filter->out_count
1047   Записывает в float_increment значение filter->index_inc * (src_ratio < 1.0 ? src_ratio : 1.0)
1048   Записывает в increment значение double_to_fp (float_increment)
1050   Записывает в start_filter_index значение double_to_fp (input_index * float_increment)
1052   Вызывает calc_output_multi (filter, increment, start_filter_index, state->channels, float_increment / filter->index_inc, data->data_out + filter->out_gen)
1053   Обновляет filter->out_gen операцией += с state->channels
1056   Обновляет input_index операцией += с 1.0 / src_ratio
1057   Записывает в rem значение fmod_one (input_index)
1059   Записывает в filter->b_current значение (filter->b_current + state->channels * lrint (input_index - rem)) % filter->b_len
1060   Записывает в input_index значение rem
1061 Операция — ;
1063 Записывает в state->last_position значение input_index
1066 Записывает в state->last_ratio значение src_ratio
1068 Записывает в data->input_frames_used значение filter->in_used / state->channels
1069 Записывает в data->output_frames_gen значение filter->out_gen / state->channels
1071 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086383"></a>

## prepare_data

Source/ThirdParty/libSampleRate/Private/src_sinc.cpp, строка 1078 · function

```
int prepare_data(SINC_FILTER * filter,int channels,SRC_DATA * data,int half_filter_chan_len)
```

AST · строки 1078–1151

```
1079 Объявляет — int len = 0 ;
1081 Если (filter->b_real_end >= 0)
1082   Возвращает 0
1084 Если (data->data_in == NULL)
1085   Возвращает 0
1087 Если (filter->b_current == 0)
1091   Записывает в len значение filter->b_len - 2 * half_filter_chan_len
1093   Записывает в filter->b_current значение filter->b_end = half_filter_chan_len
1095 Иначе
1095   Если (filter->b_end + half_filter_chan_len + channels < filter->b_len)
1097     Записывает в len значение MAX (filter->b_len - filter->b_current - half_filter_chan_len, 0)
1099   Иначе
1101     Записывает в len значение filter->b_end - filter->b_current
1102     Вызывает FMemory::Memmove(filter->buffer, filter->buffer + filter->b_current - half_filter_chan_len, (half_filter_chan_len + len) * sizeof (filter->buffer [0]))
1105     Записывает в filter->b_current значение half_filter_chan_len
1106     Записывает в filter->b_end значение filter->b_current + len
1109     Записывает в len значение MAX (filter->b_len - filter->b_current - half_filter_chan_len, 0)
1110 Операция — ;
1112 Записывает в len значение MIN ((int) (filter->in_count - filter->in_used), len)
1113 Обновляет len операцией -= с (len % channels)
1115 Если (len < 0 || filter->b_end + len > filter->b_len)
1116   Возвращает SRC_ERR_SINC_PREPARE_DATA_BAD_LEN
1118 Вызывает FMemory::Memcpy(filter->buffer + filter->b_end, data->data_in + filter->in_used, len * sizeof (filter->buffer [0]))
1121 Обновляет filter->b_end операцией += с len
1122 Обновляет filter->in_used операцией += с len
1124 Если (filter->in_used == filter->in_count && filter->b_end - filter->b_current < 2 * half_filter_chan_len && data->end_of_input)
1130   Если (filter->b_len - filter->b_end < half_filter_chan_len + 5)
1132     Записывает в len значение filter->b_end - filter->b_current
1133     Вызывает FMemory::Memmove(filter->buffer, filter->buffer + filter->b_current - half_filter_chan_len, (half_filter_chan_len + len) * sizeof (filter->buffer [0]))
1136     Записывает в filter->b_current значение half_filter_chan_len
1137     Записывает в filter->b_end значение filter->b_current + len
1138   Операция — ;
1140   Записывает в filter->b_real_end значение filter->b_end
1141   Записывает в len значение half_filter_chan_len + 5
1143   Если (len < 0 || filter->b_end + len > filter->b_len)
1144     Записывает в len значение filter->b_len - filter->b_end
1146   Вызывает FMemory::Memset(filter->buffer + filter->b_end, 0, len * sizeof (filter->buffer [0]))
1147   Обновляет filter->b_end операцией += с len
1148 Операция — ;
1150 Возвращает 0
```

<a id="sym-2086384"></a>

## zoh_vari_process

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 20 · prototype

```
enum:SRC_ERR zoh_vari_process(SRC_STATE * state,SRC_DATA * data)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086387)

<a id="sym-2086385"></a>

## zoh_reset

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 21 · prototype

```
void zoh_reset(SRC_STATE * state)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086391)

<a id="sym-2086386"></a>

## zoh_copy

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 22 · prototype

```
enum:SRC_ERR zoh_copy(SRC_STATE * from,SRC_STATE * to)
```

[Разбор связанной реализации](symbols-2087.md#sym-2086392)

<a id="sym-2086387"></a>

## zoh_vari_process

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 41 · function

```
enum:SRC_ERR zoh_vari_process(SRC_STATE * state,SRC_DATA * data)
```

AST · строки 41–131

```
42 Объявляет — ZOH_DATA *priv ;
43 Объявляет — double src_ratio, input_index, rem ;
44 Объявляет — int ch ;
46 Если (data->input_frames <= 0)
47   Возвращает SRC_ERR_NO_ERROR
49 Если (state->private_data == NULL)
50   Возвращает SRC_ERR_NO_PRIVATE
52 Записывает в priv значение (ZOH_DATA*) state->private_data
54 Если (!priv->dirty)
56   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
57     Записывает в priv->last_value [ch] значение data->data_in [ch]
58   Записывает в priv->dirty значение true
59 Операция — ;
61 Записывает в priv->in_count значение data->input_frames * state->channels
62 Записывает в priv->out_count значение data->output_frames * state->channels
63 Записывает в priv->in_used значение priv->out_gen = 0
65 Записывает в src_ratio значение state->last_ratio
67 Если (is_bad_src_ratio (src_ratio))
68   Возвращает SRC_ERR_BAD_INTERNAL_STATE
70 Записывает в input_index значение state->last_position
73 Цикл с условием — while (input_index < 1.0 && priv->out_gen < priv->out_count)
75   Если (priv->in_used + state->channels * input_index >= priv->in_count)
76     Выходит из ближайшего цикла или switch — break ;
78   Если (priv->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > SRC_MIN_RATIO_DIFF)
79     Записывает в src_ratio значение state->last_ratio + priv->out_gen * (data->src_ratio - state->last_ratio) / priv->out_count
81   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
82     Записывает в data->data_out [priv->out_gen] значение priv->last_value [ch]
83     Операция — priv->out_gen ++
84   Операция — ;
87   Обновляет input_index операцией += с 1.0 / src_ratio
88 Операция — ;
90 Записывает в rem значение fmod_one (input_index)
91 Обновляет priv->in_used операцией += с state->channels * lrint (input_index - rem)
92 Записывает в input_index значение rem
95 Цикл с условием — while (priv->out_gen < priv->out_count && priv->in_used + state->channels * input_index <= priv->in_count)
97   Если (priv->out_count > 0 && fabs (state->last_ratio - data->src_ratio) > SRC_MIN_RATIO_DIFF)
98     Записывает в src_ratio значение state->last_ratio + priv->out_gen * (data->src_ratio - state->last_ratio) / priv->out_count
100   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
101     Записывает в data->data_out [priv->out_gen] значение data->data_in [priv->in_used - state->channels + ch]
102     Операция — priv->out_gen ++
103   Операция — ;
106   Обновляет input_index операцией += с 1.0 / src_ratio
107   Записывает в rem значение fmod_one (input_index)
109   Обновляет priv->in_used операцией += с state->channels * lrint (input_index - rem)
110   Записывает в input_index значение rem
111 Операция — ;
113 Если (priv->in_used > priv->in_count)
114   Обновляет input_index операцией += с (priv->in_used - priv->in_count) / state->channels
115   Записывает в priv->in_used значение priv->in_count
116 Операция — ;
118 Записывает в state->last_position значение input_index
120 Если (priv->in_used > 0)
121   Цикл — for (ch = 0 ; ch < state->channels ; ch++)
122     Записывает в priv->last_value [ch] значение data->data_in [priv->in_used - state->channels + ch]
125 Записывает в state->last_ratio значение src_ratio
127 Записывает в data->input_frames_used значение priv->in_used / state->channels
128 Записывает в data->output_frames_gen значение priv->out_gen / state->channels
130 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086388"></a>

## zoh_get_name

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 137 · function

```
const char * zoh_get_name(int src_enum)
```

AST · строки 137–143

```
139 Если (src_enum == SRC_ZERO_ORDER_HOLD)
140   Возвращает "ZOH Interpolator"
142 Возвращает NULL
```

<a id="sym-2086389"></a>

## zoh_get_description

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 146 · function

```
const char * zoh_get_description(int src_enum)
```

AST · строки 146–152

```
148 Если (src_enum == SRC_ZERO_ORDER_HOLD)
149   Возвращает "Zero order hold interpolator, very fast, poor quality."
151 Возвращает NULL
```

<a id="sym-2086390"></a>

## zoh_set_converter

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 155 · function

```
enum:SRC_ERR zoh_set_converter(SRC_STATE * state,int src_enum)
```

AST · строки 155–184

```
156 Объявляет — ZOH_DATA *priv = NULL ;
158 Если (src_enum != SRC_ZERO_ORDER_HOLD)
159   Возвращает SRC_ERR_BAD_CONVERTER
161 Если (state->private_data != NULL)
162   Вызывает FMemory::Free (state->private_data)
163   Записывает в state->private_data значение NULL
164 Операция — ;
166 Если (state->private_data == NULL)
167   Записывает в priv значение (ZOH_DATA*)FMemory::Malloc(sizeof(ZOH_DATA) + state->channels * sizeof (float))
168   Записывает в state->private_data значение priv
169 Операция — ;
171 Если (priv == NULL)
172   Возвращает SRC_ERR_MALLOC_FAILED
174 Записывает в priv->zoh_magic_marker значение ZOH_MAGIC_MARKER
176 Записывает в state->const_process значение zoh_vari_process
177 Записывает в state->vari_process значение zoh_vari_process
178 Записывает в state->reset значение zoh_reset
179 Записывает в state->copy значение zoh_copy
181 Вызывает zoh_reset (state)
183 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086391"></a>

## zoh_reset

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 190 · function

```
void zoh_reset(SRC_STATE * state)
```

AST · строки 190–201

```
191 Объявляет — ZOH_DATA *priv ;
193 Записывает в priv значение (ZOH_DATA*) state->private_data
194 Если (priv == NULL)
195   Завершает вызов без значения
197 Записывает в priv->dirty значение false
198 Вызывает FMemory::Memset (priv->last_value, 0, sizeof (priv->last_value [0]) * state->channels)
200 Завершает вызов без значения
```

<a id="sym-2086392"></a>

## zoh_copy

Source/ThirdParty/libSampleRate/Private/src_zoh.cpp, строка 204 · function

```
enum:SRC_ERR zoh_copy(SRC_STATE * from,SRC_STATE * to)
```

AST · строки 204–221

```
206 Если (from->private_data == NULL)
207   Возвращает SRC_ERR_NO_PRIVATE
209 Объявляет — ZOH_DATA *to_priv = NULL ;
210 Объявляет — ZOH_DATA* from_priv = (ZOH_DATA*) from->private_data ;
211 Объявляет — size_t private_size = sizeof (*to_priv) + from->channels * sizeof (float) ;
213 Записывает в to_priv значение (ZOH_DATA*)FMemory::Malloc(private_size)
214 Если (to_priv == NULL)
215   Возвращает SRC_ERR_MALLOC_FAILED
217 Вызывает FMemory::Memcpy (to_priv, from_priv, private_size)
218 Записывает в to->private_data значение to_priv
220 Возвращает SRC_ERR_NO_ERROR
```

<a id="sym-2086393"></a>

## src_new

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 67 · prototype

```
SRC_EXPORT SRC_STATE * src_new(int converter_type,int channels,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086394"></a>

## src_clone

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 73 · prototype

```
SRC_EXPORT SRC_STATE * src_clone(SRC_STATE * orig,int * error)
```

Комментарий исходника

```
* Clone a handle : return an anonymous pointer to a new converter
* containing the same internal state as orig. Error returned in *error.
```

<a id="sym-2086395"></a>

## src_callback_new

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 83 · prototype

```
SRC_EXPORT SRC_STATE * src_callback_new(src_callback_t func,int converter_type,int channels,int * error,void * cb_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086396"></a>

## src_delete

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 91 · prototype

```
SRC_EXPORT SRC_STATE * src_delete(SRC_STATE * state)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 475](symbols-2087.md#sym-2086339)

<a id="sym-2086397"></a>

## src_process

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 98 · prototype

```
SRC_EXPORT int src_process(SRC_STATE * state,SRC_DATA * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086398"></a>

## src_callback_read

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 104 · prototype

```
SRC_EXPORT long src_callback_read(SRC_STATE * state,double src_ratio,long frames,float * data)
```

Комментарий исходника

```
*	Callback based processing function. Read up to frames worth of data from
*	the converter int *data and return frames read or -1 on error.
```

<a id="sym-2086399"></a>

## src_simple

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 113 · prototype

```
SRC_EXPORT int src_simple(SRC_DATA * data,int converter_type,int channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086400"></a>

## src_get_name

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 124 · prototype

```
SRC_EXPORT const char * src_get_name(int converter_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086401"></a>

## src_get_description

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 125 · prototype

```
SRC_EXPORT const char * src_get_description(int converter_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086402"></a>

## src_get_version

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 126 · prototype

```
SRC_EXPORT const char * src_get_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086403"></a>

## src_set_ratio

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 134 · prototype

```
SRC_EXPORT int src_set_ratio(SRC_STATE * state,double new_ratio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086404"></a>

## src_get_channels

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 141 · prototype

```
SRC_EXPORT int src_get_channels(SRC_STATE * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086405"></a>

## src_reset

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 150 · prototype

```
SRC_EXPORT int src_reset(SRC_STATE * state)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-2087.md#sym-2086324) · [строка 102](symbols-2087.md#sym-2086326)

<a id="sym-2086406"></a>

## src_is_valid_ratio

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 157 · prototype

```
SRC_EXPORT int src_is_valid_ratio(double ratio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086407"></a>

## src_error

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 163 · prototype

```
SRC_EXPORT int src_error(SRC_STATE * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086408"></a>

## src_strerror

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 168 · prototype

```
SRC_EXPORT const char * src_strerror(int error)
```

Комментарий исходника

```
*	Convert the error number into a string.
```

<a id="sym-2086409"></a>

## src_short_to_float_array

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 195 · prototype

```
SRC_EXPORT void src_short_to_float_array(const short * in,float * out,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086410"></a>

## src_float_to_short_array

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 196 · prototype

```
SRC_EXPORT void src_float_to_short_array(const float * in,short * out,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086411"></a>

## src_int_to_float_array

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 198 · prototype

```
SRC_EXPORT void src_int_to_float_array(const int * in,float * out,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086412"></a>

## src_float_to_int_array

Source/ThirdParty/libSampleRate/Public/samplerate.h, строка 199 · prototype

```
SRC_EXPORT void src_float_to_int_array(const float * in,int * out,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086413"></a>

## lws_pthread_mutex_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 243 · function

```
LWS_INLINE void lws_pthread_mutex_init(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_init с аргументами lock, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает pthread_mutex_init(lock, NULL)
```

<a id="sym-2086414"></a>

## lws_pthread_mutex_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 249 · function

```
LWS_INLINE void lws_pthread_mutex_destroy(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_destroy с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает pthread_mutex_destroy(lock)
```

<a id="sym-2086415"></a>

## lws_pthread_mutex_lock

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 255 · function

```
LWS_INLINE void lws_pthread_mutex_lock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_lock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает pthread_mutex_lock(lock)
```

<a id="sym-2086416"></a>

## lws_pthread_mutex_unlock

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 261 · function

```
LWS_INLINE void lws_pthread_mutex_unlock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_unlock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает pthread_mutex_unlock(lock)
```

<a id="sym-2086417"></a>

## _lws_log

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 306 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_log(int filter,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086418"></a>

## _lws_logv

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 307 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_logv(int filter,const char * format,va_list vl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086419"></a>

## lwsl_timestamp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 318 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_timestamp(int level,char * p,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086420"></a>

## lwsl_hexdump_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 382 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump_level(int level,const void * vbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086421"></a>

## lwsl_hexdump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 395 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump(const void * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086422"></a>

## lws_is_be

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 400 · function

```
LWS_INLINE int lws_is_be(void)
```

AST · строки 400–404

```
401 Объявляет — const int probe = ~0xff;
403 Возвращает *(const char *)&probe
```

<a id="sym-2086423"></a>

## lws_set_log_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 418 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_log_level(int level,void (* log_emit_function)(int level,const char * line))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086424"></a>

## lwsl_emit_syslog

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 431 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_emit_syslog(int level,const char * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086425"></a>

## lwsl_visible

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 443 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_visible(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086426"></a>

## uv_timer_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 536 · function

```
LWS_INLINE void uv_timer_init(void * l,uv_timer_t * t)
```

AST · строки 536–540

```
538 Операция — (void)l
539 Записывает в *t значение NULL
```

<a id="sym-2086427"></a>

## esp32_uvtimer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 542 · prototype

```
void esp32_uvtimer_cb(TimerHandle_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086428"></a>

## uv_timer_start

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 544 · function

```
LWS_INLINE void uv_timer_start(uv_timer_t * t,uv_cb_t * cb,int first,int rep)
```

AST · строки 544–557

```
546 Объявляет — struct timer_mapping *tm = (struct timer_mapping *)malloc(sizeof(*tm));
548 Если (!tm)
549   Завершает вызов без значения
551 Записывает в tm->t значение t
552 Записывает в tm->cb значение cb
554 Записывает в *t значение xTimerCreate("x", pdMS_TO_TICKS(first), !!rep, tm, (TimerCallbackFunction_t)esp32_uvtimer_cb)
556 Вызывает xTimerStart(*t, 0)
```

<a id="sym-2086429"></a>

## uv_timer_stop

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 559 · function

```
LWS_INLINE void uv_timer_stop(uv_timer_t * t)
```

Передаёт управление xTimerStop с аргументами *t, 0. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает xTimerStop(*t, 0)
```

<a id="sym-2086430"></a>

## uv_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 564 · function

```
LWS_INLINE void uv_close(uv_handle_t * h,void * v)
```

AST · строки 564–568

```
566 Вызывает free(pvTimerGetTimerID((uv_timer_t)h))
567 Вызывает xTimerDelete(*(uv_timer_t *)h, 0)
```

<a id="sym-2086431"></a>

## lws_esp32_identify_physical_device

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 585 · prototype

```
void lws_esp32_identify_physical_device(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086432"></a>

## lws_esp32_event_passthru

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 665 · prototype

```
esp_err_t lws_esp32_event_passthru(void * ctx,system_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086433"></a>

## lws_esp32_wlan_config

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 667 · prototype

```
void lws_esp32_wlan_config(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086434"></a>

## lws_esp32_wlan_start_ap

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 669 · prototype

```
void lws_esp32_wlan_start_ap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086435"></a>

## lws_esp32_wlan_start_station

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 671 · prototype

```
void lws_esp32_wlan_start_station(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086436"></a>

## lws_esp32_set_creation_defaults

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 674 · prototype

```
void lws_esp32_set_creation_defaults(struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086437"></a>

## lws_esp32_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 676 · prototype

```
struct:lws_context * lws_esp32_init(struct lws_context_creation_info *,struct lws_vhost ** pvh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086438"></a>

## lws_esp32_wlan_nvs_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 678 · prototype

```
int lws_esp32_wlan_nvs_get(int retry)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086439"></a>

## lws_nvs_set_str

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 680 · prototype

```
esp_err_t lws_nvs_set_str(nvs_handle handle,const char * key,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086440"></a>

## lws_esp32_restart_guided

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 682 · prototype

```
void lws_esp32_restart_guided(uint32_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086441"></a>

## lws_esp_ota_get_boot_partition

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 684 · prototype

```
const esp_partition_t * lws_esp_ota_get_boot_partition(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086442"></a>

## lws_esp32_get_image_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 686 · prototype

```
int lws_esp32_get_image_info(const esp_partition_t * part,struct lws_esp32_image * i,char * json,int json_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086443"></a>

## lws_esp32_leds_network_indication

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 688 · prototype

```
int lws_esp32_leds_network_indication(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086444"></a>

## lws_esp32_get_reboot_type

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 690 · prototype

```
uint32_t lws_esp32_get_reboot_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086445"></a>

## lws_esp32_sine_interp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 691 · prototype

```
uint16_t lws_esp32_sine_interp(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086446"></a>

## lws_esp32_leds_timer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 694 · prototype

```
void lws_esp32_leds_timer_cb(TimerHandle_t th)
```

Комментарий исходника

```
required in external code by esp32 plat (may just return if no leds)
```

<a id="sym-2086447"></a>

## lws_close_reason

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 844 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_close_reason(struct lws * wsi,enum lws_close_status status,unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086448"></a>

## lws_genhash_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1696 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhash_size(enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086449"></a>

## lws_genhmac_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1705 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhmac_size(enum lws_genhmac_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086450"></a>

## lws_genhash_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1715 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_init(struct lws_genhash_ctx * ctx,enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086451"></a>

## lws_genhash_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1726 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_update(struct lws_genhash_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086452"></a>

## lws_genhash_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1740 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genhash_destroy(struct lws_genhash_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086453"></a>

## lws_genhmac_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1755 · prototype

```
int lws_genhmac_init(struct lws_genhmac_ctx * ctx,enum lws_genhmac_types type,const uint8_t * key,size_t key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086454"></a>

## lws_genhmac_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1769 · prototype

```
int lws_genhmac_update(struct lws_genhmac_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086455"></a>

## lws_genhmac_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1783 · prototype

```
int lws_genhmac_destroy(struct lws_genhmac_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086456"></a>

## lws_jwk_destroy_genrsa_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1842 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy_genrsa_elements(struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086457"></a>

## lws_genrsa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1857 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_create(struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086458"></a>

## lws_genrsa_new_keypair

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1874 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_new_keypair(struct lws_context * context,struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086459"></a>

## lws_genrsa_public_decrypt

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1892 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_decrypt(struct lws_genrsa_ctx * ctx,const uint8_t * in,size_t in_len,uint8_t * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086460"></a>

## lws_genrsa_public_verify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1908 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_verify(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,const uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086461"></a>

## lws_genrsa_public_sign

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1925 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_sign(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086462"></a>

## lws_genrsa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1938 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_genrsa_destroy(struct lws_genrsa_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086463"></a>

## lws_genrsa_render_pkey_asn1

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1950 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_render_pkey_asn1(struct lws_genrsa_ctx * ctx,int _private,uint8_t * pkey_asn1,size_t pkey_asn1_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086464"></a>

## lws_jwk_import

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1985 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_import(struct lws_jwk * s,const char * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086465"></a>

## lws_jwk_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 1994 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy(struct lws_jwk * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086466"></a>

## lws_jwk_export

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2008 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_export(struct lws_jwk * s,int _private,char * p,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086467"></a>

## lws_jwk_load

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2018 · prototype

```
LWS_VISIBLE int lws_jwk_load(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086468"></a>

## lws_jwk_save

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2028 · prototype

```
LWS_VISIBLE int lws_jwk_save(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086469"></a>

## lws_jwk_rfc7638_fingerprint

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2038 · prototype

```
LWS_VISIBLE int lws_jwk_rfc7638_fingerprint(struct lws_jwk * s,char * digest32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086470"></a>

## lws_jws_confirm_sig

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2055 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_confirm_sig(const char * in,size_t len,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086471"></a>

## lws_jws_sign_from_b64

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2081 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_sign_from_b64(const char * b64_hdr,size_t hdr_len,const char * b64_pay,size_t pay_len,char * b64_sig,size_t sig_len,enum lws_genhash_types hash_type,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086472"></a>

## lws_jws_create_packet

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2104 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_create_packet(struct lws_jwk * jwk,const char * payload,size_t len,const char * nonce,char * out,size_t out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086473"></a>

## lws_jws_base64_enc

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2118 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_base64_enc(const char * in,size_t in_len,char * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086474"></a>

## lws_set_extension_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2254 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_extension_option(struct lws * wsi,const char * ext_name,const char * opt_name,const char * opt_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086475"></a>

## lws_ext_parse_options

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2268 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_ext_parse_options(const struct lws_extension * ext,struct lws * wsi,void * ext_user,const struct lws_ext_options * opts,const char * o,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086476"></a>

## lws_extension_callback_pm_deflate

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2285 · prototype

```
LWS_EXTERN int lws_extension_callback_pm_deflate(struct lws_context * context,const struct lws_extension * ext,struct lws * wsi,enum lws_extension_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086477"></a>

## lws_vhost_name_to_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2369 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_vhost_name_to_protocol(struct lws_vhost * vh,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086478"></a>

## lws_get_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2381 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_get_protocol(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086479"></a>

## lws_protocol_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2385 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_protocol_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086480"></a>

## lws_protocol_vh_priv_zalloc

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2398 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_zalloc(struct lws_vhost * vhost,const struct lws_protocols * prot,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086481"></a>

## lws_protocol_vh_priv_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2411 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_get(struct lws_vhost * vhost,const struct lws_protocols * prot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086482"></a>

## lws_adjust_protocol_psds

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2428 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_adjust_protocol_psds(struct lws * wsi,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086483"></a>

## lws_finalize_startup

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2439 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_finalize_startup(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086484"></a>

## lws_pvo_search

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2450 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocol_vhost_options * lws_pvo_search(const struct lws_protocol_vhost_options * pvo,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086485"></a>

## lws_protocol_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 2453 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_protocol_init(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086486"></a>

## lws_create_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3035 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * lws_create_context(const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086487"></a>

## lws_context_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3047 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_destroy(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086488"></a>

## lws_context_deprecate

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3078 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_deprecate(struct lws_context * context,lws_reload_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086489"></a>

## lws_context_is_deprecated

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3081 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_context_is_deprecated(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086490"></a>

## lws_set_proxy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3101 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_proxy(struct lws_vhost * vhost,const char * proxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086491"></a>

## lws_set_socks

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3121 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_socks(struct lws_vhost * vhost,const char * socks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086492"></a>

## lws_create_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3135 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_create_vhost(struct lws_context * context,const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086493"></a>

## lws_vhost_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3152 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_vhost_destroy(struct lws_vhost * vh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086494"></a>

## lwsws_get_config_globals

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3169 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_globals(struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086495"></a>

## lwsws_get_config_vhosts

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3188 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_vhosts(struct lws_context * context,struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086496"></a>

## lws_vhost_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3194 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_vhost_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086497"></a>

## lws_get_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3202 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_get_vhost(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086498"></a>

## lws_get_vhost_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3210 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_name(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086499"></a>

## lws_get_vhost_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3218 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_vhost_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086500"></a>

## lws_get_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3226 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086501"></a>

## lws_get_vhost_iface

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3234 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_iface(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086502"></a>

## lws_json_dump_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3244 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_vhost(const struct lws_vhost * vh,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086503"></a>

## lws_json_dump_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3257 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_context(const struct lws_context * context,char * buf,int len,int hide_vhosts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086504"></a>

## lws_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3269 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086505"></a>

## lws_context_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3281 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_context_user(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086506"></a>

## lws_client_connect_via_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3488 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_client_connect_via_info(struct lws_client_connect_info * ccinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086507"></a>

## lws_client_connect

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3512 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086508"></a>

## lws_client_connect_extended

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3538 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect_extended(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one,void * userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086509"></a>

## lws_init_vhost_client_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3570 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_init_vhost_client_ssl(const struct lws_context_creation_info * info,struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086510"></a>

## lws_http_client_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3593 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_http_client_read(struct lws * wsi,char ** buf,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086511"></a>

## lws_http_client_http_response

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3607 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned int lws_http_client_http_response(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086512"></a>

## lws_client_http_body_pending

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3610 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_client_http_body_pending(struct lws * wsi,int something_left_to_send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086513"></a>

## lws_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3675 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service(struct lws_context * context,int timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086514"></a>

## lws_service_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3690 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_tsi(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086515"></a>

## lws_cancel_service_pt

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3701 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service_pt(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086516"></a>

## lws_cancel_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3716 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086517"></a>

## lws_service_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3745 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd(struct lws_context * context,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086518"></a>

## lws_service_fd_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3757 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd_tsi(struct lws_context * context,struct lws_pollfd * pollfd,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086519"></a>

## lws_service_adjust_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3778 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_adjust_timeout(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086520"></a>

## lws_handle_POLLOUT_event

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3784 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_handle_POLLOUT_event(struct lws * wsi,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086521"></a>

## lws_get_mimetype

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3813 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_mimetype(const char * file,const struct lws_http_mount * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086522"></a>

## lws_serve_http_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3834 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file(struct lws * wsi,const char * file,const char * content_type,const char * other_headers,int other_headers_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086523"></a>

## lws_serve_http_file_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3838 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086524"></a>

## lws_chunked_html_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 3917 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_chunked_html_process(struct lws_process_html_args * args,struct lws_process_html_state * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086525"></a>

## lws_token_to_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4100 · prototype

```
LWS_VISIBLE LWS_EXTERN const unsigned char * lws_token_to_string(enum lws_token_indexes token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086526"></a>

## lws_hdr_total_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4111 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_total_length(struct lws * wsi,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086527"></a>

## lws_hdr_fragment_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4123 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_fragment_length(struct lws * wsi,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086528"></a>

## lws_hdr_copy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4139 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy(struct lws * wsi,char * dest,int len,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086529"></a>

## lws_hdr_copy_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4159 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy_fragment(struct lws * wsi,char * dest,int len,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086530"></a>

## lws_get_urlarg_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4173 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_urlarg_by_name(struct lws * wsi,const char * name,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086531"></a>

## lws_add_http_header_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4210 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_status(struct lws * wsi,unsigned int code,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086532"></a>

## lws_add_http_header_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4226 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_name(struct lws * wsi,const unsigned char * name,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086533"></a>

## lws_add_http_header_by_token

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4243 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_token(struct lws * wsi,enum lws_token_indexes token,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086534"></a>

## lws_add_http_header_content_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4257 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_content_length(struct lws * wsi,lws_filepos_t content_length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086535"></a>

## lws_finalize_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4270 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_http_header(struct lws * wsi,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086536"></a>

## lws_finalize_write_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4285 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_write_http_header(struct lws * wsi,unsigned char * start,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086537"></a>

## lws_add_http_common_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4317 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_common_headers(struct lws * wsi,unsigned int code,const char * content_type,lws_filepos_t content_len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086538"></a>

## lws_spa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4392 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_spa * lws_spa_create(struct lws * wsi,const char * const * param_names,int count_params,int max_storage,lws_spa_fileupload_cb opt_cb,void * opt_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086539"></a>

## lws_spa_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4404 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_process(struct lws_spa * spa,const char * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086540"></a>

## lws_spa_finalize

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4412 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_finalize(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086541"></a>

## lws_spa_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4421 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_get_length(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086542"></a>

## lws_spa_get_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4429 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_spa_get_string(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086543"></a>

## lws_spa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4437 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_destroy(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086544"></a>

## lws_urlencode

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4462 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_urlencode(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086545"></a>

## lws_urldecode

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4486 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_urldecode(char * string,const char * escaped,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086546"></a>

## lws_return_http_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4498 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_return_http_status(struct lws * wsi,unsigned int code,const char * html_body)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086547"></a>

## lws_http_redirect

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4514 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_redirect(struct lws * wsi,int code,const unsigned char * loc,int len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086548"></a>

## lws_http_transaction_completed

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4526 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_transaction_completed(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086549"></a>

## lws_sql_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4548 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_sql_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086550"></a>

## lws_json_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4561 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_json_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086551"></a>

## lws_filename_purify_inplace

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4572 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_filename_purify_inplace(char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086552"></a>

## lws_plat_write_cert

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4575 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_cert(struct lws_vhost * vhost,int is_key,int fd,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086553"></a>

## lws_plat_write_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4578 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086554"></a>

## lws_plat_read_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4581 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_read_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086555"></a>

## lws_plat_recommended_rsa_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4584 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_recommended_rsa_bits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086556"></a>

## lws_uv_getloop

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4610 · prototype

```
LWS_VISIBLE LWS_EXTERN uv_loop_t * lws_uv_getloop(struct lws_context * context,int tsi)
```

[Одноимённые определения макроса](macros.md#macro-2321)

<a id="sym-2086557"></a>

## lws_libuv_static_refcount_add

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4613 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_add(uv_handle_t *,struct lws_context * context)
```

[Одноимённые определения макроса](macros.md#macro-2320)

<a id="sym-2086558"></a>

## lws_libuv_static_refcount_del

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4616 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_del(uv_handle_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086559"></a>

## lws_set_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4699 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timeout(struct lws * wsi,enum pending_timeout reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086560"></a>

## lws_set_timer_usecs

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4732 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timer_usecs(struct lws * wsi,lws_usec_t usecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086561"></a>

## lws_timed_callback_vh_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4751 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_timed_callback_vh_protocol(struct lws_vhost * vh,const struct lws_protocols * prot,int reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086562"></a>

## lws_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4932 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_write(struct lws * wsi,unsigned char * buf,size_t len,enum lws_write_protocol protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086563"></a>

## lws_write_ws_flags

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4941 · function

```
LWS_INLINE int lws_write_ws_flags(int initial,int is_start,int is_end)
```

AST · строки 4941–4954

```
4943 Объявляет — int r;
4945 Если (is_start)
4946   Записывает в r значение initial
4947 Иначе
4948   Записывает в r значение LWS_WRITE_CONTINUATION
4950 Если (!is_end)
4951   Обновляет r операцией |= с LWS_WRITE_NO_FIN
4953 Возвращает r
```

<a id="sym-2086564"></a>

## lws_callback_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 4989 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086565"></a>

## lws_callback_on_writable_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5005 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086566"></a>

## lws_callback_on_writable_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5022 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol_vhost(const struct lws_vhost * vhost,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086567"></a>

## lws_callback_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5042 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol(struct lws_context * context,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086568"></a>

## lws_callback_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5059 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol_vhost(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086569"></a>

## lws_callback_all_protocol_vhost_args

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5078 · prototype

```
LWS_VISIBLE int lws_callback_all_protocol_vhost_args(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason,void * argp,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086570"></a>

## lws_callback_vhost_protocols

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5100 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols(struct lws * wsi,int reason,void * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086571"></a>

## lws_callback_vhost_protocols_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5117 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols_vhost(struct lws_vhost * vh,int reason,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086572"></a>

## lws_callback_http_dummy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5121 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_http_dummy(struct lws * wsi,enum lws_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086573"></a>

## lws_get_socket_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5132 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_sockfd_type lws_get_socket_fd(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086574"></a>

## lws_get_peer_write_allowance

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5156 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_get_peer_write_allowance(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086575"></a>

## lws_rx_flow_control

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5197 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_rx_flow_control(struct lws * wsi,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086576"></a>

## lws_rx_flow_allow_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5209 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_rx_flow_allow_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086577"></a>

## lws_remaining_packet_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5232 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_remaining_packet_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086578"></a>

## lws_adopt_socket

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5259 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket(struct lws_context * context,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086579"></a>

## lws_adopt_socket_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5274 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost(struct lws_vhost * vh,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086580"></a>

## lws_adopt_descriptor_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5324 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_descriptor_vhost(struct lws_vhost * vh,lws_adoption_type type,lws_sock_file_fd_type fd,const char * vh_prot_name,struct lws * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086581"></a>

## lws_adopt_socket_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5352 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_readbuf(struct lws_context * context,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086582"></a>

## lws_adopt_socket_vhost_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5378 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost_readbuf(struct lws_vhost * vhost,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086583"></a>

## lws_create_adopt_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5396 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_create_adopt_udp(struct lws_vhost * vhost,int port,int flags,const char * protocol_name,struct lws * parent_wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086584"></a>

## lws_canonical_hostname

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5417 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_canonical_hostname(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086585"></a>

## lws_get_peer_addresses

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5434 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_get_peer_addresses(struct lws * wsi,lws_sockfd_type fd,char * name,int name_len,char * rip,int rip_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086586"></a>

## lws_get_peer_simple

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5448 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_peer_simple(struct lws * wsi,char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086587"></a>

## lws_interface_to_sa

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5476 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_interface_to_sa(int ipv6,const char * ifname,struct sockaddr_in * addr,size_t addrlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086588"></a>

## lws_dll_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5606 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_add_front(struct lws_dll * d,struct lws_dll * phead)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-2087.md#sym-2086590) · [строка 5621](symbols-2087.md#sym-2086866) · [строка 5620](symbols-2088.md#sym-2087142)

<a id="sym-2086589"></a>

## lws_dll_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5609 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_remove(struct lws_dll * d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5627](symbols-2087.md#sym-2086591) · [строка 5627](symbols-2087.md#sym-2086867) · [строка 5626](symbols-2088.md#sym-2087143)

<a id="sym-2086590"></a>

## lws_dll_lws_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5619 · function

```
LWS_INLINE void lws_dll_lws_add_front(struct lws_dll_lws * _a,struct lws_dll_lws * _head)
```

AST · строки 5619–5622

```
5621 Вызывает lws_dll_add_front((struct lws_dll *)_a, (struct lws_dll *)_head)
```

<a id="sym-2086591"></a>

## lws_dll_lws_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5625 · function

```
LWS_INLINE void lws_dll_lws_remove(struct lws_dll_lws * _a)
```

AST · строки 5625–5628

```
5627 Вызывает lws_dll_remove((struct lws_dll *)_a)
```

<a id="sym-2086592"></a>

## lws_buflist_append_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5670 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_append_segment(struct lws_buflist ** head,const uint8_t * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086593"></a>

## lws_buflist_next_segment_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5683 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_buflist_next_segment_len(struct lws_buflist ** head,uint8_t ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086594"></a>

## lws_buflist_use_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5700 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_use_segment(struct lws_buflist ** head,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086595"></a>

## lws_buflist_destroy_all_segments

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5710 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_buflist_destroy_all_segments(struct lws_buflist ** head)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086596"></a>

## lws_buflist_describe

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5713 · prototype

```
void lws_buflist_describe(struct lws_buflist ** head,void * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086597"></a>

## lws_snprintf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5739 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_snprintf(char * str,size_t size,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086598"></a>

## lws_strncpy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5752 · prototype

```
LWS_VISIBLE LWS_EXTERN char * lws_strncpy(char * dest,const char * src,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086599"></a>

## lws_get_random

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5766 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_random(struct lws_context * context,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086600"></a>

## lws_daemonize

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5775 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_daemonize(const char * _lock_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086601"></a>

## lws_get_library_version

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5782 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_get_library_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086602"></a>

## lws_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5791 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_wsi_user(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086603"></a>

## lws_set_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5804 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_wsi_user(struct lws * wsi,void * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086604"></a>

## lws_parse_uri

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5818 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_parse_uri(char * p,const char ** prot,const char ** ads,int * port,const char ** path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086605"></a>

## lws_cmdline_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5838 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_cmdline_option(int argc,const char ** argv,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086606"></a>

## lws_now_secs

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5844 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned long lws_now_secs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086607"></a>

## lws_compare_time_t

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5864 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_compare_time_t(struct lws_context * context,time_t t1,time_t t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086608"></a>

## lws_get_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5876 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * LWS_WARN_UNUSED_RESULT lws_get_context(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086609"></a>

## lws_get_vhost_listen_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5888 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_vhost_listen_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086610"></a>

## lws_get_count_threads

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5900 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_count_threads(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086611"></a>

## lws_get_parent

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5910 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_parent(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086612"></a>

## lws_get_child

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5919 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_child(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086613"></a>

## lws_get_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5929 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_udp * LWS_WARN_UNUSED_RESULT lws_get_udp(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086614"></a>

## lws_set_parent_carries_io

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5938 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_parent_carries_io(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086615"></a>

## lws_get_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5941 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_opaque_parent_data(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086616"></a>

## lws_set_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5944 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_opaque_parent_data(struct lws * wsi,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086617"></a>

## lws_get_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5947 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_child_pending_on_writable(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086618"></a>

## lws_clear_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5950 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_clear_child_pending_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086619"></a>

## lws_get_close_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5953 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_close_length(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086620"></a>

## lws_get_close_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5956 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_get_close_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086621"></a>

## lws_get_network_wsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5969 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_get_network_wsi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086622"></a>

## lws_set_allocator

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5979 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_allocator(void * (* realloc)(void * ptr,size_t size,const char * reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086623"></a>

## lws_send_pipe_choked

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 5995 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_send_pipe_choked(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086624"></a>

## lws_is_final_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6003 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_final_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086625"></a>

## lws_is_first_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6011 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_first_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086626"></a>

## lws_get_reserved_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6018 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char lws_get_reserved_bits(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086627"></a>

## lws_partial_buffered

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6037 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_partial_buffered(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086628"></a>

## lws_frame_is_binary

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6049 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_frame_is_binary(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086629"></a>

## lws_is_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6060 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086630"></a>

## lws_is_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6066 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_cgi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086631"></a>

## lws_get_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6087 · prototype

```
LWS_VISIBLE LWS_EXTERN SSL * lws_get_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086632"></a>

## lws_tls_peer_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6152 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_peer_cert_info(struct lws * wsi,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086633"></a>

## lws_tls_vhost_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6173 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_vhost_cert_info(struct lws_vhost * vhost,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086634"></a>

## lws_tls_acme_sni_cert_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6191 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_cert_create(struct lws_vhost * vhost,const char * san_a,const char * san_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086635"></a>

## lws_tls_acme_sni_csr_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6217 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_csr_create(struct lws_context * context,const char * elements[],uint8_t * csr,size_t csr_len,char ** privkey_pem,size_t * privkey_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086636"></a>

## lws_tls_cert_updated

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6239 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_cert_updated(struct lws_context * context,const char * certpath,const char * keypath,const char * mem_cert,size_t len_mem_cert,const char * mem_privkey,size_t len_mem_privkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086637"></a>

## lws_ring_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6320 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_ring * lws_ring_create(size_t element_len,size_t count,void (* destroy_element)(void * element))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086638"></a>

## lws_ring_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6331 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_destroy(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086639"></a>

## lws_ring_get_count_free_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6342 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_free_elements(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086640"></a>

## lws_ring_get_count_waiting_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6354 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_waiting_elements(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086641"></a>

## lws_ring_insert

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6367 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_insert(struct lws_ring * ring,const void * src,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086642"></a>

## lws_ring_consume

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6391 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_consume(struct lws_ring * ring,uint32_t * tail,void * dest,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086643"></a>

## lws_ring_get_element

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6411 · prototype

```
LWS_VISIBLE LWS_EXTERN const void * lws_ring_get_element(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086644"></a>

## lws_ring_update_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6424 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_update_oldest_tail(struct lws_ring * ring,uint32_t tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086645"></a>

## lws_ring_get_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6435 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t lws_ring_get_oldest_tail(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086646"></a>

## lws_ring_next_linear_insert_range

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6456 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_ring_next_linear_insert_range(struct lws_ring * ring,void ** start,size_t * bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086647"></a>

## lws_ring_bump_head

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6466 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_bump_head(struct lws_ring * ring,size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086648"></a>

## lws_ring_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6469 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_dump(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086649"></a>

## lws_SHA1

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6547 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_SHA1(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086650"></a>

## lws_b64_encode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6560 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086651"></a>

## lws_b64_encode_string_url

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6572 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string_url(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086652"></a>

## lws_b64_decode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6583 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string(const char * in,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086653"></a>

## lws_b64_decode_string_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6595 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string_len(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086654"></a>

## lws_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6647 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi(struct lws * wsi,const char * const * exec_array,int script_uri_path_len,int timeout_secs,const struct lws_protocol_vhost_options * mp_cgienv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086655"></a>

## lws_cgi_write_split_stdout_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6657 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_write_split_stdout_headers(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086656"></a>

## lws_cgi_kill

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6665 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_kill(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086657"></a>

## lws_cgi_get_stdwsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6674 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_cgi_get_stdwsi(struct lws * wsi,enum lws_enum_stdinouterr ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086658"></a>

## lws_get_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6791 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_plat_file_ops * LWS_WARN_UNUSED_RESULT lws_get_fops(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086659"></a>

## lws_set_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6793 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_fops(struct lws_context * context,const struct lws_plat_file_ops * fops)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086660"></a>

## lws_vfs_tell

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6800 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_tell(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086661"></a>

## lws_vfs_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6807 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_get_length(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086662"></a>

## lws_vfs_get_mod_time

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6814 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t LWS_WARN_UNUSED_RESULT lws_vfs_get_mod_time(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086663"></a>

## lws_vfs_file_seek_set

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6822 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_set(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086664"></a>

## lws_vfs_file_seek_end

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6830 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_end(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086665"></a>

## lws_vfs_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6849 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t LWS_WARN_UNUSED_RESULT lws_vfs_file_open(const struct lws_plat_file_ops * fops,const char * vfs_path,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086666"></a>

## lws_vfs_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6858 · function

```
LWS_INLINE int lws_vfs_file_close(lws_fop_fd_t * fop_fd)
```

AST · строки 6858–6861

```
6860 Возвращает (*fop_fd)->fops->LWS_FOP_CLOSE(fop_fd)
```

<a id="sym-2086667"></a>

## lws_vfs_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6871 · function

```
LWS_INLINE lws_fileofs_t lws_vfs_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Возвращает результат fop_fd->fops->LWS_FOP_SEEK_CUR с аргументами fop_fd, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6871–6874

```
6873 Возвращает fop_fd->fops->LWS_FOP_SEEK_CUR(fop_fd, offset)
```

<a id="sym-2086668"></a>

## lws_vfs_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6884 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_READ с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6884–6888

```
6887 Возвращает fop_fd->fops->LWS_FOP_READ(fop_fd, amount, buf, len)
```

<a id="sym-2086669"></a>

## lws_vfs_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6898 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_WRITE с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6898–6902

```
6901 Возвращает fop_fd->fops->LWS_FOP_WRITE(fop_fd, amount, buf, len)
```

<a id="sym-2086670"></a>

## _lws_plat_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6909 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t _lws_plat_file_open(const struct lws_plat_file_ops * fops,const char * filename,const char * vpath,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086671"></a>

## _lws_plat_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6912 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_close(lws_fop_fd_t * fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086672"></a>

## _lws_plat_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6914 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t _lws_plat_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086673"></a>

## _lws_plat_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6916 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086674"></a>

## _lws_plat_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6919 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086675"></a>

## lws_alloc_vfs_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 6923 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_alloc_vfs_file(struct lws_context * context,const char * filename,uint8_t ** buf,lws_filepos_t * amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086676"></a>

## lws_email_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7026 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_email_init(struct lws_email * email,uv_loop_t * loop,int max_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086677"></a>

## lws_email_check

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7037 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_check(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086678"></a>

## lws_email_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7046 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_destroy(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086679"></a>

## _lejp_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7198 · prototype

```
LWS_EXTERN signed char _lejp_callback(struct lejp_ctx * ctx,char reason)
```

Комментарий исходника

```
_lejp_callback() - User parser actions
\param ctx:	LEJP context
\param reason:	Callback reason

Your user callback is associated with the context at construction time,
and receives calls as the parsing progresses.

All of the callbacks may be ignored and just return 0.

The reasons it might get called, found in @reason, are:

 LEJPCB_CONSTRUCTED:  The context was just constructed... you might want to
	perform one-time allocation for the life of the context.

 LEJPCB_DESTRUCTED:	The context is being destructed... if you made any
	allocations at construction-time, you can free them now

 LEJPCB_START:	Parsing is beginning at the first byte of input

 LEJPCB_COMPLETE:	Parsing has completed successfully.  You'll get a 0 or
		positive return code from lejp_parse indicating the
		amount of unused bytes left in the input buffer

 LEJPCB_FAILED:	Parsing failed.  You'll get a negative error code
 			returned from lejp_parse

 LEJPCB_PAIR_NAME:	When a "name":"value" pair has had the name parsed,
		this callback occurs.  You can find the new name at
		the end of ctx->path[]

 LEJPCB_VAL_TRUE:	The "true" value appeared

 LEJPCB_VAL_FALSE:	The "false" value appeared

 LEJPCB_VAL_NULL:	The "null" value appeared

 LEJPCB_VAL_NUM_INT:	A string representing an integer is in ctx->buf

 LEJPCB_VAL_NUM_FLOAT: A string representing a float is in ctx->buf

 LEJPCB_VAL_STR_START: We are starting to parse a string, no data yet

 LEJPCB_VAL_STR_CHUNK: We parsed LEJP_STRING_CHUNK -1 bytes of string data in
		ctx->buf, which is as much as we can buffer, so we are
		spilling it.  If all your strings are less than
		LEJP_STRING_CHUNK - 1 bytes, you will never see this
		callback.

 LEJPCB_VAL_STR_END:	String parsing has completed, the last chunk of the
		string is in ctx->buf.

 LEJPCB_ARRAY_START:	An array started

 LEJPCB_ARRAY_END:	An array ended

 LEJPCB_OBJECT_START: An object started

 LEJPCB_OBJECT_END:	An object ended
```

<a id="sym-2086680"></a>

## lejp_construct

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7272 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_construct(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason),void * user,const char * const * paths,unsigned char paths_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086681"></a>

## lejp_destruct

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7277 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_destruct(struct lejp_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086682"></a>

## lejp_parse

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7280 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_parse(struct lejp_ctx * ctx,const unsigned char * json,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086683"></a>

## lejp_change_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7283 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_change_callback(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086684"></a>

## lejp_get_wildcard

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7287 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_get_wildcard(struct lejp_ctx * ctx,int wildcard,char * dest,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086685"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7333 · prototype

```
LWS_VISIBLE LWS_EXTERN uint64_t lws_stats_get(struct lws_context * context,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086686"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7335 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_stats_log_dump(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086687"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7338 · function

```
LWS_INLINE uint64_t lws_stats_get(struct lws_context * context,int index)
```

AST · строки 7338–7338

```
7338 Операция — (void)context
7338 Операция — (void)index
7338 Возвращает 0
```

<a id="sym-2086688"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/aarch64-unknown-linux-gnueabi/libwebsockets.h, строка 7340 · function

```
LWS_INLINE void lws_stats_log_dump(struct lws_context * context)
```

AST · строки 7340–7340

```
7340 Операция — (void)context
```

<a id="sym-2086689"></a>

## lws_pthread_mutex_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 243 · function

```
LWS_INLINE void lws_pthread_mutex_init(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_init с аргументами lock, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает pthread_mutex_init(lock, NULL)
```

<a id="sym-2086690"></a>

## lws_pthread_mutex_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 249 · function

```
LWS_INLINE void lws_pthread_mutex_destroy(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_destroy с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает pthread_mutex_destroy(lock)
```

<a id="sym-2086691"></a>

## lws_pthread_mutex_lock

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 255 · function

```
LWS_INLINE void lws_pthread_mutex_lock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_lock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает pthread_mutex_lock(lock)
```

<a id="sym-2086692"></a>

## lws_pthread_mutex_unlock

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 261 · function

```
LWS_INLINE void lws_pthread_mutex_unlock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_unlock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает pthread_mutex_unlock(lock)
```

<a id="sym-2086693"></a>

## _lws_log

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 306 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_log(int filter,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086694"></a>

## _lws_logv

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 307 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_logv(int filter,const char * format,va_list vl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086695"></a>

## lwsl_timestamp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 318 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_timestamp(int level,char * p,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086696"></a>

## lwsl_hexdump_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 382 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump_level(int level,const void * vbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086697"></a>

## lwsl_hexdump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 395 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump(const void * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086698"></a>

## lws_is_be

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 400 · function

```
LWS_INLINE int lws_is_be(void)
```

AST · строки 400–404

```
401 Объявляет — const int probe = ~0xff;
403 Возвращает *(const char *)&probe
```

<a id="sym-2086699"></a>

## lws_set_log_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 418 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_log_level(int level,void (* log_emit_function)(int level,const char * line))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086700"></a>

## lwsl_emit_syslog

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 431 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_emit_syslog(int level,const char * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086701"></a>

## lwsl_visible

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 443 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_visible(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086702"></a>

## uv_timer_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 536 · function

```
LWS_INLINE void uv_timer_init(void * l,uv_timer_t * t)
```

AST · строки 536–540

```
538 Операция — (void)l
539 Записывает в *t значение NULL
```

<a id="sym-2086703"></a>

## esp32_uvtimer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 542 · prototype

```
void esp32_uvtimer_cb(TimerHandle_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086704"></a>

## uv_timer_start

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 544 · function

```
LWS_INLINE void uv_timer_start(uv_timer_t * t,uv_cb_t * cb,int first,int rep)
```

AST · строки 544–557

```
546 Объявляет — struct timer_mapping *tm = (struct timer_mapping *)malloc(sizeof(*tm));
548 Если (!tm)
549   Завершает вызов без значения
551 Записывает в tm->t значение t
552 Записывает в tm->cb значение cb
554 Записывает в *t значение xTimerCreate("x", pdMS_TO_TICKS(first), !!rep, tm, (TimerCallbackFunction_t)esp32_uvtimer_cb)
556 Вызывает xTimerStart(*t, 0)
```

<a id="sym-2086705"></a>

## uv_timer_stop

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 559 · function

```
LWS_INLINE void uv_timer_stop(uv_timer_t * t)
```

Передаёт управление xTimerStop с аргументами *t, 0. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает xTimerStop(*t, 0)
```

<a id="sym-2086706"></a>

## uv_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 564 · function

```
LWS_INLINE void uv_close(uv_handle_t * h,void * v)
```

AST · строки 564–568

```
566 Вызывает free(pvTimerGetTimerID((uv_timer_t)h))
567 Вызывает xTimerDelete(*(uv_timer_t *)h, 0)
```

<a id="sym-2086707"></a>

## lws_esp32_identify_physical_device

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 585 · prototype

```
void lws_esp32_identify_physical_device(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086708"></a>

## lws_esp32_event_passthru

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 665 · prototype

```
esp_err_t lws_esp32_event_passthru(void * ctx,system_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086709"></a>

## lws_esp32_wlan_config

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 667 · prototype

```
void lws_esp32_wlan_config(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086710"></a>

## lws_esp32_wlan_start_ap

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 669 · prototype

```
void lws_esp32_wlan_start_ap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086711"></a>

## lws_esp32_wlan_start_station

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 671 · prototype

```
void lws_esp32_wlan_start_station(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086712"></a>

## lws_esp32_set_creation_defaults

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 674 · prototype

```
void lws_esp32_set_creation_defaults(struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086713"></a>

## lws_esp32_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 676 · prototype

```
struct:lws_context * lws_esp32_init(struct lws_context_creation_info *,struct lws_vhost ** pvh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086714"></a>

## lws_esp32_wlan_nvs_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 678 · prototype

```
int lws_esp32_wlan_nvs_get(int retry)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086715"></a>

## lws_nvs_set_str

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 680 · prototype

```
esp_err_t lws_nvs_set_str(nvs_handle handle,const char * key,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086716"></a>

## lws_esp32_restart_guided

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 682 · prototype

```
void lws_esp32_restart_guided(uint32_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086717"></a>

## lws_esp_ota_get_boot_partition

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 684 · prototype

```
const esp_partition_t * lws_esp_ota_get_boot_partition(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086718"></a>

## lws_esp32_get_image_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 686 · prototype

```
int lws_esp32_get_image_info(const esp_partition_t * part,struct lws_esp32_image * i,char * json,int json_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086719"></a>

## lws_esp32_leds_network_indication

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 688 · prototype

```
int lws_esp32_leds_network_indication(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086720"></a>

## lws_esp32_get_reboot_type

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 690 · prototype

```
uint32_t lws_esp32_get_reboot_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086721"></a>

## lws_esp32_sine_interp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 691 · prototype

```
uint16_t lws_esp32_sine_interp(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086722"></a>

## lws_esp32_leds_timer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 694 · prototype

```
void lws_esp32_leds_timer_cb(TimerHandle_t th)
```

Комментарий исходника

```
required in external code by esp32 plat (may just return if no leds)
```

<a id="sym-2086723"></a>

## lws_close_reason

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 844 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_close_reason(struct lws * wsi,enum lws_close_status status,unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086724"></a>

## lws_genhash_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1696 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhash_size(enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086725"></a>

## lws_genhmac_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1705 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhmac_size(enum lws_genhmac_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086726"></a>

## lws_genhash_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1715 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_init(struct lws_genhash_ctx * ctx,enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086727"></a>

## lws_genhash_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1726 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_update(struct lws_genhash_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086728"></a>

## lws_genhash_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1740 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genhash_destroy(struct lws_genhash_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086729"></a>

## lws_genhmac_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1755 · prototype

```
int lws_genhmac_init(struct lws_genhmac_ctx * ctx,enum lws_genhmac_types type,const uint8_t * key,size_t key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086730"></a>

## lws_genhmac_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1769 · prototype

```
int lws_genhmac_update(struct lws_genhmac_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086731"></a>

## lws_genhmac_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1783 · prototype

```
int lws_genhmac_destroy(struct lws_genhmac_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086732"></a>

## lws_jwk_destroy_genrsa_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1842 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy_genrsa_elements(struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086733"></a>

## lws_genrsa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1857 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_create(struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086734"></a>

## lws_genrsa_new_keypair

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1874 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_new_keypair(struct lws_context * context,struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086735"></a>

## lws_genrsa_public_decrypt

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1892 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_decrypt(struct lws_genrsa_ctx * ctx,const uint8_t * in,size_t in_len,uint8_t * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086736"></a>

## lws_genrsa_public_verify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1908 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_verify(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,const uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086737"></a>

## lws_genrsa_public_sign

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1925 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_sign(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086738"></a>

## lws_genrsa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1938 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_genrsa_destroy(struct lws_genrsa_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086739"></a>

## lws_genrsa_render_pkey_asn1

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1950 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_render_pkey_asn1(struct lws_genrsa_ctx * ctx,int _private,uint8_t * pkey_asn1,size_t pkey_asn1_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086740"></a>

## lws_jwk_import

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1985 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_import(struct lws_jwk * s,const char * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086741"></a>

## lws_jwk_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 1994 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy(struct lws_jwk * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086742"></a>

## lws_jwk_export

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2008 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_export(struct lws_jwk * s,int _private,char * p,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086743"></a>

## lws_jwk_load

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2018 · prototype

```
LWS_VISIBLE int lws_jwk_load(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086744"></a>

## lws_jwk_save

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2028 · prototype

```
LWS_VISIBLE int lws_jwk_save(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086745"></a>

## lws_jwk_rfc7638_fingerprint

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2038 · prototype

```
LWS_VISIBLE int lws_jwk_rfc7638_fingerprint(struct lws_jwk * s,char * digest32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086746"></a>

## lws_jws_confirm_sig

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2055 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_confirm_sig(const char * in,size_t len,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086747"></a>

## lws_jws_sign_from_b64

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2081 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_sign_from_b64(const char * b64_hdr,size_t hdr_len,const char * b64_pay,size_t pay_len,char * b64_sig,size_t sig_len,enum lws_genhash_types hash_type,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086748"></a>

## lws_jws_create_packet

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2104 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_create_packet(struct lws_jwk * jwk,const char * payload,size_t len,const char * nonce,char * out,size_t out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086749"></a>

## lws_jws_base64_enc

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2118 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_base64_enc(const char * in,size_t in_len,char * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086750"></a>

## lws_set_extension_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2254 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_extension_option(struct lws * wsi,const char * ext_name,const char * opt_name,const char * opt_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086751"></a>

## lws_ext_parse_options

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2268 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_ext_parse_options(const struct lws_extension * ext,struct lws * wsi,void * ext_user,const struct lws_ext_options * opts,const char * o,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086752"></a>

## lws_extension_callback_pm_deflate

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2285 · prototype

```
LWS_EXTERN int lws_extension_callback_pm_deflate(struct lws_context * context,const struct lws_extension * ext,struct lws * wsi,enum lws_extension_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086753"></a>

## lws_vhost_name_to_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2369 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_vhost_name_to_protocol(struct lws_vhost * vh,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086754"></a>

## lws_get_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2381 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_get_protocol(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086755"></a>

## lws_protocol_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2385 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_protocol_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086756"></a>

## lws_protocol_vh_priv_zalloc

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2398 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_zalloc(struct lws_vhost * vhost,const struct lws_protocols * prot,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086757"></a>

## lws_protocol_vh_priv_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2411 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_get(struct lws_vhost * vhost,const struct lws_protocols * prot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086758"></a>

## lws_adjust_protocol_psds

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2428 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_adjust_protocol_psds(struct lws * wsi,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086759"></a>

## lws_finalize_startup

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2439 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_finalize_startup(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086760"></a>

## lws_pvo_search

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2450 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocol_vhost_options * lws_pvo_search(const struct lws_protocol_vhost_options * pvo,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086761"></a>

## lws_protocol_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 2453 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_protocol_init(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086762"></a>

## lws_create_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3035 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * lws_create_context(const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086763"></a>

## lws_context_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3047 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_destroy(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086764"></a>

## lws_context_deprecate

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3078 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_deprecate(struct lws_context * context,lws_reload_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086765"></a>

## lws_context_is_deprecated

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3081 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_context_is_deprecated(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086766"></a>

## lws_set_proxy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3101 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_proxy(struct lws_vhost * vhost,const char * proxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086767"></a>

## lws_set_socks

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3121 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_socks(struct lws_vhost * vhost,const char * socks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086768"></a>

## lws_create_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3135 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_create_vhost(struct lws_context * context,const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086769"></a>

## lws_vhost_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3152 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_vhost_destroy(struct lws_vhost * vh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086770"></a>

## lwsws_get_config_globals

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3169 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_globals(struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086771"></a>

## lwsws_get_config_vhosts

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3188 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_vhosts(struct lws_context * context,struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086772"></a>

## lws_vhost_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3194 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_vhost_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086773"></a>

## lws_get_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3202 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_get_vhost(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086774"></a>

## lws_get_vhost_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3210 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_name(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086775"></a>

## lws_get_vhost_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3218 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_vhost_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086776"></a>

## lws_get_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3226 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086777"></a>

## lws_get_vhost_iface

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3234 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_iface(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086778"></a>

## lws_json_dump_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3244 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_vhost(const struct lws_vhost * vh,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086779"></a>

## lws_json_dump_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3257 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_context(const struct lws_context * context,char * buf,int len,int hide_vhosts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086780"></a>

## lws_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3269 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086781"></a>

## lws_context_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3281 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_context_user(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086782"></a>

## lws_client_connect_via_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3488 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_client_connect_via_info(struct lws_client_connect_info * ccinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086783"></a>

## lws_client_connect

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3512 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086784"></a>

## lws_client_connect_extended

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3538 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect_extended(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one,void * userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086785"></a>

## lws_init_vhost_client_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3570 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_init_vhost_client_ssl(const struct lws_context_creation_info * info,struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086786"></a>

## lws_http_client_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3593 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_http_client_read(struct lws * wsi,char ** buf,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086787"></a>

## lws_http_client_http_response

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3607 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned int lws_http_client_http_response(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086788"></a>

## lws_client_http_body_pending

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3610 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_client_http_body_pending(struct lws * wsi,int something_left_to_send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086789"></a>

## lws_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3675 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service(struct lws_context * context,int timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086790"></a>

## lws_service_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3690 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_tsi(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086791"></a>

## lws_cancel_service_pt

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3701 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service_pt(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086792"></a>

## lws_cancel_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3716 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086793"></a>

## lws_service_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3745 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd(struct lws_context * context,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086794"></a>

## lws_service_fd_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3757 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd_tsi(struct lws_context * context,struct lws_pollfd * pollfd,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086795"></a>

## lws_service_adjust_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3778 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_adjust_timeout(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086796"></a>

## lws_handle_POLLOUT_event

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3784 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_handle_POLLOUT_event(struct lws * wsi,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086797"></a>

## lws_get_mimetype

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3813 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_mimetype(const char * file,const struct lws_http_mount * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086798"></a>

## lws_serve_http_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3834 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file(struct lws * wsi,const char * file,const char * content_type,const char * other_headers,int other_headers_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086799"></a>

## lws_serve_http_file_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3838 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086800"></a>

## lws_chunked_html_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 3917 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_chunked_html_process(struct lws_process_html_args * args,struct lws_process_html_state * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086801"></a>

## lws_token_to_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4100 · prototype

```
LWS_VISIBLE LWS_EXTERN const unsigned char * lws_token_to_string(enum lws_token_indexes token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086802"></a>

## lws_hdr_total_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4111 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_total_length(struct lws * wsi,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086803"></a>

## lws_hdr_fragment_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4123 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_fragment_length(struct lws * wsi,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086804"></a>

## lws_hdr_copy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4139 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy(struct lws * wsi,char * dest,int len,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086805"></a>

## lws_hdr_copy_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4159 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy_fragment(struct lws * wsi,char * dest,int len,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086806"></a>

## lws_get_urlarg_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4173 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_urlarg_by_name(struct lws * wsi,const char * name,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086807"></a>

## lws_add_http_header_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4210 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_status(struct lws * wsi,unsigned int code,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086808"></a>

## lws_add_http_header_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4226 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_name(struct lws * wsi,const unsigned char * name,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086809"></a>

## lws_add_http_header_by_token

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4243 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_token(struct lws * wsi,enum lws_token_indexes token,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086810"></a>

## lws_add_http_header_content_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4257 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_content_length(struct lws * wsi,lws_filepos_t content_length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086811"></a>

## lws_finalize_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4270 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_http_header(struct lws * wsi,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086812"></a>

## lws_finalize_write_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4285 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_write_http_header(struct lws * wsi,unsigned char * start,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086813"></a>

## lws_add_http_common_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4317 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_common_headers(struct lws * wsi,unsigned int code,const char * content_type,lws_filepos_t content_len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086814"></a>

## lws_spa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4392 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_spa * lws_spa_create(struct lws * wsi,const char * const * param_names,int count_params,int max_storage,lws_spa_fileupload_cb opt_cb,void * opt_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086815"></a>

## lws_spa_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4404 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_process(struct lws_spa * spa,const char * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086816"></a>

## lws_spa_finalize

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4412 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_finalize(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086817"></a>

## lws_spa_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4421 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_get_length(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086818"></a>

## lws_spa_get_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4429 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_spa_get_string(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086819"></a>

## lws_spa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4437 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_destroy(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086820"></a>

## lws_urlencode

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4462 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_urlencode(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086821"></a>

## lws_urldecode

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4486 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_urldecode(char * string,const char * escaped,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086822"></a>

## lws_return_http_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4498 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_return_http_status(struct lws * wsi,unsigned int code,const char * html_body)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086823"></a>

## lws_http_redirect

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4514 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_redirect(struct lws * wsi,int code,const unsigned char * loc,int len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086824"></a>

## lws_http_transaction_completed

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4526 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_transaction_completed(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086825"></a>

## lws_sql_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4548 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_sql_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086826"></a>

## lws_json_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4561 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_json_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086827"></a>

## lws_filename_purify_inplace

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4572 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_filename_purify_inplace(char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086828"></a>

## lws_plat_write_cert

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4575 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_cert(struct lws_vhost * vhost,int is_key,int fd,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086829"></a>

## lws_plat_write_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4578 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086830"></a>

## lws_plat_read_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4581 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_read_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086831"></a>

## lws_plat_recommended_rsa_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4584 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_recommended_rsa_bits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086832"></a>

## lws_uv_getloop

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4610 · prototype

```
LWS_VISIBLE LWS_EXTERN uv_loop_t * lws_uv_getloop(struct lws_context * context,int tsi)
```

[Одноимённые определения макроса](macros.md#macro-2321)

<a id="sym-2086833"></a>

## lws_libuv_static_refcount_add

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4613 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_add(uv_handle_t *,struct lws_context * context)
```

[Одноимённые определения макроса](macros.md#macro-2320)

<a id="sym-2086834"></a>

## lws_libuv_static_refcount_del

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4616 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_del(uv_handle_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086835"></a>

## lws_set_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4699 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timeout(struct lws * wsi,enum pending_timeout reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086836"></a>

## lws_set_timer_usecs

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4732 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timer_usecs(struct lws * wsi,lws_usec_t usecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086837"></a>

## lws_timed_callback_vh_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4751 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_timed_callback_vh_protocol(struct lws_vhost * vh,const struct lws_protocols * prot,int reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086838"></a>

## lws_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4932 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_write(struct lws * wsi,unsigned char * buf,size_t len,enum lws_write_protocol protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086839"></a>

## lws_write_ws_flags

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4941 · function

```
LWS_INLINE int lws_write_ws_flags(int initial,int is_start,int is_end)
```

AST · строки 4941–4954

```
4943 Объявляет — int r;
4945 Если (is_start)
4946   Записывает в r значение initial
4947 Иначе
4948   Записывает в r значение LWS_WRITE_CONTINUATION
4950 Если (!is_end)
4951   Обновляет r операцией |= с LWS_WRITE_NO_FIN
4953 Возвращает r
```

<a id="sym-2086840"></a>

## lws_callback_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 4989 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086841"></a>

## lws_callback_on_writable_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5005 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086842"></a>

## lws_callback_on_writable_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5022 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol_vhost(const struct lws_vhost * vhost,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086843"></a>

## lws_callback_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5042 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol(struct lws_context * context,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086844"></a>

## lws_callback_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5059 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol_vhost(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086845"></a>

## lws_callback_all_protocol_vhost_args

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5078 · prototype

```
LWS_VISIBLE int lws_callback_all_protocol_vhost_args(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason,void * argp,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086846"></a>

## lws_callback_vhost_protocols

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5100 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols(struct lws * wsi,int reason,void * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086847"></a>

## lws_callback_vhost_protocols_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5117 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols_vhost(struct lws_vhost * vh,int reason,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086848"></a>

## lws_callback_http_dummy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5121 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_http_dummy(struct lws * wsi,enum lws_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086849"></a>

## lws_get_socket_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5132 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_sockfd_type lws_get_socket_fd(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086850"></a>

## lws_get_peer_write_allowance

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5156 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_get_peer_write_allowance(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086851"></a>

## lws_rx_flow_control

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5197 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_rx_flow_control(struct lws * wsi,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086852"></a>

## lws_rx_flow_allow_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5209 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_rx_flow_allow_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086853"></a>

## lws_remaining_packet_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5232 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_remaining_packet_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086854"></a>

## lws_adopt_socket

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5259 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket(struct lws_context * context,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086855"></a>

## lws_adopt_socket_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5274 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost(struct lws_vhost * vh,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086856"></a>

## lws_adopt_descriptor_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5324 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_descriptor_vhost(struct lws_vhost * vh,lws_adoption_type type,lws_sock_file_fd_type fd,const char * vh_prot_name,struct lws * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086857"></a>

## lws_adopt_socket_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5352 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_readbuf(struct lws_context * context,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086858"></a>

## lws_adopt_socket_vhost_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5378 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost_readbuf(struct lws_vhost * vhost,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086859"></a>

## lws_create_adopt_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5396 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_create_adopt_udp(struct lws_vhost * vhost,int port,int flags,const char * protocol_name,struct lws * parent_wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086860"></a>

## lws_canonical_hostname

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5417 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_canonical_hostname(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086861"></a>

## lws_get_peer_addresses

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5434 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_get_peer_addresses(struct lws * wsi,lws_sockfd_type fd,char * name,int name_len,char * rip,int rip_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086862"></a>

## lws_get_peer_simple

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5448 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_peer_simple(struct lws * wsi,char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086863"></a>

## lws_interface_to_sa

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5476 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_interface_to_sa(int ipv6,const char * ifname,struct sockaddr_in * addr,size_t addrlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086864"></a>

## lws_dll_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5606 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_add_front(struct lws_dll * d,struct lws_dll * phead)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-2087.md#sym-2086590) · [строка 5621](symbols-2087.md#sym-2086866) · [строка 5620](symbols-2088.md#sym-2087142)

<a id="sym-2086865"></a>

## lws_dll_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5609 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_remove(struct lws_dll * d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5627](symbols-2087.md#sym-2086591) · [строка 5627](symbols-2087.md#sym-2086867) · [строка 5626](symbols-2088.md#sym-2087143)

<a id="sym-2086866"></a>

## lws_dll_lws_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5619 · function

```
LWS_INLINE void lws_dll_lws_add_front(struct lws_dll_lws * _a,struct lws_dll_lws * _head)
```

AST · строки 5619–5622

```
5621 Вызывает lws_dll_add_front((struct lws_dll *)_a, (struct lws_dll *)_head)
```

<a id="sym-2086867"></a>

## lws_dll_lws_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5625 · function

```
LWS_INLINE void lws_dll_lws_remove(struct lws_dll_lws * _a)
```

AST · строки 5625–5628

```
5627 Вызывает lws_dll_remove((struct lws_dll *)_a)
```

<a id="sym-2086868"></a>

## lws_buflist_append_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5670 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_append_segment(struct lws_buflist ** head,const uint8_t * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086869"></a>

## lws_buflist_next_segment_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5683 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_buflist_next_segment_len(struct lws_buflist ** head,uint8_t ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086870"></a>

## lws_buflist_use_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5700 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_use_segment(struct lws_buflist ** head,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086871"></a>

## lws_buflist_destroy_all_segments

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5710 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_buflist_destroy_all_segments(struct lws_buflist ** head)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086872"></a>

## lws_buflist_describe

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5713 · prototype

```
void lws_buflist_describe(struct lws_buflist ** head,void * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086873"></a>

## lws_snprintf

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5739 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_snprintf(char * str,size_t size,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086874"></a>

## lws_strncpy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5752 · prototype

```
LWS_VISIBLE LWS_EXTERN char * lws_strncpy(char * dest,const char * src,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086875"></a>

## lws_get_random

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5766 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_random(struct lws_context * context,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086876"></a>

## lws_daemonize

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5775 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_daemonize(const char * _lock_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086877"></a>

## lws_get_library_version

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5782 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_get_library_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086878"></a>

## lws_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5791 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_wsi_user(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086879"></a>

## lws_set_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5804 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_wsi_user(struct lws * wsi,void * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086880"></a>

## lws_parse_uri

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5818 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_parse_uri(char * p,const char ** prot,const char ** ads,int * port,const char ** path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086881"></a>

## lws_cmdline_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5838 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_cmdline_option(int argc,const char ** argv,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086882"></a>

## lws_now_secs

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5844 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned long lws_now_secs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086883"></a>

## lws_compare_time_t

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5864 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_compare_time_t(struct lws_context * context,time_t t1,time_t t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086884"></a>

## lws_get_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5876 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * LWS_WARN_UNUSED_RESULT lws_get_context(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086885"></a>

## lws_get_vhost_listen_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5888 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_vhost_listen_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086886"></a>

## lws_get_count_threads

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5900 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_count_threads(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086887"></a>

## lws_get_parent

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5910 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_parent(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086888"></a>

## lws_get_child

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5919 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_child(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086889"></a>

## lws_get_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5929 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_udp * LWS_WARN_UNUSED_RESULT lws_get_udp(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086890"></a>

## lws_set_parent_carries_io

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5938 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_parent_carries_io(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086891"></a>

## lws_get_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5941 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_opaque_parent_data(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086892"></a>

## lws_set_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5944 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_opaque_parent_data(struct lws * wsi,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086893"></a>

## lws_get_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5947 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_child_pending_on_writable(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086894"></a>

## lws_clear_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5950 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_clear_child_pending_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086895"></a>

## lws_get_close_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5953 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_close_length(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086896"></a>

## lws_get_close_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5956 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_get_close_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086897"></a>

## lws_get_network_wsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5969 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_get_network_wsi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086898"></a>

## lws_set_allocator

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5979 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_allocator(void * (* realloc)(void * ptr,size_t size,const char * reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086899"></a>

## lws_send_pipe_choked

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 5995 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_send_pipe_choked(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086900"></a>

## lws_is_final_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6003 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_final_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086901"></a>

## lws_is_first_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6011 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_first_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086902"></a>

## lws_get_reserved_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6018 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char lws_get_reserved_bits(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086903"></a>

## lws_partial_buffered

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6037 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_partial_buffered(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086904"></a>

## lws_frame_is_binary

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6049 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_frame_is_binary(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086905"></a>

## lws_is_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6060 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086906"></a>

## lws_is_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6066 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_cgi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086907"></a>

## lws_get_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6087 · prototype

```
LWS_VISIBLE LWS_EXTERN SSL * lws_get_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086908"></a>

## lws_tls_peer_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6152 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_peer_cert_info(struct lws * wsi,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086909"></a>

## lws_tls_vhost_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6173 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_vhost_cert_info(struct lws_vhost * vhost,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086910"></a>

## lws_tls_acme_sni_cert_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6191 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_cert_create(struct lws_vhost * vhost,const char * san_a,const char * san_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086911"></a>

## lws_tls_acme_sni_csr_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6217 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_csr_create(struct lws_context * context,const char * elements[],uint8_t * csr,size_t csr_len,char ** privkey_pem,size_t * privkey_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086912"></a>

## lws_tls_cert_updated

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6239 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_cert_updated(struct lws_context * context,const char * certpath,const char * keypath,const char * mem_cert,size_t len_mem_cert,const char * mem_privkey,size_t len_mem_privkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086913"></a>

## lws_ring_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6320 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_ring * lws_ring_create(size_t element_len,size_t count,void (* destroy_element)(void * element))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086914"></a>

## lws_ring_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6331 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_destroy(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086915"></a>

## lws_ring_get_count_free_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6342 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_free_elements(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086916"></a>

## lws_ring_get_count_waiting_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6354 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_waiting_elements(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086917"></a>

## lws_ring_insert

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6367 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_insert(struct lws_ring * ring,const void * src,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086918"></a>

## lws_ring_consume

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6391 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_consume(struct lws_ring * ring,uint32_t * tail,void * dest,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086919"></a>

## lws_ring_get_element

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6411 · prototype

```
LWS_VISIBLE LWS_EXTERN const void * lws_ring_get_element(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086920"></a>

## lws_ring_update_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6424 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_update_oldest_tail(struct lws_ring * ring,uint32_t tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086921"></a>

## lws_ring_get_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6435 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t lws_ring_get_oldest_tail(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086922"></a>

## lws_ring_next_linear_insert_range

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6456 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_ring_next_linear_insert_range(struct lws_ring * ring,void ** start,size_t * bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086923"></a>

## lws_ring_bump_head

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6466 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_bump_head(struct lws_ring * ring,size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086924"></a>

## lws_ring_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6469 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_dump(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086925"></a>

## lws_SHA1

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6547 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_SHA1(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086926"></a>

## lws_b64_encode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6560 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086927"></a>

## lws_b64_encode_string_url

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6572 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string_url(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086928"></a>

## lws_b64_decode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6583 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string(const char * in,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086929"></a>

## lws_b64_decode_string_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6595 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string_len(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086930"></a>

## lws_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6647 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi(struct lws * wsi,const char * const * exec_array,int script_uri_path_len,int timeout_secs,const struct lws_protocol_vhost_options * mp_cgienv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086931"></a>

## lws_cgi_write_split_stdout_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6657 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_write_split_stdout_headers(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086932"></a>

## lws_cgi_kill

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6665 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_kill(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086933"></a>

## lws_cgi_get_stdwsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6674 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_cgi_get_stdwsi(struct lws * wsi,enum lws_enum_stdinouterr ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086934"></a>

## lws_get_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6791 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_plat_file_ops * LWS_WARN_UNUSED_RESULT lws_get_fops(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086935"></a>

## lws_set_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6793 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_fops(struct lws_context * context,const struct lws_plat_file_ops * fops)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086936"></a>

## lws_vfs_tell

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6800 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_tell(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086937"></a>

## lws_vfs_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6807 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_get_length(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086938"></a>

## lws_vfs_get_mod_time

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6814 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t LWS_WARN_UNUSED_RESULT lws_vfs_get_mod_time(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086939"></a>

## lws_vfs_file_seek_set

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6822 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_set(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086940"></a>

## lws_vfs_file_seek_end

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6830 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_end(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086941"></a>

## lws_vfs_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6849 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t LWS_WARN_UNUSED_RESULT lws_vfs_file_open(const struct lws_plat_file_ops * fops,const char * vfs_path,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086942"></a>

## lws_vfs_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6858 · function

```
LWS_INLINE int lws_vfs_file_close(lws_fop_fd_t * fop_fd)
```

AST · строки 6858–6861

```
6860 Возвращает (*fop_fd)->fops->LWS_FOP_CLOSE(fop_fd)
```

<a id="sym-2086943"></a>

## lws_vfs_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6871 · function

```
LWS_INLINE lws_fileofs_t lws_vfs_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Возвращает результат fop_fd->fops->LWS_FOP_SEEK_CUR с аргументами fop_fd, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6871–6874

```
6873 Возвращает fop_fd->fops->LWS_FOP_SEEK_CUR(fop_fd, offset)
```

<a id="sym-2086944"></a>

## lws_vfs_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6884 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_READ с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6884–6888

```
6887 Возвращает fop_fd->fops->LWS_FOP_READ(fop_fd, amount, buf, len)
```

<a id="sym-2086945"></a>

## lws_vfs_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6898 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_WRITE с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6898–6902

```
6901 Возвращает fop_fd->fops->LWS_FOP_WRITE(fop_fd, amount, buf, len)
```

<a id="sym-2086946"></a>

## _lws_plat_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6909 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t _lws_plat_file_open(const struct lws_plat_file_ops * fops,const char * filename,const char * vpath,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086947"></a>

## _lws_plat_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6912 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_close(lws_fop_fd_t * fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086948"></a>

## _lws_plat_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6914 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t _lws_plat_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086949"></a>

## _lws_plat_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6916 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086950"></a>

## _lws_plat_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6919 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086951"></a>

## lws_alloc_vfs_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 6923 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_alloc_vfs_file(struct lws_context * context,const char * filename,uint8_t ** buf,lws_filepos_t * amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086952"></a>

## lws_email_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7026 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_email_init(struct lws_email * email,uv_loop_t * loop,int max_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086953"></a>

## lws_email_check

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7037 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_check(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086954"></a>

## lws_email_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7046 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_destroy(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086955"></a>

## _lejp_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7198 · prototype

```
LWS_EXTERN signed char _lejp_callback(struct lejp_ctx * ctx,char reason)
```

Комментарий исходника

```
_lejp_callback() - User parser actions
\param ctx:	LEJP context
\param reason:	Callback reason

Your user callback is associated with the context at construction time,
and receives calls as the parsing progresses.

All of the callbacks may be ignored and just return 0.

The reasons it might get called, found in @reason, are:

 LEJPCB_CONSTRUCTED:  The context was just constructed... you might want to
	perform one-time allocation for the life of the context.

 LEJPCB_DESTRUCTED:	The context is being destructed... if you made any
	allocations at construction-time, you can free them now

 LEJPCB_START:	Parsing is beginning at the first byte of input

 LEJPCB_COMPLETE:	Parsing has completed successfully.  You'll get a 0 or
		positive return code from lejp_parse indicating the
		amount of unused bytes left in the input buffer

 LEJPCB_FAILED:	Parsing failed.  You'll get a negative error code
 			returned from lejp_parse

 LEJPCB_PAIR_NAME:	When a "name":"value" pair has had the name parsed,
		this callback occurs.  You can find the new name at
		the end of ctx->path[]

 LEJPCB_VAL_TRUE:	The "true" value appeared

 LEJPCB_VAL_FALSE:	The "false" value appeared

 LEJPCB_VAL_NULL:	The "null" value appeared

 LEJPCB_VAL_NUM_INT:	A string representing an integer is in ctx->buf

 LEJPCB_VAL_NUM_FLOAT: A string representing a float is in ctx->buf

 LEJPCB_VAL_STR_START: We are starting to parse a string, no data yet

 LEJPCB_VAL_STR_CHUNK: We parsed LEJP_STRING_CHUNK -1 bytes of string data in
		ctx->buf, which is as much as we can buffer, so we are
		spilling it.  If all your strings are less than
		LEJP_STRING_CHUNK - 1 bytes, you will never see this
		callback.

 LEJPCB_VAL_STR_END:	String parsing has completed, the last chunk of the
		string is in ctx->buf.

 LEJPCB_ARRAY_START:	An array started

 LEJPCB_ARRAY_END:	An array ended

 LEJPCB_OBJECT_START: An object started

 LEJPCB_OBJECT_END:	An object ended
```

<a id="sym-2086956"></a>

## lejp_construct

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7272 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_construct(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason),void * user,const char * const * paths,unsigned char paths_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086957"></a>

## lejp_destruct

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7277 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_destruct(struct lejp_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086958"></a>

## lejp_parse

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7280 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_parse(struct lejp_ctx * ctx,const unsigned char * json,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086959"></a>

## lejp_change_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7283 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_change_callback(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086960"></a>

## lejp_get_wildcard

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7287 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_get_wildcard(struct lejp_ctx * ctx,int wildcard,char * dest,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086961"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7333 · prototype

```
LWS_VISIBLE LWS_EXTERN uint64_t lws_stats_get(struct lws_context * context,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086962"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7335 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_stats_log_dump(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086963"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7338 · function

```
LWS_INLINE uint64_t lws_stats_get(struct lws_context * context,int index)
```

AST · строки 7338–7338

```
7338 Операция — (void)context
7338 Операция — (void)index
7338 Возвращает 0
```

<a id="sym-2086964"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Unix/x86_64-unknown-linux-gnu/libwebsockets.h, строка 7340 · function

```
LWS_INLINE void lws_stats_log_dump(struct lws_context * context)
```

AST · строки 7340–7340

```
7340 Операция — (void)context
```

<a id="sym-2086965"></a>

## lws_pthread_mutex_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 243 · function

```
LWS_INLINE void lws_pthread_mutex_init(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_init с аргументами lock, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает pthread_mutex_init(lock, NULL)
```

<a id="sym-2086966"></a>

## lws_pthread_mutex_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 249 · function

```
LWS_INLINE void lws_pthread_mutex_destroy(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_destroy с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает pthread_mutex_destroy(lock)
```

<a id="sym-2086967"></a>

## lws_pthread_mutex_lock

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 255 · function

```
LWS_INLINE void lws_pthread_mutex_lock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_lock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает pthread_mutex_lock(lock)
```

<a id="sym-2086968"></a>

## lws_pthread_mutex_unlock

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 261 · function

```
LWS_INLINE void lws_pthread_mutex_unlock(pthread_mutex_t * lock)
```

Передаёт управление pthread_mutex_unlock с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает pthread_mutex_unlock(lock)
```

<a id="sym-2086969"></a>

## _lws_log

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 306 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_log(int filter,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086970"></a>

## _lws_logv

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 307 · prototype

```
LWS_VISIBLE LWS_EXTERN void _lws_logv(int filter,const char * format,va_list vl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086971"></a>

## lwsl_timestamp

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 318 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_timestamp(int level,char * p,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086972"></a>

## lwsl_hexdump_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 382 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump_level(int level,const void * vbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086973"></a>

## lwsl_hexdump

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 395 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_hexdump(const void * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086974"></a>

## lws_is_be

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 400 · function

```
LWS_INLINE int lws_is_be(void)
```

AST · строки 400–404

```
401 Объявляет — const int probe = ~0xff;
403 Возвращает *(const char *)&probe
```

<a id="sym-2086975"></a>

## lws_set_log_level

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 418 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_log_level(int level,void (* log_emit_function)(int level,const char * line))
```

Реализация для этой записи пока не установлена.

<a id="sym-2086976"></a>

## lwsl_emit_syslog

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 431 · prototype

```
LWS_VISIBLE LWS_EXTERN void lwsl_emit_syslog(int level,const char * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086977"></a>

## lwsl_visible

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 443 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsl_visible(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086978"></a>

## uv_timer_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 536 · function

```
LWS_INLINE void uv_timer_init(void * l,uv_timer_t * t)
```

AST · строки 536–540

```
538 Операция — (void)l
539 Записывает в *t значение NULL
```

<a id="sym-2086979"></a>

## esp32_uvtimer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 542 · prototype

```
void esp32_uvtimer_cb(TimerHandle_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086980"></a>

## uv_timer_start

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 544 · function

```
LWS_INLINE void uv_timer_start(uv_timer_t * t,uv_cb_t * cb,int first,int rep)
```

AST · строки 544–557

```
546 Объявляет — struct timer_mapping *tm = (struct timer_mapping *)malloc(sizeof(*tm));
548 Если (!tm)
549   Завершает вызов без значения
551 Записывает в tm->t значение t
552 Записывает в tm->cb значение cb
554 Записывает в *t значение xTimerCreate("x", pdMS_TO_TICKS(first), !!rep, tm, (TimerCallbackFunction_t)esp32_uvtimer_cb)
556 Вызывает xTimerStart(*t, 0)
```

<a id="sym-2086981"></a>

## uv_timer_stop

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 559 · function

```
LWS_INLINE void uv_timer_stop(uv_timer_t * t)
```

Передаёт управление xTimerStop с аргументами *t, 0. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает xTimerStop(*t, 0)
```

<a id="sym-2086982"></a>

## uv_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 564 · function

```
LWS_INLINE void uv_close(uv_handle_t * h,void * v)
```

AST · строки 564–568

```
566 Вызывает free(pvTimerGetTimerID((uv_timer_t)h))
567 Вызывает xTimerDelete(*(uv_timer_t *)h, 0)
```

<a id="sym-2086983"></a>

## lws_esp32_identify_physical_device

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 585 · prototype

```
void lws_esp32_identify_physical_device(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086984"></a>

## lws_esp32_event_passthru

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 665 · prototype

```
esp_err_t lws_esp32_event_passthru(void * ctx,system_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086985"></a>

## lws_esp32_wlan_config

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 667 · prototype

```
void lws_esp32_wlan_config(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086986"></a>

## lws_esp32_wlan_start_ap

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 669 · prototype

```
void lws_esp32_wlan_start_ap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086987"></a>

## lws_esp32_wlan_start_station

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 671 · prototype

```
void lws_esp32_wlan_start_station(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086988"></a>

## lws_esp32_set_creation_defaults

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 674 · prototype

```
void lws_esp32_set_creation_defaults(struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086989"></a>

## lws_esp32_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 676 · prototype

```
struct:lws_context * lws_esp32_init(struct lws_context_creation_info *,struct lws_vhost ** pvh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086990"></a>

## lws_esp32_wlan_nvs_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 678 · prototype

```
int lws_esp32_wlan_nvs_get(int retry)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086991"></a>

## lws_nvs_set_str

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 680 · prototype

```
esp_err_t lws_nvs_set_str(nvs_handle handle,const char * key,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086992"></a>

## lws_esp32_restart_guided

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 682 · prototype

```
void lws_esp32_restart_guided(uint32_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086993"></a>

## lws_esp_ota_get_boot_partition

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 684 · prototype

```
const esp_partition_t * lws_esp_ota_get_boot_partition(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086994"></a>

## lws_esp32_get_image_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 686 · prototype

```
int lws_esp32_get_image_info(const esp_partition_t * part,struct lws_esp32_image * i,char * json,int json_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086995"></a>

## lws_esp32_leds_network_indication

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 688 · prototype

```
int lws_esp32_leds_network_indication(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086996"></a>

## lws_esp32_get_reboot_type

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 690 · prototype

```
uint32_t lws_esp32_get_reboot_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086997"></a>

## lws_esp32_sine_interp

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 691 · prototype

```
uint16_t lws_esp32_sine_interp(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2086998"></a>

## lws_esp32_leds_timer_cb

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 694 · prototype

```
void lws_esp32_leds_timer_cb(TimerHandle_t th)
```

Комментарий исходника

```
required in external code by esp32 plat (may just return if no leds)
```

<a id="sym-2086999"></a>

## lws_close_reason

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 844 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_close_reason(struct lws * wsi,enum lws_close_status status,unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087000"></a>

## lws_genhash_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1695 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhash_size(enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

