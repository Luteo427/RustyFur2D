# Записи 205001–206000

[По модулям](README.md) · [Предыдущий том](symbols-0205.md) · [Следующий том](symbols-0207.md)

<a id="sym-205001"></a>

## UE::AVCodecCore::H265::FindNALUs

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 312 · prototype

```
FAVResult UE::AVCodecCore::H265::FindNALUs(FVideoPacket const & InPacket,TArray<FNaluH265> & FoundNalus)
```

[Разбор связанной реализации](symbols-0205.md#sym-204563)

<a id="sym-205002"></a>

## UE::AVCodecCore::H265::profile_tier_level_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 371 · prototype

```
void UE::AVCodecCore::H265::profile_tier_level_t::Parse(uint8 const & profilePresentFlag,uint8 maxNumSubLayersMinus1,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204565)

<a id="sym-205003"></a>

## UE::AVCodecCore::H265::hrd_parameters_t::sub_layer_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 409 · prototype

```
void UE::AVCodecCore::H265::hrd_parameters_t::sub_layer_t::Parse(uint8 const & in_sub_pic_hrd_params_present_flag,uint8 const & CpbCnt,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204567)

<a id="sym-205004"></a>

## UE::AVCodecCore::H265::hrd_parameters_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 414 · prototype

```
void UE::AVCodecCore::H265::hrd_parameters_t::Parse(uint8 const & commonInfPresentFlag,uint8 const & maxNumSubLayersMinus1,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204566)

<a id="sym-205005"></a>

## UE::AVCodecCore::H265::ParseVPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 452 · prototype

```
FAVResult UE::AVCodecCore::H265::ParseVPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> & OutMapVPS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204564)

<a id="sym-205006"></a>

## UE::AVCodecCore::H265::TScanOrder::MakeUpperRightDiagonal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 462 · function

```
TStaticArray<FIntPoint,TBlockSize * TBlockSize> UE::AVCodecCore::H265::TScanOrder::MakeUpperRightDiagonal()
```

AST · строки 462–485

```
464 Объявляет — TStaticArray<FIntPoint, TBlockSize * TBlockSize> diagScan;
484 Возвращает diagScan
```

<a id="sym-205007"></a>

## UE::AVCodecCore::H265::TScanOrder::MakeHorizontal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 487 · function

```
TStaticArray<FIntPoint,TBlockSize * TBlockSize> UE::AVCodecCore::H265::TScanOrder::MakeHorizontal()
```

AST · строки 487–499

```
489 Объявляет — TStaticArray<FIntPoint, TBlockSize * TBlockSize> horScan;
490 Объявляет — uint32 i = 0;
491 Цикл — for(int32 y = 0; y < TBlockSize; y++)
493   Цикл — for(int32 x = 0; x < TBlockSize; x++)
495     Записывает в horScan[i] значение { x, y }
498 Возвращает horScan
```

<a id="sym-205008"></a>

## UE::AVCodecCore::H265::TScanOrder::MakeVertical

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 501 · function

```
TStaticArray<FIntPoint,TBlockSize * TBlockSize> UE::AVCodecCore::H265::TScanOrder::MakeVertical()
```

AST · строки 501–513

```
503 Объявляет — TStaticArray<FIntPoint, TBlockSize * TBlockSize> verScan;
504 Объявляет — uint32 i = 0;
505 Цикл — for(int32 x = 0; x < TBlockSize; x++)
507   Цикл — for(int32 y = 0; y < TBlockSize; y++)
509     Записывает в verScan[i] значение { x, y }
512 Возвращает verScan
```

<a id="sym-205009"></a>

## UE::AVCodecCore::H265::TScanOrder::MakeTraverse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 515 · function

```
TStaticArray<FIntPoint,TBlockSize * TBlockSize> UE::AVCodecCore::H265::TScanOrder::MakeTraverse()
```

AST · строки 515–540

```
517 Объявляет — TStaticArray<FIntPoint, TBlockSize * TBlockSize> travScan;
518 Объявляет — uint32 i = 0;
519 Цикл — for (int32 y = 0; y < TBlockSize; y++)
521   Если (y % 2 == 0)
523     Цикл — for(int32 x = 0; x < TBlockSize; x++)
525       Записывает в travScan[i] значение { x, y }
526       Операция — i++
529   Иначе
531     Цикл — for(int32 x = TBlockSize - 1; x >= 0; x--)
533       Записывает в travScan[i] значение { x, y }
534       Операция — i++
539 Возвращает travScan
```

<a id="sym-205010"></a>

## UE::AVCodecCore::H265::TScanOrder::__anon8baca0260102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 542 · function

```
UE::AVCodecCore::H265::TScanOrder::__anon8baca0260102()
```

Лямбда AST · строки 542–555

```
542 Захват лямбды — []
543 Выбор ветви — switch (TscanIdx)
545   Ветка default
546   Ветка 0
547     Возвращает MakeUpperRightDiagonal()
548   Ветка 1
549     Возвращает MakeHorizontal()
550   Ветка 2
551     Возвращает MakeVertical()
552   Ветка 3
553     Возвращает MakeTraverse()
```

<a id="sym-205011"></a>

## UE::AVCodecCore::H265::scaling_list_data_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 566 · prototype

```
void UE::AVCodecCore::H265::scaling_list_data_t::Parse(FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204569)

<a id="sym-205012"></a>

## UE::AVCodecCore::H265::short_term_ref_pic_set_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 640 · prototype

```
void UE::AVCodecCore::H265::short_term_ref_pic_set_t::Parse(uint8 const & stRpsIdx,TArray<short_term_ref_pic_set_t> const & short_term_ref_pic_sets,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204570)

<a id="sym-205013"></a>

## UE::AVCodecCore::H265::short_term_ref_pic_set_t::CalculateValues

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 641 · prototype

```
void UE::AVCodecCore::H265::short_term_ref_pic_set_t::CalculateValues(uint8 const & stRpsIdx,TArray<short_term_ref_pic_set_t> & st_ref_pic_set)
```

[Разбор связанной реализации](symbols-0205.md#sym-204571)

<a id="sym-205014"></a>

## UE::AVCodecCore::H265::SPS_t::vui_parameters_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 766 · prototype

```
void UE::AVCodecCore::H265::SPS_t::vui_parameters_t::Parse(FBitstreamReader & Bitstream,uint8 const & sps_max_sub_layers_minus1)
```

[Разбор связанной реализации](symbols-0205.md#sym-204572)

<a id="sym-205015"></a>

## UE::AVCodecCore::H265::SPS_t::sps_range_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 789 · prototype

```
void UE::AVCodecCore::H265::SPS_t::sps_range_extension_t::Parse(FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204573)

<a id="sym-205016"></a>

## UE::AVCodecCore::H265::SPS_t::sps_multilayer_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 795 · function

```
void UE::AVCodecCore::H265::SPS_t::sps_multilayer_extension_t::Parse(FBitstreamReader & Bitstream)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 795–795

```
795 Вызывает unimplemented()
```

<a id="sym-205017"></a>

## UE::AVCodecCore::H265::SPS_t::sps_3d_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 801 · function

```
void UE::AVCodecCore::H265::SPS_t::sps_3d_extension_t::Parse(FBitstreamReader & Bitstream)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 801–801

```
801 Вызывает unimplemented()
```

<a id="sym-205018"></a>

## UE::AVCodecCore::H265::SPS_t::sps_scc_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 816 · prototype

```
void UE::AVCodecCore::H265::SPS_t::sps_scc_extension_t::Parse(uint32 const & in_chroma_format_idc,uint32 const & in_bit_depth_chroma_minus8,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204574)

<a id="sym-205019"></a>

## UE::AVCodecCore::H265::ParseSPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 823 · prototype

```
FAVResult UE::AVCodecCore::H265::ParseSPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> & OutMapSPS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204568)

<a id="sym-205020"></a>

## UE::AVCodecCore::H265::PPS_t::pps_range_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 886 · prototype

```
void UE::AVCodecCore::H265::PPS_t::pps_range_extension_t::Parse(uint8 const & in_transform_skip_enabled_flag,FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204576)

<a id="sym-205021"></a>

## UE::AVCodecCore::H265::PPS_t::pps_multilayer_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 891 · function

```
void UE::AVCodecCore::H265::PPS_t::pps_multilayer_extension_t::Parse(FBitstreamReader & Bitstream)
```

AST · строки 891–891

```
891 Пустое тело функции.
```

<a id="sym-205022"></a>

## UE::AVCodecCore::H265::PPS_t::pps_3d_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 896 · function

```
void UE::AVCodecCore::H265::PPS_t::pps_3d_extension_t::Parse(FBitstreamReader & Bitstream)
```

AST · строки 896–896

```
896 Пустое тело функции.
```

<a id="sym-205023"></a>

## UE::AVCodecCore::H265::PPS_t::pps_scc_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 914 · prototype

```
void UE::AVCodecCore::H265::PPS_t::pps_scc_extension_t::Parse(FBitstreamReader & Bitstream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204577)

<a id="sym-205024"></a>

## UE::AVCodecCore::H265::ParsePPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 918 · prototype

```
FAVResult UE::AVCodecCore::H265::ParsePPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> & OutMapPPS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204575)

<a id="sym-205025"></a>

## UE::AVCodecCore::H265::Slice_t::ref_pic_list_modification_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 965 · prototype

```
void UE::AVCodecCore::H265::Slice_t::ref_pic_list_modification_t::Parse(uint8 const & in_num_ref_idx_l0_active_minus1,uint8 const & in_num_ref_idx_l1_active_minus1,uint32 const & InNumPicTotalCurr,EH265SliceType const & SliceType,FBitstreamReader & BitStream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204579)

<a id="sym-205026"></a>

## UE::AVCodecCore::H265::Slice_t::pred_weight_table_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 990 · prototype

```
void UE::AVCodecCore::H265::Slice_t::pred_weight_table_t::Parse(const uint8 & ChromaArrayType,FNaluH265 const & InNaluInfo,Slice_t const & CurrentSlice,FBitstreamReader & BitStream)
```

[Разбор связанной реализации](symbols-0205.md#sym-204580)

<a id="sym-205027"></a>

## UE::AVCodecCore::H265::ParseSliceHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 1027 · prototype

```
FAVResult UE::AVCodecCore::H265::ParseSliceHeader(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> const & InMapPPS,Slice_t & OutSlice)
```

[Разбор связанной реализации](symbols-0205.md#sym-204578)

<a id="sym-205028"></a>

## UE::AVCodecCore::H265::ParseSEI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 1034 · prototype

```
FAVResult UE::AVCodecCore::H265::ParseSEI(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,SEI_t & OutSEI)
```

[Разбор связанной реализации](symbols-0205.md#sym-204581)

<a id="sym-205029"></a>

## UE::AVCodecCore::VP8::ENUM_CLASS_FLAGS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 30 · prototype

```
UE::AVCodecCore::VP8::ENUM_CLASS_FLAGS(EBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-205030"></a>

## UE::AVCodecCore::VP8::ENUM_CLASS_FLAGS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 40 · prototype

```
UE::AVCodecCore::VP8::ENUM_CLASS_FLAGS(EBufferType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-205031"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::GetIntraFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 44 · function

```
FVP8FrameConfig UE::AVCodecCore::VP8::FVP8FrameConfig::GetIntraFrameConfig()
```

AST · строки 44–48

```
46 Объявляет — FVP8FrameConfig FrameConfig = FVP8FrameConfig(EBufferFlags::Update, EBufferFlags::Update, EBufferFlags::Update);
47 Возвращает FrameConfig
```

<a id="sym-205032"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::FVP8FrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 50 · function

```
UE::AVCodecCore::VP8::FVP8FrameConfig::FVP8FrameConfig()
```

AST · строки 50–55

```
51 Инициализирует — : LastBufferFlags(EBufferFlags::None) , GoldenBufferFlags(EBufferFlags::None) , ArfBufferFlags(EBufferFlags::None)
54 Пустое тело функции.
```

<a id="sym-205033"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::FVP8FrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 57 · function

```
UE::AVCodecCore::VP8::FVP8FrameConfig::FVP8FrameConfig(EBufferFlags Last,EBufferFlags Golden,EBufferFlags Arf)
```

AST · строки 57–62

```
58 Инициализирует — : LastBufferFlags(Last) , GoldenBufferFlags(Golden) , ArfBufferFlags(Arf)
61 Пустое тело функции.
```

<a id="sym-205034"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::References

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 64 · function

```
bool UE::AVCodecCore::VP8::FVP8FrameConfig::References(EBufferType Buffer) const
```

AST · строки 64–78

```
66 Выбор ветви — switch (Buffer)
68   Ветка EBufferType::Last
69     Возвращает static_cast<uint8>(LastBufferFlags & EBufferFlags::Reference) != 0
70   Ветка EBufferType::Golden
71     Возвращает static_cast<uint8>(GoldenBufferFlags & EBufferFlags::Reference) != 0
72   Ветка EBufferType::Arf
73     Возвращает static_cast<uint8>(ArfBufferFlags & EBufferFlags::Reference) != 0
74   Ветка EBufferType::Count
75     Выходит из ближайшего цикла или switch — break;
77 Возвращает false
```

<a id="sym-205035"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::Updates

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 80 · function

```
bool UE::AVCodecCore::VP8::FVP8FrameConfig::Updates(EBufferType Buffer) const
```

AST · строки 80–94

```
82 Выбор ветви — switch (Buffer)
84   Ветка EBufferType::Last
85     Возвращает static_cast<uint8>(LastBufferFlags & EBufferFlags::Update) != 0
86   Ветка EBufferType::Golden
87     Возвращает static_cast<uint8>(GoldenBufferFlags & EBufferFlags::Update) != 0
88   Ветка EBufferType::Arf
89     Возвращает static_cast<uint8>(ArfBufferFlags & EBufferFlags::Update) != 0
90   Ветка EBufferType::Count
91     Выходит из ближайшего цикла или switch — break;
93 Возвращает false
```

<a id="sym-205036"></a>

## UE::AVCodecCore::VP8::FVP8FrameConfig::IntraFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP8.h, строка 96 · function

```
bool UE::AVCodecCore::VP8::FVP8FrameConfig::IntraFrame() const
```

AST · строки 96–100

```
99 Возвращает LastBufferFlags == EBufferFlags::Update && GoldenBufferFlags == EBufferFlags::Update && ArfBufferFlags == EBufferFlags::Update
```

<a id="sym-205037"></a>

## UE::AVCodecCore::VP9::FGroupOfFramesInfo::SetGofInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 49 · function

```
void UE::AVCodecCore::VP9::FGroupOfFramesInfo::SetGofInfo(ETemporalStructureMode tm)
```

AST · строки 49–97

```
51 Выбор ветви — switch (tm)
53   Ветка ETemporalStructureMode::TemporalStructureMode1
54     Записывает в NumFramesInGof значение 1
55     Записывает в TemporalIdx[0] значение 0
56     Записывает в TemporalUpSwitch[0] значение true
57     Записывает в NumRefPics[0] значение 1
58     Записывает в PidDiff[0][0] значение 1
59     Выходит из ближайшего цикла или switch — break;
60   Ветка ETemporalStructureMode::TemporalStructureMode2
61     Записывает в NumFramesInGof значение 2
62     Записывает в TemporalIdx[0] значение 0
63     Записывает в TemporalUpSwitch[0] значение true
64     Записывает в NumRefPics[0] значение 1
65     Записывает в PidDiff[0][0] значение 2
67     Записывает в TemporalIdx[1] значение 1
68     Записывает в TemporalUpSwitch[1] значение true
69     Записывает в NumRefPics[1] значение 1
70     Записывает в PidDiff[1][0] значение 1
71     Выходит из ближайшего цикла или switch — break;
72   Ветка ETemporalStructureMode::TemporalStructureMode3
73     Записывает в NumFramesInGof значение 4
74     Записывает в TemporalIdx[0] значение 0
75     Записывает в TemporalUpSwitch[0] значение true
76     Записывает в NumRefPics[0] значение 1
77     Записывает в PidDiff[0][0] значение 4
79     Записывает в TemporalIdx[1] значение 2
80     Записывает в TemporalUpSwitch[1] значение true
81     Записывает в NumRefPics[1] значение 1
82     Записывает в PidDiff[1][0] значение 1
84     Записывает в TemporalIdx[2] значение 1
85     Записывает в TemporalUpSwitch[2] значение true
86     Записывает в NumRefPics[2] значение 1
87     Записывает в PidDiff[2][0] значение 2
89     Записывает в TemporalIdx[3] значение 2
90     Записывает в TemporalUpSwitch[3] значение true
91     Записывает в NumRefPics[3] значение 1
92     Записывает в PidDiff[3][0] значение 1
93     Выходит из ближайшего цикла или switch — break;
94   Ветка default
95     Вызывает checkNoEntry()
```

<a id="sym-205038"></a>

## UE::AVCodecCore::VP9::ParseHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 202 · prototype

```
FAVResult UE::AVCodecCore::VP9::ParseHeader(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

[Разбор связанной реализации](symbols-0205.md#sym-204582)

<a id="sym-205039"></a>

## UE::AVCodecCore::VP9::ParseFrameSyncCode

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 204 · prototype

```
FAVResult UE::AVCodecCore::VP9::ParseFrameSyncCode(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

[Разбор связанной реализации](symbols-0205.md#sym-204583)

<a id="sym-205040"></a>

## UE::AVCodecCore::VP9::ParseColorConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 205 · prototype

```
FAVResult UE::AVCodecCore::VP9::ParseColorConfig(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

[Разбор связанной реализации](symbols-0205.md#sym-204584)

<a id="sym-205041"></a>

## UE::AVCodecCore::VP9::ParseFrameSize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 206 · prototype

```
FAVResult UE::AVCodecCore::VP9::ParseFrameSize(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

[Разбор связанной реализации](symbols-0205.md#sym-204585)

<a id="sym-205042"></a>

## UE::AVCodecCore::VP9::ScalabilityModeToInterLayerPredMode

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsVP9.h, строка 208 · prototype

```
EInterLayerPrediction UE::AVCodecCore::VP9::ScalabilityModeToInterLayerPredMode(EScalabilityMode ScalabilityMode)
```

[Разбор связанной реализации](symbols-0205.md#sym-204586)

<a id="sym-205043"></a>

## FVideoDecoderConfigAV1::FVideoDecoderConfigAV1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigAV1.h, строка 13 · function

```
FVideoDecoderConfigAV1::FVideoDecoderConfigAV1(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 13–16

```
14 Инициализирует — : FVideoDecoderConfig(Preset)
15 Пустое тело функции.
```

<a id="sym-205044"></a>

## FVideoDecoderConfigH264::FVideoDecoderConfigH264

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH264.h, строка 19 · function

```
FVideoDecoderConfigH264::FVideoDecoderConfigH264(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 19–22

```
20 Инициализирует — : FVideoDecoderConfig(Preset)
21 Пустое тело функции.
```

<a id="sym-205045"></a>

## FVideoDecoderConfigH264::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH264.h, строка 24 · prototype

```
UE_API FAVResult FVideoDecoderConfigH264::Parse(FVideoPacket const & Packet,TArray<UE::AVCodecCore::H264::Slice_t> & OutSlices)
```

[Разбор связанной реализации](symbols-0205.md#sym-204589)

<a id="sym-205046"></a>

## FVideoDecoderConfigH264::GetLastSliceQP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH264.h, строка 26 · prototype

```
UE_API TOptional<int> FVideoDecoderConfigH264::GetLastSliceQP(TArray<UE::AVCodecCore::H264::Slice_t> & Slices)
```

[Разбор связанной реализации](symbols-0205.md#sym-204590)

<a id="sym-205047"></a>

## FVideoDecoderConfigH265::FVideoDecoderConfigH265

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH265.h, строка 20 · function

```
FVideoDecoderConfigH265::FVideoDecoderConfigH265(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 20–23

```
21 Инициализирует — : FVideoDecoderConfig(Preset)
22 Пустое тело функции.
```

<a id="sym-205048"></a>

## FVideoDecoderConfigH265::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH265.h, строка 25 · prototype

```
UE_API FAVResult FVideoDecoderConfigH265::Parse(FVideoPacket const & Packet,TArray<UE::AVCodecCore::H265::Slice_t> & OutSlices)
```

[Разбор связанной реализации](symbols-0205.md#sym-204592)

<a id="sym-205049"></a>

## FVideoDecoderConfigH265::GetLastSliceQP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigH265.h, строка 27 · prototype

```
UE_API TOptional<int> FVideoDecoderConfigH265::GetLastSliceQP(TArray<UE::AVCodecCore::H265::Slice_t> & Slices)
```

[Разбор связанной реализации](symbols-0205.md#sym-204593)

<a id="sym-205050"></a>

## FVideoDecoderConfigVP8::FVideoDecoderConfigVP8

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigVP8.h, строка 14 · function

```
FVideoDecoderConfigVP8::FVideoDecoderConfigVP8(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 14–17

```
15 Инициализирует — : FVideoDecoderConfig(Preset)
16 Пустое тело функции.
```

<a id="sym-205051"></a>

## FVideoDecoderConfigVP9::FVideoDecoderConfigVP9

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigVP9.h, строка 21 · function

```
FVideoDecoderConfigVP9::FVideoDecoderConfigVP9(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 21–24

```
22 Инициализирует — : FVideoDecoderConfig(Preset)
23 Пустое тело функции.
```

<a id="sym-205052"></a>

## FVideoDecoderConfigVP9::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/Configs/VideoDecoderConfigVP9.h, строка 26 · prototype

```
UE_API FAVResult FVideoDecoderConfigVP9::Parse(FVideoPacket const & Packet,UE::AVCodecCore::VP9::Header_t & OutHeader)
```

[Разбор связанной реализации](symbols-0205.md#sym-204596)

<a id="sym-205053"></a>

## TStreamVideoDecoder::TStreamVideoDecoder

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 27 · prototype

```
TStreamVideoDecoder::TStreamVideoDecoder()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205054"></a>

## TStreamVideoDecoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 29 · function

```
bool TStreamVideoDecoder::IsOpen() const
```

AST · строки 29–32

```
31 Возвращает bIsOpen
```

<a id="sym-205055"></a>

## TStreamVideoDecoder::IsInitialized

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 37 · function

```
bool TStreamVideoDecoder::IsInitialized() const
```

Возвращает результат Child.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Child.IsValid()
```

<a id="sym-205056"></a>

## TStreamVideoDecoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 42 · function

```
FAVResult TStreamVideoDecoder::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 42–54

```
44 Если (!this->IsOpen())
46   Объявляет — FAVResult Result = TVideoDecoder<TResource>::Open(NewDevice, NewInstance);
48   Записывает в bIsOpen значение Result
50   Возвращает Result
53 Возвращает EAVResult::Error
```

<a id="sym-205057"></a>

## TStreamVideoDecoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 56 · function

```
void TStreamVideoDecoder::Close()
```

AST · строки 56–64

```
58 Если (this->IsOpen())
60   Вызывает Child.Reset()
62   Записывает в bIsOpen значение false
```

<a id="sym-205058"></a>

## TStreamVideoDecoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 66 · function

```
FVideoDecoderConfig TStreamVideoDecoder::GetMinimalConfig()
```

AST · строки 66–74

```
68 Если (this->IsOpen())
70   Возвращает this->Child->GetMinimalConfig()
73 Возвращает FVideoDecoderConfig()
```

<a id="sym-205059"></a>

## TStreamVideoDecoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 76 · function

```
void TStreamVideoDecoder::SetMinimalConfig(FVideoDecoderConfig const & MinimalConfig)
```

AST · строки 76–82

```
78 Если (this->IsOpen())
80   Вызывает this->SetMinimalConfig(MinimalConfig)
```

<a id="sym-205060"></a>

## TStreamVideoDecoder::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 84 · function

```
FAVResult TStreamVideoDecoder::ApplyConfig()
```

AST · строки 84–92

```
86 Если (this->IsOpen())
88   Возвращает this->Child->ApplyConfig()
91 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
```

<a id="sym-205061"></a>

## TStreamVideoDecoder::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 94 · function

```
FAVResult TStreamVideoDecoder::SendPacket(FVideoPacket const & Packet)
```

AST · строки 94–131

```
96 Если (this->IsOpen())
98   Если (IsInitialized())
100     Объявляет — FAVResult const Result = Child->SendPacket(Packet);
101     Если (Result.Value >= EAVResult::Pending)
103       Возвращает Result
107   Если (!IsInitialized())
109     Объявляет — TArray<UE::AVCodecCore::H264::Slice_t> H264Dummy;
110     Объявляет — TArray<TSharedPtr<UE::AVCodecCore::H265::FNaluH265>> H265Dummy;
112     Если (FVideoDecoderConfigH264().Parse(this->GetInstance().ToSharedRef(), Packet, H264Dummy).Handle())
114       Записывает в Child значение FVideoDecoder::Create<TResource, FVideoDecoderConfigH264>(this->GetDevice().ToSharedRef(), this->GetInstance().ToSharedRef())
116     Иначе
116       Если (FVideoDecoderConfigH265().Parse(this->GetInstance().ToSharedRef(), Packet, H265Dummy).Handle())
118         Записывает в Child значение FVideoDecoder::Create<TResource, FVideoDecoderConfigH265>(this->GetDevice().ToSharedRef(), this->GetInstance().ToSharedRef())
121     Если (!Child.IsValid())
123       Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Could not create a decoder to support the bitstream"))
127   Возвращает Child->SendPacket(Packet)
130 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
```

<a id="sym-205062"></a>

## TStreamVideoDecoder::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Decoders/StreamVideoDecoder.h, строка 133 · function

```
FAVResult TStreamVideoDecoder::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

AST · строки 133–141

```
135 Если (this->IsInitialized())
137   Возвращает Child->ReceiveFrame(InOutResource)
140 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
```

<a id="sym-205063"></a>

## FFrameDependencyTemplate::SpatialLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 24 · prototype

```
UE_API FFrameDependencyTemplate & FFrameDependencyTemplate::SpatialLayerId(int SpatialLayer)
```

[Разбор связанной реализации](symbols-0205.md#sym-204597)

Комментарий исходника

```
Setters are named briefly to chain them when building the template.
```

<a id="sym-205064"></a>

## FFrameDependencyTemplate::TemporalLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 25 · prototype

```
UE_API FFrameDependencyTemplate & FFrameDependencyTemplate::TemporalLayerId(int TemporalLayer)
```

[Разбор связанной реализации](symbols-0205.md#sym-204598)

<a id="sym-205065"></a>

## FFrameDependencyTemplate::Dtis

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 26 · prototype

```
UE_API FFrameDependencyTemplate & FFrameDependencyTemplate::Dtis(const FString & DTIS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204599)

<a id="sym-205066"></a>

## FFrameDependencyTemplate::FrameDiff

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 27 · prototype

```
UE_API FFrameDependencyTemplate & FFrameDependencyTemplate::FrameDiff(std::initializer_list<int32> Diffs)
```

[Разбор связанной реализации](symbols-0205.md#sym-204600)

<a id="sym-205067"></a>

## FFrameDependencyTemplate::ChainDiff

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 28 · prototype

```
UE_API FFrameDependencyTemplate & FFrameDependencyTemplate::ChainDiff(std::initializer_list<int32> Diffs)
```

[Разбор связанной реализации](symbols-0205.md#sym-204601)

<a id="sym-205068"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 30 · function

```
bool operator ==(const FFrameDependencyTemplate & Lhs,const FFrameDependencyTemplate & Rhs)
```

AST · строки 30–37

```
32 Возвращает Lhs.SpatialId == Rhs.SpatialId && Lhs.TemporalId == Rhs.TemporalId && Lhs.DecodeTargetIndications == Rhs.DecodeTargetIndications && Lhs.FrameDiffs == Rhs.FrameDiffs && Lhs.ChainDiffs == Rhs.ChainDiffs
```

<a id="sym-205069"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/DependencyDescriptor.h, строка 49 · function

```
bool operator ==(const FFrameDependencyStructure & Lhs,const FFrameDependencyStructure & Rhs)
```

AST · строки 49–56

```
51 Возвращает Lhs.NumDecodeTargets == Rhs.NumDecodeTargets && Lhs.NumChains == Rhs.NumChains && Lhs.DecodeTargetProtectedByChain == Rhs.DecodeTargetProtectedByChain && Lhs.Resolutions == Rhs.Resolutions && Lhs.Templates == Rhs.Templates
```

<a id="sym-205070"></a>

## FVideoEncoderConfigAV1::FVideoEncoderConfigAV1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/Configs/VideoEncoderConfigAV1.h, строка 22 · function

```
FVideoEncoderConfigAV1::FVideoEncoderConfigAV1(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 22–25

```
23 Инициализирует — : FVideoEncoderConfig(Preset)
24 Пустое тело функции.
```

<a id="sym-205071"></a>

## FVideoEncoderConfigH264::FVideoEncoderConfigH264

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/Configs/VideoEncoderConfigH264.h, строка 23 · function

```
FVideoEncoderConfigH264::FVideoEncoderConfigH264(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 23–26

```
24 Инициализирует — : FVideoEncoderConfig(Preset)
25 Пустое тело функции.
```

<a id="sym-205072"></a>

## FVideoEncoderConfigH265::FVideoEncoderConfigH265

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/Configs/VideoEncoderConfigH265.h, строка 20 · function

```
FVideoEncoderConfigH265::FVideoEncoderConfigH265(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 20–23

```
21 Инициализирует — : FVideoEncoderConfig(Preset)
22 Пустое тело функции.
```

<a id="sym-205073"></a>

## FVideoEncoderConfigVP8::FVideoEncoderConfigVP8

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/Configs/VideoEncoderConfigVP8.h, строка 16 · function

```
FVideoEncoderConfigVP8::FVideoEncoderConfigVP8(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 16–19

```
17 Инициализирует — : FVideoEncoderConfig(Preset)
18 Пустое тело функции.
```

<a id="sym-205074"></a>

## FVideoEncoderConfigVP9::FVideoEncoderConfigVP9

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/Configs/VideoEncoderConfigVP9.h, строка 22 · function

```
FVideoEncoderConfigVP9::FVideoEncoderConfigVP9(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 22–25

```
23 Инициализирует — : FVideoEncoderConfig(Preset)
24 Пустое тело функции.
```

<a id="sym-205075"></a>

## CreateScalabilityStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFactory.h, строка 13 · prototype

```
TUniquePtr<FScalableVideoController> CreateScalabilityStructure(EScalabilityMode Name)
```

[Разбор связанной реализации](symbols-0205.md#sym-204610)

<a id="sym-205076"></a>

## ScalabilityStructureConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFactory.h, строка 17 · prototype

```
TOptional<FScalableVideoController::FStreamLayersConfig> ScalabilityStructureConfig(EScalabilityMode Name)
```

[Разбор связанной реализации](symbols-0205.md#sym-204611)

Комментарий исходника

```
Returns description of the scalability structure identified by 'name',
Return nullopt for unknown name.
```

<a id="sym-205077"></a>

## FScalabilityStructureFullSvc::FScalabilityStructureFullSvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 13 · prototype

```
UE_API FScalabilityStructureFullSvc::FScalabilityStructureFullSvc(int NumSpatialLayers,int NumTemporalLayers,FIntFraction ResolutionFactor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204612)

<a id="sym-205078"></a>

## FScalabilityStructureFullSvc::~FScalabilityStructureFullSvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 14 · prototype

```
FScalabilityStructureFullSvc::~FScalabilityStructureFullSvc()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205079"></a>

## FScalabilityStructureFullSvc::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 16 · prototype

```
UE_API FStreamLayersConfig FScalabilityStructureFullSvc::StreamConfig() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204613)

<a id="sym-205080"></a>

## FScalabilityStructureFullSvc::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 18 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureFullSvc::NextFrameConfig(bool bRestart)
```

[Разбор связанной реализации](symbols-0205.md#sym-204617)

<a id="sym-205081"></a>

## FScalabilityStructureFullSvc::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 19 · prototype

```
UE_API FGenericFrameInfo FScalabilityStructureFullSvc::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204618)

<a id="sym-205082"></a>

## FScalabilityStructureFullSvc::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 20 · prototype

```
UE_API void FScalabilityStructureFullSvc::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

[Разбор связанной реализации](symbols-0205.md#sym-204619)

<a id="sym-205083"></a>

## FScalabilityStructureFullSvc::BufferIndex

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 40 · function

```
int FScalabilityStructureFullSvc::BufferIndex(int Sid,int Tid) const
```

AST · строки 40–43

```
42 Возвращает Tid * NumSpatialLayers + Sid
```

<a id="sym-205084"></a>

## FScalabilityStructureFullSvc::DecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 45 · function

```
bool FScalabilityStructureFullSvc::DecodeTargetIsActive(int Sid,int Tid) const
```

AST · строки 45–48

```
47 Возвращает static_cast<bool>(ActiveDecodeTargets[Sid * NumTemporalLayers + Tid])
```

<a id="sym-205085"></a>

## FScalabilityStructureFullSvc::SetDecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 50 · function

```
void FScalabilityStructureFullSvc::SetDecodeTargetIsActive(int Sid,int Tid,bool Value)
```

AST · строки 50–53

```
52 Записывает в ActiveDecodeTargets[Sid * NumTemporalLayers + Tid] значение Value
```

<a id="sym-205086"></a>

## FScalabilityStructureFullSvc::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 55 · prototype

```
UE_API EFramePattern FScalabilityStructureFullSvc::NextPattern() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204616)

<a id="sym-205087"></a>

## FScalabilityStructureFullSvc::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 56 · prototype

```
UE_API bool FScalabilityStructureFullSvc::TemporalLayerIsActive(int Tid) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204614)

<a id="sym-205088"></a>

## FScalabilityStructureFullSvc::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 57 · prototype

```
UE_API EDecodeTargetIndication FScalabilityStructureFullSvc::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Frame)
```

[Разбор связанной реализации](symbols-0205.md#sym-204615)

<a id="sym-205089"></a>

## FScalabilityStructureL1T2::FScalabilityStructureL1T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 76 · function

```
FScalabilityStructureL1T2::FScalabilityStructureL1T2(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 76–79

```
77 Инициализирует — : FScalabilityStructureFullSvc(1, 2, ResolutionFactor)
78 Пустое тело функции.
```

<a id="sym-205090"></a>

## FScalabilityStructureL1T2::~FScalabilityStructureL1T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 80 · prototype

```
FScalabilityStructureL1T2::~FScalabilityStructureL1T2()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205091"></a>

## FScalabilityStructureL1T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 82 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL1T2::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204620)

<a id="sym-205092"></a>

## FScalabilityStructureL1T3::FScalabilityStructureL1T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 94 · function

```
FScalabilityStructureL1T3::FScalabilityStructureL1T3(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 94–97

```
95 Инициализирует — : FScalabilityStructureFullSvc(1, 3, ResolutionFactor)
96 Пустое тело функции.
```

<a id="sym-205093"></a>

## FScalabilityStructureL1T3::~FScalabilityStructureL1T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 98 · prototype

```
FScalabilityStructureL1T3::~FScalabilityStructureL1T3()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205094"></a>

## FScalabilityStructureL1T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 100 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL1T3::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204621)

<a id="sym-205095"></a>

## FScalabilityStructureL2T1::FScalabilityStructureL2T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 109 · function

```
FScalabilityStructureL2T1::FScalabilityStructureL2T1(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 109–112

```
110 Инициализирует — : FScalabilityStructureFullSvc(2, 1, ResolutionFactor)
111 Пустое тело функции.
```

<a id="sym-205096"></a>

## FScalabilityStructureL2T1::~FScalabilityStructureL2T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 113 · prototype

```
FScalabilityStructureL2T1::~FScalabilityStructureL2T1()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205097"></a>

## FScalabilityStructureL2T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 115 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T1::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204622)

<a id="sym-205098"></a>

## FScalabilityStructureL2T2::FScalabilityStructureL2T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 129 · function

```
FScalabilityStructureL2T2::FScalabilityStructureL2T2(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 129–132

```
130 Инициализирует — : FScalabilityStructureFullSvc(2, 2, ResolutionFactor)
131 Пустое тело функции.
```

<a id="sym-205099"></a>

## FScalabilityStructureL2T2::~FScalabilityStructureL2T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 133 · prototype

```
FScalabilityStructureL2T2::~FScalabilityStructureL2T2()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205100"></a>

## FScalabilityStructureL2T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 135 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T2::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204623)

<a id="sym-205101"></a>

## FScalabilityStructureL2T3::FScalabilityStructureL2T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 149 · function

```
FScalabilityStructureL2T3::FScalabilityStructureL2T3(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 149–152

```
150 Инициализирует — : FScalabilityStructureFullSvc(2, 3, ResolutionFactor)
151 Пустое тело функции.
```

<a id="sym-205102"></a>

## FScalabilityStructureL2T3::~FScalabilityStructureL2T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 153 · prototype

```
FScalabilityStructureL2T3::~FScalabilityStructureL2T3()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205103"></a>

## FScalabilityStructureL2T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 155 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T3::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204624)

<a id="sym-205104"></a>

## FScalabilityStructureL3T1::FScalabilityStructureL3T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 167 · function

```
FScalabilityStructureL3T1::FScalabilityStructureL3T1(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 167–170

```
168 Инициализирует — : FScalabilityStructureFullSvc(3, 1, ResolutionFactor)
169 Пустое тело функции.
```

<a id="sym-205105"></a>

## FScalabilityStructureL3T1::~FScalabilityStructureL3T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 171 · prototype

```
FScalabilityStructureL3T1::~FScalabilityStructureL3T1()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205106"></a>

## FScalabilityStructureL3T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 173 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T1::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204625)

<a id="sym-205107"></a>

## FScalabilityStructureL3T2::FScalabilityStructureL3T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 180 · function

```
FScalabilityStructureL3T2::FScalabilityStructureL3T2(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 180–183

```
181 Инициализирует — : FScalabilityStructureFullSvc(3, 2, ResolutionFactor)
182 Пустое тело функции.
```

<a id="sym-205108"></a>

## FScalabilityStructureL3T2::~FScalabilityStructureL3T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 184 · prototype

```
FScalabilityStructureL3T2::~FScalabilityStructureL3T2()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205109"></a>

## FScalabilityStructureL3T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 186 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T2::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204626)

<a id="sym-205110"></a>

## FScalabilityStructureL3T3::FScalabilityStructureL3T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 193 · function

```
FScalabilityStructureL3T3::FScalabilityStructureL3T3(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 193–196

```
194 Инициализирует — : FScalabilityStructureFullSvc(3, 3, ResolutionFactor)
195 Пустое тело функции.
```

<a id="sym-205111"></a>

## FScalabilityStructureL3T3::~FScalabilityStructureL3T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 197 · prototype

```
FScalabilityStructureL3T3::~FScalabilityStructureL3T3()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205112"></a>

## FScalabilityStructureL3T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureFull.h, строка 199 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T3::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204627)

<a id="sym-205113"></a>

## FScalabilityStructureKeySvc::FScalabilityStructureKeySvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 13 · prototype

```
UE_API FScalabilityStructureKeySvc::FScalabilityStructureKeySvc(int NumSpatialLayers,int NumTemporalLayers)
```

[Разбор связанной реализации](symbols-0205.md#sym-204628)

<a id="sym-205114"></a>

## FScalabilityStructureKeySvc::~FScalabilityStructureKeySvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 14 · prototype

```
FScalabilityStructureKeySvc::~FScalabilityStructureKeySvc()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205115"></a>

## FScalabilityStructureKeySvc::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 16 · prototype

```
UE_API FStreamLayersConfig FScalabilityStructureKeySvc::StreamConfig() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204629)

<a id="sym-205116"></a>

## FScalabilityStructureKeySvc::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 18 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::NextFrameConfig(bool bRestart)
```

[Разбор связанной реализации](symbols-0205.md#sym-204637)

<a id="sym-205117"></a>

## FScalabilityStructureKeySvc::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 19 · prototype

```
UE_API FGenericFrameInfo FScalabilityStructureKeySvc::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204638)

<a id="sym-205118"></a>

## FScalabilityStructureKeySvc::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 20 · prototype

```
UE_API void FScalabilityStructureKeySvc::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

[Разбор связанной реализации](symbols-0205.md#sym-204639)

<a id="sym-205119"></a>

## FScalabilityStructureKeySvc::BufferIndex

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 39 · function

```
int FScalabilityStructureKeySvc::BufferIndex(int Sid,int Tid) const
```

AST · строки 39–42

```
41 Возвращает Tid * NumSpatialLayers + Sid
```

<a id="sym-205120"></a>

## FScalabilityStructureKeySvc::DecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 44 · function

```
bool FScalabilityStructureKeySvc::DecodeTargetIsActive(int Sid,int Tid) const
```

AST · строки 44–47

```
46 Возвращает static_cast<bool>(ActiveDecodeTargets[Sid * NumTemporalLayers + Tid])
```

<a id="sym-205121"></a>

## FScalabilityStructureKeySvc::SetDecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 49 · function

```
void FScalabilityStructureKeySvc::SetDecodeTargetIsActive(int Sid,int Tid,bool value)
```

AST · строки 49–52

```
51 Записывает в ActiveDecodeTargets[Sid * NumTemporalLayers + Tid] значение value
```

<a id="sym-205122"></a>

## FScalabilityStructureKeySvc::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 54 · prototype

```
UE_API bool FScalabilityStructureKeySvc::TemporalLayerIsActive(int Tid) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204630)

<a id="sym-205123"></a>

## FScalabilityStructureKeySvc::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 55 · prototype

```
UE_API EDecodeTargetIndication FScalabilityStructureKeySvc::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204631)

<a id="sym-205124"></a>

## FScalabilityStructureKeySvc::KeyframeConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 57 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::KeyframeConfig()
```

[Разбор связанной реализации](symbols-0205.md#sym-204632)

<a id="sym-205125"></a>

## FScalabilityStructureKeySvc::T0Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 58 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T0Config()
```

[Разбор связанной реализации](symbols-0205.md#sym-204633)

<a id="sym-205126"></a>

## FScalabilityStructureKeySvc::T1Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 59 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T1Config()
```

[Разбор связанной реализации](symbols-0205.md#sym-204634)

<a id="sym-205127"></a>

## FScalabilityStructureKeySvc::T2Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 60 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T2Config(EFramePattern Pattern)
```

[Разбор связанной реализации](symbols-0205.md#sym-204635)

<a id="sym-205128"></a>

## FScalabilityStructureKeySvc::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 62 · prototype

```
UE_API EFramePattern FScalabilityStructureKeySvc::NextPattern(EFramePattern InLastPattern) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204636)

<a id="sym-205129"></a>

## FScalabilityStructureL2T1Key::FScalabilityStructureL2T1Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 79 · function

```
FScalabilityStructureL2T1Key::FScalabilityStructureL2T1Key()
```

AST · строки 79–82

```
80 Инициализирует — : FScalabilityStructureKeySvc(2, 1)
81 Пустое тело функции.
```

<a id="sym-205130"></a>

## FScalabilityStructureL2T1Key::~FScalabilityStructureL2T1Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 83 · prototype

```
FScalabilityStructureL2T1Key::~FScalabilityStructureL2T1Key()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205131"></a>

## FScalabilityStructureL2T1Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 85 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T1Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204640)

<a id="sym-205132"></a>

## FScalabilityStructureL2T2Key::FScalabilityStructureL2T2Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 99 · function

```
FScalabilityStructureL2T2Key::FScalabilityStructureL2T2Key()
```

AST · строки 99–102

```
100 Инициализирует — : FScalabilityStructureKeySvc(2, 2)
101 Пустое тело функции.
```

<a id="sym-205133"></a>

## FScalabilityStructureL2T2Key::~FScalabilityStructureL2T2Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 103 · prototype

```
FScalabilityStructureL2T2Key::~FScalabilityStructureL2T2Key()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205134"></a>

## FScalabilityStructureL2T2Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 105 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T2Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204641)

<a id="sym-205135"></a>

## FScalabilityStructureL2T3Key::FScalabilityStructureL2T3Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 111 · function

```
FScalabilityStructureL2T3Key::FScalabilityStructureL2T3Key()
```

AST · строки 111–114

```
112 Инициализирует — : FScalabilityStructureKeySvc(2, 3)
113 Пустое тело функции.
```

<a id="sym-205136"></a>

## FScalabilityStructureL2T3Key::~FScalabilityStructureL2T3Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 115 · prototype

```
FScalabilityStructureL2T3Key::~FScalabilityStructureL2T3Key()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205137"></a>

## FScalabilityStructureL2T3Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 117 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T3Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204642)

<a id="sym-205138"></a>

## FScalabilityStructureL3T1Key::FScalabilityStructureL3T1Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 123 · function

```
FScalabilityStructureL3T1Key::FScalabilityStructureL3T1Key()
```

AST · строки 123–126

```
124 Инициализирует — : FScalabilityStructureKeySvc(3, 1)
125 Пустое тело функции.
```

<a id="sym-205139"></a>

## FScalabilityStructureL3T1Key::~FScalabilityStructureL3T1Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 127 · prototype

```
FScalabilityStructureL3T1Key::~FScalabilityStructureL3T1Key()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205140"></a>

## FScalabilityStructureL3T1Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 129 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T1Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204643)

<a id="sym-205141"></a>

## FScalabilityStructureL3T2Key::FScalabilityStructureL3T2Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 135 · function

```
FScalabilityStructureL3T2Key::FScalabilityStructureL3T2Key()
```

AST · строки 135–138

```
136 Инициализирует — : FScalabilityStructureKeySvc(3, 2)
137 Пустое тело функции.
```

<a id="sym-205142"></a>

## FScalabilityStructureL3T2Key::~FScalabilityStructureL3T2Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 139 · prototype

```
FScalabilityStructureL3T2Key::~FScalabilityStructureL3T2Key()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205143"></a>

## FScalabilityStructureL3T2Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 141 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T2Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204644)

<a id="sym-205144"></a>

## FScalabilityStructureL3T3Key::FScalabilityStructureL3T3Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 147 · function

```
FScalabilityStructureL3T3Key::FScalabilityStructureL3T3Key()
```

AST · строки 147–150

```
148 Инициализирует — : FScalabilityStructureKeySvc(3, 3)
149 Пустое тело функции.
```

<a id="sym-205145"></a>

## FScalabilityStructureL3T3Key::~FScalabilityStructureL3T3Key

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 151 · prototype

```
FScalabilityStructureL3T3Key::~FScalabilityStructureL3T3Key()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205146"></a>

## FScalabilityStructureL3T3Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureKey.h, строка 153 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL3T3Key::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204645)

<a id="sym-205147"></a>

## FScalabilityStructureL2T2KeyShift::FScalabilityStructureL2T2KeyShift

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 21 · prototype

```
UE_API FScalabilityStructureL2T2KeyShift::FScalabilityStructureL2T2KeyShift()
```

[Разбор связанной реализации](symbols-0205.md#sym-204646)

<a id="sym-205148"></a>

## FScalabilityStructureL2T2KeyShift::~FScalabilityStructureL2T2KeyShift

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 22 · prototype

```
FScalabilityStructureL2T2KeyShift::~FScalabilityStructureL2T2KeyShift()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205149"></a>

## FScalabilityStructureL2T2KeyShift::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 24 · prototype

```
UE_API FStreamLayersConfig FScalabilityStructureL2T2KeyShift::StreamConfig() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204647)

<a id="sym-205150"></a>

## FScalabilityStructureL2T2KeyShift::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 25 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureL2T2KeyShift::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204648)

<a id="sym-205151"></a>

## FScalabilityStructureL2T2KeyShift::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 27 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureL2T2KeyShift::NextFrameConfig(bool bRestart)
```

[Разбор связанной реализации](symbols-0205.md#sym-204649)

<a id="sym-205152"></a>

## FScalabilityStructureL2T2KeyShift::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 28 · prototype

```
UE_API FGenericFrameInfo FScalabilityStructureL2T2KeyShift::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204650)

<a id="sym-205153"></a>

## FScalabilityStructureL2T2KeyShift::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 29 · prototype

```
UE_API void FScalabilityStructureL2T2KeyShift::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

[Разбор связанной реализации](symbols-0205.md#sym-204651)

<a id="sym-205154"></a>

## FScalabilityStructureL2T2KeyShift::DecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 44 · function

```
bool FScalabilityStructureL2T2KeyShift::DecodeTargetIsActive(int Sid,int Tid) const
```

AST · строки 44–47

```
46 Возвращает static_cast<bool>(ActiveDecodeTargets[Sid * NumTemporalLayers + Tid])
```

<a id="sym-205155"></a>

## FScalabilityStructureL2T2KeyShift::SetDecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 48 · function

```
void FScalabilityStructureL2T2KeyShift::SetDecodeTargetIsActive(int Sid,int Tid,bool value)
```

AST · строки 48–51

```
50 Записывает в ActiveDecodeTargets[Sid * NumTemporalLayers + Tid] значение value
```

<a id="sym-205156"></a>

## FScalabilityStructureL2T2KeyShift::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.h, строка 52 · prototype

```
UE_API EDecodeTargetIndication FScalabilityStructureL2T2KeyShift::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204652)

<a id="sym-205157"></a>

## FScalabilityStructureSimulcast::FScalabilityStructureSimulcast

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 15 · prototype

```
UE_API FScalabilityStructureSimulcast::FScalabilityStructureSimulcast(int NumSpatialLayers,int NumTemporalLayers,FIntFraction ResolutionFactor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204653)

<a id="sym-205158"></a>

## FScalabilityStructureSimulcast::~FScalabilityStructureSimulcast

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 16 · prototype

```
FScalabilityStructureSimulcast::~FScalabilityStructureSimulcast()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205159"></a>

## FScalabilityStructureSimulcast::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 18 · prototype

```
UE_API FStreamLayersConfig FScalabilityStructureSimulcast::StreamConfig() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204654)

<a id="sym-205160"></a>

## FScalabilityStructureSimulcast::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 19 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureSimulcast::NextFrameConfig(bool bRestart)
```

[Разбор связанной реализации](symbols-0205.md#sym-204658)

<a id="sym-205161"></a>

## FScalabilityStructureSimulcast::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 20 · prototype

```
UE_API FGenericFrameInfo FScalabilityStructureSimulcast::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204659)

<a id="sym-205162"></a>

## FScalabilityStructureSimulcast::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 21 · prototype

```
UE_API void FScalabilityStructureSimulcast::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

[Разбор связанной реализации](symbols-0205.md#sym-204660)

<a id="sym-205163"></a>

## FScalabilityStructureSimulcast::BufferIndex

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 38 · function

```
int FScalabilityStructureSimulcast::BufferIndex(int Sid,int Tid) const
```

AST · строки 38–41

```
40 Возвращает Tid * NumSpatialLayers + Sid
```

<a id="sym-205164"></a>

## FScalabilityStructureSimulcast::DecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 43 · function

```
bool FScalabilityStructureSimulcast::DecodeTargetIsActive(int Sid,int Tid) const
```

AST · строки 43–46

```
45 Возвращает static_cast<bool>(ActiveDecodeTargets[Sid * NumTemporalLayers + Tid])
```

<a id="sym-205165"></a>

## FScalabilityStructureSimulcast::SetDecodeTargetIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 48 · function

```
void FScalabilityStructureSimulcast::SetDecodeTargetIsActive(int Sid,int Tid,bool Value)
```

AST · строки 48–51

```
50 Записывает в ActiveDecodeTargets[Sid * NumTemporalLayers + Tid] значение Value
```

<a id="sym-205166"></a>

## FScalabilityStructureSimulcast::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 53 · prototype

```
UE_API EFramePattern FScalabilityStructureSimulcast::NextPattern() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204657)

<a id="sym-205167"></a>

## FScalabilityStructureSimulcast::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 54 · prototype

```
UE_API bool FScalabilityStructureSimulcast::TemporalLayerIsActive(int Tid) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204655)

<a id="sym-205168"></a>

## FScalabilityStructureSimulcast::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 55 · prototype

```
UE_API EDecodeTargetIndication FScalabilityStructureSimulcast::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204656)

<a id="sym-205169"></a>

## FScalabilityStructureS2T1::FScalabilityStructureS2T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 73 · function

```
FScalabilityStructureS2T1::FScalabilityStructureS2T1(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 73–76

```
74 Инициализирует — : FScalabilityStructureSimulcast(2, 1, ResolutionFactor)
75 Пустое тело функции.
```

<a id="sym-205170"></a>

## FScalabilityStructureS2T1::~FScalabilityStructureS2T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 77 · prototype

```
FScalabilityStructureS2T1::~FScalabilityStructureS2T1()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205171"></a>

## FScalabilityStructureS2T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 79 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS2T1::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204661)

<a id="sym-205172"></a>

## FScalabilityStructureS2T2::FScalabilityStructureS2T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 85 · function

```
FScalabilityStructureS2T2::FScalabilityStructureS2T2(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 85–86

```
86 Инициализирует — : FScalabilityStructureSimulcast(2, 2, ResolutionFactor)
86 Пустое тело функции.
```

<a id="sym-205173"></a>

## FScalabilityStructureS2T2::~FScalabilityStructureS2T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 87 · prototype

```
FScalabilityStructureS2T2::~FScalabilityStructureS2T2()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205174"></a>

## FScalabilityStructureS2T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 89 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS2T2::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204662)

<a id="sym-205175"></a>

## FScalabilityStructureS2T3::FScalabilityStructureS2T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 107 · function

```
FScalabilityStructureS2T3::FScalabilityStructureS2T3(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 107–110

```
108 Инициализирует — : FScalabilityStructureSimulcast(2, 3, ResolutionFactor)
109 Пустое тело функции.
```

<a id="sym-205176"></a>

## FScalabilityStructureS2T3::~FScalabilityStructureS2T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 111 · prototype

```
FScalabilityStructureS2T3::~FScalabilityStructureS2T3()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205177"></a>

## FScalabilityStructureS2T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 113 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS2T3::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204663)

<a id="sym-205178"></a>

## FScalabilityStructureS3T1::FScalabilityStructureS3T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 119 · function

```
FScalabilityStructureS3T1::FScalabilityStructureS3T1(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 119–120

```
120 Инициализирует — : FScalabilityStructureSimulcast(3, 1, ResolutionFactor)
120 Пустое тело функции.
```

<a id="sym-205179"></a>

## FScalabilityStructureS3T1::~FScalabilityStructureS3T1

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 121 · prototype

```
FScalabilityStructureS3T1::~FScalabilityStructureS3T1()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205180"></a>

## FScalabilityStructureS3T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 123 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS3T1::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204664)

<a id="sym-205181"></a>

## FScalabilityStructureS3T2::FScalabilityStructureS3T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 129 · function

```
FScalabilityStructureS3T2::FScalabilityStructureS3T2(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 129–132

```
130 Инициализирует — : FScalabilityStructureSimulcast(3, 2, ResolutionFactor)
131 Пустое тело функции.
```

<a id="sym-205182"></a>

## FScalabilityStructureS3T2::~FScalabilityStructureS3T2

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 133 · prototype

```
FScalabilityStructureS3T2::~FScalabilityStructureS3T2()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205183"></a>

## FScalabilityStructureS3T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 135 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS3T2::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204665)

<a id="sym-205184"></a>

## FScalabilityStructureS3T3::FScalabilityStructureS3T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 141 · function

```
FScalabilityStructureS3T3::FScalabilityStructureS3T3(FIntFraction ResolutionFactor={ 1, 2 })
```

AST · строки 141–144

```
142 Инициализирует — : FScalabilityStructureSimulcast(3, 3, ResolutionFactor)
143 Пустое тело функции.
```

<a id="sym-205185"></a>

## FScalabilityStructureS3T3::~FScalabilityStructureS3T3

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 145 · prototype

```
FScalabilityStructureS3T3::~FScalabilityStructureS3T3()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205186"></a>

## FScalabilityStructureS3T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalabilityStructureSimulcast.h, строка 147 · prototype

```
UE_API FFrameDependencyStructure FScalabilityStructureS3T3::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204666)

<a id="sym-205187"></a>

## FScalableVideoController::FLayerFrameConfig::Id

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 37 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Id(int Value)
```

[Разбор связанной реализации](symbols-0205.md#sym-204667)

Комментарий исходника

```
Builders/setters.
```

<a id="sym-205188"></a>

## FScalableVideoController::FLayerFrameConfig::Keyframe

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 38 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Keyframe()
```

[Разбор связанной реализации](symbols-0205.md#sym-204668)

<a id="sym-205189"></a>

## FScalableVideoController::FLayerFrameConfig::SpatialLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 39 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::SpatialLayerId(int Value)
```

[Разбор связанной реализации](symbols-0205.md#sym-204669)

<a id="sym-205190"></a>

## FScalableVideoController::FLayerFrameConfig::TemporalLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 40 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::TemporalLayerId(int Value)
```

[Разбор связанной реализации](symbols-0205.md#sym-204670)

<a id="sym-205191"></a>

## FScalableVideoController::FLayerFrameConfig::Reference

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 41 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Reference(int BufferId)
```

[Разбор связанной реализации](symbols-0205.md#sym-204671)

<a id="sym-205192"></a>

## FScalableVideoController::FLayerFrameConfig::Update

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 42 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Update(int BufferId)
```

[Разбор связанной реализации](symbols-0205.md#sym-204672)

<a id="sym-205193"></a>

## FScalableVideoController::FLayerFrameConfig::ReferenceAndUpdate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 43 · prototype

```
UE_API FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::ReferenceAndUpdate(int BufferId)
```

[Разбор связанной реализации](symbols-0205.md#sym-204673)

<a id="sym-205194"></a>

## FScalableVideoController::FLayerFrameConfig::GetId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 46 · prototype

```
UE_API int FScalableVideoController::FLayerFrameConfig::GetId() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204674)

Комментарий исходника

```
Getters.
```

<a id="sym-205195"></a>

## FScalableVideoController::FLayerFrameConfig::GetIsKeyframe

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 47 · prototype

```
UE_API bool FScalableVideoController::FLayerFrameConfig::GetIsKeyframe() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204675)

<a id="sym-205196"></a>

## FScalableVideoController::FLayerFrameConfig::GetSpatialId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 48 · prototype

```
UE_API int FScalableVideoController::FLayerFrameConfig::GetSpatialId() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204676)

<a id="sym-205197"></a>

## FScalableVideoController::FLayerFrameConfig::GetTemporalId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 49 · prototype

```
UE_API int FScalableVideoController::FLayerFrameConfig::GetTemporalId() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204677)

<a id="sym-205198"></a>

## FScalableVideoController::FLayerFrameConfig::GetBuffers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 50 · prototype

```
UE_API const TArray<FCodecBufferUsage> & FScalableVideoController::FLayerFrameConfig::GetBuffers() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204678)

<a id="sym-205199"></a>

## FScalableVideoController::~FScalableVideoController

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 71 · prototype

```
FScalableVideoController::~FScalableVideoController()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205200"></a>

## FScalableVideoController::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 74 · prototype

```
FStreamLayersConfig FScalableVideoController::StreamConfig() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205201"></a>

## FScalableVideoController::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 78 · prototype

```
FFrameDependencyStructure FScalableVideoController::DependencyStructure() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205202"></a>

## FScalableVideoController::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 83 · prototype

```
void FScalableVideoController::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205203"></a>

## FScalableVideoController::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 88 · prototype

```
TArray<FLayerFrameConfig> FScalableVideoController::NextFrameConfig(bool bRestart)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205204"></a>

## FScalableVideoController::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoController.h, строка 91 · prototype

```
FGenericFrameInfo FScalableVideoController::OnEncodeDone(const FLayerFrameConfig & Config)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205205"></a>

## FScalableVideoControllerNoLayering::~FScalableVideoControllerNoLayering

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 12 · prototype

```
FScalableVideoControllerNoLayering::~FScalableVideoControllerNoLayering()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205206"></a>

## FScalableVideoControllerNoLayering::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 14 · prototype

```
UE_API FStreamLayersConfig FScalableVideoControllerNoLayering::StreamConfig() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204679)

<a id="sym-205207"></a>

## FScalableVideoControllerNoLayering::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 15 · prototype

```
UE_API FFrameDependencyStructure FScalableVideoControllerNoLayering::DependencyStructure() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204680)

<a id="sym-205208"></a>

## FScalableVideoControllerNoLayering::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 17 · prototype

```
UE_API TArray<FScalableVideoController::FLayerFrameConfig> FScalableVideoControllerNoLayering::NextFrameConfig(bool bRestart)
```

[Разбор связанной реализации](symbols-0205.md#sym-204681)

<a id="sym-205209"></a>

## FScalableVideoControllerNoLayering::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 18 · prototype

```
UE_API FGenericFrameInfo FScalableVideoControllerNoLayering::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204682)

<a id="sym-205210"></a>

## FScalableVideoControllerNoLayering::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/ScalableVideoControllerNoLayering.h, строка 19 · prototype

```
UE_API void FScalableVideoControllerNoLayering::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

[Разбор связанной реализации](symbols-0205.md#sym-204683)

<a id="sym-205211"></a>

## FVideoBitrateAllocatorSVC::FVideoBitrateAllocatorSVC

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 14 · prototype

```
UE_API FVideoBitrateAllocatorSVC::FVideoBitrateAllocatorSVC(const FVideoEncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204689)

Комментарий исходника

```
NOTE: Config stores its rates as kbps whereas this class will use bps. Convert to bps everywhere
```

<a id="sym-205212"></a>

## FVideoBitrateAllocatorSVC::~FVideoBitrateAllocatorSVC

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 15 · prototype

```
FVideoBitrateAllocatorSVC::~FVideoBitrateAllocatorSVC()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205213"></a>

## FVideoBitrateAllocatorSVC::Allocate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 17 · prototype

```
UE_API FVideoBitrateAllocation FVideoBitrateAllocatorSVC::Allocate(FVideoBitrateAllocationParameters Parameters)
```

[Разбор связанной реализации](symbols-0205.md#sym-204690)

<a id="sym-205214"></a>

## FVideoBitrateAllocatorSVC::GetMaxBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 19 · prototype

```
UE_API uint32 FVideoBitrateAllocatorSVC::GetMaxBitrate(const FVideoEncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204693)

<a id="sym-205215"></a>

## FVideoBitrateAllocatorSVC::GetPaddingBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 20 · prototype

```
UE_API uint32 FVideoBitrateAllocatorSVC::GetPaddingBitrate(const FVideoEncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204694)

<a id="sym-205216"></a>

## FVideoBitrateAllocatorSVC::GetLayerStartBitrates

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 21 · prototype

```
UE_API TArray<uint32> FVideoBitrateAllocatorSVC::GetLayerStartBitrates(const FVideoEncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204695)

<a id="sym-205217"></a>

## FVideoBitrateAllocatorSVC::GetNumLayers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 30 · prototype

```
UE_API FNumLayers FVideoBitrateAllocatorSVC::GetNumLayers(const FVideoEncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0205.md#sym-204688)

<a id="sym-205218"></a>

## FVideoBitrateAllocatorSVC::GetAllocationNormalVideo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 31 · prototype

```
UE_API FVideoBitrateAllocation FVideoBitrateAllocatorSVC::GetAllocationNormalVideo(uint32 TotalBitrateBps,size_t FirstActiveLayer,size_t NumSpatialLayers) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204691)

<a id="sym-205219"></a>

## FVideoBitrateAllocatorSVC::FindNumEnabledLayers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/SVC/VideoBitrateAllocatorSVC.h, строка 35 · prototype

```
UE_API size_t FVideoBitrateAllocatorSVC::FindNumEnabledLayers(uint32 TargetRate) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204692)

Комментарий исходника

```
Returns the number of layers that are active and have enough bitrate to
actually be enabled.
```

<a id="sym-205220"></a>

## FVideoBitrateAllocation::FVideoBitrateAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 17 · prototype

```
UE_API FVideoBitrateAllocation::FVideoBitrateAllocation()
```

[Разбор связанной реализации](symbols-0205.md#sym-204696)

<a id="sym-205221"></a>

## FVideoBitrateAllocation::~FVideoBitrateAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 19 · prototype

```
FVideoBitrateAllocation::~FVideoBitrateAllocation()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205222"></a>

## FVideoBitrateAllocation::HasBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 21 · prototype

```
UE_API bool FVideoBitrateAllocation::HasBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204697)

<a id="sym-205223"></a>

## FVideoBitrateAllocation::GetBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 23 · prototype

```
UE_API uint32 FVideoBitrateAllocation::GetBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204698)

<a id="sym-205224"></a>

## FVideoBitrateAllocation::IsSpatialLayerUsed

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 25 · prototype

```
UE_API bool FVideoBitrateAllocation::IsSpatialLayerUsed(uint64 SpatialIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204699)

<a id="sym-205225"></a>

## FVideoBitrateAllocation::GetSpatialLayerSumBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 27 · prototype

```
UE_API uint32 FVideoBitrateAllocation::GetSpatialLayerSumBitrate(uint64 SpatialIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204700)

<a id="sym-205226"></a>

## FVideoBitrateAllocation::GetTemporalLayerSumBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 29 · prototype

```
UE_API uint32 FVideoBitrateAllocation::GetTemporalLayerSumBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204701)

<a id="sym-205227"></a>

## FVideoBitrateAllocation::GetTemporalLayerAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 31 · prototype

```
UE_API TArray<uint32> FVideoBitrateAllocation::GetTemporalLayerAllocation(uint64 SpatialIndex) const
```

[Разбор связанной реализации](symbols-0205.md#sym-204702)

<a id="sym-205228"></a>

## FVideoBitrateAllocation::GetSumBps

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 33 · prototype

```
UE_API uint32 FVideoBitrateAllocation::GetSumBps() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204703)

<a id="sym-205229"></a>

## FVideoBitrateAllocation::IsBwLimited

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 35 · prototype

```
UE_API bool FVideoBitrateAllocation::IsBwLimited() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204704)

<a id="sym-205230"></a>

## FVideoBitrateAllocation::SetBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 37 · prototype

```
UE_API bool FVideoBitrateAllocation::SetBitrate(size_t SpatialIndex,size_t TemporalIndex,uint32 BitrateBps)
```

[Разбор связанной реализации](symbols-0205.md#sym-204705)

<a id="sym-205231"></a>

## FVideoBitrateAllocation::SetBwLimited

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 41 · prototype

```
UE_API void FVideoBitrateAllocation::SetBwLimited(bool Limited)
```

[Разбор связанной реализации](symbols-0205.md#sym-204706)

Комментарий исходника

```
Indicates if the allocation has some layers/streams disabled due to
low available bandwidth.
```

<a id="sym-205232"></a>

## FVideoBitrateAllocation::GetSimulcastAllocations

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 46 · prototype

```
UE_API TArray<TOptional<FVideoBitrateAllocation>> FVideoBitrateAllocation::GetSimulcastAllocations() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204707)

Комментарий исходника

```
Returns one FVideoBitrateAllocation for each spatial layer. This is used to
configure simulcast streams. Note that the length of the returned vector is
always 5, the optional is unset for unused layers.
```

<a id="sym-205233"></a>

## FVideoBitrateAllocation::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 48 · function

```
bool FVideoBitrateAllocation::operator ==(const FVideoBitrateAllocation & Other) const
```

AST · строки 48–61

```
50 Цикл — for (size_t si = 0; si < 5; ++si)
52   Цикл — for (size_t ti = 0; ti < 4; ++ti)
54     Если (Bitrates[si][ti] != Other.Bitrates[si][ti])
56       Возвращает false
60 Возвращает true
```

<a id="sym-205234"></a>

## FVideoBitrateAllocation::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocation.h, строка 63 · function

```
bool FVideoBitrateAllocation::operator !=(const FVideoBitrateAllocation & Other) const
```

AST · строки 63–66

```
65 Возвращает !(*this == Other)
```

<a id="sym-205235"></a>

## FVideoBitrateAllocationParameters::FVideoBitrateAllocationParameters

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 13 · function

```
FVideoBitrateAllocationParameters::FVideoBitrateAllocationParameters(uint32 TotalBitrateBps,FFrameRate Framerate)
```

AST · строки 13–18

```
14 Инициализирует — : TotalBitrateBps(TotalBitrateBps) , StableBitrateBps(TotalBitrateBps) , Framerate(Framerate)
17 Пустое тело функции.
```

<a id="sym-205236"></a>

## FVideoBitrateAllocationParameters::FVideoBitrateAllocationParameters

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 19 · function

```
FVideoBitrateAllocationParameters::FVideoBitrateAllocationParameters(uint32 TotalBitrateBps,uint32 StableBitrateBps,FFrameRate Framerate)
```

AST · строки 19–24

```
20 Инициализирует — : TotalBitrateBps(TotalBitrateBps) , StableBitrateBps(StableBitrateBps) , Framerate(Framerate)
23 Пустое тело функции.
```

<a id="sym-205237"></a>

## FVideoBitrateAllocator::FVideoBitrateAllocator

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 34 · prototype

```
FVideoBitrateAllocator::FVideoBitrateAllocator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205238"></a>

## FVideoBitrateAllocator::~FVideoBitrateAllocator

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 35 · prototype

```
FVideoBitrateAllocator::~FVideoBitrateAllocator()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205239"></a>

## FVideoBitrateAllocator::GetAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 37 · prototype

```
UE_API FVideoBitrateAllocation FVideoBitrateAllocator::GetAllocation(uint32 TotalBitrateBps,FFrameRate Framerate)
```

[Разбор связанной реализации](symbols-0205.md#sym-204708)

<a id="sym-205240"></a>

## FVideoBitrateAllocator::Allocate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Encoders/VideoBitrateAllocator.h, строка 39 · prototype

```
UE_API FVideoBitrateAllocation FVideoBitrateAllocator::Allocate(FVideoBitrateAllocationParameters Parameters)
```

[Разбор связанной реализации](symbols-0205.md#sym-204709)

<a id="sym-205241"></a>

## FGenericFrameInfo::FGenericFrameInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/GenericFrameInfo.h, строка 20 · prototype

```
UE_API FGenericFrameInfo::FGenericFrameInfo()
```

[Разбор связанной реализации](symbols-0205.md#sym-204607)

<a id="sym-205242"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/GenericFrameInfo.h, строка 22 · function

```
bool operator ==(const FGenericFrameInfo & Lhs,const FGenericFrameInfo & Rhs)
```

AST · строки 22–29

```
24 Возвращает Lhs.SpatialId == Rhs.SpatialId && Lhs.TemporalId == Rhs.TemporalId && Lhs.DecodeTargetIndications == Rhs.DecodeTargetIndications && Lhs.FrameDiffs == Rhs.FrameDiffs && Lhs.ChainDiffs == Rhs.ChainDiffs
```

<a id="sym-205243"></a>

## FVideoContextD3D11::FVideoContextD3D11

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 43 · prototype

```
FVideoContextD3D11::FVideoContextD3D11(TRefCountPtr<ID3D11Device> const & Device)
```

[Разбор связанной реализации](symbols-0205.md#sym-204715)

<a id="sym-205244"></a>

## FVideoContextD3D12::FVideoContextD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 51 · prototype

```
FVideoContextD3D12::FVideoContextD3D12(TRefCountPtr<ID3D12Device> const & Device)
```

[Разбор связанной реализации](symbols-0205.md#sym-204716)

<a id="sym-205245"></a>

## FVideoResourceD3D11::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 61 · prototype

```
FVideoDescriptor FVideoResourceD3D11::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,TRefCountPtr<ID3D11Texture2D> const & Raw)
```

[Разбор связанной реализации](symbols-0205.md#sym-204717)

<a id="sym-205246"></a>

## FVideoResourceD3D11::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 63 · function

```
TRefCountPtr<ID3D11Texture2D> const & FVideoResourceD3D11::GetRaw() const
```

Границы Ctags · строки 63–63

```
63 Возвращает Raw
```

<a id="sym-205247"></a>

## FVideoResourceD3D11::GetSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 64 · function

```
HANDLE const & FVideoResourceD3D11::GetSharedHandle() const
```

Границы Ctags · строки 64–64

```
64 Возвращает SharedHandle
```

<a id="sym-205248"></a>

## FVideoResourceD3D11::FVideoResourceD3D11

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 66 · prototype

```
FVideoResourceD3D11::FVideoResourceD3D11(TSharedRef<FAVDevice> const & Device,TRefCountPtr<ID3D11Texture2D> const & Raw,FAVLayout const & Layout)
```

[Разбор связанной реализации](symbols-0205.md#sym-204718)

<a id="sym-205249"></a>

## FVideoResourceD3D11::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 68 · prototype

```
FAVResult FVideoResourceD3D11::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204719)

<a id="sym-205250"></a>

## FVideoResourceD3D12::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 89 · prototype

```
FVideoDescriptor FVideoResourceD3D12::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw)
```

[Разбор связанной реализации](symbols-0205.md#sym-204720)

<a id="sym-205251"></a>

## FVideoResourceD3D12::GetResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 91 · function

```
TRefCountPtr<ID3D12Resource> const & FVideoResourceD3D12::GetResource() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Raw.D3DResource
```

<a id="sym-205252"></a>

## FVideoResourceD3D12::GetResourceSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 92 · function

```
HANDLE const & FVideoResourceD3D12::GetResourceSharedHandle() const
```

Границы Ctags · строки 92–92

```
92 Возвращает Raw.D3DResourceShared
```

<a id="sym-205253"></a>

## FVideoResourceD3D12::GetHeap

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 94 · function

```
TRefCountPtr<ID3D12Heap> const & FVideoResourceD3D12::GetHeap() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Raw.D3DHeap
```

<a id="sym-205254"></a>

## FVideoResourceD3D12::GetHeapSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 95 · function

```
HANDLE const & FVideoResourceD3D12::GetHeapSharedHandle() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Raw.D3DHeapShared
```

<a id="sym-205255"></a>

## FVideoResourceD3D12::GetFence

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 97 · function

```
TRefCountPtr<ID3D12Fence> const & FVideoResourceD3D12::GetFence() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Raw.D3DFence
```

<a id="sym-205256"></a>

## FVideoResourceD3D12::GetFenceSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 98 · function

```
HANDLE const & FVideoResourceD3D12::GetFenceSharedHandle() const
```

Границы Ctags · строки 98–98

```
98 Возвращает Raw.D3DFenceShared
```

<a id="sym-205257"></a>

## FVideoResourceD3D12::GetFenceValue

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 99 · function

```
uint64 const & FVideoResourceD3D12::GetFenceValue() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Raw.FenceValue
```

<a id="sym-205258"></a>

## FVideoResourceD3D12::GetSizeInBytes

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 101 · prototype

```
uint64 FVideoResourceD3D12::GetSizeInBytes()
```

[Разбор связанной реализации](symbols-0205.md#sym-204724)

<a id="sym-205259"></a>

## FVideoResourceD3D12::FVideoResourceD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 103 · prototype

```
FVideoResourceD3D12::FVideoResourceD3D12(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw,FAVLayout const & Layout)
```

[Разбор связанной реализации](symbols-0205.md#sym-204721)

<a id="sym-205260"></a>

## FVideoResourceD3D12::FVideoResourceD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 104 · prototype

```
FVideoResourceD3D12::FVideoResourceD3D12(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204722)

<a id="sym-205261"></a>

## FVideoResourceD3D12::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/D3D/VideoResourceD3D.h, строка 107 · prototype

```
FAVResult FVideoResourceD3D12::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204725)

<a id="sym-205262"></a>

## FVideoContextMetal::FVideoContextMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 32 · prototype

```
FVideoContextMetal::FVideoContextMetal(MTL::Device * Device)
```

[Разбор связанной реализации](symbols-0205.md#sym-204730)

<a id="sym-205263"></a>

## FVideoResourceMetal::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 43 · prototype

```
FVideoDescriptor FVideoResourceMetal::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,MTL::Texture * Raw)
```

[Разбор связанной реализации](symbols-0205.md#sym-204731)

<a id="sym-205264"></a>

## FVideoResourceMetal::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 45 · function

```
MTL::Texture * FVideoResourceMetal::GetRaw() const
```

AST · строки 45–45

```
45 Возвращает Raw
```

<a id="sym-205265"></a>

## FVideoResourceMetal::FVideoResourceMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 47 · prototype

```
FVideoResourceMetal::FVideoResourceMetal(TSharedRef<FAVDevice> const & Device,MTL::Texture * Raw,FAVLayout const & Layout)
```

[Разбор связанной реализации](symbols-0205.md#sym-204732)

<a id="sym-205266"></a>

## FVideoResourceMetal::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 50 · prototype

```
FAVResult FVideoResourceMetal::CopyFrom(CVPixelBufferRef Other)
```

[Разбор связанной реализации](symbols-0205.md#sym-204734)

<a id="sym-205267"></a>

## FVideoResourceMetal::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 52 · prototype

```
FAVResult FVideoResourceMetal::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204735)

<a id="sym-205268"></a>

## FVideoResourceMetal::FVideoResourceMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 55 · prototype

```
FVideoResourceMetal::FVideoResourceMetal(FVideoResourceMetal const &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-205269"></a>

## FVideoResourceMetal::FVideoResourceMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 56 · prototype

```
FVideoResourceMetal::FVideoResourceMetal(FVideoResourceMetal &&)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-205270"></a>

## FVideoResourceMetal::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 57 · prototype

```
FVideoResourceMetal & FVideoResourceMetal::operator =(FVideoResourceMetal const &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-205271"></a>

## FVideoResourceMetal::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Metal/VideoResourceMetal.h, строка 58 · prototype

```
FVideoResourceMetal & FVideoResourceMetal::operator =(FVideoResourceMetal &&)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-205272"></a>

## FVideoContextCPU::FVideoContextCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 17 · prototype

```
UE_API FVideoContextCPU::FVideoContextCPU()
```

[Разбор связанной реализации](symbols-0205.md#sym-204739)

<a id="sym-205273"></a>

## FVideoResourceCPU::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 26 · function

```
TSharedPtr<uint8> const & FVideoResourceCPU::GetRaw() const
```

Границы Ctags · строки 26–26

```
26 Возвращает Raw
```

<a id="sym-205274"></a>

## FVideoResourceCPU::SetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 27 · function

```
void FVideoResourceCPU::SetRaw(TSharedPtr<uint8> RawData)
```

Выполняет присваивание Raw из RawData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в Raw значение RawData
```

<a id="sym-205275"></a>

## FVideoResourceCPU::FVideoResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 29 · prototype

```
UE_API FVideoResourceCPU::FVideoResourceCPU(TSharedRef<FAVDevice> const & Device,TSharedPtr<uint8> const & Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204740)

<a id="sym-205276"></a>

## FVideoResourceCPU::~FVideoResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 30 · prototype

```
FVideoResourceCPU::~FVideoResourceCPU()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205277"></a>

## FVideoResourceCPU::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 32 · prototype

```
UE_API FAVResult FVideoResourceCPU::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204741)

<a id="sym-205278"></a>

## FResolvableVideoResourceCPU::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 38 · prototype

```
UE_API TSharedPtr<FVideoResourceCPU> FResolvableVideoResourceCPU::TryResolve(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204742)

<a id="sym-205279"></a>

## FResolvableVideoResourceCPU::GetStrideInterleavedOrLuma

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 41 · prototype

```
UE_API uint32 FResolvableVideoResourceCPU::GetStrideInterleavedOrLuma(FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204743)

<a id="sym-205280"></a>

## FResolvableVideoResourceCPU::GetSize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/VideoResourceCPU.h, строка 42 · prototype

```
UE_API uint32 FResolvableVideoResourceCPU::GetSize(FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204744)

<a id="sym-205281"></a>

## FVideoContextVulkan::FVideoContextVulkan

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 34 · prototype

```
FVideoContextVulkan::FVideoContextVulkan(VkInstance const & Instance,VkDevice const & Device,VkPhysicalDevice const & PhysicalDevice,TFunction<PFN_vkVoidFunction (const char *)> const & GetDeviceProcAddrFunc)
```

[Разбор связанной реализации](symbols-0205.md#sym-204747)

<a id="sym-205282"></a>

## FVideoResourceVulkan::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 52 · function

```
VkDeviceMemory FVideoResourceVulkan::GetRaw() const
```

AST · строки 52–52

```
52 Возвращает DeviceMemory
```

<a id="sym-205283"></a>

## FVideoResourceVulkan::GetSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 53 · function

```
FVulkanSharedHandle const & FVideoResourceVulkan::GetSharedHandle() const
```

Границы Ctags · строки 53–53

```
53 Возвращает DeviceMemorySharedHandle
```

<a id="sym-205284"></a>

## FVideoResourceVulkan::GetFenceSharedHandle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 54 · function

```
FVulkanSharedHandle const & FVideoResourceVulkan::GetFenceSharedHandle() const
```

Границы Ctags · строки 54–54

```
54 Возвращает FenceSharedHandle
```

<a id="sym-205285"></a>

## FVideoResourceVulkan::FVideoResourceVulkan

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 56 · prototype

```
FVideoResourceVulkan::FVideoResourceVulkan(TSharedRef<FAVDevice> const & Device,VkDeviceMemory Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204748)

<a id="sym-205286"></a>

## FVideoResourceVulkan::~FVideoResourceVulkan

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 57 · prototype

```
FVideoResourceVulkan::~FVideoResourceVulkan()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205287"></a>

## FVideoResourceVulkan::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/Resources/Vulkan/VideoResourceVulkan.h, строка 59 · prototype

```
FAVResult FVideoResourceVulkan::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204749)

<a id="sym-205288"></a>

## FCodecSpecificInfo::FCodecSpecificInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoCodecSpecificInfo.h, строка 80 · function

```
FCodecSpecificInfo::FCodecSpecificInfo()
```

AST · строки 80–84

```
81 Инициализирует — : Codec(EVideoCodec::Undefined)
83 Вызывает memset(&CodecSpecific, 0, sizeof(CodecSpecific))
```

<a id="sym-205289"></a>

## FCodecSpecificInfo::FCodecSpecificInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoCodecSpecificInfo.h, строка 85 · prototype

```
FCodecSpecificInfo::FCodecSpecificInfo(const FCodecSpecificInfo &)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205290"></a>

## FCodecSpecificInfo::~FCodecSpecificInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoCodecSpecificInfo.h, строка 86 · prototype

```
FCodecSpecificInfo::~FCodecSpecificInfo()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205291"></a>

## FVideoConfig::FVideoConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoConfig.h, строка 23 · function

```
FVideoConfig::FVideoConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 23–27

```
24 Инициализирует — : FAVConfig(Preset) , Codec(EVideoCodec::Undefined)
26 Пустое тело функции.
```

<a id="sym-205292"></a>

## FVideoDecoderConfig::FVideoDecoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 17 · function

```
FVideoDecoderConfig::FVideoDecoderConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 17–18

```
18 Инициализирует — : FVideoConfig(Preset)
18 Пустое тело функции.
```

<a id="sym-205293"></a>

## TVideoDecoder::TWrapper::TWrapper

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 40 · function

```
TVideoDecoder::TWrapper::TWrapper(TSharedRef<TVideoDecoder<TChildResource,TChildConfig>> const & Child)
```

AST · строки 40–43

```
41 Инициализирует — : TAVCoder<TVideoDecoder, TResource, TConfig>::template TWrapper<TChildResource, TChildConfig>(Child)
42 Пустое тело функции.
```

<a id="sym-205294"></a>

## TVideoDecoder::TWrapper::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 45 · function

```
FAVResult TVideoDecoder::TWrapper::SendPacket(FVideoPacket const & Packet)
```

AST · строки 45–59

```
47 Если (!this->IsOpen())
49   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
52 Объявляет — FAVResult Result = this->ApplyConfig();
53 Если (Result.IsNotSuccess())
55   Возвращает Result
58 Возвращает this->Child->SendPacket(Packet)
```

<a id="sym-205295"></a>

## TVideoDecoder::TWrapper::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 61 · function

```
FAVResult TVideoDecoder::TWrapper::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

AST · строки 61–85

```
63 Если (!this->IsOpen())
65   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
68 Объявляет — TDelegatedVideoResource<TChildResource> WrappedResource([&InOutResource](TSharedPtr<TChildResource>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FVideoDescriptor const& Descriptor) { InOutResult = nullptr; if (InOutResource.Resolve(InDevice, Descriptor)) { InOutResult = InOutResource->template PinMapping<TChildResource>(); if (!InOutResult.IsValid() || InOutResult->Validate().IsNotSuccess()) { if (FAVExtension::TransformResource<TChildResource, TResource>(InOutResult, InOutResource).IsNotSuccess()) { InOutResult.Reset(); } } } });
84 Возвращает this->Child->ReceiveFrame(WrappedResource)
```

<a id="sym-205296"></a>

## TVideoDecoder::TWrapper::ReceiveFrame::__anon9c7d5e410102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 68 · function

```
TVideoDecoder::TWrapper::ReceiveFrame::__anon9c7d5e410102(TSharedPtr<TChildResource>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FVideoDescriptor const& Descriptor)
```

Лямбда AST · строки 68–82

```
68 Захват лямбды — [&InOutResource]
69 Записывает в InOutResult значение nullptr
71 Если (InOutResource.Resolve(InDevice, Descriptor))
73   Записывает в InOutResult значение InOutResource->template PinMapping<TChildResource>()
74   Если (!InOutResult.IsValid() || InOutResult->Validate().IsNotSuccess())
76     Если (FAVExtension::TransformResource<TChildResource, TResource>(InOutResult, InOutResource).IsNotSuccess())
78       Вызывает InOutResult.Reset()
```

<a id="sym-205297"></a>

## TVideoDecoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 93 · function

```
FVideoDecoderConfig TVideoDecoder::GetMinimalConfig()
```

AST · строки 93–99

```
95 Объявляет — FVideoDecoderConfig MinimalConfig;
96 Вызывает FAVExtension::TransformConfig<FVideoDecoderConfig, TConfig>(MinimalConfig, this->GetPendingConfig())
98 Возвращает MinimalConfig
```

<a id="sym-205298"></a>

## TVideoDecoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 106 · function

```
void TVideoDecoder::SetMinimalConfig(FVideoDecoderConfig const & MinimalConfig)
```

AST · строки 106–109

```
108 Вызывает FAVExtension::TransformConfig<TConfig, FVideoDecoderConfig>(this->EditPendingConfig(), MinimalConfig)
```

<a id="sym-205299"></a>

## TVideoDecoder::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 127 · prototype

```
FAVResult TVideoDecoder::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205300"></a>

## TVideoDecoder::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 145 · prototype

```
FAVResult TVideoDecoder::SendPacket(FVideoPacket const & Packet)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205301"></a>

## TVideoDecoder::FlushFrames

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 152 · function

```
FAVResult TVideoDecoder::FlushFrames()
```

AST · строки 152–155

```
154 Возвращает SendPacket(FVideoPacket())
```

<a id="sym-205302"></a>

## TVideoDecoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 162 · prototype

```
FVideoDecoderConfig TVideoDecoder::GetMinimalConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205297)

Комментарий исходника

```
Get generic configuration values.

@return The current minimal configuration.
```

<a id="sym-205303"></a>

## TVideoDecoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoDecoder.h, строка 169 · prototype

```
void TVideoDecoder::SetMinimalConfig(FVideoDecoderConfig const & MinimalConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205298)

Комментарий исходника

```
Set generic configuration values.

@param MinimalConfig New minimal configuration to set.
```

<a id="sym-205304"></a>

## ScalabilityModeFromString

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 58 · function

```
TOptional<EScalabilityMode> ScalabilityModeFromString(const FString & ModeString)
```

AST · строки 58–66

```
60 Если (ScalabilityModeMap.Find(ModeString) != nullptr)
62   Возвращает ScalabilityModeMap[ModeString]
65 Возвращает FNullOpt(0)
```

<a id="sym-205305"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 99 · function

```
bool operator ==(const FSpatialLayer & Lhs,const FSpatialLayer & Rhs)
```

AST · строки 99–110

```
101 Возвращает Lhs.Width == Rhs.Width && Lhs.Height == Rhs.Height && Lhs.Framerate == Rhs.Framerate && Lhs.NumberOfTemporalLayers == Rhs.NumberOfTemporalLayers && Lhs.MaxBitrate == Rhs.MaxBitrate && Lhs.TargetBitrate == Rhs.TargetBitrate && Lhs.MinBitrate == Rhs.MinBitrate && Lhs.MaxQP == Rhs.MaxQP && Lhs.bActive == Rhs.bActive
```

<a id="sym-205306"></a>

## FVideoEncoderConfig::FVideoEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 148 · function

```
FVideoEncoderConfig::FVideoEncoderConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 148–205

```
149 Инициализирует — : FVideoConfig(Preset) , bFillData(false)
152 Выбор ветви — switch (Preset)
154   Ветка EAVPreset::UltraLowQuality
155     Записывает в TargetBitrate значение 500000
156     Записывает в MaxBitrate значение 1000000
158     Записывает в MinQuality значение 0
159     Записывает в MaxQuality значение 33
161     Записывает в RateControlMode значение ERateControlMode::CBR
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EAVPreset::LowQuality
165     Записывает в TargetBitrate значение 3000000
166     Записывает в MaxBitrate значение 4500000
168     Записывает в MinQuality значение 0
169     Записывает в MaxQuality значение 50
171     Записывает в RateControlMode значение ERateControlMode::CBR
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EAVPreset::Default
175     Записывает в TargetBitrate значение 5000000
176     Записывает в MaxBitrate значение 12500000
178     Записывает в MinQuality значение 25
179     Записывает в MaxQuality значение 75
181     Записывает в RateControlMode значение ERateControlMode::CBR
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EAVPreset::HighQuality
185     Записывает в TargetBitrate значение 10000000
186     Записывает в MaxBitrate значение 20000000
188     Записывает в MinQuality значение 50
189     Записывает в MaxQuality значение 100
191     Записывает в RateControlMode значение ERateControlMode::VBR
193     Выходит из ближайшего цикла или switch — break;
194   Ветка EAVPreset::Lossless
195     Записывает в TargetBitrate значение 0
196     Записывает в MaxBitrate значение 0
198     Записывает в MinQuality значение -1
199     Записывает в MaxQuality значение -1
201     Записывает в RateControlMode значение ERateControlMode::ConstQP
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-205307"></a>

## TVideoEncoder::TWrapper::TWrapper

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 227 · function

```
TVideoEncoder::TWrapper::TWrapper(TSharedRef<TVideoEncoder<TChildResource,TChildConfig>> const & Child)
```

AST · строки 227–230

```
228 Инициализирует — : TAVCoder<TVideoEncoder, TResource, TConfig>::template TWrapper<TChildResource, TChildConfig>(Child)
229 Пустое тело функции.
```

<a id="sym-205308"></a>

## TVideoEncoder::TWrapper::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 232 · function

```
FAVResult TVideoEncoder::TWrapper::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

AST · строки 232–265

```
234 Если (!this->IsOpen())
236   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
239 Объявляет — FAVResult Result = this->ApplyConfig();
240 Если (Result.IsNotSuccess())
242   Возвращает Result
245 Если (!Resource.IsValid())
247   Возвращает this->Child->SendFrame(nullptr, Timestamp, bForceKeyframe)
250 Объявляет — FScopeLock const Lock = Resource->LockScope();
252 Объявляет — TSharedPtr<TChildResource> MappedResource = Resource->template PinMapping<TChildResource>();
253 Если (!MappedResource.IsValid() || MappedResource->Validate().IsNotSuccess())
255   Записывает в Result значение FAVExtension::TransformResource<TChildResource, TResource>(MappedResource, Resource)
256   Если (Result.IsNotSuccess())
258     Вызывает MappedResource.Reset()
260     Возвращает Result
264 Возвращает this->Child->SendFrame(MappedResource, Timestamp, bForceKeyframe)
```

<a id="sym-205309"></a>

## TVideoEncoder::TWrapper::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 267 · function

```
FAVResult TVideoEncoder::TWrapper::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 267–275

```
269 Если (!this->IsOpen())
271   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
274 Возвращает this->Child->ReceivePacket(OutPacket)
```

<a id="sym-205310"></a>

## TVideoEncoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 283 · function

```
FVideoEncoderConfig TVideoEncoder::GetMinimalConfig()
```

AST · строки 283–289

```
285 Объявляет — FVideoEncoderConfig MinimalConfig;
286 Вызывает FAVExtension::TransformConfig<FVideoEncoderConfig, TConfig>(MinimalConfig, this->GetPendingConfig())
288 Возвращает MinimalConfig
```

<a id="sym-205311"></a>

## TVideoEncoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 296 · function

```
void TVideoEncoder::SetMinimalConfig(FVideoEncoderConfig const & MinimalConfig)
```

AST · строки 296–299

```
298 Вызывает FAVExtension::TransformConfig<TConfig, FVideoEncoderConfig>(this->EditPendingConfig(), MinimalConfig)
```

<a id="sym-205312"></a>

## TVideoEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 319 · prototype

```
FAVResult TVideoEncoder::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205313"></a>

## TVideoEncoder::FlushPackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 326 · function

```
FAVResult TVideoEncoder::FlushPackets()
```

Возвращает результат SendFrame с аргументами nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает SendFrame(nullptr, 0)
```

<a id="sym-205314"></a>

## TVideoEncoder::FlushAndReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 336 · function

```
FAVResult TVideoEncoder::FlushAndReceivePackets(TArray<FVideoPacket> & OutPackets)
```

AST · строки 336–345

```
338 Объявляет — FAVResult Result = FlushPackets();
339 Если (Result.IsNotSuccess())
341   Возвращает Result
344 Возвращает this->ReceivePackets(OutPackets)
```

<a id="sym-205315"></a>

## TVideoEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 363 · prototype

```
FAVResult TVideoEncoder::ReceivePacket(FVideoPacket & OutPacket)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205316"></a>

## TVideoEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 371 · function

```
FAVResult TVideoEncoder::ReceivePackets(TArray<FVideoPacket> & OutPackets)
```

AST · строки 371–382

```
373 Объявляет — FAVResult Result;
375 Объявляет — FVideoPacket Packet;
376 Цикл с условием — while ((Result = ReceivePacket(Packet)).IsSuccess())
378   Вызывает OutPackets.Add(Packet)
381 Возвращает Result
```

<a id="sym-205317"></a>

## TVideoEncoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 389 · prototype

```
FVideoEncoderConfig TVideoEncoder::GetMinimalConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205310)

Комментарий исходника

```
Get generic configuration values.

@return The current minimal configuration.
```

<a id="sym-205318"></a>

## TVideoEncoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoEncoder.h, строка 396 · prototype

```
void TVideoEncoder::SetMinimalConfig(FVideoEncoderConfig const & MinimalConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205311)

Комментарий исходника

```
Set generic configuration values.

@param MinimalConfig New minimal configuration to set.
```

<a id="sym-205319"></a>

## FVideoPacket::FVideoPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoPacket.h, строка 40 · prototype

```
FVideoPacket::FVideoPacket()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205320"></a>

## FVideoPacket::FVideoPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoPacket.h, строка 41 · function

```
FVideoPacket::FVideoPacket(TSharedPtr<uint8> const & DataPtr,uint64 DataSize,uint64 Timestamp,uint64 Index,uint32 QP,bool bIsKeyframe)
```

AST · строки 41–46

```
42 Инициализирует — : FAVPacket(DataPtr, DataSize, Timestamp, Index) , QP(QP) , bIsKeyframe(bIsKeyframe)
45 Пустое тело функции.
```

<a id="sym-205321"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 31 · function

```
bool operator ==(EPixelFormat LHS,EVideoFormat RHS)
```

AST · строки 31–34

```
33 Возвращает static_cast<uint8>(LHS) == static_cast<uint8>(RHS)
```

<a id="sym-205322"></a>

## operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 36 · function

```
bool operator !=(EPixelFormat LHS,EVideoFormat RHS)
```

AST · строки 36–39

```
38 Возвращает !(LHS == RHS)
```

<a id="sym-205323"></a>

## operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 41 · function

```
bool operator ==(EVideoFormat LHS,EPixelFormat RHS)
```

AST · строки 41–44

```
43 Возвращает static_cast<uint8>(LHS) == static_cast<uint8>(RHS)
```

<a id="sym-205324"></a>

## operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 46 · function

```
bool operator !=(EVideoFormat LHS,EPixelFormat RHS)
```

AST · строки 46–49

```
48 Возвращает !(LHS == RHS)
```

<a id="sym-205325"></a>

## FVideoDescriptor::FVideoDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 83 · prototype

```
FVideoDescriptor::FVideoDescriptor()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205326"></a>

## FVideoDescriptor::FVideoDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 84 · function

```
FVideoDescriptor::FVideoDescriptor(const FVideoDescriptor & Descriptor)
```

AST · строки 84–91

```
85 Инициализирует — : Format(Descriptor.Format) , Width(Descriptor.Width) , Height(Descriptor.Height) , BulkData(Descriptor.BulkData) , RawDescriptor(Descriptor.RawDescriptor ? new FVideoDescriptor(*Descriptor.RawDescriptor) : nullptr)
90 Пустое тело функции.
```

<a id="sym-205327"></a>

## FVideoDescriptor::FVideoDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 93 · function

```
FVideoDescriptor::FVideoDescriptor(EVideoFormat Format,uint32 Width,uint32 Height,FResourceBulkDataInterface * BulkData=nullptr)
```

AST · строки 93–96

```
94 Инициализирует — : Format(Format), Width(Width), Height(Height), BulkData(BulkData), RawDescriptor(nullptr)
95 Пустое тело функции.
```

<a id="sym-205328"></a>

## FVideoDescriptor::FVideoDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 98 · function

```
FVideoDescriptor::FVideoDescriptor(EVideoFormat Format,uint32 Width,uint32 Height,const FVideoDescriptor & RawDescriptor,FResourceBulkDataInterface * BulkData=nullptr)
```

AST · строки 98–101

```
99 Инициализирует — : Format(Format), Width(Width), Height(Height), BulkData(BulkData), RawDescriptor(new FVideoDescriptor(RawDescriptor))
100 Пустое тело функции.
```

<a id="sym-205329"></a>

## FVideoDescriptor::~FVideoDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 103 · function

```
FVideoDescriptor::~FVideoDescriptor()
```

AST · строки 103–109

```
105 Если (RawDescriptor)
107   Операция — delete RawDescriptor
```

<a id="sym-205330"></a>

## FVideoDescriptor::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 111 · function

```
bool FVideoDescriptor::operator ==(FVideoDescriptor const & RHS) const
```

AST · строки 111–114

```
113 Возвращает Format == RHS.Format && Width == RHS.Width && Height == RHS.Height
```

<a id="sym-205331"></a>

## FVideoDescriptor::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 116 · function

```
bool FVideoDescriptor::operator !=(FVideoDescriptor const & RHS) const
```

AST · строки 116–119

```
118 Возвращает !(*this == RHS)
```

<a id="sym-205332"></a>

## FVideoDescriptor::GetNumChannels

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 122 · function

```
uint8 FVideoDescriptor::GetNumChannels() const
```

AST · строки 122–138

```
124 Выбор ветви — switch (Format)
126   Ветка EVideoFormat::BGRA
127   Ветка EVideoFormat::ABGR10
128     Возвращает 4
129   Ветка EVideoFormat::YUV444
130   Ветка EVideoFormat::YUV444_16
131   Ветка EVideoFormat::NV12
132   Ветка EVideoFormat::P010
133   Ветка EVideoFormat::R8
134     Возвращает 1
135   Ветка default
136     Возвращает 0
```

<a id="sym-205333"></a>

## FVideoDescriptor::GetSizeInBytes

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 141 · function

```
uint32 FVideoDescriptor::GetSizeInBytes() const
```

AST · строки 141–160

```
143 Объявляет — const uint32 ChannelSize = Width * Height;
144 Выбор ветви — switch (Format)
146   Ветка EVideoFormat::BGRA
147   Ветка EVideoFormat::ABGR10
148     Возвращает ChannelSize * 4
149   Ветка EVideoFormat::YUV444
150     Возвращает ChannelSize * 3
151   Ветка EVideoFormat::YUV444_16
152     Возвращает ChannelSize * 6
153   Ветка EVideoFormat::NV12
154     Возвращает ChannelSize + (ChannelSize >> 1)
155   Ветка EVideoFormat::P010
156     Возвращает ChannelSize * 3
157   Ветка default
158     Возвращает 0
```

<a id="sym-205334"></a>

## FVideoResource::GetRawDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 183 · function

```
FVideoDescriptor const & FVideoResource::GetRawDescriptor() const
```

Границы Ctags · строки 183–183

```
183 Возвращает Descriptor.RawDescriptor ? *Descriptor.RawDescriptor : Descriptor
```

<a id="sym-205335"></a>

## FVideoResource::GetDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 188 · function

```
FVideoDescriptor const & FVideoResource::GetDescriptor() const
```

Границы Ctags · строки 188–188

```
188 Возвращает Descriptor
```

<a id="sym-205336"></a>

## FVideoResource::GetFormat

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 193 · function

```
EVideoFormat FVideoResource::GetFormat() const
```

AST · строки 193–193

```
193 Возвращает Descriptor.Format
```

<a id="sym-205337"></a>

## FVideoResource::GetWidth

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 198 · function

```
uint32 FVideoResource::GetWidth() const
```

AST · строки 198–198

```
198 Возвращает Descriptor.Width
```

<a id="sym-205338"></a>

## FVideoResource::GetHeight

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 203 · function

```
uint32 FVideoResource::GetHeight() const
```

AST · строки 203–203

```
203 Возвращает Descriptor.Height
```

<a id="sym-205339"></a>

## FVideoResource::GetSize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 208 · function

```
uint32 FVideoResource::GetSize() const
```

Возвращает результат Descriptor.GetSizeInBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает Descriptor.GetSizeInBytes()
```

<a id="sym-205340"></a>

## FVideoResource::SetUsing

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 213 · function

```
void FVideoResource::SetUsing(bool bUsing)
```

Выполняет присваивание bIsInUse из bUsing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в bIsInUse значение bUsing
```

<a id="sym-205341"></a>

## FVideoResource::IsInUse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 218 · function

```
bool FVideoResource::IsInUse()
```

AST · строки 218–218

```
218 Возвращает bIsInUse
```

<a id="sym-205342"></a>

## FVideoResource::FVideoResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 220 · prototype

```
UE_API FVideoResource::FVideoResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204752)

<a id="sym-205343"></a>

## FVideoResource::~FVideoResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 221 · prototype

```
FVideoResource::~FVideoResource()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205344"></a>

## TVideoResource::GetContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 231 · function

```
TSharedPtr<TContext> TVideoResource::GetContext() const
```

AST · строки 231–231

```
231 Возвращает GetDevice()->template GetContext<TContext>()
```

<a id="sym-205345"></a>

## TVideoResource::TVideoResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 233 · function

```
TVideoResource::TVideoResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST · строки 233–236

```
234 Инициализирует — : FVideoResource(Device, Layout, Descriptor)
235 Пустое тело функции.
```

<a id="sym-205346"></a>

## TPooledVideoResource::IsResolved

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 260 · function

```
bool TPooledVideoResource::IsResolved(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor) const
```

AST · строки 260–263

```
262 Возвращает TResolvableVideoResource<TResource>::IsResolved(Device, Descriptor) && Pool.Contains(this->Get())
```

<a id="sym-205347"></a>

## TPooledVideoResource::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/VideoResource.h, строка 266 · function

```
TSharedPtr<TResource> TPooledVideoResource::TryResolve(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor)
```

AST · строки 266–277

```
268 Цикл — for (int i = 0; i < Pool.Num(); ++i)
270   Если (Pool[i]->GetDevice() == Device && Pool[i]->GetDescriptor() == Descriptor)
272     Возвращает Pool[i]
276 Возвращает nullptr
```

<a id="sym-205348"></a>

## FAVCodecsCoreRHI::StartupModule

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/AVCodecsCoreRHIModule.cpp, строка 37 · function

```
void FAVCodecsCoreRHI::StartupModule()
```

AST · строки 37–59

```
39 Если (FApp::CanEverRender())
41   Если (!GEngine || !GEngine->IsInitialized())
43     Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddStatic(&FAVCodecsCoreRHI::PostEngineInit)
45   Иначе
47     Вызывает FAVCodecsCoreRHI::PostEngineInit()
51 Вызывает FVideoEncoder::Register<TVideoEncoderRHI<FVideoEncoderConfigAV1>, FVideoResourceRHI, FVideoEncoderConfigAV1>()
52 Вызывает FVideoEncoder::Register<TVideoEncoderRHI<FVideoEncoderConfigH264>, FVideoResourceRHI, FVideoEncoderConfigH264>()
53 Вызывает FVideoEncoder::Register<TVideoEncoderRHI<FVideoEncoderConfigH265>, FVideoResourceRHI, FVideoEncoderConfigH265>()
55 Вызывает FVideoDecoder::Register<TVideoDecoderRHI<FVideoDecoderConfigH264>, FVideoResourceRHI, FVideoDecoderConfigH264>()
56 Вызывает FVideoDecoder::Register<TVideoDecoderRHI<FVideoDecoderConfigH265>, FVideoResourceRHI, FVideoDecoderConfigH265>()
57 Вызывает FVideoDecoder::Register<TVideoDecoderRHI<FVideoDecoderConfigVP9>, FVideoResourceRHI, FVideoDecoderConfigVP9>()
58 Вызывает FVideoDecoder::Register<TVideoDecoderRHI<FVideoDecoderConfigAV1>, FVideoResourceRHI, FVideoDecoderConfigAV1>()
```

<a id="sym-205349"></a>

## FAVCodecsCoreRHI::ShutdownModule

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/AVCodecsCoreRHIModule.cpp, строка 61 · function

```
void FAVCodecsCoreRHI::ShutdownModule()
```

AST · строки 61–69

```
64 Если (PostEngineInitHandle.IsValid())
66   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
67   Вызывает PostEngineInitHandle.Reset()
```

<a id="sym-205350"></a>

## FAVCodecsCoreRHI::PostEngineInit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/AVCodecsCoreRHIModule.cpp, строка 71 · function

```
void FAVCodecsCoreRHI::PostEngineInit()
```

AST · строки 71–121

```
74 Если (PostEngineInitHandle.IsValid())
76   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
77   Вызывает PostEngineInitHandle.Reset()
80 Выбор ветви — switch (GDynamicRHI->GetInterfaceType())
82   Ветка препроцессора — #if AVCODECS_USE_VULKAN
83     Ветка ERHIInterfaceType::Vulkan
84       Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextVulkan>( MakeShared<FVideoContextVulkan>( GetIVulkanDynamicRHI()->RHIGetVkInstance(), GetIVulkanDynamicRHI()->RHIGetVkDevice(), GetIVulkanDynamicRHI()->RHIGetVkPhysicalDevice(), [](char const* Name) -> PFN_vkVoidFunction { return (PFN_vkVoidFunction)GetIVulkanDynamicRHI()->RHIGetVkDeviceProcAddr(Name); }))
93       Выходит из ближайшего цикла или switch — break;
95   Ветка препроцессора — #if AVCODECS_USE_D3D
96     Ветка ERHIInterfaceType::D3D11
97       Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextD3D11>( MakeShared<FVideoContextD3D11>( GetID3D11DynamicRHI()->RHIGetDevice()))
101       Выходит из ближайшего цикла или switch — break;
102     Ветка ERHIInterfaceType::D3D12
103       Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextD3D12>( MakeShared<FVideoContextD3D12>( GetID3D12DynamicRHI()->RHIGetDevice(0)))
107       Выходит из ближайшего цикла или switch — break;
109   Ветка препроцессора — #if AVCODECS_USE_METAL
110     Ветка ERHIInterfaceType::Metal
111       Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextMetal>( MakeShared<FVideoContextMetal>( static_cast<MTL::Device*>(GDynamicRHI->RHIGetNativeDevice())))
114       Выходит из ближайшего цикла или switch — break;
116   Ветка default
117     Выходит из ближайшего цикла или switch — break;
120 Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextRHI>(MakeShared<FVideoContextRHI>())
```

<a id="sym-205351"></a>

## FAVCodecsCoreRHI::PostEngineInit::__anon9e5339c20102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/AVCodecsCoreRHIModule.cpp, строка 89 · function

```
PFN_vkVoidFunction FAVCodecsCoreRHI::PostEngineInit::__anon9e5339c20102(char const* Name)
```

Лямбда AST · строки 89–91

```
89 Захват лямбды — []
90 Возвращает (PFN_vkVoidFunction)GetIVulkanDynamicRHI()->RHIGetVkDeviceProcAddr(Name)
```

<a id="sym-205352"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/AVCodecsCoreRHIModule.cpp, строка 129 · prototype

```
IMPLEMENT_MODULE(FAVCodecsCoreRHI,AVCodecsCoreRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205353"></a>

## USimpleAudioEncoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 12 · function

```
uint32 USimpleAudioEncoder::Run()
```

AST · строки 12–26

```
14 Цикл с условием — while (IsOpen() && IsAsync())
16   Объявляет — FAsyncFrame Frame;
17   Если (AsyncQueue.Dequeue(Frame))
19     Вызывает this->Child->SendFrame(Frame.Resource, Frame.Timestamp)
21     Вызывает AsyncPool.Enqueue(Frame.Resource)
25 Возвращает 0
```

<a id="sym-205354"></a>

## USimpleAudioEncoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 28 · function

```
void USimpleAudioEncoder::Exit()
```

AST · строки 28–34

```
30 Записывает в AsyncThread значение nullptr
32 Вызывает AsyncQueue.Empty()
33 Вызывает AsyncPool.Empty()
```

<a id="sym-205355"></a>

## USimpleAudioEncoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 36 · function

```
bool USimpleAudioEncoder::IsAsync() const
```

Результат определяет оператор != для левого операнда AsyncThread и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает AsyncThread != nullptr
```

<a id="sym-205356"></a>

## USimpleAudioEncoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 41 · function

```
bool USimpleAudioEncoder::IsOpen() const
```

AST · строки 41–44

```
43 Возвращает Child.IsValid() && Child->IsOpen()
```

<a id="sym-205357"></a>

## USimpleAudioEncoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 46 · function

```
bool USimpleAudioEncoder::Open(ESimpleAudioCodec Codec,FSimpleAudioEncoderConfig Config,bool bAsynchronous)
```

AST · строки 46–72

```
48 Если (IsOpen())
50   Возвращает false
53 Выбор ветви — switch (Codec)
55   Ветка ESimpleAudioCodec::AAC
57     Объявляет — FAudioEncoderConfigAAC AVConfig;
58     Вызывает FAVExtension::TransformConfig<FAudioEncoderConfigAAC, FAudioEncoderConfig>(AVConfig, Config)
60     Записывает в Child значение FAudioEncoder::Create<FAudioResourceCPU>(FAVDevice::GetHardwareDevice(), AVConfig)
63     Выходит из ближайшего цикла или switch — break;
66 Если (IsOpen() && bAsynchronous && FPlatformProcess::SupportsMultithreading())
68   Записывает в AsyncThread значение FRunnableThread::Create(this, TEXT("Simple Audio"))
71 Возвращает IsOpen()
```

<a id="sym-205358"></a>

## USimpleAudioEncoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 74 · function

```
void USimpleAudioEncoder::Close()
```

AST · строки 74–89

```
76 Если (IsOpen())
78   Если (AsyncThread != nullptr)
80     Вызывает AsyncThread->Kill()
81     Записывает в AsyncThread значение nullptr
84   Вызывает Child.Reset()
86   Вызывает AsyncQueue.Empty()
87   Вызывает AsyncPool.Empty()
```

<a id="sym-205359"></a>

## USimpleAudioEncoder::SendFrameFloat

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 91 · function

```
bool USimpleAudioEncoder::SendFrameFloat(TArray<float> const & Resource,double Timestamp,int32 NumSamples,float SampleDuration)
```

AST · строки 91–104

```
93 Если (!IsOpen())
95   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
98 Если (Resource.IsEmpty())
100   Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Encoder resource is null"))
103 Возвращает SendFrame(Resource.GetData(), Timestamp, NumSamples, SampleDuration)
```

<a id="sym-205360"></a>

## USimpleAudioEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 106 · function

```
bool USimpleAudioEncoder::SendFrame(Audio::TSampleBuffer<float> const & Resource,double Timestamp)
```

AST · строки 106–119

```
108 Если (!IsOpen())
110   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
113 Если (Resource.GetNumSamples() <= 0)
115   Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Encoder resource is null"))
118 Возвращает SendFrame(Resource.GetData(), Timestamp, Resource.GetNumSamples(), Resource.GetSampleDuration())
```

<a id="sym-205361"></a>

## USimpleAudioEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 121 · function

```
bool USimpleAudioEncoder::SendFrame(float const * ResourceData,double Timestamp,int32 NumSamples,float SampleDuration)
```

AST · строки 121–172

```
123 Если (!IsOpen())
125   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
128 Объявляет — FAVLayout const ResourceLayout = FAVLayout(NumSamples, 0, NumSamples);
129 Объявляет — FAudioDescriptor const ResourceDescriptor = FAudioDescriptor(NumSamples, SampleDuration);
131 Если (IsAsync())
133   Объявляет — TSharedPtr<FAudioResourceCPU> ResourceCPU = nullptr;
134   Цикл с условием — while (!ResourceCPU.IsValid() && AsyncPool.Dequeue(ResourceCPU))
136     Если (ResourceCPU->GetLayout() != ResourceLayout || ResourceCPU->GetDescriptor() != ResourceDescriptor)
138       Вызывает ResourceCPU.Reset()
142   Если (!ResourceCPU.IsValid())
144     Записывает в ResourceCPU значение MakeShared<FAudioResourceCPU>( Child->GetDevice().ToSharedRef(), MakeShareable(new float[ResourceLayout.Size]), ResourceLayout, ResourceDescriptor)
151   Вызывает FMemory::Memcpy(ResourceCPU->GetRaw().Get(), ResourceData, ResourceLayout.Size)
153   Вызывает AsyncQueue.Enqueue( FAsyncFrame( ResourceCPU, Timestamp * 1000))
158   Возвращает true
160 Иначе
162   Объявляет — TSharedPtr<FAudioResourceCPU> const Resource = MakeShared<FAudioResourceCPU>( Child->GetDevice().ToSharedRef(), MakeShareable(new float[ResourceLayout.Size]), ResourceLayout, ResourceDescriptor);
168   Вызывает FMemory::Memcpy(Resource->GetRaw().Get(), ResourceData, ResourceLayout.Size)
170   Возвращает this->Child->SendFrame(Resource, Timestamp * 1000)
```

<a id="sym-205362"></a>

## USimpleAudioEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 174 · function

```
bool USimpleAudioEncoder::ReceivePacket(FSimpleAudioPacket & OutPacket)
```

AST · строки 174–182

```
176 Если (!IsOpen())
178   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
181 Возвращает Child->ReceivePacket(OutPacket.RawPacket)
```

<a id="sym-205363"></a>

## USimpleAudioEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 184 · function

```
void USimpleAudioEncoder::ReceivePackets(TArray<FSimpleAudioPacket> & OutPackets)
```

AST · строки 184–197

```
186 Если (IsOpen())
188   Объявляет — TArray<FAudioPacket> Packets;
189   Вызывает Child->ReceivePackets(Packets)
191   Вызывает OutPackets.Reserve(Packets.Num())
192   Цикл — for (int i = 0; i < Packets.Num(); ++i)
194     Записывает в OutPackets.AddDefaulted_GetRef().RawPacket значение Packets[i]
```

<a id="sym-205364"></a>

## USimpleAudioEncoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 199 · function

```
ESimpleAudioCodec USimpleAudioEncoder::GetCodec() const
```

AST · строки 199–207

```
201 Если (IsOpen())
203   Возвращает USimpleAudioHelper::GuessCodec(Child->GetInstance().ToSharedRef())
206 Возвращает ESimpleAudioCodec::AAC
```

<a id="sym-205365"></a>

## USimpleAudioEncoder::GetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 209 · function

```
FSimpleAudioEncoderConfig USimpleAudioEncoder::GetConfig() const
```

AST · строки 209–217

```
211 Если (IsOpen())
213   Возвращает Child->GetMinimalConfig()
216 Возвращает FSimpleAudioEncoderConfig()
```

<a id="sym-205366"></a>

## USimpleAudioEncoder::SetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/Encoders/SimpleAudioEncoder.cpp, строка 219 · function

```
void USimpleAudioEncoder::SetConfig(FSimpleAudioEncoderConfig NewConfig)
```

AST · строки 219–225

```
221 Если (IsOpen())
223   Вызывает Child->SetMinimalConfig(NewConfig)
```

<a id="sym-205367"></a>

## USimpleAudioHelper::GuessCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Audio/SimpleAudio.cpp, строка 9 · function

```
ESimpleAudioCodec USimpleAudioHelper::GuessCodec(TSharedRef<FAVInstance> const & Instance)
```

AST · строки 9–17

```
11 Если (Instance->Has<FAudioEncoderConfigAAC>())
13   Возвращает ESimpleAudioCodec::AAC
16 Возвращает ESimpleAudioCodec::AAC
```

<a id="sym-205368"></a>

## USimpleAVHelper::ConvertPreset

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/SimpleAV.cpp, строка 7 · function

```
EAVPreset USimpleAVHelper::ConvertPreset(ESimpleAVPreset From)
```

AST · строки 7–22

```
9 Выбор ветви — switch (From)
11   Ветка ESimpleAVPreset::UltraLowQuality
12     Возвращает EAVPreset::UltraLowQuality
13   Ветка ESimpleAVPreset::LowQuality
14     Возвращает EAVPreset::LowQuality
15   Ветка ESimpleAVPreset::HighQuality
16     Возвращает EAVPreset::HighQuality
17   Ветка ESimpleAVPreset::Lossless
18     Возвращает EAVPreset::Lossless
19   Ветка default
20     Возвращает EAVPreset::Default
```

<a id="sym-205369"></a>

## USimpleVideoDecoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 15 · function

```
uint32 USimpleVideoDecoder::Run()
```

AST · строки 15–27

```
17 Цикл с условием — while (IsOpen() && IsAsync())
19   Объявляет — FSimpleVideoPacket Packet;
20   Если (AsyncQueue.Dequeue(Packet))
22     Вызывает this->Child->SendPacket(Packet.RawPacket)
26 Возвращает 0
```

<a id="sym-205370"></a>

## USimpleVideoDecoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 29 · function

```
void USimpleVideoDecoder::Exit()
```

AST · строки 29–34

```
31 Записывает в AsyncThread значение nullptr
33 Вызывает AsyncQueue.Empty()
```

<a id="sym-205371"></a>

## USimpleVideoDecoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 36 · function

```
bool USimpleVideoDecoder::IsAsync() const
```

Результат определяет оператор != для левого операнда AsyncThread и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает AsyncThread != nullptr
```

<a id="sym-205372"></a>

## USimpleVideoDecoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 41 · function

```
bool USimpleVideoDecoder::IsOpen() const
```

AST · строки 41–44

```
43 Возвращает Child.IsValid() && Child->IsOpen()
```

<a id="sym-205373"></a>

## USimpleVideoDecoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 46 · function

```
bool USimpleVideoDecoder::Open(ESimpleVideoCodec Codec,bool bAsynchronous)
```

AST · строки 46–71

```
48 Если (IsOpen())
50   Возвращает false
53 Выбор ветви — switch (Codec)
55   Ветка ESimpleVideoCodec::H264
56     Записывает в Child значение FVideoDecoder::Create<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), FVideoDecoderConfigH264())
58     Выходит из ближайшего цикла или switch — break;
59   Ветка ESimpleVideoCodec::H265
60     Записывает в Child значение FVideoDecoder::Create<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), FVideoDecoderConfigH265())
62     Выходит из ближайшего цикла или switch — break;
65 Если (IsOpen() && bAsynchronous && FPlatformProcess::SupportsMultithreading())
67   Записывает в AsyncThread значение FRunnableThread::Create(this, TEXT("Simple Video"))
70 Возвращает IsOpen()
```

<a id="sym-205374"></a>

## USimpleVideoDecoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 73 · function

```
void USimpleVideoDecoder::Close()
```

AST · строки 73–87

```
75 Если (IsOpen())
77   Если (AsyncThread != nullptr)
79     Вызывает AsyncThread->Kill()
80     Записывает в AsyncThread значение nullptr
83   Вызывает Child.Reset()
85   Вызывает AsyncQueue.Empty()
```

<a id="sym-205375"></a>

## USimpleVideoDecoder::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 89 · function

```
bool USimpleVideoDecoder::SendPacket(FSimpleVideoPacket const & Packet)
```

AST · строки 89–106

```
91 Если (!IsOpen())
93   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
96 Если (IsAsync())
98   Вызывает AsyncQueue.Enqueue(Packet)
100   Возвращает true
102 Иначе
104   Возвращает this->Child->SendPacket(Packet.RawPacket)
```

<a id="sym-205376"></a>

## USimpleVideoDecoder::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 108 · function

```
bool USimpleVideoDecoder::ReceiveFrame(UTextureRenderTarget2D * Resource)
```

AST · строки 108–140

```
110 Если (!IsOpen())
112   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
115 Если (Resource == nullptr)
117   Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Decoder resource is null"))
120 Вызывает USimpleVideoHelper::ShareRenderTarget2D(Resource)
122 Объявляет — TDelegatedVideoResource<FVideoResourceRHI> WrappedResource([&Resource](TSharedPtr<FVideoResourceRHI>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FVideoDescriptor const& Descriptor) { FRHITextureDesc const& RawDesc = Resource->GetResource()->GetTexture2DRHI()->GetDesc(); /*if (RawDesc.Format != LayoutFormat) { Resource->InitCustomFormat(Layout.Extent.X, Layout.Extent.Y, LayoutFormat, false); } else */if (RawDesc.GetSize().X != Descriptor.Width || RawDesc.GetSize().Y != Descriptor.Height) { Resource->ResizeTarget(Descriptor.Width , Descriptor.Height); } //TODO-TE InOutResult = MakeShared<FVideoResourceRHI>(InDevice.ToSharedRef(), FVideoResourceRHI::FRawData{ Resource->GetResource()->GetTexture2DRHI(), nullptr, 0 }); });
139 Возвращает Child->ReceiveFrame(WrappedResource)
```

<a id="sym-205377"></a>

## USimpleVideoDecoder::ReceiveFrame::__anon3b067f7d0102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 123 · function

```
USimpleVideoDecoder::ReceiveFrame::__anon3b067f7d0102(TSharedPtr<FVideoResourceRHI>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FVideoDescriptor const& Descriptor)
```

Лямбда AST · строки 123–137

```
122 Захват лямбды — [&Resource]
124 Объявляет — FRHITextureDesc const& RawDesc = Resource->GetResource()->GetTexture2DRHI()->GetDesc();
130 Если (RawDesc.GetSize().X != Descriptor.Width || RawDesc.GetSize().Y != Descriptor.Height)
132   Вызывает Resource->ResizeTarget(Descriptor.Width , Descriptor.Height)
136 Записывает в InOutResult значение MakeShared<FVideoResourceRHI>(InDevice.ToSharedRef(), FVideoResourceRHI::FRawData{ Resource->GetResource()->GetTexture2DRHI(), nullptr, 0 })
```

<a id="sym-205378"></a>

## USimpleVideoDecoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Decoders/SimpleVideoDecoder.cpp, строка 142 · function

```
ESimpleVideoCodec USimpleVideoDecoder::GetCodec() const
```

AST · строки 142–150

```
144 Если (IsOpen())
146   Возвращает USimpleVideoHelper::GuessCodec(Child->GetInstance().ToSharedRef())
149 Возвращает ESimpleVideoCodec::H264
```

<a id="sym-205379"></a>

## USimpleVideoEncoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 18 · function

```
uint32 USimpleVideoEncoder::Run()
```

AST · строки 18–32

```
20 Цикл с условием — while (IsOpen() && IsAsync())
22   Объявляет — FAsyncFrame Frame;
23   Если (AsyncQueue.Dequeue(Frame))
25     Вызывает this->Child->SendFrame(Frame.Resource, Frame.Timestamp, Frame.bForceKeyframe)
27     Вызывает AsyncPool.Enqueue(Frame.Resource)
31 Возвращает 0
```

<a id="sym-205380"></a>

## USimpleVideoEncoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 34 · function

```
void USimpleVideoEncoder::Exit()
```

AST · строки 34–40

```
36 Записывает в AsyncThread значение nullptr
38 Вызывает AsyncQueue.Empty()
39 Вызывает AsyncPool.Empty()
```

<a id="sym-205381"></a>

## USimpleVideoEncoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 42 · function

```
bool USimpleVideoEncoder::IsAsync() const
```

Результат определяет оператор != для левого операнда AsyncThread и правого операнда nullptr.

AST · строки 42–45

```
44 Возвращает AsyncThread != nullptr
```

<a id="sym-205382"></a>

## USimpleVideoEncoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 47 · function

```
bool USimpleVideoEncoder::IsOpen() const
```

AST · строки 47–50

```
49 Возвращает Child.IsValid() && Child->IsOpen()
```

<a id="sym-205383"></a>

## USimpleVideoEncoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 52 · function

```
bool USimpleVideoEncoder::Open(ESimpleVideoCodec Codec,FSimpleVideoEncoderConfig Config,bool bAsynchronous)
```

AST · строки 52–87

```
54 Если (IsOpen())
56   Возвращает false
59 Выбор ветви — switch (Codec)
61   Ветка ESimpleVideoCodec::H264
63     Объявляет — FVideoEncoderConfigH264 AVConfig;
64     Вызывает FAVExtension::TransformConfig<FVideoEncoderConfigH264, FVideoEncoderConfig>(AVConfig, Config)
66     Записывает в Child значение FVideoEncoder::Create<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), AVConfig)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка ESimpleVideoCodec::H265
72     Объявляет — FVideoEncoderConfigH265 AVConfig;
73     Вызывает FAVExtension::TransformConfig<FVideoEncoderConfigH265, FVideoEncoderConfig>(AVConfig, Config)
75     Записывает в Child значение FVideoEncoder::Create<FVideoResourceRHI>(FAVDevice::GetHardwareDevice(), AVConfig)
78     Выходит из ближайшего цикла или switch — break;
81 Если (IsOpen() && bAsynchronous && FPlatformProcess::SupportsMultithreading())
83   Записывает в AsyncThread значение FRunnableThread::Create(this, TEXT("Simple Video"))
86 Возвращает IsOpen()
```

<a id="sym-205384"></a>

## USimpleVideoEncoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 89 · function

```
void USimpleVideoEncoder::Close()
```

AST · строки 89–104

```
91 Если (IsOpen())
93   Если (AsyncThread != nullptr)
95     Вызывает AsyncThread->Kill()
96     Записывает в AsyncThread значение nullptr
99   Вызывает Child.Reset()
101   Вызывает AsyncQueue.Empty()
102   Вызывает AsyncPool.Empty()
```

<a id="sym-205385"></a>

## USimpleVideoEncoder::SendFrameRenderTarget

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 106 · function

```
bool USimpleVideoEncoder::SendFrameRenderTarget(UTextureRenderTarget2D * Resource,double Timestamp,bool bForceKeyframe)
```

AST · строки 106–121

```
108 Если (!IsOpen())
110   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
113 Если (Resource == nullptr)
115   Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Encoder resource is null"))
118 Вызывает USimpleVideoHelper::ShareRenderTarget2D(Resource)
120 Возвращает SendFrame(Resource->GetResource()->GetTexture2DRHI(), Timestamp, bForceKeyframe)
```

<a id="sym-205386"></a>

## USimpleVideoEncoder::SendFrameTexture

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 123 · function

```
bool USimpleVideoEncoder::SendFrameTexture(UTexture2D * Resource,double Timestamp,bool bForceKeyframe)
```

AST · строки 123–136

```
125 Если (!IsOpen())
127   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
130 Если (Resource == nullptr)
132   Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Encoder resource is null"))
135 Возвращает SendFrame(Resource->GetResource()->GetTexture2DRHI(), Timestamp, bForceKeyframe)
```

<a id="sym-205387"></a>

## USimpleVideoEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 138 · function

```
bool USimpleVideoEncoder::SendFrame(FTextureRHIRef const & Resource,double Timestamp,bool bForceKeyframe)
```

AST · строки 138–179

```
140 Если (!IsOpen())
142   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
145 Если (IsAsync())
147   Объявляет — FAVLayout const ResourceLayout = FVideoResourceRHI::GetLayoutFrom(Child->GetDevice().ToSharedRef(), Resource);
148   Объявляет — FVideoDescriptor const ResourceDescriptor = FVideoResourceRHI::GetDescriptorFrom(Child->GetDevice().ToSharedRef(), Resource);
150   Объявляет — TSharedPtr<FVideoResourceRHI> ResourceRHI = nullptr;
151   Цикл с условием — while (!ResourceRHI.IsValid() && AsyncPool.Dequeue(ResourceRHI))
153     Если (ResourceRHI->GetLayout() != ResourceLayout || ResourceRHI->GetDescriptor() != ResourceDescriptor)
155       Вызывает ResourceRHI.Reset()
159   Если (!ResourceRHI.IsValid())
161     Записывает в ResourceRHI значение FVideoResourceRHI::Create(Child->GetDevice().ToSharedRef(), ResourceDescriptor)
164   Вызывает ResourceRHI->CopyFrom(Resource)
166   Вызывает AsyncQueue.Enqueue(FAsyncFrame(ResourceRHI, Timestamp * 1000, bForceKeyframe))
168   Возвращает true
170 Иначе
173   Объявляет — TSharedPtr<FVideoResourceRHI> const ResourceRHI = MakeShared<FVideoResourceRHI>( Child->GetDevice().ToSharedRef(), FVideoResourceRHI::FRawData{ Resource, nullptr, 0 });
177   Возвращает this->Child->SendFrame(ResourceRHI, Timestamp * 1000, bForceKeyframe)
```

<a id="sym-205388"></a>

## USimpleVideoEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 181 · function

```
bool USimpleVideoEncoder::ReceivePacket(FSimpleVideoPacket & OutPacket)
```

AST · строки 181–189

```
183 Если (!IsOpen())
185   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
188 Возвращает Child->ReceivePacket(OutPacket.RawPacket)
```

<a id="sym-205389"></a>

## USimpleVideoEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 191 · function

```
void USimpleVideoEncoder::ReceivePackets(TArray<FSimpleVideoPacket> & OutPackets)
```

AST · строки 191–204

```
193 Если (IsOpen())
195   Объявляет — TArray<FVideoPacket> Packets;
196   Вызывает Child->ReceivePackets(Packets)
198   Вызывает OutPackets.Reserve(Packets.Num())
199   Цикл — for (int i = 0; i < Packets.Num(); ++i)
201     Записывает в OutPackets.AddDefaulted_GetRef().RawPacket значение Packets[i]
```

<a id="sym-205390"></a>

## USimpleVideoEncoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 206 · function

```
ESimpleVideoCodec USimpleVideoEncoder::GetCodec() const
```

AST · строки 206–214

```
208 Если (IsOpen())
210   Возвращает USimpleVideoHelper::GuessCodec(Child->GetInstance().ToSharedRef())
213 Возвращает ESimpleVideoCodec::H264
```

<a id="sym-205391"></a>

## USimpleVideoEncoder::GetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 216 · function

```
FSimpleVideoEncoderConfig USimpleVideoEncoder::GetConfig() const
```

AST · строки 216–224

```
218 Если (IsOpen())
220   Возвращает Child->GetMinimalConfig()
223 Возвращает FSimpleVideoEncoderConfig()
```

<a id="sym-205392"></a>

## USimpleVideoEncoder::SetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Encoders/SimpleVideoEncoder.cpp, строка 226 · function

```
void USimpleVideoEncoder::SetConfig(FSimpleVideoEncoderConfig NewConfig)
```

AST · строки 226–232

```
228 Если (IsOpen())
230   Вызывает Child->SetMinimalConfig(NewConfig)
```

<a id="sym-205393"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 33 · prototype

```
REGISTER_TYPEID(FVideoContextRHI)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205394"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 34 · prototype

```
REGISTER_TYPEID(FVideoResourceRHI)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205395"></a>

## FVideoResourceRHI::GetLayoutFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 43 · function

```
FAVLayout FVideoResourceRHI::GetLayoutFrom(TSharedRef<FAVDevice> const & Device,FTextureRHIRef const & Raw)
```

AST · строки 43–127

```
45 Выбор ветви — switch (GDynamicRHI->GetInterfaceType())
47   Ветка препроцессора — #if AVCODECS_USE_VULKAN
48     Ветка ERHIInterfaceType::Vulkan
50       Объявляет — FRHITextureDesc const& Desc = Raw->GetDesc();
51       Объявляет — EPixelFormat const PixelFormat = Raw->GetDesc().Format;
52       Объявляет — uint32 const BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
53       Объявляет — uint32 NumBlocksX = (Desc.Extent.X + BlockSizeX - 1) / BlockSizeX;
55       Если (PixelFormat == PF_PVRTC2 || PixelFormat == PF_PVRTC4)
58         Записывает в NumBlocksX значение FMath::Max<uint32>(NumBlocksX, 2)
61       Объявляет — uint32 const BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
63       Объявляет — FVulkanRHIAllocationInfo const TextureAllocationInfo = GetIVulkanDynamicRHI()->RHIGetAllocationInfo(Raw.GetReference());
65       Возвращает FAVLayout(NumBlocksX * BlockBytes, TextureAllocationInfo.Offset, TextureAllocationInfo.Size)
69   Ветка препроцессора — #if AVCODECS_USE_D3D
70     Ветка ERHIInterfaceType::D3D11
73       Объявляет — int64 const Size = GetID3D11DynamicRHI()->RHIGetResourceMemorySize(Raw);
75       Объявляет — uint32 const BlockSizeX = GPixelFormats[Raw->GetFormat()].BlockSizeX;
76       Объявляет — uint32 const BlockBytes = GPixelFormats[Raw->GetFormat()].BlockBytes;
77       Объявляет — uint32 const NumBlocksX = (Raw->GetSizeX() + BlockSizeX - 1) / BlockSizeX;
80       Возвращает FAVLayout(NumBlocksX * BlockBytes, 0, Size)
83     Ветка ERHIInterfaceType::D3D12
85       Объявляет — TRefCountPtr<ID3D12Device4> AdvancedDevice;
87       Объявляет — HRESULT const Result = Device->GetContext<FVideoContextD3D12>()->Device->QueryInterface(AdvancedDevice.GetInitReference());
88       Если (FAILED(Result))
90         Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("D3D12 version is outdated"), TEXT("D3D12"), Result)
92         Выходит из ближайшего цикла или switch — break;
95       Объявляет — D3D12_RESOURCE_DESC const& RawDesc = GetID3D12DynamicRHI()->RHIGetResource(Raw)->GetDesc();
96       Объявляет — D3D12_RESOURCE_ALLOCATION_INFO1 RawInfo;
98       Вызывает AdvancedDevice->GetResourceAllocationInfo1(0, 1, &RawDesc, &RawInfo)
100       Объявляет — uint32 const BlockSizeX = GPixelFormats[Raw->GetFormat()].BlockSizeX;
101       Объявляет — uint32 const BlockBytes = GPixelFormats[Raw->GetFormat()].BlockBytes;
102       Объявляет — uint32 const NumBlocksX = (Raw->GetSizeX() + BlockSizeX - 1) / BlockSizeX;
104       Возвращает FAVLayout(Align(NumBlocksX * BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT), RawInfo.Offset, RawInfo.SizeInBytes)
108   Ветка препроцессора — #if AVCODECS_USE_METAL
109     Ветка ERHIInterfaceType::Metal
111       Объявляет — uint32 const Size = GDynamicRHI->RHIComputeMemorySize(Raw);
113       Объявляет — uint32 const BlockSizeX = GPixelFormats[Raw->GetFormat()].BlockSizeX;
114       Объявляет — uint32 const BlockBytes = GPixelFormats[Raw->GetFormat()].BlockBytes;
115       Объявляет — uint32 const NumBlocksX = (Raw->GetSizeX() + BlockSizeX - 1) / BlockSizeX;
118       Возвращает FAVLayout(NumBlocksX * BlockBytes, 0, Size)
122   Ветка default
123     Выходит из ближайшего цикла или switch — break;
126 Возвращает FAVLayout()
```

<a id="sym-205396"></a>

## FVideoResourceRHI::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 129 · function

```
FVideoDescriptor FVideoResourceRHI::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,FTextureRHIRef const & Raw)
```

AST · строки 129–133

```
131 Объявляет — FRHITextureDesc const& RawDesc = Raw->GetDesc();
132 Возвращает FVideoDescriptor(static_cast<EVideoFormat>(RawDesc.Format), RawDesc.Extent.X, RawDesc.Extent.Y)
```

<a id="sym-205397"></a>

## FVideoResourceRHI::Create

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 135 · function

```
TSharedPtr<FVideoResourceRHI> FVideoResourceRHI::Create(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor,ETextureCreateFlags AdditionalFlags,bool bIsSRGB)
```

AST · строки 135–237

```
137 Если (Device->HasContext<FVideoContextRHI>())
139   Объявляет — FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("AVCodecs Resource"), Descriptor.Width, Descriptor.Height, static_cast<EPixelFormat>(Descriptor.Format));
141   Вызывает TextureDesc.SetClearValue(FClearValueBinding::None)
142   Ветка препроцессора — #if AVCODECS_USE_METAL
143     Вызывает TextureDesc.SetFlags(ETextureCreateFlags::CPUReadback)
144     Вызывает TextureDesc.SetInitialState(ERHIAccess::CPURead)
145     Ветка препроцессора — #else
146       Вызывает TextureDesc.SetFlags(ETextureCreateFlags::RenderTargetable)
147       Вызывает TextureDesc.SetInitialState(ERHIAccess::Present)
150   Вызывает TextureDesc.SetNumMips(1)
152   Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
154     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::External)
156   Иначе
158     Вызывает TextureDesc.AddFlags(ETextureCreateFlags::Shared)
161   Вызывает TextureDesc.AddFlags(AdditionalFlags)
163   Если (Descriptor.BulkData)
165     Вызывает TextureDesc.SetInitActionBulkData(Descriptor.BulkData)
169   Выбор ветви — switch (Descriptor.Format)
172     Ветка EVideoFormat::NV12
173       Записывает в TextureDesc.Format значение EPixelFormat::PF_R8
174       Обновляет TextureDesc.Extent.Y операцией *= с 1.5
175       Записывает в Descriptor.RawDescriptor значение new FVideoDescriptor(EVideoFormat::R8, TextureDesc.Extent.X, TextureDesc.Extent.Y)
176       Выходит из ближайшего цикла или switch — break;
177     Ветка EVideoFormat::P010
178       Записывает в TextureDesc.Format значение EPixelFormat::PF_G16
179       Обновляет TextureDesc.Extent.Y операцией *= с 1.5
180       Записывает в Descriptor.RawDescriptor значение new FVideoDescriptor(EVideoFormat::G16, TextureDesc.Extent.X, TextureDesc.Extent.Y)
181       Выходит из ближайшего цикла или switch — break;
183     Ветка EVideoFormat::YUV444
184       Записывает в TextureDesc.Format значение EPixelFormat::PF_R8
185       Обновляет TextureDesc.Extent.X операцией *= с 3
186       Записывает в Descriptor.RawDescriptor значение new FVideoDescriptor(EVideoFormat::R8, TextureDesc.Extent.X, TextureDesc.Extent.Y)
187       Выходит из ближайшего цикла или switch — break;
188     Ветка EVideoFormat::YUV444_16
189       Записывает в TextureDesc.Format значение EPixelFormat::PF_G16
190       Обновляет TextureDesc.Extent.X операцией *= с 3
191       Записывает в Descriptor.RawDescriptor значение new FVideoDescriptor(EVideoFormat::G16, TextureDesc.Extent.X, TextureDesc.Extent.Y)
192       Выходит из ближайшего цикла или switch — break;
193     Ветка EVideoFormat::BGRA
194       Записывает в TextureDesc.Format значение EPixelFormat::PF_B8G8R8A8
195       Записывает в Descriptor.RawDescriptor значение new FVideoDescriptor(EVideoFormat::BGRA, TextureDesc.Extent.X, TextureDesc.Extent.Y)
198       Если (bIsSRGB)
200         Вызывает TextureDesc.AddFlags(ETextureCreateFlags::SRGB)
202       Выходит из ближайшего цикла или switch — break;
203     Ветка default
204       Выходит из ближайшего цикла или switch — break;
209   Объявляет — FTextureRHIRef Texture;
210   Если (IsInRenderingThread())
212     Записывает в Texture значение FRHICommandListImmediate::Get().CreateTexture(TextureDesc)
214   Иначе
219     Объявляет — FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence("CreateVideoResourceRHI");
221     Вызывает ENQUEUE_RENDER_COMMAND(CreateTexture) ([&Texture, TextureDesc, Fence](FRHICommandListImmediate& RHICmdList) { Texture = RHICmdList.CreateTexture(TextureDesc); RHICmdList.WriteGPUFence(Fence); })
227     Цикл с условием — while (!Fence->Poll())
228       Объявляет — constexpr float SleepTimeSeconds = 50 * 1E-6f;
229       Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
233   Возвращает MakeShareable(new FVideoResourceRHI(Device.ToSharedRef(), { Texture, nullptr, 0 }, Descriptor))
236 Возвращает nullptr
```

<a id="sym-205398"></a>

## FVideoResourceRHI::Create::__anon7e094c3a0102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 222 · function

```
FVideoResourceRHI::Create::__anon7e094c3a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 222–225

```
222 Захват лямбды — [&Texture, TextureDesc, Fence]
223 Записывает в Texture значение RHICmdList.CreateTexture(TextureDesc)
224 Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-205399"></a>

## FVideoResourceRHI::FVideoResourceRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 239 · function

```
FVideoResourceRHI::FVideoResourceRHI(TSharedRef<FAVDevice> const & Device,FRawData const & Raw,FVideoDescriptor const & OverrideDescriptor)
```

AST · строки 239–254

```
240 Инициализирует — : TVideoResource(Device, GetLayoutFrom(Device, Raw.Texture), OverrideDescriptor) , Raw(Raw)
243 Ветка препроцессора — #if AVCODECS_USE_D3D
244   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
247     Если (!this->Raw.Fence.IsValid())
249       Вызывает Device->GetContext<FVideoContextD3D12>()->Device->CreateFence(0, D3D12_FENCE_FLAG_SHARED, IID_PPV_ARGS(this->Raw.Fence.GetInitReference()))
```

<a id="sym-205400"></a>

## FVideoResourceRHI::FVideoResourceRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 256 · function

```
FVideoResourceRHI::FVideoResourceRHI(TSharedRef<FAVDevice> const & Device,FRawData const & Raw)
```

AST · строки 256–259

```
257 Инициализирует — : FVideoResourceRHI(Device, Raw, GetDescriptorFrom(Device, Raw.Texture))
258 Пустое тело функции.
```

<a id="sym-205401"></a>

## FVideoResourceRHI::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 261 · function

```
FAVResult FVideoResourceRHI::Validate() const
```

AST · строки 261–275

```
263 Если (!Raw.Texture.IsValid())
265   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("RHI"))
268 Объявляет — FRHITextureDesc const& RawDesc = Raw.Texture->GetDesc();
269 Если (RawDesc.Format == GetFormat() || RawDesc.GetSize().X != GetWidth() || RawDesc.GetSize().Y != GetHeight())
271   Возвращает FAVResult(EAVResult::WarningInvalidState, TEXT("Raw resource differs from wrapper"), TEXT("RHI"))
274 Возвращает EAVResult::Success
```

<a id="sym-205402"></a>

## FVideoResourceRHI::Lock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 277 · function

```
void FVideoResourceRHI::Lock()
```

Передаёт управление TVideoResource::Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает TVideoResource::Lock()
```

<a id="sym-205403"></a>

## FVideoResourceRHI::LockScope

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 282 · function

```
FScopeLock FVideoResourceRHI::LockScope()
```

Возвращает результат TVideoResource::LockScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает TVideoResource::LockScope()
```

<a id="sym-205404"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 287 · function

```
void FVideoResourceRHI::CopyFrom(TArrayView64<uint8> const & From)
```

AST · строки 287–295

```
289 Вызывает ENQUEUE_RENDER_COMMAND(WriteRHITextureData) ([this, &From](FRHICommandListImmediate& RHICmdList) { // TODO (aidan.possemiers) probably need a transition here to do the update FUpdateTextureRegion2D UpdateRegion = FUpdateTextureRegion2D(0, 0, 0, 0, this->GetRawDescriptor().Width, this->GetRawDescriptor().Height); RHICmdList.UpdateTexture2D(this->GetRaw().Texture, 0, UpdateRegion, this->GetRawDescriptor().Width, From.GetData()); })
```

<a id="sym-205405"></a>

## FVideoResourceRHI::CopyFrom::__anon7e094c3a0202

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 290 · function

```
FVideoResourceRHI::CopyFrom::__anon7e094c3a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 290–294

```
290 Захват лямбды — [this, &From]
292 Объявляет — FUpdateTextureRegion2D UpdateRegion = FUpdateTextureRegion2D(0, 0, 0, 0, this->GetRawDescriptor().Width, this->GetRawDescriptor().Height);
293 Вызывает RHICmdList.UpdateTexture2D(this->GetRaw().Texture, 0, UpdateRegion, this->GetRawDescriptor().Width, From.GetData())
```

<a id="sym-205406"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 297 · function

```
void FVideoResourceRHI::CopyFrom(TArrayView<uint8> const & From)
```

AST · строки 297–300

```
299 Вызывает this->CopyFrom(TArrayView64<uint8>(const_cast<uint8*>(From.GetData()), From.Num()))
```

<a id="sym-205407"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 302 · function

```
void FVideoResourceRHI::CopyFrom(TArray64<uint8> const & From)
```

AST · строки 302–305

```
304 Вызывает this->CopyFrom(TArrayView64<uint8>(const_cast<uint8*>(From.GetData()), From.Num()))
```

<a id="sym-205408"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 307 · function

```
void FVideoResourceRHI::CopyFrom(TArray<uint8> const & From)
```

AST · строки 307–310

```
309 Вызывает this->CopyFrom(TArrayView64<uint8>(const_cast<uint8*>(From.GetData()), From.Num()))
```

<a id="sym-205409"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 312 · function

```
void FVideoResourceRHI::CopyFrom(FTextureRHIRef const & From)
```

AST · строки 312–323

```
314 Вызывает ENQUEUE_RENDER_COMMAND(CopyRHITextureData) ([this, &From](FRHICommandListImmediate& RHICmdList) { RHICmdList.Transition(FRHITransitionInfo(From, ERHIAccess::Unknown, ERHIAccess::CopySrc)); RHICmdList.Transition(FRHITransitionInfo(this->GetRaw().Texture, ERHIAccess::Unknown, ERHIAccess::CopyDest)); RHICmdList.CopyTexture(From, this->GetRaw().Texture, FRHICopyTextureInfo()); RHICmdList.Transition(FRHITransitionInfo(From, ERHIAccess::CopySrc, ERHIAccess::Present)); })
```

<a id="sym-205410"></a>

## FVideoResourceRHI::CopyFrom::__anon7e094c3a0302

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 315 · function

```
FVideoResourceRHI::CopyFrom::__anon7e094c3a0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 315–322

```
315 Захват лямбды — [this, &From]
316 Вызывает RHICmdList.Transition(FRHITransitionInfo(From, ERHIAccess::Unknown, ERHIAccess::CopySrc))
317 Вызывает RHICmdList.Transition(FRHITransitionInfo(this->GetRaw().Texture, ERHIAccess::Unknown, ERHIAccess::CopyDest))
319 Вызывает RHICmdList.CopyTexture(From, this->GetRaw().Texture, FRHICopyTextureInfo())
321 Вызывает RHICmdList.Transition(FRHITransitionInfo(From, ERHIAccess::CopySrc, ERHIAccess::Present))
```

<a id="sym-205411"></a>

## FResolvableVideoResourceRHI::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 325 · function

```
TSharedPtr<FVideoResourceRHI> FResolvableVideoResourceRHI::TryResolve(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor)
```

Возвращает результат FVideoResourceRHI::Create с аргументами Device, Descriptor, AdditionalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает FVideoResourceRHI::Create(Device, Descriptor, AdditionalFlags)
```

<a id="sym-205412"></a>

## FVideoResourceRHI::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 330 · function

```
TSharedPtr<FVideoResourceRHI> FVideoResourceRHI::TransformResource(FVideoDescriptor const & OutDescriptor)
```

AST · строки 330–411

```
332 Объявляет — TSharedPtr<FVideoResourceRHI> OutResource;
334 Если (Raw.Texture.IsValid())
336   Записывает в OutResource значение FVideoResourceRHI::Create(GetDevice(), OutDescriptor)
338   Если (GetDescriptor() == OutResource->GetDescriptor())
340     Вызывает OutResource->CopyFrom(Raw.Texture)
342   Иначе
345     Если (GetFormat() == EVideoFormat::NV12 && OutResource->GetFormat() == EVideoFormat::BGRA)
347       Вызывает ENQUEUE_RENDER_COMMAND(TransformNV12toRGBA) ([Source = GetRaw().Texture, Dest = OutResource->GetRaw().Texture](FRHICommandListImmediate& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, FVideoResourceRHI_NV12toBGRA); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.Transition(FRHITransitionInfo(Dest, ERHIAccess::Unknown, ERHIAccess::RTV)); FIntPoint OutputDim(Dest->GetDesc().Extent.X, Dest->GetDesc().Extent.Y); RHICmdList.Transition(FRHITransitionInfo(Source, ERHIAccess::Unknown, ERHIAccess::RTV)); FRHIRenderPassInfo RPInfo(Dest, ERenderTargetActions::DontLoad_Store); RHICmdList.BeginRenderPass(RPInfo, TEXT("TransformVideoResource")); { RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; // configure media shaders auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GMediaVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); // TODO (aidan.possemiers) do we need get the not scaled version of this matrix FMatrix PreMtx = FMatrix::Identity; PreMtx.M[0][3] = -MediaShaders::YUVOffset8bits.X; PreMtx.M[1][3] = -MediaShaders::YUVOffset8bits.Y; PreMtx.M[2][3] = -MediaShaders::YUVOffset8bits.Z; auto YUVToRGBMatrix = FMatrix44f(MediaShaders::YuvToRgbRec709Scaled * PreMtx); TShaderMapRef<FNV12ConvertAsBytesPS> ConvertShader(ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = ConvertShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, ConvertShader, Source, OutputDim, YUVToRGBMatrix, UE::Color::EEncoding::sRGB, FMatrix44f::Identity, false); // draw full size quad into render target FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList); RHICmdList.SetStreamSource(0, VertexBuffer, 0); // set viewport to RT size RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f); RHICmdList.DrawPrimitive(0, 2, 1); } RHICmdList.EndRenderPass(); RHICmdList.Transition(FRHITransitionInfo(Dest, ERHIAccess::RTV, ERHIAccess::SRVGraphics)); })
403     Иначе
405       Вызывает unimplemented()
410 Возвращает OutResource
```

<a id="sym-205413"></a>

## FVideoResourceRHI::TransformResource::__anon7e094c3a0402

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 348 · function

```
FVideoResourceRHI::TransformResource::__anon7e094c3a0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 348–401

```
348 Захват лямбды — [Source = GetRaw().Texture, Dest = OutResource->GetRaw().Texture]
350 Вызывает SCOPED_DRAW_EVENT(RHICmdList, FVideoResourceRHI_NV12toBGRA)
352 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
353 Вызывает RHICmdList.Transition(FRHITransitionInfo(Dest, ERHIAccess::Unknown, ERHIAccess::RTV))
355 Объявляет — FIntPoint OutputDim(Dest->GetDesc().Extent.X, Dest->GetDesc().Extent.Y);
357 Вызывает RHICmdList.Transition(FRHITransitionInfo(Source, ERHIAccess::Unknown, ERHIAccess::RTV))
359 Объявляет — FRHIRenderPassInfo RPInfo(Dest, ERenderTargetActions::DontLoad_Store);
360 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("TransformVideoResource"))
362 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
363 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
365 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
366 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
367 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
368 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
371 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
372 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
374 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
375 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
378 Объявляет — FMatrix PreMtx = FMatrix::Identity;
379 Записывает в PreMtx.M[0][3] значение -MediaShaders::YUVOffset8bits.X
380 Записывает в PreMtx.M[1][3] значение -MediaShaders::YUVOffset8bits.Y
381 Записывает в PreMtx.M[2][3] значение -MediaShaders::YUVOffset8bits.Z
382 Объявляет — auto YUVToRGBMatrix = FMatrix44f(MediaShaders::YuvToRgbRec709Scaled * PreMtx);
384 Объявляет — TShaderMapRef<FNV12ConvertAsBytesPS> ConvertShader(ShaderMap);
385 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
386 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
387 Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, Source, OutputDim, YUVToRGBMatrix, UE::Color::EEncoding::sRGB, FMatrix44f::Identity, false)
390 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
391 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
393 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
395 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
397 Вызывает RHICmdList.EndRenderPass()
399 Вызывает RHICmdList.Transition(FRHITransitionInfo(Dest, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
```

<a id="sym-205414"></a>

## FVideoResourceRHI::TransformResourceTo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 413 · function

```
void FVideoResourceRHI::TransformResourceTo(FRHICommandListImmediate & RHICmdList,FTextureRHIRef Target,FVideoDescriptor const & OutDescriptor)
```

AST · строки 413–475

```
415 Если (Raw.Texture.IsValid())
417   Если (GetFormat() == EVideoFormat::NV12 && Target->GetDesc().Format == EVideoFormat::BGRA)
419     Вызывает SCOPED_DRAW_EVENT(RHICmdList, FVideoResourceRHI_NV12toBGRA)
421     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
422     Вызывает RHICmdList.Transition(FRHITransitionInfo(Target, ERHIAccess::Unknown, ERHIAccess::RTV))
424     Объявляет — FIntPoint OutputDim(Target->GetDesc().Extent.X, Target->GetDesc().Extent.Y);
426     Вызывает RHICmdList.Transition(FRHITransitionInfo(Raw.Texture, ERHIAccess::Unknown, ERHIAccess::RTV))
428     Объявляет — FRHIRenderPassInfo RPInfo(Target, ERenderTargetActions::DontLoad_Store);
429     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("TransformVideoResource"))
431     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
432     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
434     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
435     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
436     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
437     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
440     Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
441     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
443     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
444     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
447     Объявляет — FMatrix PreMtx = FMatrix::Identity;
448     Записывает в PreMtx.M[0][3] значение -MediaShaders::YUVOffset8bits.X
449     Записывает в PreMtx.M[1][3] значение -MediaShaders::YUVOffset8bits.Y
450     Записывает в PreMtx.M[2][3] значение -MediaShaders::YUVOffset8bits.Z
451     Объявляет — auto YUVToRGBMatrix = FMatrix44f(MediaShaders::YuvToRgbRec709Scaled * PreMtx);
453     Объявляет — TShaderMapRef<FNV12ConvertAsBytesPS> ConvertShader(ShaderMap);
454     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
455     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
456     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, Raw.Texture, OutputDim, YUVToRGBMatrix, UE::Color::EEncoding::sRGB, FMatrix44f::Identity, false)
459     Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
460     Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
462     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)OutputDim.X, (float)OutputDim.Y, 1.0f)
464     Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
466     Вызывает RHICmdList.EndRenderPass()
468     Вызывает RHICmdList.Transition(FRHITransitionInfo(Target, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
470   Иначе
472     Вызывает unimplemented()
```

<a id="sym-205415"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 478 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceRHI> & OutResource,TSharedPtr<FVideoResourceCPU> const & InResource)
```

AST · строки 478–498

```
480 Если (InResource.IsValid())
482   Если (InResource->GetDevice()->HasContext<FVideoContextCPU>())
484     Если (!OutResource.IsValid())
486       Записывает в OutResource значение FVideoResourceRHI::Create(InResource->GetDevice(), InResource->GetDescriptor())
489     Вызывает OutResource->CopyFrom(TArrayView<uint8>(InResource->GetRaw().Get(), InResource->GetSize()))
491     Возвращает OutResource->Validate()
494   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No CPU context found"), TEXT("RHI"))
497 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("RHI"))
```

<a id="sym-205416"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 503 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceD3D11> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

AST · строки 503–529

```
505 Если (InResource.IsValid())
507   Если (InResource->GetDevice()->HasContext<FVideoContextD3D11>())
509     Объявляет — TRefCountPtr<ID3D11Texture2D> InResourceRaw = nullptr;
511     Объявляет — HRESULT const Result = GetID3D11DynamicRHI()->RHIGetResource(InResource->GetRaw().Texture)->QueryInterface(InResourceRaw.GetInitReference());
512     Если (FAILED(Result))
514       Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Raw resource is not a 2D texture"), TEXT("D3D11"), Result)
517     Записывает в OutResource значение MakeShared<FVideoResourceD3D11>( InResource->GetDevice(), InResourceRaw, InResource->GetLayout())
522     Возвращает OutResource->Validate()
525   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No D3D11 context found"), TEXT("RHI"))
528 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("RHI"))
```

<a id="sym-205417"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 532 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceD3D12> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

AST · строки 532–559

```
534 Если (InResource.IsValid())
536   Если (InResource->GetDevice()->HasContext<FVideoContextD3D12>())
538     Записывает в OutResource значение MakeShareable( new FVideoResourceD3D12( InResource->GetDevice(), { GetID3D12DynamicRHI()->RHIGetResource(InResource->GetRaw().Texture), nullptr, nullptr, // GetID3D12DynamicRHI()->RHIGetHeap(InResource->GetRaw().Texture), nullptr, InResource->GetRaw().Fence, nullptr, 0 }, InResource->GetLayout(), InResource->GetDescriptor()))
552     Возвращает OutResource->Validate()
555   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No D3D12 context found"), TEXT("RHI"))
558 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("RHI"))
```

<a id="sym-205418"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 565 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceVulkan> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

AST · строки 565–584

```
567 Если (InResource.IsValid())
569   Если (InResource->GetDevice()->HasContext<FVideoContextVulkan>())
571     Записывает в OutResource значение MakeShared<FVideoResourceVulkan>( InResource->GetDevice(), GetIVulkanDynamicRHI()->RHIGetAllocationInfo(InResource->GetRaw().Texture.GetReference()).Handle, InResource->GetLayout(), InResource->GetDescriptor())
577     Возвращает OutResource->Validate()
580   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No Vulkan context found"), TEXT("RHI"))
583 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("RHI"))
```

<a id="sym-205419"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/Resources/VideoResourceRHI.cpp, строка 589 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceMetal> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

AST · строки 589–621

```
591 Если (InResource.IsValid())
593   Если (InResource->GetDevice()->HasContext<FVideoContextMetal>())
595     Объявляет — FTextureRHIRef InResourceTexture = InResource->GetRaw().Texture;
596     Если (bool(InResourceTexture->GetDesc().Flags & TexCreate_CPUReadback))
598       Записывает в OutResource значение MakeShared<FVideoResourceMetal>(InResource->GetDevice(), static_cast<MTL::Texture*>(InResource->GetRaw().Texture->GetNativeResource()), InResource->GetLayout())
602       Возвращает OutResource->Validate()
604     Иначе
606       Объявляет — static bool bLogWarning = true;
607       Если (bLogWarning)
609         Записывает в bLogWarning значение false
610         Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Unable to transform video resource! Metal RHI requires FVideoResourceRHI textures be created with the ETextureCreateFlags::CPUReadback flag"), TEXT("RHI"))
613       Возвращает EAVResult::Error
617   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No Metal context found"), TEXT("RHI"))
620 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("RHI"))
```

<a id="sym-205420"></a>

## USimpleVideoHelper::GuessCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/SimpleVideo.cpp, строка 16 · function

```
ESimpleVideoCodec USimpleVideoHelper::GuessCodec(TSharedRef<FAVInstance> const & Instance)
```

AST · строки 16–28

```
18 Если (Instance->Has<FVideoEncoderConfigH264>() || Instance->Has<FVideoDecoderConfigH264>())
20   Возвращает ESimpleVideoCodec::H264
22 Иначе
22   Если (Instance->Has<FVideoEncoderConfigH265>() || Instance->Has<FVideoDecoderConfigH265>())
24     Возвращает ESimpleVideoCodec::H265
27 Возвращает ESimpleVideoCodec::H264
```

<a id="sym-205421"></a>

## USimpleVideoHelper::ShareRenderTarget2D

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Private/Video/SimpleVideo.cpp, строка 30 · function

```
void USimpleVideoHelper::ShareRenderTarget2D(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 30–40

```
32 Если (RenderTarget != nullptr && !RenderTarget->bGPUSharedFlag)
34   Записывает в RenderTarget->bGPUSharedFlag значение true
35   Вызывает RenderTarget->UpdateResource()
36   Вызывает RenderTarget->UpdateResourceImmediate()
38   Вызывает FlushRenderingCommands()
```

<a id="sym-205422"></a>

## FSimpleAudioEncoderConfig::FSimpleAudioEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 33 · function

```
FSimpleAudioEncoderConfig::FSimpleAudioEncoderConfig(ESimpleAVPreset Preset=ESimpleAVPreset::Default)
```

AST · строки 33–36

```
34 Инициализирует — : FSimpleAudioEncoderConfig(FAudioEncoderConfig(USimpleAudioHelper::ConvertPreset(Preset)))
35 Пустое тело функции.
```

<a id="sym-205423"></a>

## FSimpleAudioEncoderConfig::FSimpleAudioEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 38 · function

```
FSimpleAudioEncoderConfig::FSimpleAudioEncoderConfig(FAudioEncoderConfig const & From)
```

AST · строки 38–43

```
39 Инициализирует — : Bitrate(From.Bitrate) , Samplerate(From.Samplerate) , NumChannels(From.NumChannels)
42 Пустое тело функции.
```

<a id="sym-205424"></a>

## FSimpleAudioEncoderConfig::operator FAudioEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 45 · function

```
FSimpleAudioEncoderConfig::operator FAudioEncoderConfig() const
```

Границы Ctags · строки 45–53

```
47 Объявляет — FAudioEncoderConfig Result;
48 Записывает в Result.Bitrate значение Bitrate
49 Записывает в Result.Samplerate значение Samplerate
50 Записывает в Result.NumChannels значение NumChannels
52 Возвращает Result
```

<a id="sym-205425"></a>

## USimpleAudioEncoder::FAsyncFrame::FAsyncFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 69 · prototype

```
USimpleAudioEncoder::FAsyncFrame::FAsyncFrame()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205426"></a>

## USimpleAudioEncoder::FAsyncFrame::FAsyncFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 70 · function

```
USimpleAudioEncoder::FAsyncFrame::FAsyncFrame(TSharedPtr<FAudioResourceCPU> const & Resource,uint32 Timestamp)
```

AST · строки 70–74

```
71 Инициализирует — : Resource(Resource) , Timestamp(Timestamp)
73 Пустое тело функции.
```

<a id="sym-205427"></a>

## USimpleAudioEncoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 81 · prototype

```
UE_API uint32 USimpleAudioEncoder::Run()
```

[Разбор связанной реализации](symbols-0206.md#sym-205353)

<a id="sym-205428"></a>

## USimpleAudioEncoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 82 · prototype

```
UE_API void USimpleAudioEncoder::Exit()
```

[Разбор связанной реализации](symbols-0206.md#sym-205354)

<a id="sym-205429"></a>

## USimpleAudioEncoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 86 · prototype

```
UE_API bool USimpleAudioEncoder::IsAsync() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205355)

<a id="sym-205430"></a>

## USimpleAudioEncoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 89 · prototype

```
UE_API bool USimpleAudioEncoder::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205356)

<a id="sym-205431"></a>

## USimpleAudioEncoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 92 · prototype

```
UE_API bool USimpleAudioEncoder::Open(ESimpleAudioCodec Codec,FSimpleAudioEncoderConfig Config,bool bAsynchronous)
```

[Разбор связанной реализации](symbols-0206.md#sym-205357)

<a id="sym-205432"></a>

## USimpleAudioEncoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 95 · prototype

```
UE_API void USimpleAudioEncoder::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205358)

<a id="sym-205433"></a>

## USimpleAudioEncoder::SendFrameFloat

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 98 · prototype

```
UE_API bool USimpleAudioEncoder::SendFrameFloat(TArray<float> const & Resource,double Timestamp,int32 NumSamples,float SampleDuration)
```

[Разбор связанной реализации](symbols-0206.md#sym-205359)

<a id="sym-205434"></a>

## USimpleAudioEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 100 · prototype

```
UE_API bool USimpleAudioEncoder::SendFrame(Audio::TSampleBuffer<float> const & Resource,double Timestamp)
```

[Разбор связанной реализации](symbols-0206.md#sym-205360)

<a id="sym-205435"></a>

## USimpleAudioEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 101 · prototype

```
UE_API bool USimpleAudioEncoder::SendFrame(float const * ResourceData,double Timestamp,int32 NumSamples,float SampleDuration)
```

[Разбор связанной реализации](symbols-0206.md#sym-205361)

<a id="sym-205436"></a>

## USimpleAudioEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 104 · prototype

```
UE_API bool USimpleAudioEncoder::ReceivePacket(FSimpleAudioPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205362)

<a id="sym-205437"></a>

## USimpleAudioEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 107 · prototype

```
UE_API void USimpleAudioEncoder::ReceivePackets(TArray<FSimpleAudioPacket> & OutPackets)
```

[Разбор связанной реализации](symbols-0206.md#sym-205363)

<a id="sym-205438"></a>

## USimpleAudioEncoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 112 · prototype

```
UE_API ESimpleAudioCodec USimpleAudioEncoder::GetCodec() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205364)

<a id="sym-205439"></a>

## USimpleAudioEncoder::GetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 115 · prototype

```
UE_API FSimpleAudioEncoderConfig USimpleAudioEncoder::GetConfig() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205365)

<a id="sym-205440"></a>

## USimpleAudioEncoder::SetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/Encoders/SimpleAudioEncoder.h, строка 118 · prototype

```
UE_API void USimpleAudioEncoder::SetConfig(FSimpleAudioEncoderConfig NewConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205366)

<a id="sym-205441"></a>

## USimpleAudioHelper::GuessCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Audio/SimpleAudio.h, строка 35 · prototype

```
UE_API ESimpleAudioCodec USimpleAudioHelper::GuessCodec(TSharedRef<FAVInstance> const & Instance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205367)

<a id="sym-205442"></a>

## USimpleAVHelper::ConvertPreset

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/SimpleAV.h, строка 28 · prototype

```
UE_API EAVPreset USimpleAVHelper::ConvertPreset(ESimpleAVPreset From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205368)

<a id="sym-205443"></a>

## USimpleVideoDecoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 27 · prototype

```
UE_API uint32 USimpleVideoDecoder::Run()
```

[Разбор связанной реализации](symbols-0206.md#sym-205369)

<a id="sym-205444"></a>

## USimpleVideoDecoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 28 · prototype

```
UE_API void USimpleVideoDecoder::Exit()
```

[Разбор связанной реализации](symbols-0206.md#sym-205370)

<a id="sym-205445"></a>

## USimpleVideoDecoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 32 · prototype

```
UE_API bool USimpleVideoDecoder::IsAsync() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205371)

<a id="sym-205446"></a>

## USimpleVideoDecoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 35 · prototype

```
UE_API bool USimpleVideoDecoder::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205372)

<a id="sym-205447"></a>

## USimpleVideoDecoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 38 · prototype

```
UE_API bool USimpleVideoDecoder::Open(ESimpleVideoCodec Codec,bool bAsynchronous)
```

[Разбор связанной реализации](symbols-0206.md#sym-205373)

<a id="sym-205448"></a>

## USimpleVideoDecoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 41 · prototype

```
UE_API void USimpleVideoDecoder::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205374)

<a id="sym-205449"></a>

## USimpleVideoDecoder::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 44 · prototype

```
UE_API bool USimpleVideoDecoder::SendPacket(FSimpleVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205375)

<a id="sym-205450"></a>

## USimpleVideoDecoder::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 47 · prototype

```
UE_API bool USimpleVideoDecoder::ReceiveFrame(UTextureRenderTarget2D * Resource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205376)

<a id="sym-205451"></a>

## USimpleVideoDecoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/SimpleVideoDecoder.h, строка 52 · prototype

```
UE_API ESimpleVideoCodec USimpleVideoDecoder::GetCodec() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205378)

<a id="sym-205452"></a>

## TVideoDecoderRHI::Register

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 24 · function

```
FVideoDecoder::TFactory<FVideoResourceRHI,TConfig> & TVideoDecoderRHI::Register()
```

Границы Ctags · строки 24–27

```
26 Возвращает FVideoDecoder::Register<TVideoDecoderRHI<TConfig>, FVideoResourceRHI, TConfig>()
```

<a id="sym-205453"></a>

## TVideoDecoderRHI::TVideoDecoderRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 31 · prototype

```
TVideoDecoderRHI::TVideoDecoderRHI()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205454"></a>

## TVideoDecoderRHI::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 33 · function

```
bool TVideoDecoderRHI::IsOpen() const
```

AST · строки 33–36

```
35 Возвращает Child.IsValid() && Child->IsOpen()
```

<a id="sym-205455"></a>

## TVideoDecoderRHI::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 38 · function

```
FAVResult TVideoDecoderRHI::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 38–85

```
40 Если (this->IsOpen())
42   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder already open"), TEXT("RHI"))
45 Объявляет — FAVResult const Result = TVideoDecoder<FVideoResourceRHI, TConfig>::Open(NewDevice, NewInstance);
46 Если (Result.IsNotSuccess())
48   Возвращает Result
51 Выбор ветви — switch (GDynamicRHI->GetInterfaceType())
53   Ветка препроцессора — #if AVCODECS_USE_VULKAN
54     Ветка ERHIInterfaceType::Vulkan
55       Записывает в Child значение FVideoDecoder::Wrap<FVideoResourceRHI, TConfig>(FVideoDecoder::Create<FVideoResourceVulkan, TConfig>(NewDevice, NewInstance))
57       Выходит из ближайшего цикла или switch — break;
59   Ветка препроцессора — #if AVCODECS_USE_D3D
60     Ветка ERHIInterfaceType::D3D11
61       Записывает в Child значение FVideoDecoder::Wrap<FVideoResourceRHI, TConfig>(FVideoDecoder::Create<FVideoResourceD3D11, TConfig>(NewDevice, NewInstance))
63       Выходит из ближайшего цикла или switch — break;
64     Ветка ERHIInterfaceType::D3D12
65       Записывает в Child значение FVideoDecoder::Wrap<FVideoResourceRHI, TConfig>(FVideoDecoder::Create<FVideoResourceD3D12, TConfig>(NewDevice, NewInstance))
67       Выходит из ближайшего цикла или switch — break;
69   Ветка препроцессора — #if AVCODECS_USE_METAL
70     Ветка ERHIInterfaceType::Metal
71       Записывает в Child значение FVideoDecoder::Wrap<FVideoResourceRHI, TConfig>(FVideoDecoder::Create<FVideoResourceMetal, TConfig>(NewDevice, NewInstance))
73       Выходит из ближайшего цикла или switch — break;
75   Ветка default
76     Возвращает FAVResult(EAVResult::ErrorCreating, FString::Printf(TEXT("RHI type %d not supported"), EnumToUnderlyingType(GDynamicRHI->GetInterfaceType())), TEXT("RHI"))
79 Если (!IsOpen())
81   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create RHI child platform decoder"), TEXT("RHI"))
84 Возвращает EAVResult::Success
```

<a id="sym-205456"></a>

## TVideoDecoderRHI::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 87 · function

```
void TVideoDecoderRHI::Close()
```

AST · строки 87–93

```
89 Если (this->IsOpen())
91   Вызывает Child.Reset()
```

<a id="sym-205457"></a>

## TVideoDecoderRHI::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 95 · function

```
FAVResult TVideoDecoderRHI::ApplyConfig()
```

AST · строки 95–111

```
97 Если (!this->IsOpen())
99   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("RHI"))
102 Объявляет — FAVResult const Result = TVideoDecoder<FVideoResourceRHI, TConfig>::ApplyConfig();
103 Если (Result.IsNotSuccess())
105   Возвращает Result
108 Вызывает Child->SetPendingConfig(this->GetAppliedConfig())
110 Возвращает EAVResult::Success
```

<a id="sym-205458"></a>

## TVideoDecoderRHI::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 113 · function

```
FAVResult TVideoDecoderRHI::SendPacket(FVideoPacket const & Packet)
```

AST · строки 113–127

```
115 Если (!this->IsOpen())
117   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("RHI"))
120 Объявляет — FAVResult const Result = this->ApplyConfig();
121 Если (Result.IsNotSuccess())
123   Возвращает Result
126 Возвращает Child->SendPacket(Packet)
```

<a id="sym-205459"></a>

## TVideoDecoderRHI::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Decoders/VideoDecoderRHI.h, строка 129 · function

```
FAVResult TVideoDecoderRHI::ReceiveFrame(TResolvableVideoResource<FVideoResourceRHI> & InOutResource)
```

AST · строки 129–137

```
131 Если (!this->IsOpen())
133   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("RHI"))
136 Возвращает Child->ReceiveFrame(InOutResource)
```

<a id="sym-205460"></a>

## FSimpleVideoEncoderConfig::FSimpleVideoEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 39 · function

```
FSimpleVideoEncoderConfig::FSimpleVideoEncoderConfig(ESimpleAVPreset Preset=ESimpleAVPreset::Default)
```

AST · строки 39–42

```
40 Инициализирует — : FSimpleVideoEncoderConfig(FVideoEncoderConfig(USimpleVideoHelper::ConvertPreset(Preset)))
41 Пустое тело функции.
```

<a id="sym-205461"></a>

## FSimpleVideoEncoderConfig::FSimpleVideoEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 44 · function

```
FSimpleVideoEncoderConfig::FSimpleVideoEncoderConfig(FVideoEncoderConfig const & From)
```

AST · строки 44–51

```
45 Инициализирует — : Width(From.Width) , Height(From.Height) , TargetFramerate(From.TargetFramerate) , TargetBitrate(From.TargetBitrate) , MaxBitrate(From.MaxBitrate)
50 Пустое тело функции.
```

<a id="sym-205462"></a>

## FSimpleVideoEncoderConfig::operator FVideoEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 53 · function

```
FSimpleVideoEncoderConfig::operator FVideoEncoderConfig() const
```

Границы Ctags · строки 53–63

```
55 Объявляет — FVideoEncoderConfig Result;
56 Записывает в Result.Width значение Width
57 Записывает в Result.Height значение Height
58 Записывает в Result.TargetFramerate значение TargetFramerate
59 Записывает в Result.TargetBitrate значение TargetBitrate
60 Записывает в Result.MaxBitrate значение MaxBitrate
62 Возвращает Result
```

<a id="sym-205463"></a>

## USimpleVideoEncoder::FAsyncFrame::FAsyncFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 80 · prototype

```
USimpleVideoEncoder::FAsyncFrame::FAsyncFrame()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205464"></a>

## USimpleVideoEncoder::FAsyncFrame::FAsyncFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 81 · function

```
USimpleVideoEncoder::FAsyncFrame::FAsyncFrame(TSharedPtr<FVideoResourceRHI> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST · строки 81–86

```
82 Инициализирует — : Resource(Resource) , Timestamp(Timestamp) , bForceKeyframe(bForceKeyframe)
85 Пустое тело функции.
```

<a id="sym-205465"></a>

## USimpleVideoEncoder::Run

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 93 · prototype

```
UE_API uint32 USimpleVideoEncoder::Run()
```

[Разбор связанной реализации](symbols-0206.md#sym-205379)

<a id="sym-205466"></a>

## USimpleVideoEncoder::Exit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 94 · prototype

```
UE_API void USimpleVideoEncoder::Exit()
```

[Разбор связанной реализации](symbols-0206.md#sym-205380)

<a id="sym-205467"></a>

## USimpleVideoEncoder::IsAsync

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 98 · prototype

```
UE_API bool USimpleVideoEncoder::IsAsync() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205381)

<a id="sym-205468"></a>

## USimpleVideoEncoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 101 · prototype

```
UE_API bool USimpleVideoEncoder::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205382)

<a id="sym-205469"></a>

## USimpleVideoEncoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 104 · prototype

```
UE_API bool USimpleVideoEncoder::Open(ESimpleVideoCodec Codec,FSimpleVideoEncoderConfig Config,bool bAsynchronous)
```

[Разбор связанной реализации](symbols-0206.md#sym-205383)

<a id="sym-205470"></a>

## USimpleVideoEncoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 107 · prototype

```
UE_API void USimpleVideoEncoder::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205384)

<a id="sym-205471"></a>

## USimpleVideoEncoder::SendFrameRenderTarget

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 110 · prototype

```
UE_API bool USimpleVideoEncoder::SendFrameRenderTarget(UTextureRenderTarget2D * Resource,double Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205385)

<a id="sym-205472"></a>

## USimpleVideoEncoder::SendFrameTexture

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 113 · prototype

```
UE_API bool USimpleVideoEncoder::SendFrameTexture(UTexture2D * Resource,double Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205386)

<a id="sym-205473"></a>

## USimpleVideoEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 115 · prototype

```
UE_API bool USimpleVideoEncoder::SendFrame(FTextureRHIRef const & Resource,double Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205387)

<a id="sym-205474"></a>

## USimpleVideoEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 118 · prototype

```
UE_API bool USimpleVideoEncoder::ReceivePacket(FSimpleVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205388)

<a id="sym-205475"></a>

## USimpleVideoEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 121 · prototype

```
UE_API void USimpleVideoEncoder::ReceivePackets(TArray<FSimpleVideoPacket> & OutPackets)
```

[Разбор связанной реализации](symbols-0206.md#sym-205389)

<a id="sym-205476"></a>

## USimpleVideoEncoder::GetCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 126 · prototype

```
UE_API ESimpleVideoCodec USimpleVideoEncoder::GetCodec() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205390)

<a id="sym-205477"></a>

## USimpleVideoEncoder::GetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 129 · prototype

```
UE_API FSimpleVideoEncoderConfig USimpleVideoEncoder::GetConfig() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205391)

<a id="sym-205478"></a>

## USimpleVideoEncoder::SetConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/SimpleVideoEncoder.h, строка 132 · prototype

```
UE_API void USimpleVideoEncoder::SetConfig(FSimpleVideoEncoderConfig NewConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205392)

<a id="sym-205479"></a>

## TVideoEncoderRHI::Register

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 23 · function

```
FVideoEncoder::TFactory<FVideoResourceRHI,TConfig> & TVideoEncoderRHI::Register()
```

Границы Ctags · строки 23–26

```
25 Возвращает FVideoEncoder::Register<TVideoEncoderRHI<TConfig>, FVideoResourceRHI, TConfig>()
```

<a id="sym-205480"></a>

## TVideoEncoderRHI::TVideoEncoderRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 30 · prototype

```
TVideoEncoderRHI::TVideoEncoderRHI()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205481"></a>

## TVideoEncoderRHI::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 32 · function

```
bool TVideoEncoderRHI::IsOpen() const
```

AST · строки 32–35

```
34 Возвращает Child.IsValid() && Child->IsOpen()
```

<a id="sym-205482"></a>

## TVideoEncoderRHI::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 37 · function

```
FAVResult TVideoEncoderRHI::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 37–84

```
39 Если (IsOpen())
41   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder already open"), TEXT("RHI"))
44 Объявляет — FAVResult const Result = TVideoEncoder<FVideoResourceRHI, TConfig>::Open(NewDevice, NewInstance);
45 Если (Result.IsNotSuccess())
47   Возвращает Result
50 Выбор ветви — switch (GDynamicRHI->GetInterfaceType())
52   Ветка препроцессора — #if AVCODECS_USE_VULKAN
53     Ветка ERHIInterfaceType::Vulkan
54       Записывает в Child значение FVideoEncoder::Wrap<FVideoResourceRHI, TConfig>(FVideoEncoder::Create<FVideoResourceVulkan, TConfig>(NewDevice, NewInstance))
56       Выходит из ближайшего цикла или switch — break;
58   Ветка препроцессора — #if AVCODECS_USE_D3D
59     Ветка ERHIInterfaceType::D3D11
60       Записывает в Child значение FVideoEncoder::Wrap<FVideoResourceRHI, TConfig>(FVideoEncoder::Create<FVideoResourceD3D11, TConfig>(NewDevice, NewInstance))
62       Выходит из ближайшего цикла или switch — break;
63     Ветка ERHIInterfaceType::D3D12
64       Записывает в Child значение FVideoEncoder::Wrap<FVideoResourceRHI, TConfig>(FVideoEncoder::Create<FVideoResourceD3D12, TConfig>(NewDevice, NewInstance))
66       Выходит из ближайшего цикла или switch — break;
68   Ветка препроцессора — #if AVCODECS_USE_METAL
69     Ветка ERHIInterfaceType::Metal
70       Записывает в Child значение FVideoEncoder::Wrap<FVideoResourceRHI, TConfig>(FVideoEncoder::Create<FVideoResourceMetal, TConfig>(NewDevice, NewInstance))
72       Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Возвращает FAVResult(EAVResult::ErrorCreating, FString::Printf(TEXT("RHI type %d not supported"), EnumToUnderlyingType(GDynamicRHI->GetInterfaceType())), TEXT("RHI"))
78 Если (!IsOpen())
80   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create RHI child platform encoder"), TEXT("RHI"))
83 Возвращает EAVResult::Success
```

<a id="sym-205483"></a>

## TVideoEncoderRHI::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 86 · function

```
void TVideoEncoderRHI::Close()
```

AST · строки 86–92

```
88 Если (this->IsOpen())
90   Вызывает Child.Reset()
```

<a id="sym-205484"></a>

## TVideoEncoderRHI::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 94 · function

```
FAVResult TVideoEncoderRHI::ApplyConfig()
```

AST · строки 94–110

```
96 Если (!this->IsOpen())
98   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("RHI"))
101 Объявляет — FAVResult const Result = TVideoEncoder<FVideoResourceRHI, TConfig>::ApplyConfig();
102 Если (Result.IsNotSuccess())
104   Возвращает Result
107 Вызывает Child->SetPendingConfig(this->GetAppliedConfig())
109 Возвращает EAVResult::Success
```

<a id="sym-205485"></a>

## TVideoEncoderRHI::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 112 · function

```
FAVResult TVideoEncoderRHI::SendFrame(TSharedPtr<FVideoResourceRHI> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST · строки 112–126

```
114 Если (!this->IsOpen())
116   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("RHI"))
119 Объявляет — FAVResult const Result = this->ApplyConfig();
120 Если (Result.IsNotSuccess())
122   Возвращает Result
125 Возвращает Child->SendFrame(Resource, Timestamp, bForceKeyframe)
```

<a id="sym-205486"></a>

## TVideoEncoderRHI::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Encoders/VideoEncoderRHI.h, строка 128 · function

```
FAVResult TVideoEncoderRHI::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 128–136

```
130 Если (!this->IsOpen())
132   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("RHI"))
135 Возвращает Child->ReceivePacket(OutPacket)
```

<a id="sym-205487"></a>

## FVideoResourceRHI::GetLayoutFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 39 · prototype

```
FAVLayout FVideoResourceRHI::GetLayoutFrom(TSharedRef<FAVDevice> const & Device,FTextureRHIRef const & Raw)
```

[Разбор связанной реализации](symbols-0206.md#sym-205395)

<a id="sym-205488"></a>

## FVideoResourceRHI::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 40 · prototype

```
FVideoDescriptor FVideoResourceRHI::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,FTextureRHIRef const & Raw)
```

[Разбор связанной реализации](symbols-0206.md#sym-205396)

<a id="sym-205489"></a>

## FVideoResourceRHI::Create

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 42 · prototype

```
TSharedPtr<FVideoResourceRHI> FVideoResourceRHI::Create(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor,ETextureCreateFlags AdditionalFlags=ETextureCreateFlags::None,bool bIsSRGB=true)
```

[Разбор связанной реализации](symbols-0206.md#sym-205397)

<a id="sym-205490"></a>

## FVideoResourceRHI::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 45 · function

```
FRawData const & FVideoResourceRHI::GetRaw() const
```

Границы Ctags · строки 45–45

```
45 Возвращает Raw
```

<a id="sym-205491"></a>

## FVideoResourceRHI::FVideoResourceRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 47 · prototype

```
FVideoResourceRHI::FVideoResourceRHI(TSharedRef<FAVDevice> const & Device,FRawData const & Raw,FVideoDescriptor const & OverrideDescriptor)
```

[Разбор связанной реализации](symbols-0206.md#sym-205399)

<a id="sym-205492"></a>

## FVideoResourceRHI::FVideoResourceRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 48 · prototype

```
FVideoResourceRHI::FVideoResourceRHI(TSharedRef<FAVDevice> const & Device,FRawData const & Raw)
```

[Разбор связанной реализации](symbols-0206.md#sym-205400)

<a id="sym-205493"></a>

## FVideoResourceRHI::~FVideoResourceRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 49 · prototype

```
FVideoResourceRHI::~FVideoResourceRHI()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205494"></a>

## FVideoResourceRHI::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 51 · prototype

```
FAVResult FVideoResourceRHI::Validate() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205401)

<a id="sym-205495"></a>

## FVideoResourceRHI::Lock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 53 · prototype

```
void FVideoResourceRHI::Lock()
```

[Разбор связанной реализации](symbols-0206.md#sym-205402)

<a id="sym-205496"></a>

## FVideoResourceRHI::LockScope

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 54 · prototype

```
FScopeLock FVideoResourceRHI::LockScope()
```

[Разбор связанной реализации](symbols-0206.md#sym-205403)

<a id="sym-205497"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 56 · prototype

```
void FVideoResourceRHI::CopyFrom(TArrayView64<uint8> const & From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205404)

<a id="sym-205498"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 57 · prototype

```
void FVideoResourceRHI::CopyFrom(TArrayView<uint8> const & From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205406)

<a id="sym-205499"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 58 · prototype

```
void FVideoResourceRHI::CopyFrom(TArray64<uint8> const & From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205407)

<a id="sym-205500"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 59 · prototype

```
void FVideoResourceRHI::CopyFrom(TArray<uint8> const & From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205408)

<a id="sym-205501"></a>

## FVideoResourceRHI::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 60 · prototype

```
void FVideoResourceRHI::CopyFrom(FTextureRHIRef const & From)
```

[Разбор связанной реализации](symbols-0206.md#sym-205409)

<a id="sym-205502"></a>

## FVideoResourceRHI::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 62 · prototype

```
TSharedPtr<FVideoResourceRHI> FVideoResourceRHI::TransformResource(FVideoDescriptor const & OutDescriptor)
```

[Разбор связанной реализации](symbols-0206.md#sym-205412)

<a id="sym-205503"></a>

## FVideoResourceRHI::TransformResourceTo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 63 · prototype

```
void FVideoResourceRHI::TransformResourceTo(FRHICommandListImmediate & RHICmdList,FTextureRHIRef Target,FVideoDescriptor const & OutDescriptor)
```

[Разбор связанной реализации](symbols-0206.md#sym-205414)

<a id="sym-205504"></a>

## FResolvableVideoResourceRHI::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 72 · prototype

```
TSharedPtr<FVideoResourceRHI> FResolvableVideoResourceRHI::TryResolve(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0206.md#sym-205411)

<a id="sym-205505"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 79 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceRHI> & OutResource,TSharedPtr<class FVideoResourceRHI> const & InResource)
```

Комментарий исходника

```
Handles pixel format or colorspace transformations
```

<a id="sym-205506"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 82 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceRHI> & OutResource,TSharedPtr<class FVideoResourceCPU> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205507"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 87 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<class FVideoResourceD3D11> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205508"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 90 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<class FVideoResourceD3D12> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205509"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 97 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<class FVideoResourceVulkan> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205510"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/Resources/VideoResourceRHI.h, строка 104 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<class FVideoResourceMetal> & OutResource,TSharedPtr<FVideoResourceRHI> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205511"></a>

## USimpleVideoHelper::GuessCodec

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/SimpleVideo.h, строка 36 · prototype

```
UE_API ESimpleVideoCodec USimpleVideoHelper::GuessCodec(TSharedRef<FAVInstance> const & Instance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205420)

<a id="sym-205512"></a>

## USimpleVideoHelper::ShareRenderTarget2D

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/Public/Video/SimpleVideo.h, строка 39 · prototype

```
UE_API void USimpleVideoHelper::ShareRenderTarget2D(class UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0206.md#sym-205421)

<a id="sym-205513"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpx.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FLibVpx)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205514"></a>

## FLibVpx::IsValid

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpx.cpp, строка 7 · function

```
bool FLibVpx::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7–10

```
9 Возвращает true
```

<a id="sym-205515"></a>

## FLibVpxCodecModule::StartupModule

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 20 · function

```
void FLibVpxCodecModule::StartupModule()
```

AST · строки 20–59

```
23 Вызывает FVideoEncoder ::RegisterPermutationsOf<TVideoEncoderLibVpxVP8<FVideoResourceCPU>> ::With<FVideoResourceCPU> ::And<FVideoEncoderConfigLibVpx, FVideoEncoderConfigVP8>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FLibVpx>().IsValid(); })
32 Вызывает FVideoEncoder ::RegisterPermutationsOf<TVideoEncoderLibVpxVP9<FVideoResourceCPU>> ::With<FVideoResourceCPU> ::And<FVideoEncoderConfigLibVpx, FVideoEncoderConfigVP9>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FLibVpx>().IsValid(); })
41 Вызывает FVideoDecoder ::RegisterPermutationsOf<TVideoDecoderLibVpxVP8<FVideoResourceCPU>> ::With<FVideoResourceCPU> ::And<FVideoDecoderConfigLibVpx, FVideoDecoderConfigVP8>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FLibVpx>().IsValid(); })
50 Вызывает FVideoDecoder ::RegisterPermutationsOf<TVideoDecoderLibVpxVP9<FVideoResourceCPU>> ::With<FVideoResourceCPU> ::And<FVideoDecoderConfigLibVpx, FVideoDecoderConfigVP9>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FLibVpx>().IsValid(); })
```

<a id="sym-205516"></a>

## FLibVpxCodecModule::StartupModule::__anon9f7ee11b0102

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 28 · function

```
FLibVpxCodecModule::StartupModule::__anon9f7ee11b0102(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Возвращает FAPI::Get<FLibVpx>().IsValid()
```

<a id="sym-205517"></a>

## FLibVpxCodecModule::StartupModule::__anon9f7ee11b0202

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 37 · function

```
FLibVpxCodecModule::StartupModule::__anon9f7ee11b0202(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает FAPI::Get<FLibVpx>().IsValid()
```

<a id="sym-205518"></a>

## FLibVpxCodecModule::StartupModule::__anon9f7ee11b0302

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 46 · function

```
FLibVpxCodecModule::StartupModule::__anon9f7ee11b0302(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает FAPI::Get<FLibVpx>().IsValid()
```

<a id="sym-205519"></a>

## FLibVpxCodecModule::StartupModule::__anon9f7ee11b0402

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 55 · function

```
FLibVpxCodecModule::StartupModule::__anon9f7ee11b0402(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Возвращает FAPI::Get<FLibVpx>().IsValid()
```

<a id="sym-205520"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/LibVpxCodecsModule.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FLibVpxCodecModule,LibVpxCodecs)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205521"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigLibVpx.cpp, строка 8 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigLibVpx)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205522"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigLibVpx.cpp, строка 11 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,FVideoDecoderConfig const & InConfig)
```

AST · строки 11–14

```
13 Возвращает EAVResult::Success
```

<a id="sym-205523"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigLibVpx.cpp, строка 17 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfig & OutConfig,FVideoDecoderConfigLibVpx const & InConfig)
```

AST · строки 17–20

```
19 Возвращает EAVResult::Success
```

<a id="sym-205524"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigLibVpx.cpp, строка 23 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,FVideoDecoderConfigVP8 const & InConfig)
```

AST · строки 23–28

```
25 Записывает в OutConfig.NumberOfCores значение InConfig.NumberOfCores
27 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigLibVpx, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205525"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigLibVpx.cpp, строка 31 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,FVideoDecoderConfigVP9 const & InConfig)
```

AST · строки 31–39

```
33 Записывает в OutConfig.MaxOutputWidth значение InConfig.MaxOutputWidth
34 Записывает в OutConfig.MaxOutputHeight значение InConfig.MaxOutputHeight
36 Записывает в OutConfig.NumberOfCores значение InConfig.NumberOfCores
38 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigLibVpx, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205526"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigLibVpx.cpp, строка 8 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigLibVpx)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205527"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigLibVpx.cpp, строка 16 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,FVideoEncoderConfig const & InConfig)
```

AST · строки 16–46

```
18 Записывает в OutConfig.Width значение InConfig.Width
19 Записывает в OutConfig.Height значение InConfig.Height
20 Записывает в OutConfig.Preset значение InConfig.Preset
21 Записывает в OutConfig.Framerate значение InConfig.TargetFramerate
22 Записывает в OutConfig.MinBitrate значение InConfig.MinBitrate > -1 ? InConfig.MinBitrate : DEFAULT_BITRATE_MIN
23 Записывает в OutConfig.TargetBitrate значение InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET
24 Записывает в OutConfig.MaxBitrate значение InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX
25 Записывает в OutConfig.MaxQP значение static_cast<int32>(QPRANGE * (1.0f - (InConfig.MinQuality / 100.0f)))
26 Записывает в OutConfig.MinQP значение static_cast<int32>(QPRANGE * (1.0f - (InConfig.MaxQuality / 100.0f)))
27 Записывает в OutConfig.KeyframeInterval значение InConfig.KeyframeInterval > 0 ? InConfig.KeyframeInterval : 0
28 Записывает в OutConfig.ScalabilityMode значение InConfig.ScalabilityMode
29 Записывает в OutConfig.NumberOfSpatialLayers значение InConfig.NumberOfSpatialLayers
30 Записывает в OutConfig.NumberOfTemporalLayers значение InConfig.NumberOfTemporalLayers
31 Вызывает FMemory::Memcpy(OutConfig.SpatialLayers, InConfig.SpatialLayers, sizeof(FSpatialLayer) * Video::MaxSpatialLayers)
32 Записывает в OutConfig.NumberOfSimulcastStreams значение InConfig.NumberOfSimulcastStreams
33 Вызывает FMemory::Memcpy(OutConfig.SimulcastStreams, InConfig.SimulcastStreams, sizeof(FSpatialLayer) * Video::MaxSimulcastStreams)
34 Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; si++)
36   Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ti++)
38     Если (InConfig.Bitrates[si][ti].IsSet())
40       Записывает в OutConfig.Bitrates[si][ti] значение InConfig.Bitrates[si][ti].GetValue()
45 Возвращает EAVResult::Success
```

<a id="sym-205528"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigLibVpx.cpp, строка 49 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfig & OutConfig,FVideoEncoderConfigLibVpx const & InConfig)
```

AST · строки 49–80

```
51 Записывает в OutConfig.Width значение InConfig.Width
52 Записывает в OutConfig.Height значение InConfig.Height
53 Записывает в OutConfig.Preset значение InConfig.Preset
54 Записывает в OutConfig.TargetFramerate значение InConfig.Framerate
55 Записывает в OutConfig.MinBitrate значение InConfig.MinBitrate > -1 ? InConfig.MinBitrate : DEFAULT_BITRATE_MIN
56 Записывает в OutConfig.TargetBitrate значение InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET
57 Записывает в OutConfig.MaxBitrate значение InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX
58 Записывает в OutConfig.MinQuality значение static_cast<int32>((1.0f - (InConfig.MaxQP / QPRANGE)) * 100.0f)
59 Записывает в OutConfig.MaxQuality значение static_cast<int32>((1.0f - (InConfig.MinQP / QPRANGE)) * 100.0f)
60 Записывает в OutConfig.KeyframeInterval значение InConfig.KeyframeInterval > 0 ? InConfig.KeyframeInterval : 0
61 Записывает в OutConfig.ScalabilityMode значение InConfig.ScalabilityMode
62 Записывает в OutConfig.NumberOfSpatialLayers значение InConfig.NumberOfSpatialLayers
63 Записывает в OutConfig.NumberOfTemporalLayers значение InConfig.NumberOfTemporalLayers
64 Вызывает FMemory::Memcpy(OutConfig.SpatialLayers, InConfig.SpatialLayers, sizeof(FSpatialLayer) * Video::MaxSpatialLayers)
65 Записывает в OutConfig.NumberOfSimulcastStreams значение InConfig.NumberOfSimulcastStreams
66 Вызывает FMemory::Memcpy(OutConfig.SimulcastStreams, InConfig.SimulcastStreams, sizeof(FSpatialLayer) * Video::MaxSimulcastStreams)
68 Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; si++)
70   Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ti++)
72     Если (InConfig.Bitrates[si][ti].IsSet())
74       Записывает в OutConfig.Bitrates[si][ti] значение InConfig.Bitrates[si][ti].GetValue()
79 Возвращает EAVResult::Success
```

<a id="sym-205529"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigLibVpx.cpp, строка 83 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,FVideoEncoderConfigVP8 const & InConfig)
```

AST · строки 83–86

```
85 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigLibVpx, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205530"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigLibVpx.cpp, строка 89 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,FVideoEncoderConfigVP9 const & InConfig)
```

AST · строки 89–99

```
91 Записывает в OutConfig.NumberOfCores значение InConfig.NumberOfCores
92 Записывает в OutConfig.bDenoisingOn значение InConfig.bDenoisingOn
93 Записывает в OutConfig.bAdaptiveQpMode значение InConfig.bAdaptiveQpMode
94 Записывает в OutConfig.bAutomaticResizeOn значение InConfig.bAutomaticResizeOn
95 Записывает в OutConfig.bFlexibleMode значение InConfig.bFlexibleMode
96 Записывает в OutConfig.InterLayerPrediction значение InConfig.InterLayerPrediction
98 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigLibVpx, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205531"></a>

## LibVpxUtil::CopyI420

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Util/LibVpxUtil.cpp, строка 5 · function

```
void LibVpxUtil::CopyI420(const uint8_t * RESTRICT SrcY,int SrcStrideY,const uint8_t * RESTRICT SrcU,int SrcStrideU,const uint8_t * RESTRICT SrcV,int SrcStrideV,uint8_t * RESTRICT DstY,int DstStrideY,uint8_t * RESTRICT DstU,int DstStrideU,uint8_t * RESTRICT DstV,int DstStrideV,int Width,int Height)
```

AST · строки 5–46

```
20 Объявляет — int HalfWidth = (Width + 1) >> 1;
21 Объявляет — int HalfHeight = (Height + 1) >> 1;
22 Если ((!SrcY && DstY) || !SrcU || !SrcV || !DstU || !DstV || Width <= 0 || Height == 0)
24   Завершает вызов без значения
27 Если (Height < 0)
29   Записывает в Height значение -Height
30   Записывает в HalfHeight значение (Height + 1) >> 1
31   Записывает в SrcY значение SrcY + (Height - 1) * SrcStrideY
32   Записывает в SrcU значение SrcU + (HalfHeight - 1) * SrcStrideU
33   Записывает в SrcV значение SrcV + (HalfHeight - 1) * SrcStrideV
34   Записывает в SrcStrideY значение -SrcStrideY
35   Записывает в SrcStrideU значение -SrcStrideU
36   Записывает в SrcStrideV значение -SrcStrideV
39 Если (DstY)
41   Вызывает CopyPlane(SrcY, SrcStrideY, DstY, DstStrideY, Width, Height)
44 Вызывает CopyPlane(SrcU, SrcStrideU, DstU, DstStrideU, HalfWidth, HalfHeight)
45 Вызывает CopyPlane(SrcV, SrcStrideV, DstV, DstStrideV, HalfWidth, HalfHeight)
```

<a id="sym-205532"></a>

## LibVpxUtil::CopyPlane

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Private/Video/Util/LibVpxUtil.cpp, строка 48 · function

```
void LibVpxUtil::CopyPlane(const uint8_t * RESTRICT SrcY,int SrcStrideY,uint8_t * RESTRICT DstY,int DstStrideY,int Width,int Height)
```

AST · строки 48–86

```
55 Если (Width <= 0 || Height == 0)
57   Завершает вызов без значения
60 Если (Height < 0)
62   Записывает в Height значение -Height
63   Записывает в DstY значение DstY + (Height - 1) * DstStrideY
64   Записывает в DstStrideY значение -DstStrideY
67 Если (SrcStrideY == Width && DstStrideY == Width)
69   Обновляет Width операцией *= с Height
70   Записывает в Height значение 1
71   Записывает в SrcStrideY значение DstStrideY = 0
74 Если (SrcY == DstY && SrcStrideY == DstStrideY)
76   Завершает вызов без значения
80 Цикл — for (int y = 0; y < Height; ++y)
82   Вызывает memcpy(DstY, SrcY, Width)
83   Обновляет SrcY операцией += с SrcStrideY
84   Обновляет DstY операцией += с DstStrideY
```

<a id="sym-205533"></a>

## FLibVpx::FLibVpx

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/LibVpx.h, строка 27 · prototype

```
FLibVpx::FLibVpx()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205534"></a>

## FLibVpx::IsValid

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/LibVpx.h, строка 29 · prototype

```
UE_API bool FLibVpx::IsValid() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205514)

<a id="sym-205535"></a>

## FVideoDecoderConfigLibVpx::FVideoDecoderConfigLibVpx

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 18 · function

```
FVideoDecoderConfigLibVpx::FVideoDecoderConfigLibVpx()
```

AST · строки 18–21

```
19 Инициализирует — : FAVConfig()
20 Пустое тело функции.
```

<a id="sym-205536"></a>

## FVideoDecoderConfigLibVpx::FVideoDecoderConfigLibVpx

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 23 · function

```
FVideoDecoderConfigLibVpx::FVideoDecoderConfigLibVpx(FVideoDecoderConfigLibVpx const & Other)
```

AST · строки 23–26

```
25 Записывает в *this значение Other
```

<a id="sym-205537"></a>

## FVideoDecoderConfigLibVpx::operator =

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 28 · function

```
FVideoDecoderConfigLibVpx & FVideoDecoderConfigLibVpx::operator =(FVideoDecoderConfigLibVpx const & Other)
```

Границы Ctags · строки 28–33

```
30 Вызывает FMemory::Memcpy(*this, Other)
32 Возвращает *this
```

<a id="sym-205538"></a>

## FVideoDecoderConfigLibVpx::operator ==

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 35 · function

```
bool FVideoDecoderConfigLibVpx::operator ==(FVideoDecoderConfigLibVpx const & Other) const
```

AST · строки 35–40

```
37 Возвращает this->MaxOutputWidth == Other.MaxOutputWidth && this->MaxOutputHeight == Other.MaxOutputHeight && this->NumberOfCores == Other.NumberOfCores
```

<a id="sym-205539"></a>

## FVideoDecoderConfigLibVpx::operator !=

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 42 · function

```
bool FVideoDecoderConfigLibVpx::operator !=(FVideoDecoderConfigLibVpx const & Other) const
```

AST · строки 42–45

```
44 Возвращает !(*this == Other)
```

<a id="sym-205540"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 49 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,struct FVideoDecoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205541"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 52 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoDecoderConfig & OutConfig,FVideoDecoderConfigLibVpx const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205542"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 55 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,struct FVideoDecoderConfigVP8 const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205543"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigLibVpx.h, строка 58 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigLibVpx & OutConfig,struct FVideoDecoderConfigVP9 const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205544"></a>

## TVideoDecoderLibVpxVP8::TVideoDecoderLibVpxVP8

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 37 · prototype

```
TVideoDecoderLibVpxVP8::TVideoDecoderLibVpxVP8()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205545"></a>

## TVideoDecoderLibVpxVP8::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 40 · prototype

```
bool TVideoDecoderLibVpxVP8::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205554)

<a id="sym-205546"></a>

## TVideoDecoderLibVpxVP8::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 41 · prototype

```
FAVResult TVideoDecoderLibVpxVP8::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205555)

<a id="sym-205547"></a>

## TVideoDecoderLibVpxVP8::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 42 · prototype

```
void TVideoDecoderLibVpxVP8::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205556)

<a id="sym-205548"></a>

## TVideoDecoderLibVpxVP8::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 44 · prototype

```
bool TVideoDecoderLibVpxVP8::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205557)

<a id="sym-205549"></a>

## TVideoDecoderLibVpxVP8::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 46 · prototype

```
FAVResult TVideoDecoderLibVpxVP8::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205558)

<a id="sym-205550"></a>

## TVideoDecoderLibVpxVP8::ReceiveFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 48 · prototype

```
FAVResult TVideoDecoderLibVpxVP8::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205560)

<a id="sym-205551"></a>

## TVideoDecoderLibVpxVP8::SendPacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 50 · prototype

```
FAVResult TVideoDecoderLibVpxVP8::SendPacket(FVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205559)

<a id="sym-205552"></a>

## TVideoDecoderLibVpxVP8::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.h, строка 53 · prototype

```
FAVResult TVideoDecoderLibVpxVP8::Destroy()
```

[Разбор связанной реализации](symbols-0206.md#sym-205561)

<a id="sym-205553"></a>

## TVideoDecoderLibVpxVP8::~TVideoDecoderLibVpxVP8

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 9 · function

```
TVideoDecoderLibVpxVP8::~TVideoDecoderLibVpxVP8()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Close()
```

<a id="sym-205554"></a>

## TVideoDecoderLibVpxVP8::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 15 · function

```
bool TVideoDecoderLibVpxVP8::IsOpen() const
```

AST · строки 15–18

```
17 Возвращает bIsOpen
```

<a id="sym-205555"></a>

## TVideoDecoderLibVpxVP8::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 21 · function

```
FAVResult TVideoDecoderLibVpxVP8::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 21–32

```
23 Вызывает Close()
25 Вызывает TVideoDecoder<TResource, FVideoDecoderConfigLibVpx>::Open(NewDevice, NewInstance)
27 Записывает в FrameCount значение 0
29 Записывает в bIsOpen значение true
31 Возвращает EAVResult::Success
```

<a id="sym-205556"></a>

## TVideoDecoderLibVpxVP8::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 35 · function

```
void TVideoDecoderLibVpxVP8::Close()
```

AST · строки 35–40

```
37 Вызывает Destroy()
39 Записывает в bIsOpen значение false
```

<a id="sym-205557"></a>

## TVideoDecoderLibVpxVP8::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 43 · function

```
bool TVideoDecoderLibVpxVP8::IsInitialized() const
```

Результат определяет оператор != для левого операнда Decoder и правого операнда nullptr.

AST · строки 43–46

```
45 Возвращает Decoder != nullptr
```

<a id="sym-205558"></a>

## TVideoDecoderLibVpxVP8::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 49 · function

```
FAVResult TVideoDecoderLibVpxVP8::ApplyConfig()
```

AST · строки 49–103

```
51 Если (IsOpen())
53   Объявляет — FVideoDecoderConfigLibVpx const& PendingConfig = this->GetPendingConfig();
54   Если (this->AppliedConfig != PendingConfig)
56     Если (IsInitialized())
58       Объявляет — FAVResult Result = Destroy();
59       Если (Result != EAVResult::Success)
61         Возвращает Result
65     Если (!IsInitialized())
67       Если (Decoder == nullptr)
69         Записывает в Decoder значение new vpx_codec_ctx_t
70         Вызывает memset(Decoder, 0, sizeof(*Decoder))
73       Объявляет — vpx_codec_dec_cfg_t VpxConfig;
75       Записывает в VpxConfig.threads значение 1
76       Записывает в VpxConfig.h значение VpxConfig.w = 0
78       Объявляет — vpx_codec_flags_t Flags = 0;
79       Объявляет — vpx_codec_err_t VpxResult = VPX_CODEC_OK;
81       Записывает в VpxResult значение ::vpx_codec_dec_init(Decoder, vpx_codec_vp8_dx(), &VpxConfig, Flags)
82       Если (VpxResult != VPX_CODEC_OK)
84         Операция — delete Decoder
85         Записывает в Decoder значение nullptr
87         Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
88         Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_dec_init. Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
91       Записывает в PropagationCount значение -1
92       Записывает в bInitialized значение true
95       Записывает в bKeyFrameRequired значение true
99   Возвращает TVideoDecoder<TResource, FVideoDecoderConfigLibVpx>::ApplyConfig()
102 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205559"></a>

## TVideoDecoderLibVpxVP8::SendPacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 106 · function

```
FAVResult TVideoDecoderLibVpxVP8::SendPacket(FVideoPacket const & Packet)
```

AST · строки 106–209

```
108 Если (IsOpen())
110   Объявляет — FAVResult AVResult = ApplyConfig();
111   Если (AVResult.IsNotSuccess())
113     Возвращает AVResult
117   Если (bKeyFrameRequired)
119     Если (!Packet.bIsKeyframe)
121       Возвращает FAVResult(EAVResult::Error, TEXT("KeyFrame required"), TEXT("LibVpx"))
123     Записывает в bKeyFrameRequired значение false
128   Если (Packet.bIsKeyframe)
130     Записывает в PropagationCount значение -1
134   Если (PropagationCount >= 0)
136     Операция — PropagationCount++
139   Объявляет — vpx_codec_iter_t Iter = NULL;
140   Объявляет — vpx_image_t* Img;
142   Объявляет — const uint8_t* Buffer = Packet.DataPtr.Get();
143   Если (Packet.DataSize == 0)
145     Записывает в Buffer значение nullptr
148   Объявляет — vpx_codec_err_t VpxResult = ::vpx_codec_decode(Decoder, Buffer, Packet.DataSize, 0, VPX_DL_REALTIME);
149   Если (VpxResult != VPX_CODEC_OK)
152     Если (PropagationCount > 0)
154       Записывает в PropagationCount значение 0
157     Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
158     Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_decode. Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
161   Записывает в Img значение vpx_codec_get_frame(Decoder, &Iter)
162   Объявляет — int QP;
163   Записывает в VpxResult значение ::vpx_codec_control(Decoder, VPXD_GET_LAST_QUANTIZER, &QP)
164   Если (VpxResult != VPX_CODEC_OK)
166     Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
167     Вызывает FAVResult::Log(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_control. Setting VPXD_GET_LAST_QUANTIZER, Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
170   Если (Img == nullptr)
173     Если (PropagationCount > 0)
175       Записывает в PropagationCount значение 0
178     Возвращает EAVResult::PendingOutput
181   Объявляет — FFrame Frame = {};
182   Записывает в Frame.Width значение Img->d_w
183   Записывает в Frame.Height значение Img->d_h
184   Вызывает Frame.RawData.SetNum(Frame.Width * Frame.Height + (2 * ((Frame.Width + 1) / 2) * ((Frame.Height + 1) / 2)))
185   Вызывает LibVpxUtil::CopyI420( Img->planes[VPX_PLANE_Y], Img->stride[VPX_PLANE_Y], Img->planes[VPX_PLANE_U], Img->stride[VPX_PLANE_U], Img->planes[VPX_PLANE_V], Img->stride[VPX_PLANE_V], Frame.RawData.GetData(), Frame.Width, Frame.RawData.GetData() + Frame.Width * Frame.Height, (Frame.Width + 1) / 2, Frame.RawData.GetData() + Frame.Width * Frame.Height + (((Frame.Width + 1) / 2) * ((Frame.Height + 1) / 2)), (Frame.Width + 1) / 2, Img->d_w, Img->d_h)
193   Записывает в Frame.FrameNumber значение FrameCount++
195   Вызывает Frames.Enqueue(Frame)
198   Если (PropagationCount > 30)
201     Записывает в PropagationCount значение 0
202     Возвращает EAVResult::Error
205   Возвращает EAVResult::Success
208 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205560"></a>

## TVideoDecoderLibVpxVP8::ReceiveFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 212 · function

```
FAVResult TVideoDecoderLibVpxVP8::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

AST · строки 212–238

```
214 Если (IsOpen())
216   Объявляет — FFrame Frame;
217   Если (Frames.Peek(Frame))
219     Если (!InOutResource.Resolve(this->GetDevice(), FVideoDescriptor(EVideoFormat::YUV420, Frame.Width, Frame.Height)))
221       Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Failed to resolve frame resource"), TEXT("LibVpx"))
224     Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[Frame.RawData.Num()]);
225     Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), Frame.RawData.GetData(), Frame.RawData.Num())
227     Вызывает InOutResource->SetRaw(CopiedData)
229     Вызывает Frames.Pop()
231     Возвращает EAVResult::Success
234   Возвращает EAVResult::PendingInput
237 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205561"></a>

## TVideoDecoderLibVpxVP8::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP8.hpp, строка 241 · function

```
FAVResult TVideoDecoderLibVpxVP8::Destroy()
```

AST · строки 241–260

```
243 Объявляет — EAVResult Result = EAVResult::Success;
245 Если (Decoder != nullptr)
247   Если (bInitialized)
249     Если (::vpx_codec_destroy(Decoder))
251       Записывает в Result значение EAVResult::Error
254   Операция — delete Decoder
255   Записывает в Decoder значение nullptr
258 Записывает в bInitialized значение false
259 Возвращает Result
```

<a id="sym-205562"></a>

## TVideoDecoderLibVpxVP9::TVideoDecoderLibVpxVP9

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 41 · prototype

```
TVideoDecoderLibVpxVP9::TVideoDecoderLibVpxVP9()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205563"></a>

## TVideoDecoderLibVpxVP9::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 44 · prototype

```
bool TVideoDecoderLibVpxVP9::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205572)

<a id="sym-205564"></a>

## TVideoDecoderLibVpxVP9::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 45 · prototype

```
FAVResult TVideoDecoderLibVpxVP9::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205573)

<a id="sym-205565"></a>

## TVideoDecoderLibVpxVP9::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 46 · prototype

```
void TVideoDecoderLibVpxVP9::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205574)

<a id="sym-205566"></a>

## TVideoDecoderLibVpxVP9::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 48 · prototype

```
bool TVideoDecoderLibVpxVP9::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205575)

<a id="sym-205567"></a>

## TVideoDecoderLibVpxVP9::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 50 · prototype

```
FAVResult TVideoDecoderLibVpxVP9::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205576)

<a id="sym-205568"></a>

## TVideoDecoderLibVpxVP9::ReceiveFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 52 · prototype

```
FAVResult TVideoDecoderLibVpxVP9::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205578)

<a id="sym-205569"></a>

## TVideoDecoderLibVpxVP9::SendPacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 54 · prototype

```
FAVResult TVideoDecoderLibVpxVP9::SendPacket(FVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205577)

<a id="sym-205570"></a>

## TVideoDecoderLibVpxVP9::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.h, строка 57 · prototype

```
FAVResult TVideoDecoderLibVpxVP9::Destroy()
```

[Разбор связанной реализации](symbols-0206.md#sym-205579)

<a id="sym-205571"></a>

## TVideoDecoderLibVpxVP9::~TVideoDecoderLibVpxVP9

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 9 · function

```
TVideoDecoderLibVpxVP9::~TVideoDecoderLibVpxVP9()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Close()
```

<a id="sym-205572"></a>

## TVideoDecoderLibVpxVP9::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 15 · function

```
bool TVideoDecoderLibVpxVP9::IsOpen() const
```

AST · строки 15–18

```
17 Возвращает bIsOpen
```

<a id="sym-205573"></a>

## TVideoDecoderLibVpxVP9::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 21 · function

```
FAVResult TVideoDecoderLibVpxVP9::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 21–32

```
23 Вызывает Close()
25 Вызывает TVideoDecoder<TResource, FVideoDecoderConfigLibVpx>::Open(NewDevice, NewInstance)
27 Записывает в FrameCount значение 0
29 Записывает в bIsOpen значение true
31 Возвращает EAVResult::Success
```

<a id="sym-205574"></a>

## TVideoDecoderLibVpxVP9::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 35 · function

```
void TVideoDecoderLibVpxVP9::Close()
```

Выполняет присваивание bIsOpen из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bIsOpen значение false
```

<a id="sym-205575"></a>

## TVideoDecoderLibVpxVP9::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 41 · function

```
bool TVideoDecoderLibVpxVP9::IsInitialized() const
```

Результат определяет оператор != для левого операнда Decoder и правого операнда nullptr.

AST · строки 41–44

```
43 Возвращает Decoder != nullptr
```

<a id="sym-205576"></a>

## TVideoDecoderLibVpxVP9::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 47 · function

```
FAVResult TVideoDecoderLibVpxVP9::ApplyConfig()
```

AST · строки 47–122

```
49 Если (IsOpen())
51   Объявляет — FVideoDecoderConfigLibVpx const& PendingConfig = this->GetPendingConfig();
52   Если (this->AppliedConfig != PendingConfig)
54     Если (IsInitialized())
56       Если (PendingConfig.MaxOutputWidth > 0 && PendingConfig.MaxOutputHeight > 0)
58         Объявляет — FAVResult Result = Destroy();
59         Если (Result != EAVResult::Success)
61           Возвращает Result
66     Если (!IsInitialized())
68       Если (Decoder == nullptr)
70         Записывает в Decoder значение new vpx_codec_ctx_t
71         Вызывает memset(Decoder, 0, sizeof(*Decoder))
74       Объявляет — vpx_codec_dec_cfg_t VpxConfig;
76       Если (!(PendingConfig.MaxOutputWidth > 0 && PendingConfig.MaxOutputHeight > 0))
79         Записывает в VpxConfig.threads значение 1
81       Иначе
94         Объявляет — int NumThreads = FMath::Max<uint32>(1, 2 * PendingConfig.MaxOutputWidth * PendingConfig.MaxOutputHeight / (1280 * 720));
95         Записывает в VpxConfig.threads значение FMath::Min(PendingConfig.NumberOfCores, NumThreads)
98       Объявляет — vpx_codec_flags_t Flags = 0;
99       Объявляет — vpx_codec_err_t VpxResult = VPX_CODEC_OK;
101       Записывает в VpxResult значение ::vpx_codec_dec_init(Decoder, vpx_codec_vp9_dx(), &VpxConfig, Flags)
102       Если (VpxResult != VPX_CODEC_OK)
104         Операция — delete Decoder
105         Записывает в Decoder значение nullptr
107         Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
108         Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_dec_init. Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
111       Записывает в bInitialized значение true
114       Записывает в bKeyFrameRequired значение true
118   Возвращает TVideoDecoder<TResource, FVideoDecoderConfigLibVpx>::ApplyConfig()
121 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205577"></a>

## TVideoDecoderLibVpxVP9::SendPacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 125 · function

```
FAVResult TVideoDecoderLibVpxVP9::SendPacket(FVideoPacket const & Packet)
```

AST · строки 125–212

```
127 Если (IsOpen())
129   Объявляет — FVideoDecoderConfigLibVpx& PendingConfig = this->EditPendingConfig();
130   Если (Packet.bIsKeyframe)
132     Объявляет — UE::AVCodecCore::VP9::Header_t Header;
134     Объявляет — FVideoDecoderConfigVP9 VP9Config;
135     Если (VP9Config.Parse(Packet, Header).IsSuccess())
137       Записывает в PendingConfig.MaxOutputWidth значение Header.FrameWidth
138       Записывает в PendingConfig.MaxOutputHeight значение Header.FrameHeight
140     Иначе
142       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse VP9 header"), TEXT("LibVpx"))
146   Объявляет — FAVResult AVResult = ApplyConfig();
147   Если (AVResult.IsNotSuccess())
149     Возвращает AVResult
153   Если (bKeyFrameRequired)
155     Если (!Packet.bIsKeyframe)
157       Возвращает FAVResult(EAVResult::Error, TEXT("KeyFrame required"), TEXT("LibVpx"))
159     Записывает в bKeyFrameRequired значение false
162   Объявляет — vpx_codec_iter_t Iter = NULL;
163   Объявляет — vpx_image_t* Img;
165   Объявляет — const uint8_t* Buffer = Packet.DataPtr.Get();
166   Если (Packet.DataSize == 0)
168     Записывает в Buffer значение nullptr
171   Объявляет — vpx_codec_err_t VpxResult = ::vpx_codec_decode(Decoder, Buffer, Packet.DataSize, 0, VPX_DL_REALTIME);
172   Если (VpxResult != VPX_CODEC_OK)
174     Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
175     Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_decode. Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
178   Записывает в Img значение vpx_codec_get_frame(Decoder, &Iter)
179   Объявляет — int QP;
180   Записывает в VpxResult значение ::vpx_codec_control(Decoder, VPXD_GET_LAST_QUANTIZER, &QP)
181   Если (VpxResult != VPX_CODEC_OK)
183     Объявляет — FString ErrorString(::vpx_codec_error_detail(Decoder));
184     Вызывает FAVResult::Log(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_control. Setting VPXD_GET_LAST_QUANTIZER, Error: %d, Details: %s"), VpxResult, *ErrorString), TEXT("LibVpx"))
187   Если (Img == nullptr)
189     Возвращает EAVResult::PendingOutput
192   Объявляет — FFrame Frame = {};
193   Записывает в Frame.Width значение Img->d_w
194   Записывает в Frame.Height значение Img->d_h
195   Вызывает Frame.RawData.SetNum(Frame.Width * Frame.Height + (2 * ((Frame.Width + 1) / 2) * ((Frame.Height + 1) / 2)))
196   Вызывает LibVpxUtil::CopyI420( Img->planes[VPX_PLANE_Y], Img->stride[VPX_PLANE_Y], Img->planes[VPX_PLANE_U], Img->stride[VPX_PLANE_U], Img->planes[VPX_PLANE_V], Img->stride[VPX_PLANE_V], Frame.RawData.GetData(), Frame.Width, Frame.RawData.GetData() + Frame.Width * Frame.Height, (Frame.Width + 1) / 2, Frame.RawData.GetData() + Frame.Width * Frame.Height + (((Frame.Width + 1) / 2) * ((Frame.Height + 1) / 2)), (Frame.Width + 1) / 2, Img->d_w, Img->d_h)
204   Записывает в Frame.FrameNumber значение FrameCount++
206   Вызывает Frames.Enqueue(Frame)
208   Возвращает EAVResult::Success
211 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205578"></a>

## TVideoDecoderLibVpxVP9::ReceiveFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 215 · function

```
FAVResult TVideoDecoderLibVpxVP9::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

AST · строки 215–241

```
217 Если (IsOpen())
219   Объявляет — FFrame Frame;
220   Если (Frames.Peek(Frame))
222     Если (!InOutResource.Resolve(this->GetDevice(), FVideoDescriptor(EVideoFormat::YUV420, Frame.Width, Frame.Height)))
224       Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Failed to resolve frame resource"), TEXT("LibVpx"))
227     Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[Frame.RawData.Num()]);
228     Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), Frame.RawData.GetData(), Frame.RawData.Num())
230     Вызывает InOutResource->SetRaw(CopiedData)
232     Вызывает Frames.Pop()
234     Возвращает EAVResult::Success
237   Возвращает EAVResult::PendingInput
240 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("LibVpx"))
```

<a id="sym-205579"></a>

## TVideoDecoderLibVpxVP9::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Decoders/VideoDecoderLibVpxVP9.hpp, строка 244 · function

```
FAVResult TVideoDecoderLibVpxVP9::Destroy()
```

AST · строки 244–263

```
246 Объявляет — EAVResult Result = EAVResult::Success;
248 Если (Decoder != nullptr)
250   Если (bInitialized)
252     Если (::vpx_codec_destroy(Decoder))
254       Записывает в Result значение EAVResult::Error
257   Операция — delete Decoder
258   Записывает в Decoder значение nullptr
261 Записывает в bInitialized значение false
262 Возвращает Result
```

<a id="sym-205580"></a>

## FVideoEncoderConfigLibVpx::FVideoEncoderConfigLibVpx

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 44 · function

```
FVideoEncoderConfigLibVpx::FVideoEncoderConfigLibVpx()
```

AST · строки 44–47

```
45 Инициализирует — : FAVConfig()
46 Пустое тело функции.
```

<a id="sym-205581"></a>

## FVideoEncoderConfigLibVpx::FVideoEncoderConfigLibVpx

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 49 · function

```
FVideoEncoderConfigLibVpx::FVideoEncoderConfigLibVpx(FVideoEncoderConfigLibVpx const & Other)
```

AST · строки 49–52

```
51 Записывает в *this значение Other
```

<a id="sym-205582"></a>

## FVideoEncoderConfigLibVpx::operator =

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 54 · function

```
FVideoEncoderConfigLibVpx & FVideoEncoderConfigLibVpx::operator =(FVideoEncoderConfigLibVpx const & Other)
```

Границы Ctags · строки 54–59

```
56 Вызывает FMemory::Memcpy(*this, Other)
58 Возвращает *this
```

<a id="sym-205583"></a>

## FVideoEncoderConfigLibVpx::operator ==

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 61 · function

```
bool FVideoEncoderConfigLibVpx::operator ==(FVideoEncoderConfigLibVpx const & Other) const
```

AST · строки 61–86

```
63 Возвращает this->Width == Other.Width && this->Height == Other.Height && this->Framerate == Other.Framerate && this->MaxBitrate == Other.MaxBitrate && this->TargetBitrate == Other.TargetBitrate && this->MinBitrate == Other.MinBitrate && this->KeyframeInterval == Other.KeyframeInterval && this->PixelFormat == Other.PixelFormat && this->MinQP == Other.MinQP && this->MaxQP == Other.MaxQP && this->NumberOfCores == Other.NumberOfCores && this->bDenoisingOn == Other.bDenoisingOn && this->bAdaptiveQpMode == Other.bAdaptiveQpMode && this->bAutomaticResizeOn == Other.bAutomaticResizeOn && this->bFlexibleMode == Other.bFlexibleMode && this->InterLayerPrediction == Other.InterLayerPrediction && this->NumberOfSpatialLayers == Other.NumberOfSpatialLayers && this->NumberOfTemporalLayers == Other.NumberOfTemporalLayers && this->NumberOfSimulcastStreams == Other.NumberOfSimulcastStreams && this->ScalabilityMode == Other.ScalabilityMode && this->SameBitrates(Other.Bitrates) && this->SameSpatialLayers(Other.SpatialLayers) && this->SameSimulcastStreams(Other.SimulcastStreams)
```

<a id="sym-205584"></a>

## FVideoEncoderConfigLibVpx::operator !=

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 88 · function

```
bool FVideoEncoderConfigLibVpx::operator !=(FVideoEncoderConfigLibVpx const & Other) const
```

AST · строки 88–91

```
90 Возвращает !(*this == Other)
```

<a id="sym-205585"></a>

## FVideoEncoderConfigLibVpx::SameBitrates

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 93 · function

```
bool FVideoEncoderConfigLibVpx::SameBitrates(const TOptional<int32> OtherBitrates[Video::MaxSpatialLayers][Video::MaxTemporalStreams]) const
```

AST · строки 93–107

```
95 Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; si++)
97   Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ti++)
99     Если (Bitrates[si][ti] != OtherBitrates[si][ti])
101       Возвращает false
106 Возвращает true
```

<a id="sym-205586"></a>

## FVideoEncoderConfigLibVpx::SameSpatialLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 109 · function

```
bool FVideoEncoderConfigLibVpx::SameSpatialLayers(const FSpatialLayer OtherSpatialLayers[Video::MaxSpatialLayers]) const
```

AST · строки 109–120

```
111 Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; si++)
113   Если (SpatialLayers[si] != OtherSpatialLayers[si])
115     Возвращает false
119 Возвращает true
```

<a id="sym-205587"></a>

## FVideoEncoderConfigLibVpx::SameSimulcastStreams

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 122 · function

```
bool FVideoEncoderConfigLibVpx::SameSimulcastStreams(const FSpatialLayer OtherSimulcastStreams[Video::MaxSimulcastStreams]) const
```

AST · строки 122–133

```
124 Цикл — for (size_t si = 0; si < Video::MaxSimulcastStreams; si++)
126   Если (SimulcastStreams[si] != OtherSimulcastStreams[si])
128     Возвращает false
132 Возвращает true
```

<a id="sym-205588"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 137 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,struct FVideoEncoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205589"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 140 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoEncoderConfig & OutConfig,FVideoEncoderConfigLibVpx const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205590"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 143 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,struct FVideoEncoderConfigVP8 const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205591"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigLibVpx.h, строка 146 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigLibVpx & OutConfig,struct FVideoEncoderConfigVP9 const & InConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 765](symbols-0206.md#sym-205671)

<a id="sym-205592"></a>

## TVideoEncoderLibVpxVP8::TVideoEncoderLibVpxVP8

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 41 · prototype

```
TVideoEncoderLibVpxVP8::TVideoEncoderLibVpxVP8()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205593"></a>

## TVideoEncoderLibVpxVP8::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 44 · prototype

```
bool TVideoEncoderLibVpxVP8::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205608)

<a id="sym-205594"></a>

## TVideoEncoderLibVpxVP8::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 45 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205609)

<a id="sym-205595"></a>

## TVideoEncoderLibVpxVP8::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 46 · prototype

```
void TVideoEncoderLibVpxVP8::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205610)

<a id="sym-205596"></a>

## TVideoEncoderLibVpxVP8::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 48 · prototype

```
bool TVideoEncoderLibVpxVP8::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205611)

<a id="sym-205597"></a>

## TVideoEncoderLibVpxVP8::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 50 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205612)

<a id="sym-205598"></a>

## TVideoEncoderLibVpxVP8::SendFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 52 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::SendFrame(TSharedPtr<FVideoResourceCPU> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205613)

<a id="sym-205599"></a>

## TVideoEncoderLibVpxVP8::ReceivePacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 54 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205614)

<a id="sym-205600"></a>

## TVideoEncoderLibVpxVP8::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 63 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::Destroy()
```

[Разбор связанной реализации](symbols-0206.md#sym-205615)

<a id="sym-205601"></a>

## TVideoEncoderLibVpxVP8::MaxIntraTarget

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 64 · prototype

```
uint32_t TVideoEncoderLibVpxVP8::MaxIntraTarget(uint32_t OptimalBuffersize,uint32_t MaxFramerate)
```

[Разбор связанной реализации](symbols-0206.md#sym-205616)

<a id="sym-205602"></a>

## TVideoEncoderLibVpxVP8::GetCpuSpeed

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 65 · prototype

```
int TVideoEncoderLibVpxVP8::GetCpuSpeed(uint32_t Width,uint32_t Height)
```

[Разбор связанной реализации](symbols-0206.md#sym-205617)

<a id="sym-205603"></a>

## TVideoEncoderLibVpxVP8::NumberOfThreads

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 66 · prototype

```
int TVideoEncoderLibVpxVP8::NumberOfThreads(uint32_t Width,uint32_t Height,int Cpus)
```

[Разбор связанной реализации](symbols-0206.md#sym-205618)

<a id="sym-205604"></a>

## TVideoEncoderLibVpxVP8::InitAndSetControlSettings

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 67 · prototype

```
FAVResult TVideoEncoderLibVpxVP8::InitAndSetControlSettings(FVideoEncoderConfigLibVpx const & Config)
```

[Разбор связанной реализации](symbols-0206.md#sym-205619)

<a id="sym-205605"></a>

## TVideoEncoderLibVpxVP8::MaybeUpdatePixelFormat

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 68 · prototype

```
void TVideoEncoderLibVpxVP8::MaybeUpdatePixelFormat(vpx_img_fmt Format)
```

[Разбор связанной реализации](symbols-0206.md#sym-205620)

<a id="sym-205606"></a>

## TVideoEncoderLibVpxVP8::GetEncodedPartitions

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.h, строка 69 · prototype

```
EEncodeResult TVideoEncoderLibVpxVP8::GetEncodedPartitions(uint32 Timestamp,bool bRetransmissionAllowed)
```

[Разбор связанной реализации](symbols-0206.md#sym-205621)

<a id="sym-205607"></a>

## TVideoEncoderLibVpxVP8::~TVideoEncoderLibVpxVP8

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 21 · function

```
TVideoEncoderLibVpxVP8::~TVideoEncoderLibVpxVP8()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Close()
```

<a id="sym-205608"></a>

## TVideoEncoderLibVpxVP8::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 27 · function

```
bool TVideoEncoderLibVpxVP8::IsOpen() const
```

AST · строки 27–30

```
29 Возвращает bIsOpen
```

<a id="sym-205609"></a>

## TVideoEncoderLibVpxVP8::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 33 · function

```
FAVResult TVideoEncoderLibVpxVP8::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 33–44

```
35 Вызывает Close()
37 Вызывает TVideoEncoder<TResource, FVideoEncoderConfigLibVpx>::Open(NewDevice, NewInstance)
39 Записывает в FrameCount значение 0
41 Записывает в bIsOpen значение true
43 Возвращает EAVResult::Success
```

<a id="sym-205610"></a>

## TVideoEncoderLibVpxVP8::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 47 · function

```
void TVideoEncoderLibVpxVP8::Close()
```

AST · строки 47–52

```
49 Вызывает Destroy()
51 Записывает в bIsOpen значение false
```

<a id="sym-205611"></a>

## TVideoEncoderLibVpxVP8::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 55 · function

```
bool TVideoEncoderLibVpxVP8::IsInitialized() const
```

Возвращает результат Encoder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Encoder.IsValid()
```

<a id="sym-205612"></a>

## TVideoEncoderLibVpxVP8::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 61 · function

```
FAVResult TVideoEncoderLibVpxVP8::ApplyConfig()
```

AST · строки 61–209

```
63 Если (IsOpen())
65   Объявляет — FVideoEncoderConfigLibVpx const& PendingConfig = this->GetPendingConfig();
66   Если (this->AppliedConfig != PendingConfig)
68     Если (IsInitialized())
72       Если (this->AppliedConfig.Width != PendingConfig.Width || this->AppliedConfig.Height != PendingConfig.Height || this->AppliedConfig.KeyframeInterval != PendingConfig.KeyframeInterval || this->AppliedConfig.PixelFormat != PendingConfig.PixelFormat || this->AppliedConfig.NumberOfCores != PendingConfig.NumberOfCores || this->AppliedConfig.bDenoisingOn != PendingConfig.bDenoisingOn)
80         Вызывает Destroy()
81         Вызывает FAVResult::Log(EAVResult::Success, TEXT("Re-initializing encoding session"), TEXT("LibVpx"))
83       Иначе
83         Если ( this->AppliedConfig.TargetBitrate != PendingConfig.TargetBitrate || this->AppliedConfig.MaxQP != PendingConfig.MaxQP || this->AppliedConfig.MinQP != PendingConfig.MinQP)
88           Записывает в bSendStream значение PendingConfig.TargetBitrate > 0
89           Записывает в VpxConfig->rc_target_bitrate значение PendingConfig.TargetBitrate / 1000
91           Записывает в VpxConfig->rc_min_quantizer значение PendingConfig.MinQP
92           Записывает в VpxConfig->rc_max_quantizer значение PendingConfig.MaxQP
94           Записывает в RCMaxIntraTarget значение MaxIntraTarget(VpxConfig->rc_buf_optimal_sz, PendingConfig.Framerate)
96           Объявляет — vpx_codec_err_t Result = ::vpx_codec_enc_config_set(Encoder.Get(), VpxConfig.Get());
97           Если (Result != VPX_CODEC_OK)
99             Объявляет — FString ErrorString(::vpx_codec_error_detail(Encoder.Get()));
100             Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error configuring codec, error code: %d, details: %s"), Result, *ErrorString), TEXT("LibVpx"))
104         Иначе
104           Если (this->AppliedConfig.Framerate != PendingConfig.Framerate)
106             Записывает в RCMaxIntraTarget значение MaxIntraTarget(VpxConfig->rc_buf_optimal_sz, PendingConfig.Framerate)
110     Если (!IsInitialized())
112       Объявляет — TOptional<vpx_img_fmt_t> PreviousImgFmt = RawImage ? RawImage->fmt : TOptional<vpx_img_fmt_t>();
114       Объявляет — FAVResult Result = Destroy();
115       Если (Result != EAVResult::Success)
117         Возвращает Result
120       Если (!Encoder.IsValid())
122         Записывает в Encoder значение TUniquePtr<vpx_codec_ctx_t, LibVpxUtil::FCodecContextDeleter>(new vpx_codec_ctx_t, LibVpxUtil::FCodecContextDeleter())
123         Вызывает memset(Encoder.Get(), 0, sizeof(*(Encoder.Get())))
126       Если (!VpxConfig.IsValid())
128         Вызывает VpxConfig.Reset(new vpx_codec_enc_cfg_t)
129         Вызывает memset(VpxConfig.Get(), 0, sizeof(*(VpxConfig.Get())))
133       Объявляет — int NumStreams = 1;
135       Записывает в Timestamp значение 0
136       Записывает в bSendStream значение true
137       Записывает в bKeyFrameRequest значение false
139       Если (::vpx_codec_enc_config_default(vpx_codec_vp8_cx(), VpxConfig.Get(), 0))
141         Возвращает EAVResult::Error
147       Записывает в VpxConfig->g_timebase.num значение 1
148       Записывает в VpxConfig->g_timebase.den значение 90000
149       Записывает в VpxConfig->g_lag_in_frames значение 0
151       Записывает в VpxConfig->g_error_resilient значение 0
153       Записывает в VpxConfig->rc_dropframe_thresh значение 30
154       Записывает в VpxConfig->rc_end_usage значение VPX_CBR
155       Записывает в VpxConfig->g_pass значение VPX_RC_ONE_PASS
157       Записывает в VpxConfig->rc_resize_allowed значение 0
158       Записывает в VpxConfig->rc_min_quantizer значение PendingConfig.MinQP
159       Записывает в VpxConfig->rc_max_quantizer значение PendingConfig.MaxQP
160       Записывает в VpxConfig->rc_undershoot_pct значение 100
161       Записывает в VpxConfig->rc_overshoot_pct значение 15
162       Записывает в VpxConfig->rc_buf_initial_sz значение 500
163       Записывает в VpxConfig->rc_buf_optimal_sz значение 600
164       Записывает в VpxConfig->rc_buf_sz значение 1000
167       Записывает в RCMaxIntraTarget значение MaxIntraTarget(VpxConfig->rc_buf_optimal_sz, PendingConfig.Framerate)
169       Если (PendingConfig.KeyframeInterval > 0)
171         Записывает в VpxConfig->kf_mode значение VPX_KF_AUTO
172         Записывает в VpxConfig->kf_max_dist значение PendingConfig.KeyframeInterval
174       Иначе
176         Записывает в VpxConfig->kf_mode значение VPX_KF_DISABLED
179       Записывает в CpuSpeed значение -6
180       Записывает в CpuSpeedDefault значение CpuSpeed
183       Записывает в CpuSpeed значение GetCpuSpeed(PendingConfig.Width, PendingConfig.Height)
185       Записывает в VpxConfig->g_w значение PendingConfig.Width
186       Записывает в VpxConfig->g_h значение PendingConfig.Height
189       Записывает в VpxConfig->g_threads значение NumberOfThreads(VpxConfig->g_w, VpxConfig->g_h, PendingConfig.NumberOfCores)
194       Записывает в RawImage значение TUniquePtr<vpx_image_t, LibVpxUtil::FImageDeleter>(::vpx_img_wrap(nullptr, PreviousImgFmt.Get(VPX_IMG_FMT_I420), PendingConfig.Width, PendingConfig.Height, 1, NULL), LibVpxUtil::FImageDeleter())
196       Записывает в VpxConfig->rc_target_bitrate значение PendingConfig.TargetBitrate / 1000
198       Если (InitAndSetControlSettings(PendingConfig) != EAVResult::Success)
200         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create TVideoEncoderLibVpxVP8"), TEXT("LibVpx"))
205   Возвращает TVideoEncoder<TResource, FVideoEncoderConfigLibVpx>::ApplyConfig()
208 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
```

<a id="sym-205613"></a>

## TVideoEncoderLibVpxVP8::SendFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 212 · function

```
FAVResult TVideoEncoderLibVpxVP8::SendFrame(TSharedPtr<FVideoResourceCPU> const & Resource,uint32 InTimestamp,bool bForceKeyframe)
```

AST · строки 212–301

```
214 Если (!IsOpen())
216   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
219 Объявляет — FAVResult AVResult = ApplyConfig();
220 Если (AVResult.IsNotSuccess())
222   Возвращает AVResult
225 Если (Resource.IsValid())
227   Объявляет — bool bKeyFrameRequested = bKeyFrameRequest && bSendStream;
228   Если (!bKeyFrameRequested)
230     Записывает в bKeyFrameRequested значение bForceKeyframe
233   Объявляет — bool bSendKeyFrame = bKeyFrameRequested;
234   Объявляет — bool bRetransmissionAllowed = true;
236   Вызывает PendingFrames.Enqueue(FVP8FrameConfig(EBufferFlags::ReferenceAndUpdate, EBufferFlags::None, EBufferFlags::None))
238   Объявляет — vpx_enc_frame_flags_t Flags = bSendKeyFrame ? VPX_EFLAG_FORCE_KF : 0;
240   Вызывает MaybeUpdatePixelFormat(VPX_IMG_FMT_I420)
242   Объявляет — int StrideY = Resource->GetWidth();
243   Объявляет — int StrideUV = (Resource->GetWidth() + 1) / 2;
245   Объявляет — int DataSizeY = StrideY * Resource->GetHeight();
246   Объявляет — int DataSizeUV = StrideUV * ((Resource->GetHeight() + 1) / 2);
248   Записывает в RawImage->planes[VPX_PLANE_Y] значение static_cast<uint8*>(Resource->GetRaw().Get())
249   Записывает в RawImage->planes[VPX_PLANE_U] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY
250   Записывает в RawImage->planes[VPX_PLANE_V] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY + DataSizeUV
251   Записывает в RawImage->stride[VPX_PLANE_Y] значение StrideY
252   Записывает в RawImage->stride[VPX_PLANE_U] значение StrideUV
253   Записывает в RawImage->stride[VPX_PLANE_V] значение StrideUV
255   Если (bSendKeyFrame)
257     Записывает в bKeyFrameRequest значение false
260   Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_FRAME_FLAGS, static_cast<int>(Flags))
261   Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_TEMPORAL_LAYER_ID, 0)
263   Объявляет — uint32_t Duration = 90000 / this->AppliedConfig.Framerate;
265   Объявляет — EEncodeResult EncodeResult = EEncodeResult::Success;
266   Объявляет — int NumTries = 0;
270   Цикл с условием — while (NumTries == 0 || (NumTries == 1 && EncodeResult == EEncodeResult::TargetBitrateOvershoot))
272     Операция — ++NumTries
276     Объявляет — int Result = ::vpx_codec_encode(Encoder.Get(), RawImage.Get(), Timestamp, Duration, 0, VPX_DL_REALTIME);
278     Если (bSendKeyFrame)
280       Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_MAX_INTRA_BITRATE_PCT, RCMaxIntraTarget)
283     Если (Result)
285       Возвращает EAVResult::Error
289     Записывает в EncodeResult значение GetEncodedPartitions(InTimestamp, bRetransmissionAllowed)
292   Обновляет Timestamp операцией += с Duration
294   Возвращает EAVResult::Success
296 Иначе
299   Возвращает EAVResult::Success
```

<a id="sym-205614"></a>

## TVideoEncoderLibVpxVP8::ReceivePacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 304 · function

```
FAVResult TVideoEncoderLibVpxVP8::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 304–317

```
306 Если (IsOpen())
308   Если (Packets.Dequeue(OutPacket))
310     Возвращает EAVResult::Success
313   Возвращает EAVResult::PendingInput
316 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
```

<a id="sym-205615"></a>

## TVideoEncoderLibVpxVP8::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 320 · function

```
FAVResult TVideoEncoderLibVpxVP8::Destroy()
```

AST · строки 320–340

```
322 Объявляет — EAVResult Result = EAVResult::Success;
324 Если (Encoder.IsValid())
326   Вызывает Encoder.Reset()
329 Если (RawImage.IsValid())
331   Вызывает RawImage.Reset()
334 Если (VpxConfig.IsValid())
336   Вызывает VpxConfig.Reset()
339 Возвращает Result
```

<a id="sym-205616"></a>

## TVideoEncoderLibVpxVP8::MaxIntraTarget

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 343 · function

```
uint32_t TVideoEncoderLibVpxVP8::MaxIntraTarget(uint32_t OptimalBuffersize,uint32_t MaxFramerate)
```

AST · строки 343–357

```
351 Объявляет — float ScalePar = 0.5;
352 Объявляет — uint32_t TargetPct = OptimalBuffersize * ScalePar * MaxFramerate / 10;
355 Объявляет — const uint32_t MinIntraTh = 300;
356 Возвращает (TargetPct < MinIntraTh) ? MinIntraTh : TargetPct
```

<a id="sym-205617"></a>

## TVideoEncoderLibVpxVP8::GetCpuSpeed

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 360 · function

```
int TVideoEncoderLibVpxVP8::GetCpuSpeed(uint32_t Width,uint32_t Height)
```

AST · строки 360–370

```
362 Если (Width * Height < 352 * 288)
364   Возвращает (CpuSpeedDefault < -4) ? -4 : CpuSpeedDefault
366 Иначе
368   Возвращает CpuSpeedDefault
```

<a id="sym-205618"></a>

## TVideoEncoderLibVpxVP8::NumberOfThreads

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 373 · function

```
int TVideoEncoderLibVpxVP8::NumberOfThreads(uint32_t Width,uint32_t Height,int Cpus)
```

AST · строки 373–400

```
375 Если (Width * Height >= 1920 * 1080 && Cpus > 8)
377   Возвращает 8
379 Иначе
379   Если (Width * Height > 1280 * 960 && Cpus >= 6)
382     Возвращает 3
384   Иначе
384     Если (Width * Height > 640 * 480 && Cpus >= 3)
389       Если (Cpus >= 6)
391         Возвращает 3
393       Возвращает 2
395     Иначе
398       Возвращает 1
```

<a id="sym-205619"></a>

## TVideoEncoderLibVpxVP8::InitAndSetControlSettings

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 403 · function

```
FAVResult TVideoEncoderLibVpxVP8::InitAndSetControlSettings(FVideoEncoderConfigLibVpx const & Config)
```

AST · строки 403–423

```
405 Объявляет — vpx_codec_flags_t Flags = 0;
406 Обновляет Flags операцией |= с VPX_CODEC_USE_OUTPUT_PARTITION
408 Если (::vpx_codec_enc_init(Encoder.Get(), vpx_codec_vp8_cx(), VpxConfig.Get(), Flags))
410   Возвращает EAVResult::ErrorCreating
413 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_NOISE_SENSITIVITY, static_cast<unsigned int>(Config.bDenoisingOn ? EDenoiserState::DenoiserOnAdaptive : EDenoiserState::DenoiserOff))
416 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_STATIC_THRESHOLD, 1u)
417 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_CPUUSED, CpuSpeed)
418 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_TOKEN_PARTITIONS, static_cast<vp8e_token_partitions>(0))
419 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_MAX_INTRA_BITRATE_PCT, RCMaxIntraTarget)
420 Вызывает SAFECONTROL(Encoder.Get(), VP8E_SET_SCREEN_CONTENT_MODE, 0u)
422 Возвращает EAVResult::Success
```

<a id="sym-205620"></a>

## TVideoEncoderLibVpxVP8::MaybeUpdatePixelFormat

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 426 · function

```
void TVideoEncoderLibVpxVP8::MaybeUpdatePixelFormat(vpx_img_fmt Format)
```

AST · строки 426–436

```
428 Если (RawImage->fmt == Format)
430   Завершает вызов без значения
432 Объявляет — auto Width = RawImage->d_w;
433 Объявляет — auto Height = RawImage->d_h;
434 Вызывает ::vpx_img_free(RawImage.Get())
435 Записывает в RawImage значение TUniquePtr<vpx_image_t, LibVpxUtil::FImageDeleter>(::vpx_img_wrap(nullptr, Format, Width, Height, 1, NULL), LibVpxUtil::FImageDeleter())
```

<a id="sym-205621"></a>

## TVideoEncoderLibVpxVP8::GetEncodedPartitions

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP8.hpp, строка 439 · function

```
TVideoEncoderLibVpxVP8<TResource>::EEncodeResult TVideoEncoderLibVpxVP8::GetEncodedPartitions(uint32 InTimestamp,bool bRetransmissionAllowed)
```

AST · строки 439–536

```
441 Объявляет — vpx_codec_iter_t Iter = nullptr;
443 Объявляет — const vpx_codec_cx_pkt_t* Packet = nullptr;
445 Объявляет — size_t EncodedSize = 0;
446 Записывает в Packet значение ::vpx_codec_get_cx_data(Encoder.Get(), &Iter)
447 Цикл с условием — while (Packet != nullptr)
449   Если (Packet->kind == VPX_CODEC_CX_FRAME_PKT)
451     Обновляет EncodedSize операцией += с Packet->data.frame.sz
454   Записывает в Packet значение ::vpx_codec_get_cx_data(Encoder.Get(), &Iter)
457 Объявляет — TArray<uint8_t> Buffer;
458 Вызывает Buffer.SetNum(EncodedSize)
460 Записывает в Iter значение nullptr
461 Объявляет — size_t EncodedPos = 0;
463 Записывает в Packet значение ::vpx_codec_get_cx_data(Encoder.Get(), &Iter)
464 Цикл с условием — while (Packet != nullptr)
466   Выбор ветви — switch (Packet->kind)
468     Ветка VPX_CODEC_CX_FRAME_PKT
470       Вызывает FMemory::Memcpy(&Buffer.GetData()[EncodedPos], Packet->data.frame.buf, Packet->data.frame.sz)
471       Обновляет EncodedPos операцией += с Packet->data.frame.sz
472       Выходит из ближайшего цикла или switch — break;
474     Ветка default
475       Выходит из ближайшего цикла или switch — break;
479   Если ((Packet->data.frame.flags & VPX_FRAME_IS_FRAGMENT) == 0)
481     Выходит из ближайшего цикла или switch — break;
484   Записывает в Packet значение ::vpx_codec_get_cx_data(Encoder.Get(), &Iter)
487 Если (bSendStream && Packet != nullptr)
489   Если (Buffer.Num() > 0)
491     Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[Buffer.Num()]);
492     Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), Buffer.GetData(), Buffer.Num())
494     Объявляет — int QP = 0;
495     Вызывает SAFECONTROL(Encoder.Get(), VP8E_GET_LAST_QUANTIZER_64, &QP)
497     Объявляет — FCodecSpecificInfo CodecSpecificInfo = {};
499     Объявляет — FCodecSpecificInfoVP8& Info = CodecSpecificInfo.CodecSpecific.VP8;
500     Записывает в Info.bNonReference значение (Packet->data.frame.flags & VPX_FRAME_IS_DROPPABLE) != 0
501     Записывает в Info.TemporalIdx значение 0xff
502     Записывает в Info.bLayerSync значение false
503     Записывает в Info.KeyIdx значение -1
504     Записывает в Info.bUseExplicitDependencies значение true
505     Записывает в Info.ReferencedBuffersCount значение 0
506     Записывает в Info.UpdatedBuffersCount значение 0
508     Объявляет — using namespace UE::AVCodecCore::VP8;
510     Объявляет — FVP8FrameConfig FrameConfig;
511     Вызывает PendingFrames.Dequeue(FrameConfig)
513     Объявляет — bool bIsKeyframe = (Packet->data.frame.flags & VPX_FRAME_IS_KEY) != 0;
514     Цикл — for (int i = 0; i < static_cast<int>(EBufferType::Count); ++i)
516       Если (!bIsKeyframe && FrameConfig.References(static_cast<EBufferType>(i)))
518         Записывает в Info.ReferencedBuffers[Info.ReferencedBuffersCount++] значение i
521       Если (bIsKeyframe || FrameConfig.Updates(static_cast<EBufferType>(i)))
523         Записывает в Info.UpdatedBuffers[Info.UpdatedBuffersCount++] значение i
527     Объявляет — FVideoPacket VideoPacket = FVideoPacket(CopiedData, Buffer.Num(), InTimestamp, ++FrameCount, (uint32_t)QP, bIsKeyframe);
528     Записывает в VideoPacket.CodecSpecificInfo значение CodecSpecificInfo
529     Вызывает Packets.Enqueue(VideoPacket)
531     Возвращает EEncodeResult::Success
535 Возвращает EEncodeResult::Success
```

<a id="sym-205622"></a>

## TVideoEncoderLibVpxVP9::TVideoEncoderLibVpxVP9

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 27 · prototype

```
TVideoEncoderLibVpxVP9::TVideoEncoderLibVpxVP9()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205623"></a>

## TVideoEncoderLibVpxVP9::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 30 · prototype

```
bool TVideoEncoderLibVpxVP9::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205661)

<a id="sym-205624"></a>

## TVideoEncoderLibVpxVP9::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 31 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205662)

<a id="sym-205625"></a>

## TVideoEncoderLibVpxVP9::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 32 · prototype

```
void TVideoEncoderLibVpxVP9::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205663)

<a id="sym-205626"></a>

## TVideoEncoderLibVpxVP9::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 34 · prototype

```
bool TVideoEncoderLibVpxVP9::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205664)

<a id="sym-205627"></a>

## TVideoEncoderLibVpxVP9::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 36 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205665)

<a id="sym-205628"></a>

## TVideoEncoderLibVpxVP9::SendFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 38 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::SendFrame(TSharedPtr<FVideoResourceCPU> const & Resource,uint32 Timestamp,bool bTriggerKeyFrame=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205666)

<a id="sym-205629"></a>

## TVideoEncoderLibVpxVP9::ReceivePacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 40 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205667)

<a id="sym-205630"></a>

## TVideoEncoderLibVpxVP9::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 43 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::Destroy()
```

[Разбор связанной реализации](symbols-0206.md#sym-205668)

<a id="sym-205631"></a>

## TVideoEncoderLibVpxVP9::MaxIntraTarget

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 44 · prototype

```
uint32 TVideoEncoderLibVpxVP9::MaxIntraTarget(uint32 OptimalBuffersize,uint32 MaxFramerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-205632"></a>

## TVideoEncoderLibVpxVP9::NumberOfThreads

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 45 · prototype

```
int TVideoEncoderLibVpxVP9::NumberOfThreads(uint32 Width,uint32 Height,int Cpus)
```

Реализация для этой записи пока не установлена.

<a id="sym-205633"></a>

## TVideoEncoderLibVpxVP9::InitAndSetControlSettings

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 46 · prototype

```
FAVResult TVideoEncoderLibVpxVP9::InitAndSetControlSettings(FVideoEncoderConfigLibVpx const & Config)
```

[Разбор связанной реализации](symbols-0206.md#sym-205671)

<a id="sym-205634"></a>

## TVideoEncoderLibVpxVP9::ExplicitlyConfiguredSpatialLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 47 · prototype

```
bool TVideoEncoderLibVpxVP9::ExplicitlyConfiguredSpatialLayers(FVideoEncoderConfigLibVpx const & Config) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205685)

<a id="sym-205635"></a>

## TVideoEncoderLibVpxVP9::UpdatePerformanceFlags

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 48 · prototype

```
void TVideoEncoderLibVpxVP9::UpdatePerformanceFlags(FVideoEncoderConfigLibVpx const & Config)
```

[Разбор связанной реализации](symbols-0206.md#sym-205686)

<a id="sym-205636"></a>

## TVideoEncoderLibVpxVP9::CreateScalabilityStructureFromConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 49 · prototype

```
TUniquePtr<FScalableVideoController> TVideoEncoderLibVpxVP9::CreateScalabilityStructureFromConfig(FVideoEncoderConfigLibVpx const & Config)
```

[Разбор связанной реализации](symbols-0206.md#sym-205672)

<a id="sym-205637"></a>

## TVideoEncoderLibVpxVP9::SetSvcRates

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 50 · prototype

```
bool TVideoEncoderLibVpxVP9::SetSvcRates(FVideoEncoderConfigLibVpx const & Config,const FVideoBitrateAllocation & Allocation)
```

[Разбор связанной реализации](symbols-0206.md#sym-205684)

<a id="sym-205638"></a>

## TVideoEncoderLibVpxVP9::MaybeRewrapRawWithFormat

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 51 · prototype

```
void TVideoEncoderLibVpxVP9::MaybeRewrapRawWithFormat(const vpx_img_fmt Format)
```

[Разбор связанной реализации](symbols-0206.md#sym-205688)

<a id="sym-205639"></a>

## TVideoEncoderLibVpxVP9::GetActiveLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 52 · prototype

```
TTuple<size_t,size_t> TVideoEncoderLibVpxVP9::GetActiveLayers(const FVideoBitrateAllocation & Allocation)
```

[Разбор связанной реализации](symbols-0206.md#sym-205689)

<a id="sym-205640"></a>

## TVideoEncoderLibVpxVP9::EnableSpatialLayer

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 56 · prototype

```
void TVideoEncoderLibVpxVP9::EnableSpatialLayer(int Sid)
```

[Разбор связанной реализации](symbols-0206.md#sym-205673)

Комментарий исходника

```
Configures which spatial layers libvpx should encode according to
configuration provided by SvcController.
```

<a id="sym-205641"></a>

## TVideoEncoderLibVpxVP9::DisableSpatialLayer

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 57 · prototype

```
void TVideoEncoderLibVpxVP9::DisableSpatialLayer(int Sid)
```

[Разбор связанной реализации](symbols-0206.md#sym-205674)

<a id="sym-205642"></a>

## TVideoEncoderLibVpxVP9::SetActiveSpatialLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 58 · prototype

```
void TVideoEncoderLibVpxVP9::SetActiveSpatialLayers()
```

[Разбор связанной реализации](symbols-0206.md#sym-205675)

<a id="sym-205643"></a>

## TVideoEncoderLibVpxVP9::DeliverBufferedFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 60 · prototype

```
void TVideoEncoderLibVpxVP9::DeliverBufferedFrame(bool bEndOfPicture)
```

[Разбор связанной реализации](symbols-0206.md#sym-205677)

<a id="sym-205644"></a>

## TVideoEncoderLibVpxVP9::PopulateCodecSpecific

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 61 · prototype

```
bool TVideoEncoderLibVpxVP9::PopulateCodecSpecific(FCodecSpecificInfo * CodecSpecificInfo,TOptional<int> * SpatialIdx,TOptional<int> * TemporalIdx,const vpx_codec_cx_pkt & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205678)

<a id="sym-205645"></a>

## TVideoEncoderLibVpxVP9::FillReferenceIndices

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 62 · prototype

```
void TVideoEncoderLibVpxVP9::FillReferenceIndices(const vpx_codec_cx_pkt & Packet,const size_t PicNum,const bool bInterLayerPredicted,FCodecSpecificInfoVP9 * Info)
```

[Разбор связанной реализации](symbols-0206.md#sym-205680)

<a id="sym-205646"></a>

## TVideoEncoderLibVpxVP9::UpdateReferenceBuffers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 63 · prototype

```
void TVideoEncoderLibVpxVP9::UpdateReferenceBuffers(const vpx_codec_cx_pkt & Packet,size_t PicNum)
```

[Разбор связанной реализации](symbols-0206.md#sym-205681)

<a id="sym-205647"></a>

## TVideoEncoderLibVpxVP9::SetReferences

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 64 · prototype

```
vpx_svc_ref_frame_config_t TVideoEncoderLibVpxVP9::SetReferences(TArray<FScalableVideoController::FLayerFrameConfig> & LayerFrames)
```

[Разбор связанной реализации](symbols-0206.md#sym-205682)

<a id="sym-205648"></a>

## TVideoEncoderLibVpxVP9::SetReferences

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 65 · prototype

```
vpx_svc_ref_frame_config_t TVideoEncoderLibVpxVP9::SetReferences(bool bIsKeyPic,int FirstActiveSpatialLayerId)
```

[Разбор связанной реализации](symbols-0206.md#sym-205683)

<a id="sym-205649"></a>

## TVideoEncoderLibVpxVP9::operator ==

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 70 · function

```
bool TVideoEncoderLibVpxVP9::operator ==(const FRefFrameBuffer & Lhs,const FRefFrameBuffer & Rhs)
```

AST · строки 70–73

```
72 Возвращает Lhs.PicNum == Rhs.PicNum && Lhs.SpatialLayerId == Rhs.SpatialLayerId && Lhs.TemporalLayerId == Rhs.TemporalLayerId
```

<a id="sym-205650"></a>

## TVideoEncoderLibVpxVP9::GetDefaultPerformanceFlags

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 105 · prototype

```
FPerformanceFlags TVideoEncoderLibVpxVP9::GetDefaultPerformanceFlags()
```

[Разбор связанной реализации](symbols-0206.md#sym-205659)

<a id="sym-205651"></a>

## TVideoEncoderLibVpxVP9::FInputImage::FInputImage

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 116 · function

```
TVideoEncoderLibVpxVP9::FInputImage::FInputImage(uint32 Timestamp)
```

AST · строки 116–119

```
117 Инициализирует — : Timestamp(Timestamp)
118 Пустое тело функции.
```

<a id="sym-205652"></a>

## TVideoEncoderLibVpxVP9::FEncodedImage::GetEncodedData

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 127 · function

```
TArray<uint8> TVideoEncoderLibVpxVP9::FEncodedImage::GetEncodedData()
```

AST · строки 127–130

```
129 Возвращает EncodedData
```

<a id="sym-205653"></a>

## TVideoEncoderLibVpxVP9::FEncodedImage::SetEncodedData

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 132 · function

```
void TVideoEncoderLibVpxVP9::FEncodedImage::SetEncodedData(TArray<uint8> InEncodedData)
```

AST · строки 132–136

```
134 Записывает в EncodedData значение InEncodedData
135 Записывает в Size значение InEncodedData.Num()
```

<a id="sym-205654"></a>

## TVideoEncoderLibVpxVP9::FEncodedImage::GetSize

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 138 · function

```
size_t TVideoEncoderLibVpxVP9::FEncodedImage::GetSize() const
```

AST · строки 138–141

```
140 Возвращает Size
```

<a id="sym-205655"></a>

## TVideoEncoderLibVpxVP9::FEncodedImage::SetSize

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 143 · function

```
void TVideoEncoderLibVpxVP9::FEncodedImage::SetSize(size_t NewSize)
```

AST · строки 143–148

```
146 Вызывает check(NewSize <= NewSize == 0 ? 0 : Capacity())
147 Записывает в Size значение NewSize
```

<a id="sym-205656"></a>

## TVideoEncoderLibVpxVP9::FEncodedImage::Capacity

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 160 · function

```
size_t TVideoEncoderLibVpxVP9::FEncodedImage::Capacity() const
```

Возвращает результат EncodedData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает EncodedData.Num()
```

<a id="sym-205657"></a>

## TVideoEncoderLibVpxVP9::GetEncodedLayerFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 214 · prototype

```
void TVideoEncoderLibVpxVP9::GetEncodedLayerFrame(const vpx_codec_cx_pkt * Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205676)

<a id="sym-205658"></a>

## Internal::EncoderOutputCodedPacketCallback

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.h, строка 220 · function

```
void Internal::EncoderOutputCodedPacketCallback(vpx_codec_cx_pkt * Packet,void * UserData)
```

AST · строки 220–223

```
222 Вызывает static_cast<TVideoEncoderLibVpxVP9<TResource>*>(UserData)->GetEncodedLayerFrame(Packet)
```

<a id="sym-205659"></a>

## TVideoEncoderLibVpxVP9::GetDefaultPerformanceFlags

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 27 · function

```
TVideoEncoderLibVpxVP9<TResource>::FPerformanceFlags TVideoEncoderLibVpxVP9::GetDefaultPerformanceFlags()
```

AST · строки 27–49

```
29 Объявляет — FPerformanceFlags Flags;
30 Записывает в Flags.bUsePerLayerSpeed значение true
35 Вызывает Flags.SettingsByResolution.Add(0, FParameterSet{ .BaseLayerSpeed = 5, .HighLayerSpeed = 8, .DeblockMode = 1, .bAllowDenoising = true })
40 Вызывает Flags.SettingsByResolution.Add(352 * 288, FParameterSet{ .BaseLayerSpeed = 7, .HighLayerSpeed = 8, .DeblockMode = 0, .bAllowDenoising = true })
46 Вызывает Flags.SettingsByResolution.Add(1920 * 1080, FParameterSet{ .BaseLayerSpeed = 9, .HighLayerSpeed = 9, .DeblockMode = 0, .bAllowDenoising = false })
48 Возвращает Flags
```

<a id="sym-205660"></a>

## TVideoEncoderLibVpxVP9::~TVideoEncoderLibVpxVP9

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 52 · function

```
TVideoEncoderLibVpxVP9::~TVideoEncoderLibVpxVP9()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Close()
```

<a id="sym-205661"></a>

## TVideoEncoderLibVpxVP9::IsOpen

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 58 · function

```
bool TVideoEncoderLibVpxVP9::IsOpen() const
```

AST · строки 58–61

```
60 Возвращает bIsOpen
```

<a id="sym-205662"></a>

## TVideoEncoderLibVpxVP9::Open

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 64 · function

```
FAVResult TVideoEncoderLibVpxVP9::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 64–75

```
66 Вызывает Close()
68 Вызывает TVideoEncoder<TResource, FVideoEncoderConfigLibVpx>::Open(NewDevice, NewInstance)
70 Записывает в FrameCount значение 0
72 Записывает в bIsOpen значение true
74 Возвращает EAVResult::Success
```

<a id="sym-205663"></a>

## TVideoEncoderLibVpxVP9::Close

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 78 · function

```
void TVideoEncoderLibVpxVP9::Close()
```

AST · строки 78–83

```
80 Вызывает Destroy()
82 Записывает в bIsOpen значение false
```

<a id="sym-205664"></a>

## TVideoEncoderLibVpxVP9::IsInitialized

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 86 · function

```
bool TVideoEncoderLibVpxVP9::IsInitialized() const
```

Возвращает результат Encoder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Encoder.IsValid()
```

<a id="sym-205665"></a>

## TVideoEncoderLibVpxVP9::ApplyConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 92 · function

```
FAVResult TVideoEncoderLibVpxVP9::ApplyConfig()
```

AST · строки 92–353

```
94 Если (IsOpen())
107   Объявляет — FVideoEncoderConfigLibVpx& PendingConfig = this->EditPendingConfig();
108   Если (PendingConfig.bAutomaticResizeOn)
111     Записывает в PendingConfig.Width значение PendingConfig.Width & (~1)
112     Записывает в PendingConfig.Height значение PendingConfig.Height & (~1)
114   Если (this->AppliedConfig != PendingConfig)
116     Если (IsInitialized())
118       Если (this->AppliedConfig.Width == PendingConfig.Width && this->AppliedConfig.Height == PendingConfig.Height && this->AppliedConfig.KeyframeInterval == PendingConfig.KeyframeInterval && this->AppliedConfig.PixelFormat == PendingConfig.PixelFormat && this->AppliedConfig.MinQP == PendingConfig.MinQP && this->AppliedConfig.MaxQP == PendingConfig.MaxQP && this->AppliedConfig.NumberOfCores == PendingConfig.NumberOfCores && this->AppliedConfig.bDenoisingOn == PendingConfig.bDenoisingOn && this->AppliedConfig.bAdaptiveQpMode == PendingConfig.bAdaptiveQpMode && this->AppliedConfig.bAutomaticResizeOn == PendingConfig.bAutomaticResizeOn && this->AppliedConfig.bFlexibleMode == PendingConfig.bFlexibleMode && this->AppliedConfig.InterLayerPrediction == PendingConfig.InterLayerPrediction && this->AppliedConfig.NumberOfSpatialLayers == PendingConfig.NumberOfSpatialLayers && this->AppliedConfig.NumberOfTemporalLayers == PendingConfig.NumberOfTemporalLayers && this->AppliedConfig.NumberOfSimulcastStreams == PendingConfig.NumberOfSimulcastStreams && this->AppliedConfig.ScalabilityMode == PendingConfig.ScalabilityMode)
135         Объявляет — FVideoBitrateAllocation NewAllocation;
136         Цикл — for (size_t si = 0; si < Video::MaxSpatialLayers; ++si)
138           Цикл — for (size_t ti = 0; ti < Video::MaxTemporalStreams; ++ti)
140             Вызывает NewAllocation.SetBitrate(si, ti, PendingConfig.Bitrates[si][ti].Get(0))
144         Если (!SetSvcRates(PendingConfig, NewAllocation))
146           Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to set new bitrate allocation"), TEXT("LibVpx"))
149       Иначе
152         Вызывает Destroy()
153         Вызывает FAVResult::Log(EAVResult::Success, TEXT("Re-initializing encoding session"), TEXT("LibVpx"))
157     Если (!IsInitialized())
159       Объявляет — TOptional<vpx_img_fmt_t> PreviousImgFmt = RawImage ? RawImage->fmt : TOptional<vpx_img_fmt_t>();
161       Объявляет — FAVResult Result = Destroy();
162       Если (Result != EAVResult::Success)
164         Возвращает Result
167       Если (!Encoder.IsValid())
169         Записывает в Encoder значение TUniquePtr<vpx_codec_ctx_t, LibVpxUtil::FCodecContextDeleter>(new vpx_codec_ctx_t, LibVpxUtil::FCodecContextDeleter())
170         Вызывает memset(Encoder.Get(), 0, sizeof(vpx_codec_ctx_t))
173       Если (!VpxConfig.IsValid())
175         Вызывает VpxConfig.Reset(new vpx_codec_enc_cfg_t)
176         Вызывает memset(VpxConfig.Get(), 0, sizeof(vpx_codec_enc_cfg_t))
179       Если (!SvcParams.IsValid())
181         Вызывает SvcParams.Reset(new vpx_svc_extra_cfg_t)
182         Вызывает memset(SvcParams.Get(), 0, sizeof(vpx_svc_extra_cfg_t))
185       Записывает в Timestamp значение 0
186       Записывает в bForceKeyFrame значение true
187       Записывает в PicsSinceKey значение 0
189       Если (PendingConfig.ScalabilityMode != EScalabilityMode::None)
191         Записывает в SvcController значение CreateScalabilityStructure(PendingConfig.ScalabilityMode)
192         Если (!SvcController)
194           Возвращает FAVResult(EAVResult::Error, TEXT("Failed to create scalability structure"), TEXT("LibVpx"))
197         Объявляет — FScalableVideoController::FStreamLayersConfig Info = SvcController->StreamConfig();
198         Записывает в NumSpatialLayers значение Info.NumSpatialLayers
199         Записывает в NumTemporalLayers значение Info.NumTemporalLayers
200         Записывает в InterLayerPrediction значение ScalabilityModeToInterLayerPredMode(PendingConfig.ScalabilityMode)
202       Иначе
204         Записывает в NumSpatialLayers значение PendingConfig.NumberOfSpatialLayers
205         Вызывает check(NumSpatialLayers > 0)
206         Записывает в NumTemporalLayers значение PendingConfig.NumberOfTemporalLayers
207         Если (NumTemporalLayers == 0)
209           Записывает в NumTemporalLayers значение 1
211         Записывает в InterLayerPrediction значение PendingConfig.InterLayerPrediction
212         Записывает в SvcController значение CreateScalabilityStructureFromConfig(PendingConfig)
215       Записывает в bIsSvc значение (NumSpatialLayers > 1 || NumTemporalLayers > 1)
217       Объявляет — vpx_codec_err_t Res = ::vpx_codec_enc_config_default(vpx_codec_vp9_cx(), VpxConfig.Get(), 0);
218       Если (Res != VPX_CODEC_OK)
220         Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error executing ::vpx_codec_enc_config_default. Error: %d"), Res), TEXT("LibVpx"))
223       Объявляет — vpx_img_fmt_t PixelFormat = VPX_IMG_FMT_NONE;
224       Объявляет — unsigned int BitsForStorage = 8;
225       Выбор ветви — switch (Profile)
227         Ветка EProfile::Profile0
228           Записывает в PixelFormat значение PreviousImgFmt.Get(VPX_IMG_FMT_I420)
229           Записывает в BitsForStorage значение 8
230           Записывает в VpxConfig->g_bit_depth значение VPX_BITS_8
231           Записывает в VpxConfig->g_profile значение 0
232           Записывает в VpxConfig->g_input_bit_depth значение 8
233           Выходит из ближайшего цикла или switch — break;
234         Ветка EProfile::Profile1
237           Вызывает checkNoEntry()
238           Выходит из ближайшего цикла или switch — break;
239         Ветка EProfile::Profile2
240           Записывает в PixelFormat значение VPX_IMG_FMT_I42016
241           Записывает в BitsForStorage значение 16
242           Записывает в VpxConfig->g_bit_depth значение VPX_BITS_10
243           Записывает в VpxConfig->g_profile значение 2
244           Записывает в VpxConfig->g_input_bit_depth значение 10
245           Выходит из ближайшего цикла или switch — break;
246         Ветка EProfile::Profile3
248           Вызывает checkNoEntry()
249           Выходит из ближайшего цикла или switch — break;
255       Записывает в RawImage значение TUniquePtr<vpx_image_t, LibVpxUtil::FImageDeleter>(::vpx_img_wrap(nullptr, PixelFormat, PendingConfig.Width, PendingConfig.Height, 1, NULL), LibVpxUtil::FImageDeleter())
256       Записывает в RawImage->bit_depth значение BitsForStorage
260       Записывает в VpxConfig->g_w значение PendingConfig.Width
261       Записывает в VpxConfig->g_h значение PendingConfig.Height
262       Записывает в VpxConfig->rc_target_bitrate значение PendingConfig.MinBitrate
263       Записывает в VpxConfig->g_error_resilient значение bIsSvc ? VPX_ERROR_RESILIENT_DEFAULT : 0
265       Записывает в VpxConfig->g_timebase.num значение 1
266       Записывает в VpxConfig->g_timebase.den значение 90000
267       Записывает в VpxConfig->g_lag_in_frames значение 0
268       Записывает в VpxConfig->g_threads значение 1
269       Записывает в VpxConfig->rc_dropframe_thresh значение 0
270       Записывает в VpxConfig->rc_end_usage значение VPX_CBR
271       Записывает в VpxConfig->g_pass значение VPX_RC_ONE_PASS
272       Записывает в VpxConfig->rc_min_quantizer значение PendingConfig.MinQP
273       Записывает в VpxConfig->rc_max_quantizer значение PendingConfig.MaxQP
274       Записывает в VpxConfig->rc_undershoot_pct значение 50
275       Записывает в VpxConfig->rc_overshoot_pct значение 50
276       Записывает в VpxConfig->rc_buf_initial_sz значение 500
277       Записывает в VpxConfig->rc_buf_optimal_sz значение 600
278       Записывает в VpxConfig->rc_buf_sz значение 1000
280       Записывает в RCMaxIntraTarget значение MaxIntraTarget(VpxConfig->rc_buf_optimal_sz, PendingConfig.Framerate)
282       Записывает в VpxConfig->kf_mode значение VPX_KF_DISABLED
285       Записывает в VpxConfig->kf_max_dist значение PendingConfig.KeyframeInterval
286       Записывает в VpxConfig->kf_min_dist значение VpxConfig->kf_max_dist
287       Записывает в VpxConfig->rc_resize_allowed значение PendingConfig.bAutomaticResizeOn ? 1 : 0
290       Записывает в VpxConfig->g_threads значение NumberOfThreads(VpxConfig->g_w, VpxConfig->g_h, PendingConfig.NumberOfCores)
292       Записывает в bIsFlexibleMode значение PendingConfig.bFlexibleMode
294       Записывает в bExternalRefControl значение true
296       Если (NumTemporalLayers == 1)
298         Вызывает Gof.SetGofInfo(ETemporalStructureMode::TemporalStructureMode1)
299         Записывает в VpxConfig->temporal_layering_mode значение VP9E_TEMPORAL_LAYERING_MODE_NOLAYERING
300         Записывает в VpxConfig->ts_number_layers значение 1
301         Записывает в VpxConfig->ts_rate_decimator[0] значение 1
302         Записывает в VpxConfig->ts_periodicity значение 1
303         Записывает в VpxConfig->ts_layer_id[0] значение 0
305       Иначе
305         Если (NumTemporalLayers == 2)
307           Вызывает Gof.SetGofInfo(ETemporalStructureMode::TemporalStructureMode2)
308           Записывает в VpxConfig->temporal_layering_mode значение VP9E_TEMPORAL_LAYERING_MODE_0101
309           Записывает в VpxConfig->ts_number_layers значение 2
310           Записывает в VpxConfig->ts_rate_decimator[0] значение 2
311           Записывает в VpxConfig->ts_rate_decimator[1] значение 1
312           Записывает в VpxConfig->ts_periodicity значение 2
313           Записывает в VpxConfig->ts_layer_id[0] значение 0
314           Записывает в VpxConfig->ts_layer_id[1] значение 1
316         Иначе
316           Если (NumTemporalLayers == 3)
318             Вызывает Gof.SetGofInfo(ETemporalStructureMode::TemporalStructureMode3)
319             Записывает в VpxConfig->temporal_layering_mode значение VP9E_TEMPORAL_LAYERING_MODE_0212
320             Записывает в VpxConfig->ts_number_layers значение 3
321             Записывает в VpxConfig->ts_rate_decimator[0] значение 4
322             Записывает в VpxConfig->ts_rate_decimator[1] значение 2
323             Записывает в VpxConfig->ts_rate_decimator[2] значение 1
324             Записывает в VpxConfig->ts_periodicity значение 4
325             Записывает в VpxConfig->ts_layer_id[0] значение 0
326             Записывает в VpxConfig->ts_layer_id[1] значение 2
327             Записывает в VpxConfig->ts_layer_id[2] значение 1
328             Записывает в VpxConfig->ts_layer_id[3] значение 2
330           Иначе
332             Возвращает EAVResult::Error
335       Если (bExternalRefControl)
337         Записывает в VpxConfig->temporal_layering_mode значение VP9E_TEMPORAL_LAYERING_MODE_BYPASS
340       Вызывает RefBuf.SetNum(8)
342       Если (InitAndSetControlSettings(PendingConfig) != EAVResult::Success)
344         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create TVideoEncoderLibVpxVP9"), TEXT("LibVpx"))
349   Возвращает TVideoEncoder<TResource, FVideoEncoderConfigLibVpx>::ApplyConfig()
352 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
```

<a id="sym-205666"></a>

## TVideoEncoderLibVpxVP9::SendFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 356 · function

```
FAVResult TVideoEncoderLibVpxVP9::SendFrame(TSharedPtr<FVideoResourceCPU> const & Resource,uint32 InTimestamp,bool bTriggerKeyFrame)
```

AST · строки 356–605

```
358 Если (!IsOpen())
360   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
363 Объявляет — FAVResult AVResult = ApplyConfig();
364 Если (AVResult.IsNotSuccess())
366   Возвращает AVResult
369 Если (Resource.IsValid())
371   Если (NumActiveSpatialLayers == 0)
374     Возвращает EAVResult::Success
377   Если (bTriggerKeyFrame)
379     Записывает в bForceKeyFrame значение true
382   Если (PicsSinceKey + 1 == static_cast<size_t>(this->AppliedConfig.KeyframeInterval))
384     Записывает в bForceKeyFrame значение true
387   Если (SvcController)
389     Записывает в LayerFrames значение SvcController->NextFrameConfig(bForceKeyFrame)
390     Если (LayerFrames.IsEmpty())
392       Возвращает EAVResult::Error
394     Если (LayerFrames[0].GetIsKeyframe())
396       Записывает в bForceKeyFrame значение true
400   Объявляет — vpx_svc_layer_id_t LayerId = { 0 };
401   Если (!bForceKeyFrame)
403     Объявляет — const size_t GofIdx = (PicsSinceKey + 1) % Gof.NumFramesInGof;
404     Записывает в LayerId.temporal_layer_id значение Gof.TemporalIdx[GofIdx]
406     Если (bForceAllActiveLayers)
408       Записывает в LayerId.spatial_layer_id значение FirstActiveLayer
409       Записывает в bForceAllActiveLayers значение false
412     Вызывает check(LayerId.spatial_layer_id <= NumActiveSpatialLayers)
413     Если (LayerId.spatial_layer_id >= NumActiveSpatialLayers)
416       Возвращает EAVResult::Success
423   Цикл — for (int sl_idx = 0; sl_idx < NumSpatialLayers; ++sl_idx)
425     Записывает в LayerId.temporal_layer_id_per_spatial[sl_idx] значение LayerId.temporal_layer_id
428   Если (LayerId.spatial_layer_id < FirstActiveLayer)
430     Записывает в LayerId.spatial_layer_id значение FirstActiveLayer
433   Если (SvcController)
435     Записывает в LayerId.spatial_layer_id значение LayerFrames[0].GetSpatialId()
436     Записывает в LayerId.temporal_layer_id значение LayerFrames[0].GetTemporalId()
437     Перебор — for (const auto& Layer : LayerFrames)
439       Записывает в LayerId.temporal_layer_id_per_spatial[Layer.GetSpatialId()] значение Layer.GetTemporalId()
441     Вызывает SetActiveSpatialLayers()
444   Если (bIsSvc && PerformanceFlags.bUsePerLayerSpeed)
447     Объявляет — bool bSpeedUpdated = false;
448     Цикл — for (int sl_idx = 0; sl_idx < NumSpatialLayers; ++sl_idx)
450       Объявляет — const int TargetSpeed = LayerId.temporal_layer_id_per_spatial[sl_idx] == 0 ? PerformanceFlagsBySpatialIndex[sl_idx].BaseLayerSpeed : PerformanceFlagsBySpatialIndex[sl_idx].HighLayerSpeed;
454       Если (SvcParams->speed_per_layer[sl_idx] != TargetSpeed)
456         Записывает в SvcParams->speed_per_layer[sl_idx] значение TargetSpeed
457         Записывает в bSpeedUpdated значение true
460     Если (bSpeedUpdated)
462       Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_PARAMETERS, SvcParams.Get())
466   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_LAYER_ID, &LayerId)
468   Если (NumSpatialLayers > 1)
471     Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_FRAME_DROP_LAYER, SvcDropFrame.Get())
474   Если (bVpxConfigChanged)
476     Объявляет — vpx_codec_err_t Result = ::vpx_codec_enc_config_set(Encoder.Get(), VpxConfig.Get());
477     Если (Result != VPX_CODEC_OK)
479       Объявляет — FString ErrorString(::vpx_codec_error_detail(Encoder.Get()));
480       Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error configuring encoder, error code: %d, details: %s"), Result, *ErrorString), TEXT("LibVpx"))
483     Если (!PerformanceFlags.bUsePerLayerSpeed)
487       Цикл — for (int i = NumSpatialLayers - 1; i >= 0; --i)
489         Если (VpxConfig->ss_target_bitrate[i] > 0)
491           Объявляет — int Width = (SvcParams->scaling_factor_num[i] * VpxConfig->g_w) / SvcParams->scaling_factor_den[i];
492           Объявляет — int Height = (SvcParams->scaling_factor_num[i] * VpxConfig->g_h) / SvcParams->scaling_factor_den[i];
494           Объявляет — TArray<int> ResolutionArray;
495           Вызывает PerformanceFlags.SettingsByResolution.GenerateKeyArray(ResolutionArray)
496           Объявляет — size_t Index = Algo::LowerBound(ResolutionArray, Width * Height);
497           Если (Index > 0)
499             Операция — --Index
502           Объявляет — int Speed = PerformanceFlags.SettingsByResolution[ResolutionArray[Index]].BaseLayerSpeed;
504           Вызывает SAFECONTROLVP9(Encoder.Get(), VP8E_SET_CPUUSED, Speed)
505           Выходит из ближайшего цикла или switch — break;
509     Записывает в bVpxConfigChanged значение false
512   Записывает в InputImage значение MakeUnique<FInputImage>(InTimestamp)
514   Выбор ветви — switch (Profile)
516     Ветка EProfile::Profile0
518       Объявляет — int StrideY = Resource->GetWidth();
519       Объявляет — int StrideUV = (Resource->GetWidth() + 1) / 2;
521       Объявляет — int DataSizeY = StrideY * Resource->GetHeight();
522       Объявляет — int DataSizeUV = StrideUV * ((Resource->GetHeight() + 1) / 2);
524       Записывает в RawImage->planes[VPX_PLANE_Y] значение static_cast<uint8*>(Resource->GetRaw().Get())
525       Записывает в RawImage->planes[VPX_PLANE_U] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY
526       Записывает в RawImage->planes[VPX_PLANE_V] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY + DataSizeUV
527       Записывает в RawImage->stride[VPX_PLANE_Y] значение StrideY
528       Записывает в RawImage->stride[VPX_PLANE_U] значение StrideUV
529       Записывает в RawImage->stride[VPX_PLANE_V] значение StrideUV
531       Выходит из ближайшего цикла или switch — break;
533     Ветка EProfile::Profile1
534       Вызывает checkNoEntry()
535       Выходит из ближайшего цикла или switch — break;
536     Ветка EProfile::Profile2
538       Объявляет — int StrideY = Resource->GetWidth();
539       Объявляет — int StrideUV = (Resource->GetWidth() + 1) / 2;
541       Объявляет — int DataSizeY = 2 * StrideY * Resource->GetHeight();
542       Объявляет — int DataSizeUV = 2 * StrideUV * ((Resource->GetHeight() + 1) / 2);
544       Записывает в RawImage->planes[VPX_PLANE_Y] значение static_cast<uint8*>(Resource->GetRaw().Get())
545       Записывает в RawImage->planes[VPX_PLANE_U] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY
546       Записывает в RawImage->planes[VPX_PLANE_V] значение static_cast<uint8*>(Resource->GetRaw().Get()) + DataSizeY + DataSizeUV
547       Записывает в RawImage->stride[VPX_PLANE_Y] значение StrideY * 2
548       Записывает в RawImage->stride[VPX_PLANE_U] значение StrideUV * 2
549       Записывает в RawImage->stride[VPX_PLANE_V] значение StrideUV * 2
551     Ветка EProfile::Profile3
552       Вызывает checkNoEntry()
553       Выходит из ближайшего цикла или switch — break;
556   Объявляет — vpx_enc_frame_flags_t Flags = 0;
557   Если (bForceKeyFrame)
559     Записывает в Flags значение VPX_EFLAG_FORCE_KF
562   Если (SvcController)
564     Объявляет — vpx_svc_ref_frame_config_t RefConfig = SetReferences(LayerFrames);
565     Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_REF_FRAME_CONFIG, &RefConfig)
567   Иначе
567     Если (bExternalRefControl)
569       Объявляет — vpx_svc_ref_frame_config_t RefConfig = SetReferences(bForceKeyFrame, LayerId.spatial_layer_id);
570       Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_REF_FRAME_CONFIG, &RefConfig)
573   Записывает в bFirstFrameInPicture значение true
582   Объявляет — uint32_t Duration = static_cast<uint32_t>(90000 / this->AppliedConfig.Framerate);
584   Объявляет — const vpx_codec_err_t Result = ::vpx_codec_encode(Encoder.Get(), RawImage.Get(), Timestamp, Duration, Flags, VPX_DL_REALTIME);
585   Если (Result != VPX_CODEC_OK)
587     Объявляет — FString ErrorString(::vpx_codec_error_detail(Encoder.Get()));
588     Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Error encoding, error code: %d, details: %s"), Result, *ErrorString), TEXT("LibVpx"))
590   Обновляет Timestamp операцией += с Duration
592   Если (bLayerBuffering)
594     Объявляет — const bool bEndOfPicture = true;
595     Вызывает DeliverBufferedFrame(bEndOfPicture)
598   Возвращает EAVResult::Success
600 Иначе
603   Возвращает EAVResult::Success
```

<a id="sym-205667"></a>

## TVideoEncoderLibVpxVP9::ReceivePacket

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 608 · function

```
FAVResult TVideoEncoderLibVpxVP9::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 608–621

```
610 Если (IsOpen())
612   Если (Packets.Dequeue(OutPacket))
614     Возвращает EAVResult::Success
617   Возвращает EAVResult::PendingInput
620 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("LibVpx"))
```

<a id="sym-205668"></a>

## TVideoEncoderLibVpxVP9::Destroy

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 624 · function

```
FAVResult TVideoEncoderLibVpxVP9::Destroy()
```

AST · строки 624–649

```
626 Объявляет — EAVResult Result = EAVResult::Success;
628 Если (Encoder.IsValid())
630   Вызывает Encoder.Reset()
633 Если (RawImage.IsValid())
635   Вызывает RawImage.Reset()
638 Если (VpxConfig.IsValid())
640   Вызывает VpxConfig.Reset()
643 Если (SvcParams.IsValid())
645   Вызывает SvcParams.Reset()
648 Возвращает Result
```

<a id="sym-205669"></a>

## TVideoEncoderLibVpxVP9::MaxIntraTarget

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 652 · function

```
uint32_t TVideoEncoderLibVpxVP9::MaxIntraTarget(uint32_t OptimalBuffersize,uint32_t MaxFramerate)
```

AST · строки 652–666

```
660 Объявляет — float ScalePar = 0.5;
661 Объявляет — uint32_t TargetPct = OptimalBuffersize * ScalePar * MaxFramerate / 10;
664 Объявляет — const uint32_t MinIntraTh = 300;
665 Возвращает (TargetPct < MinIntraTh) ? MinIntraTh : TargetPct
```

<a id="sym-205670"></a>

## TVideoEncoderLibVpxVP9::NumberOfThreads

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 669 · function

```
int TVideoEncoderLibVpxVP9::NumberOfThreads(uint32_t Width,uint32_t Height,int Cpus)
```

AST · строки 669–689

```
673 Если (Width * Height >= 1280 * 720 && Cpus > 8)
675   Возвращает 8
677 Иначе
677   Если (Width * Height >= 1280 * 720 && Cpus > 4)
679     Возвращает 4
681   Иначе
681     Если (Width * Height >= 640 * 360 && Cpus > 2)
683       Возвращает 2
685     Иначе
687       Возвращает 1
```

<a id="sym-205671"></a>

## TVideoEncoderLibVpxVP9::InitAndSetControlSettings

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 692 · function

```
FAVResult TVideoEncoderLibVpxVP9::InitAndSetControlSettings(FVideoEncoderConfigLibVpx const & Config)
```

AST · строки 692–875

```
695 Объявляет — int TotalNumLayers = NumSpatialLayers * NumTemporalLayers;
696 Цикл — for (int i = 0; i < TotalNumLayers; ++i)
698   Записывает в SvcParams->max_quantizers[i] значение VpxConfig->rc_max_quantizer
699   Записывает в SvcParams->min_quantizers[i] значение VpxConfig->rc_min_quantizer
701 Записывает в VpxConfig->ss_number_layers значение NumSpatialLayers
702 Если (SvcController)
704   Объявляет — FScalableVideoController::FStreamLayersConfig StreamConfig = SvcController->StreamConfig();
705   Цикл — for (int i = 0; i < StreamConfig.NumSpatialLayers; ++i)
707     Записывает в SvcParams->scaling_factor_num[i] значение StreamConfig.ScalingFactors[i].Num
708     Записывает в SvcParams->scaling_factor_den[i] значение StreamConfig.ScalingFactors[i].Den
711 Иначе
711   Если (ExplicitlyConfiguredSpatialLayers(Config))
713     Цикл — for (int i = 0; i < NumSpatialLayers; ++i)
715       Объявляет — const FSpatialLayer& Layer = Config.SpatialLayers[i];
716       Вызывает check(Layer.Width > 0)
717       Объявляет — const int ScaleFactor = Config.Width / Layer.Width;
718       Вызывает check(ScaleFactor > 0)
721       Если (ScaleFactor * Layer.Width != Config.Width)
723         Возвращает EAVResult::Error
727       Если (ScaleFactor * Layer.Height != Config.Height)
729         Возвращает EAVResult::Error
733       Объявляет — const bool bIsPowOfTwo = (ScaleFactor & (ScaleFactor - 1)) == 0;
734       Если (!bIsPowOfTwo)
736         Возвращает EAVResult::Error
739       Записывает в SvcParams->scaling_factor_num[i] значение 1
740       Записывает в SvcParams->scaling_factor_den[i] значение ScaleFactor
742       Вызывает check(Config.SpatialLayers[i].Framerate > 0)
743       Вызывает check(Config.SpatialLayers[i].Framerate <= Config.Framerate)
744       Если (i > 0)
747         Вызывает check(Config.SpatialLayers[i].Framerate >= Config.SpatialLayers[i - 1].Framerate)
751   Иначе
753     Цикл — for (int i = NumSpatialLayers - 1; i >= 0; --i)
756       Записывает в SvcParams->scaling_factor_num[i] значение 128
757       Записывает в SvcParams->scaling_factor_den[i] значение 256
761 Вызывает UpdatePerformanceFlags(Config)
762 Вызывает check(PerformanceFlagsBySpatialIndex.Num() == static_cast<size_t>(NumSpatialLayers))
764 Объявляет — FVideoEncoderConfig BaseConfig;
765 Вызывает FAVExtension::TransformConfig(BaseConfig, Config)
767 Объявляет — FVideoBitrateAllocatorSVC InitAllocator(BaseConfig);
768 Записывает в CurrentBitrateAllocation значение InitAllocator.Allocate(FVideoBitrateAllocationParameters(Config.MinBitrate, FFrameRate(Config.Framerate, 1)))
769 Если (!SetSvcRates(Config, CurrentBitrateAllocation))
771   Возвращает EAVResult::Error
774 Объявляет — const vpx_codec_err_t Result = ::vpx_codec_enc_init(Encoder.Get(), vpx_codec_vp9_cx(), VpxConfig.Get(), VpxConfig->g_bit_depth == VPX_BITS_8 ? 0 : VPX_CODEC_USE_HIGHBITDEPTH);
775 Если (Result != VPX_CODEC_OK)
777   Возвращает FAVResult(EAVResult::Error, FString::Printf(TEXT("Init error %hs"), ::vpx_codec_err_to_string(Result)), TEXT("LibVpx"))
780 Если (PerformanceFlags.bUsePerLayerSpeed)
782   Цикл — for (int si = 0; si < NumSpatialLayers; ++si)
784     Записывает в SvcParams->speed_per_layer[si] значение PerformanceFlagsBySpatialIndex[si].BaseLayerSpeed
785     Записывает в SvcParams->loopfilter_ctrl[si] значение PerformanceFlagsBySpatialIndex[si].DeblockMode
787   Объявляет — bool bDenoiserOn = Config.bDenoisingOn && PerformanceFlagsBySpatialIndex[NumSpatialLayers - 1].bAllowDenoising;
788   Вызывает ::vpx_codec_control(Encoder.Get(), VP9E_SET_NOISE_SENSITIVITY, bDenoiserOn ? 1 : 0)
791 Вызывает SAFECONTROLVP9(Encoder.Get(), VP8E_SET_MAX_INTRA_BITRATE_PCT, RCMaxIntraTarget)
792 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_AQ_MODE, Config.bAdaptiveQpMode ? 3 : 0)
794 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_FRAME_PARALLEL_DECODING, 0)
795 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_GF_TEMPORAL_REF, 0)
797 Если (bIsSvc)
799   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC, 1)
800   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_PARAMETERS, SvcParams.Get())
802 Если (!bIsSvc || !PerformanceFlags.bUsePerLayerSpeed)
804   Вызывает SAFECONTROLVP9(Encoder.Get(), VP8E_SET_CPUUSED, PerformanceFlagsBySpatialIndex.Last().BaseLayerSpeed)
807 Если (NumSpatialLayers > 1)
809   Выбор ветви — switch (InterLayerPrediction)
811     Ветка EInterLayerPrediction::On
812       Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_INTER_LAYER_PRED, 0)
813       Выходит из ближайшего цикла или switch — break;
814     Ветка EInterLayerPrediction::Off
815       Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_INTER_LAYER_PRED, 1)
816       Выходит из ближайшего цикла или switch — break;
817     Ветка EInterLayerPrediction::OnKeyPicture
818       Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_INTER_LAYER_PRED, 2)
819       Выходит из ближайшего цикла или switch — break;
820     Ветка default
821       Вызывает checkNoEntry()
824   Если (!SvcDropFrame.IsValid())
826     Вызывает SvcDropFrame.Reset(new vpx_svc_frame_drop_t)
829   Вызывает memset(SvcDropFrame.Get(), 0, sizeof(vpx_svc_frame_drop_t))
834   Записывает в SvcDropFrame->framedrop_mode значение bFullSuperframeDrop ? FULL_SUPERFRAME_DROP : CONSTRAINED_LAYER_DROP
837   Записывает в bLayerBuffering значение !bFullSuperframeDrop
838   Записывает в SvcDropFrame->max_consec_drop значение TNumericLimits<int>::Max()
839   Цикл — for (size_t i = 0; i < NumSpatialLayers; ++i)
841     Записывает в SvcDropFrame->framedrop_thresh[i] значение VpxConfig->rc_dropframe_thresh
844   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_SVC_FRAME_DROP_LAYER, SvcDropFrame.Get())
848 Объявляет — vpx_codec_priv_output_cx_pkt_cb_pair_t cbp = { Internal::EncoderOutputCodedPacketCallback<TResource>, reinterpret_cast<void*>(this) };
853 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_REGISTER_CX_CALLBACK, reinterpret_cast<void*>(&cbp))
859 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_TILE_COLUMNS, static_cast<int>((VpxConfig->g_threads >> 1)))
862 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_SET_ROW_MT, 1)
864 Если (!PerformanceFlags.bUsePerLayerSpeed)
866   Вызывает ::vpx_codec_control(Encoder.Get(), VP9E_SET_NOISE_SENSITIVITY, Config.bDenoisingOn ? 1 : 0)
870 Вызывает SAFECONTROLVP9(Encoder.Get(), VP8E_SET_STATIC_THRESHOLD, 1)
872 Записывает в bVpxConfigChanged значение true
874 Возвращает EAVResult::Success
```

<a id="sym-205672"></a>

## TVideoEncoderLibVpxVP9::CreateScalabilityStructureFromConfig

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 878 · function

```
TUniquePtr<FScalableVideoController> TVideoEncoderLibVpxVP9::CreateScalabilityStructureFromConfig(FVideoEncoderConfigLibVpx const & Config)
```

AST · строки 878–958

```
880 Объявляет — int NumSpatialLayer = Config.NumberOfSpatialLayers;
881 Объявляет — int NumTemporalLayer = FMath::Max(1, int{ Config.NumberOfTemporalLayers });
882 Если (NumSpatialLayer == 1 && NumTemporalLayer == 1)
884   Возвращает MakeUnique<FScalableVideoControllerNoLayering>()
887 Объявляет — TStringBuilder<64> Builder;
888 Если (Config.InterLayerPrediction == EInterLayerPrediction::On || NumSpatialLayer == 1)
890   Операция — Builder << TEXT("L") << NumSpatialLayer << TEXT("T") << NumTemporalLayer
892 Иначе
892   Если (Config.InterLayerPrediction == EInterLayerPrediction::OnKeyPicture)
894     Операция — Builder << TEXT("L") << NumSpatialLayer << TEXT("T") << NumTemporalLayer << TEXT("_KEY")
896   Иначе
898     Вызывает check(Config.InterLayerPrediction == EInterLayerPrediction::Off)
899     Операция — Builder << TEXT("S") << NumSpatialLayer << TEXT("T") << NumTemporalLayer
903 Если (NumSpatialLayer > 1 && Config.SpatialLayers[0].TargetBitrate > 0)
905   Если (Config.Width != Config.SpatialLayers[NumSpatialLayer - 1].Width || Config.Height != Config.SpatialLayers[NumSpatialLayer - 1].Height)
907     Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Top Layer resolution expected to match overall resolution"), TEXT("LibVpx"))
908     Возвращает nullptr
911   Объявляет — int Numerator;
912   Объявляет — int Denominator;
913   Если (Config.SpatialLayers[1].Width == 2 * Config.SpatialLayers[0].Width)
915     Записывает в Numerator значение 1
916     Записывает в Denominator значение 2
919   Иначе
919     Если (2 * Config.SpatialLayers[1].Width == 3 * Config.SpatialLayers[0].Width)
921       Записывает в Numerator значение 2
922       Записывает в Denominator значение 3
923       Операция — Builder << TEXT("h")
925     Иначе
927       Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Unsupported scalability ratio %d:%d"), Config.SpatialLayers[0].Width, Config.SpatialLayers[1].Width), TEXT("LibVpx"))
928       Возвращает nullptr
931   Цикл — for (int Sid = 1; Sid < NumSpatialLayer; ++Sid)
933     Если (Config.SpatialLayers[Sid].Width * Numerator != Config.SpatialLayers[Sid - 1].Width * Denominator || Config.SpatialLayers[Sid].Height * Numerator != Config.SpatialLayers[Sid - 1].Height * Denominator)
935       Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Unsupported scalability ratio %d:%d"), Numerator, Denominator), TEXT("LibVpx"))
936       Возвращает nullptr
941 Объявляет — TOptional<EScalabilityMode> ScalabilityMode = ScalabilityModeFromString(FString(Builder));
942 Если (!ScalabilityMode.IsSet())
944   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Invalid scalability mode %s"), Builder.ToString()), TEXT("LibVpx"))
945   Возвращает nullptr
948 Объявляет — TUniquePtr<FScalableVideoController> ScalabilityStructureController = CreateScalabilityStructure(*ScalabilityMode);
949 Если (!ScalabilityStructureController)
951   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Unsupported scalability structure %s"), Builder.ToString()), TEXT("LibVpx"))
953 Иначе
955   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("Created scalability structure %s"), Builder.ToString()), TEXT("LibVpx"))
957 Возвращает ScalabilityStructureController
```

<a id="sym-205673"></a>

## TVideoEncoderLibVpxVP9::EnableSpatialLayer

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 961 · function

```
void TVideoEncoderLibVpxVP9::EnableSpatialLayer(int Sid)
```

AST · строки 961–975

```
963 Вызывает check(Sid < NumSpatialLayers)
964 Если (VpxConfig->ss_target_bitrate[Sid] > 0)
966   Завершает вызов без значения
968 Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
970   Записывает в VpxConfig->layer_target_bitrate[Sid * NumTemporalLayers + Tid] значение CurrentBitrateAllocation.GetTemporalLayerSumBitrate(Sid, Tid) / 1000
972 Записывает в VpxConfig->ss_target_bitrate[Sid] значение CurrentBitrateAllocation.GetSpatialLayerSumBitrate(Sid) / 1000
973 Вызывает check(VpxConfig->ss_target_bitrate[Sid] > 0)
974 Записывает в bVpxConfigChanged значение true
```

<a id="sym-205674"></a>

## TVideoEncoderLibVpxVP9::DisableSpatialLayer

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 978 · function

```
void TVideoEncoderLibVpxVP9::DisableSpatialLayer(int Sid)
```

AST · строки 978–991

```
980 Вызывает check(Sid < NumSpatialLayers)
981 Если (VpxConfig->ss_target_bitrate[Sid] == 0)
983   Завершает вызов без значения
985 Записывает в VpxConfig->ss_target_bitrate[Sid] значение 0
986 Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
988   Записывает в VpxConfig->layer_target_bitrate[Sid * NumTemporalLayers + Tid] значение 0
990 Записывает в bVpxConfigChanged значение true
```

<a id="sym-205675"></a>

## TVideoEncoderLibVpxVP9::SetActiveSpatialLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 994 · function

```
void TVideoEncoderLibVpxVP9::SetActiveSpatialLayers()
```

AST · строки 994–1015

```
999 Вызывает check(SvcController)
1000 Вызывает check(!LayerFrames.IsEmpty())
1002 Объявляет — auto FrameIt = LayerFrames.CreateIterator();
1003 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
1005   Если (FrameIt && FrameIt->GetSpatialId() == Sid)
1007     Вызывает EnableSpatialLayer(Sid)
1008     Операция — ++FrameIt
1010   Иначе
1012     Вызывает DisableSpatialLayer(Sid)
```

<a id="sym-205676"></a>

## TVideoEncoderLibVpxVP9::GetEncodedLayerFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1018 · function

```
void TVideoEncoderLibVpxVP9::GetEncodedLayerFrame(const vpx_codec_cx_pkt * Packet)
```

AST · строки 1018–1080

```
1020 Вызывает check(Packet->kind == VPX_CODEC_CX_FRAME_PKT)
1022 Если (Packet->data.frame.sz == 0)
1025   Завершает вызов без значения
1028 Объявляет — vpx_svc_layer_id_t LayerId = { 0 };
1029 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_LAYER_ID, &LayerId)
1031 Если (bLayerBuffering)
1034   Объявляет — const bool bEndOfPicture = false;
1035   Вызывает DeliverBufferedFrame(bEndOfPicture)
1038 Объявляет — TArray<uint8> EncodedData(static_cast<uint8*>(Packet->data.frame.buf), Packet->data.frame.sz);
1039 Вызывает EncodedImage.SetEncodedData(EncodedData)
1041 Записывает в CodecSpecific значение {}
1042 Объявляет — TOptional<int> SpatialIndex;
1043 Объявляет — TOptional<int> TemporalIndex;
1044 Если (!PopulateCodecSpecific(&CodecSpecific, &SpatialIndex, &TemporalIndex, *Packet))
1047   Вызывает EncodedImage.SetSize(0)
1048   Завершает вызов без значения
1050 Записывает в EncodedImage.SpatialIndex значение SpatialIndex
1051 Записывает в EncodedImage.TemporalIndex значение TemporalIndex
1053 Объявляет — const bool bIsKeyFrame = ((Packet->data.frame.flags & VPX_FRAME_IS_KEY) ? true : false) && !CodecSpecific.CodecSpecific.VP9.bInterLayerPredicted;
1056 Вызывает check(bIsKeyFrame || !bForceKeyFrame)
1059 Записывает в EncodedImage.FrameType значение EFrameType::P
1060 Если (bIsKeyFrame)
1062   Записывает в EncodedImage.FrameType значение EFrameType::I
1063   Записывает в bForceKeyFrame значение false
1066 Вызывает UpdateReferenceBuffers(*Packet, PicsSinceKey)
1068 Записывает в EncodedImage.Timestamp значение InputImage->Timestamp
1069 Записывает в EncodedImage.Width значение Packet->data.frame.height[LayerId.spatial_layer_id]
1070 Записывает в EncodedImage.Height значение Packet->data.frame.width[LayerId.spatial_layer_id]
1071 Объявляет — int QP = -1;
1072 Вызывает SAFECONTROLVP9(Encoder.Get(), VP8E_GET_LAST_QUANTIZER, &QP)
1073 Записывает в EncodedImage.QP значение QP
1075 Если (!bLayerBuffering)
1077   Объявляет — const bool bEndOfPicture = EncodedImage.SpatialIndex.Get(0) + 1 == NumActiveSpatialLayers;
1078   Вызывает DeliverBufferedFrame(bEndOfPicture)
```

<a id="sym-205677"></a>

## TVideoEncoderLibVpxVP9::DeliverBufferedFrame

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1083 · function

```
void TVideoEncoderLibVpxVP9::DeliverBufferedFrame(bool bEndOfPicture)
```

AST · строки 1083–1110

```
1085 Если (EncodedImage.GetSize() > 0)
1087   Если (NumSpatialLayers > 1)
1091     Цикл — for (size_t i = 0; i < NumSpatialLayers; ++i)
1093       Записывает в SvcDropFrame->framedrop_thresh[i] значение VpxConfig->rc_dropframe_thresh
1097   Записывает в CodecSpecific.bEndOfPicture значение bEndOfPicture
1099   Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[EncodedImage.GetSize()]);
1100   Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), EncodedImage.GetEncodedData().GetData(), EncodedImage.GetSize())
1102   Объявляет — FVideoPacket Packet = FVideoPacket(CopiedData, EncodedImage.GetSize(), EncodedImage.Timestamp, ++FrameCount, EncodedImage.QP, EncodedImage.FrameType == EFrameType::I);
1103   Записывает в Packet.CodecSpecificInfo значение CodecSpecific
1104   Записывает в Packet.SpatialIndex значение EncodedImage.SpatialIndex
1105   Записывает в Packet.TemporalIndex значение EncodedImage.TemporalIndex
1106   Вызывает Packets.Enqueue(Packet)
1108   Вызывает EncodedImage.SetSize(0)
```

<a id="sym-205678"></a>

## TVideoEncoderLibVpxVP9::PopulateCodecSpecific

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1113 · function

```
bool TVideoEncoderLibVpxVP9::PopulateCodecSpecific(FCodecSpecificInfo * CodecSpecificInfo,TOptional<int> * SpatialIdx,TOptional<int> * TemporalIdx,const vpx_codec_cx_pkt & Packet)
```

AST · строки 1113–1301

```
1115 Записывает в CodecSpecificInfo->Codec значение EVideoCodec::VP9
1117 Объявляет — FCodecSpecificInfoVP9& Info = CodecSpecificInfo->CodecSpecific.VP9;
1119 Записывает в Info.bFirstFrameInPicture значение bFirstFrameInPicture
1120 Записывает в Info.bFlexibleMode значение bIsFlexibleMode
1122 Если (Packet.data.frame.flags & VPX_FRAME_IS_KEY)
1124   Записывает в PicsSinceKey значение 0
1126 Иначе
1126   Если (bFirstFrameInPicture)
1128     Операция — PicsSinceKey++
1131 Объявляет — vpx_svc_layer_id_t LayerId = { 0 };
1132 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_LAYER_ID, &LayerId)
1135 Вызывает check(PicsSinceKey != 0 || LayerId.temporal_layer_id == 0)
1137 Вызывает check(NumTemporalLayers > 0)
1138 Вызывает check(NumActiveSpatialLayers > 0)
1139 Если (NumTemporalLayers == 1)
1141   Вызывает check(LayerId.temporal_layer_id == 0)
1142   Записывает в Info.TemporalIdx значение 0xFF
1143   Записывает в *TemporalIdx значение FNullOpt(0)
1145 Иначе
1147   Записывает в Info.TemporalIdx значение LayerId.temporal_layer_id
1148   Записывает в *TemporalIdx значение LayerId.temporal_layer_id
1150 Если (NumActiveSpatialLayers == 1)
1152   Вызывает check(LayerId.spatial_layer_id == 0)
1153   Записывает в *SpatialIdx значение FNullOpt(0)
1155 Иначе
1157   Записывает в *SpatialIdx значение LayerId.spatial_layer_id
1160 Объявляет — const bool bIsKeyPic = (PicsSinceKey == 0);
1161 Объявляет — const bool bIsInterLayerPredAllowed = (InterLayerPrediction == EInterLayerPrediction::On || (InterLayerPrediction == EInterLayerPrediction::OnKeyPicture && bIsKeyPic));
1169 Записывает в Info.bInterLayerPredicted значение bFirstFrameInPicture ? false : bIsInterLayerPredAllowed
1175 Записывает в Info.bNonRefForInterLayerPred значение !bIsInterLayerPredAllowed || LayerId.spatial_layer_id + 1 == NumSpatialLayers
1179 Записывает в Info.NumSpatialLayers значение NumActiveSpatialLayers
1180 Записывает в Info.FirstActiveLayer значение FirstActiveLayer
1182 Записывает в Info.NumRefPics значение 0
1183 Вызывает FillReferenceIndices(Packet, PicsSinceKey, Info.bInterLayerPredicted, &Info)
1184 Если (Info.bFlexibleMode)
1186   Записывает в Info.GofIdx значение 0xFF
1187   Если (!SvcController)
1189     Если (NumTemporalLayers == 1)
1191       Записывает в Info.bTemporalUpSwitch значение true
1193     Иначе
1199       Записывает в Info.GofIdx значение static_cast<uint8_t>(PicsSinceKey % Gof.NumFramesInGof)
1200       Записывает в Info.bTemporalUpSwitch значение Gof.TemporalUpSwitch[Info.GofIdx]
1204 Иначе
1206   Записывает в Info.GofIdx значение static_cast<uint8_t>(PicsSinceKey % Gof.NumFramesInGof)
1207   Записывает в Info.bTemporalUpSwitch значение Gof.TemporalUpSwitch[Info.GofIdx]
1208   Вызывает check(Info.NumRefPics == Gof.NumRefPics[Info.GofIdx] || Info.NumRefPics == 0)
1211 Записывает в Info.bInterPicPredicted значение (!bIsKeyPic && Info.NumRefPics > 0)
1216 Объявляет — const bool bIsKeyFrame = bIsKeyPic && !Info.bInterLayerPredicted;
1217 Если (bIsKeyFrame || (bSsInfoNeeded && LayerId.temporal_layer_id == 0 && LayerId.spatial_layer_id == FirstActiveLayer))
1219   Записывает в Info.bSSDataAvailable значение true
1220   Записывает в Info.bSpatialLayerResolutionPresent значение true
1222   Цикл — for (size_t i = 0; i < FirstActiveLayer; ++i)
1224     Записывает в Info.Width[i] значение 0
1225     Записывает в Info.Height[i] значение 0
1227   Цикл — for (size_t i = FirstActiveLayer; i < NumActiveSpatialLayers; ++i)
1229     Записывает в Info.Width[i] значение this->AppliedConfig.Width * SvcParams->scaling_factor_num[i] / SvcParams->scaling_factor_den[i]
1230     Записывает в Info.Height[i] значение this->AppliedConfig.Height * SvcParams->scaling_factor_num[i] / SvcParams->scaling_factor_den[i]
1232   Если (Info.bFlexibleMode)
1234     Записывает в Info.Gof.NumFramesInGof значение 0
1236   Иначе
1238     Записывает в Info.Gof.NumFramesInGof значение Gof.NumFramesInGof
1239     Цикл — for (size_t i = 0; i < Gof.NumFramesInGof; ++i)
1241       Записывает в Info.Gof.TemporalIdx[i] значение Gof.TemporalIdx[i]
1242       Записывает в Info.Gof.TemporalUpSwitch[i] значение Gof.TemporalUpSwitch[i]
1243       Записывает в Info.Gof.NumRefPics[i] значение Gof.NumRefPics[i]
1244       Цикл — for (uint8_t r = 0; r < Gof.NumRefPics[i]; ++r)
1246         Записывает в Info.Gof.PidDiff[i][r] значение Gof.PidDiff[i][r]
1251   Записывает в bSsInfoNeeded значение false
1253 Иначе
1255   Записывает в Info.bSSDataAvailable значение false
1258 Записывает в bFirstFrameInPicture значение false
1261 Если (SvcController)
1263   Объявляет — FScalableVideoController::FLayerFrameConfig* FoundLayer = LayerFrames.FindByPredicate([&LayerId](FScalableVideoController::FLayerFrameConfig& Config) { return Config.GetSpatialId() == LayerId.spatial_layer_id; });
1266   Если (FoundLayer == nullptr)
1269     Возвращает false
1272   Записывает в CodecSpecificInfo->GenericFrameInfo значение SvcController->OnEncodeDone(*FoundLayer)
1273   Если (bIsKeyFrame)
1275     Записывает в CodecSpecificInfo->TemplateStructure значение SvcController->DependencyStructure()
1276     Объявляет — TArray<FIntPoint>& Resolutions = (*(CodecSpecificInfo->TemplateStructure)).Resolutions;
1277     Вызывает Resolutions.SetNum(NumSpatialLayers)
1278     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
1280       Записывает в Resolutions[Sid] значение FIntPoint( static_cast<int32_t>(this->AppliedConfig.Width * SvcParams->scaling_factor_num[Sid] / SvcParams->scaling_factor_den[Sid]), static_cast<int32_t>(this->AppliedConfig.Height * SvcParams->scaling_factor_num[Sid] / SvcParams->scaling_factor_den[Sid]))
1285   Если (bIsFlexibleMode)
1290     Записывает в Info.bTemporalUpSwitch значение true
1291     Цикл — for (int i = LayerId.temporal_layer_id + 1; i < NumTemporalLayers; ++i)
1295       Объявляет — size_t dti_index = (LayerId.spatial_layer_id * NumTemporalLayers) + i;
1296       Обновляет Info.bTemporalUpSwitch операцией &= с ((*(CodecSpecificInfo->GenericFrameInfo)).DecodeTargetIndications[dti_index] == EDecodeTargetIndication::Switch)
1300 Возвращает true
```

<a id="sym-205679"></a>

## TVideoEncoderLibVpxVP9::PopulateCodecSpecific::__anonbd95e42b0102

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1263 · function

```
TVideoEncoderLibVpxVP9::PopulateCodecSpecific::__anonbd95e42b0102(FScalableVideoController::FLayerFrameConfig& Config)
```

Лямбда AST · строки 1263–1265

```
1263 Захват лямбды — [&LayerId]
1264 Возвращает Config.GetSpatialId() == LayerId.spatial_layer_id
```

<a id="sym-205680"></a>

## TVideoEncoderLibVpxVP9::FillReferenceIndices

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1304 · function

```
void TVideoEncoderLibVpxVP9::FillReferenceIndices(const vpx_codec_cx_pkt & Packet,const size_t PicNum,const bool bInterLayerPredicted,FCodecSpecificInfoVP9 * Info)
```

AST · строки 1304–1410

```
1306 Объявляет — vpx_svc_layer_id_t LayerId = { 0 };
1307 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_LAYER_ID, &LayerId)
1309 Объявляет — const bool bIsKeyFrame = (Packet.data.frame.flags & VPX_FRAME_IS_KEY) ? true : false;
1311 Объявляет — TArray<FRefFrameBuffer> RefBufList;
1313 Если (bIsSvc)
1315   Объявляет — vpx_svc_ref_frame_config_t EncLayerConf = { { 0 } };
1316   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_REF_FRAME_CONFIG, &EncLayerConf)
1317   Объявляет — char RefBufFlags[] = "00000000";
1319   Операция — static_assert(sizeof(RefBufFlags) == 9);
1321   Если (EncLayerConf.reference_last[LayerId.spatial_layer_id])
1323     Объявляет — const size_t fb_idx = EncLayerConf.lst_fb_idx[LayerId.spatial_layer_id];
1324     Вызывает check(fb_idx < RefBuf.Num())
1325     Если (RefBufList.Find(RefBuf[fb_idx]) == INDEX_NONE)
1327       Вызывает RefBufList.Add(RefBuf[fb_idx])
1328       Записывает в RefBufFlags[fb_idx] значение '1'
1332   Если (EncLayerConf.reference_alt_ref[LayerId.spatial_layer_id])
1334     Объявляет — const size_t fb_idx = EncLayerConf.alt_fb_idx[LayerId.spatial_layer_id];
1335     Вызывает check(fb_idx < RefBuf.Num())
1336     Если (RefBufList.Find(RefBuf[fb_idx]) == INDEX_NONE)
1338       Вызывает RefBufList.Add(RefBuf[fb_idx])
1339       Записывает в RefBufFlags[fb_idx] значение '1'
1343   Если (EncLayerConf.reference_golden[LayerId.spatial_layer_id])
1345     Объявляет — const size_t fb_idx = EncLayerConf.gld_fb_idx[LayerId.spatial_layer_id];
1346     Вызывает check(fb_idx < RefBuf.Num())
1347     Если (RefBufList.Find(RefBuf[fb_idx]) == INDEX_NONE)
1349       Вызывает RefBufList.Add(RefBuf[fb_idx])
1350       Записывает в RefBufFlags[fb_idx] значение '1'
1354   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("Frame %zu S%dT%d referenced buffers %hs"), PicNum, LayerId.spatial_layer_id, LayerId.temporal_layer_id, RefBufFlags), TEXT("LibVpx"))
1356 Иначе
1356   Если (!bIsKeyFrame)
1358     Вызывает check(NumSpatialLayers == 1)
1359     Вызывает check(NumTemporalLayers == 1)
1362     Вызывает RefBufList.Add(RefBuf[0])
1365 Объявляет — TArray<size_t> RefPidList;
1367 Записывает в Info->NumRefPics значение 0
1368 Перебор — for (const FRefFrameBuffer& Ref_Buf : RefBufList)
1370   Вызывает check(Ref_Buf.PicNum <= PicNum)
1371   Если (Ref_Buf.PicNum < PicNum)
1373     Если (InterLayerPrediction != EInterLayerPrediction::On)
1378       Вызывает check(Ref_Buf.SpatialLayerId == LayerId.spatial_layer_id)
1380     Иначе
1382       Вызывает check(Ref_Buf.SpatialLayerId <= LayerId.spatial_layer_id)
1384     Вызывает check(Ref_Buf.TemporalLayerId <= LayerId.temporal_layer_id)
1390     Если (RefPidList.Find(Ref_Buf.PicNum) != INDEX_NONE)
1392       Переходит к следующей итерации — continue;
1394     Вызывает RefPidList.Add(Ref_Buf.PicNum)
1396     Объявляет — const size_t PDiff = PicNum - Ref_Buf.PicNum;
1397     Вызывает check(PDiff <= 127UL)
1399     Записывает в Info->PDiff[Info->NumRefPics] значение static_cast<uint8_t>(PDiff)
1400     Операция — ++Info->NumRefPics
1402   Иначе
1404     Вызывает check(bInterLayerPredicted)
1407     Вызывает check(Ref_Buf.SpatialLayerId + 1 == LayerId.spatial_layer_id)
```

<a id="sym-205681"></a>

## TVideoEncoderLibVpxVP9::UpdateReferenceBuffers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1413 · function

```
void TVideoEncoderLibVpxVP9::UpdateReferenceBuffers(const vpx_codec_cx_pkt & Packet,size_t PicNum)
```

AST с фрагментами · строки 1413–1451

```
1415 Объявляет — vpx_svc_layer_id_t LayerId = { 0 };
1416 Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_LAYER_ID, &LayerId)
1418 Объявляет — FRefFrameBuffer FrameBuf = { .PicNum = PicNum, .SpatialLayerId = LayerId.spatial_layer_id, .TemporalLayerId = LayerId.temporal_layer_id };
1424 Если (bIsSvc)
1426   Объявляет — vpx_svc_ref_frame_config_t EncLayerConf = { { 0 } };
1427   Вызывает SAFECONTROLVP9(Encoder.Get(), VP9E_GET_SVC_REF_FRAME_CONFIG, &EncLayerConf)
1428   Объявляет — const int bUpdateBufferSlot = EncLayerConf.update_buffer_slot[LayerId.spatial_layer_id];
1430   Объявляет — TStaticBitArray<8> BitArray;
1432   Цикл — for (size_t i = 0; i < RefBuf.Num(); ++i)
1434     Если (bUpdateBufferSlot & (1 << i))
1436       Записывает в RefBuf[i] значение FrameBuf
1437       Записывает в BitArray[7 - i] значение true
1441   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("Frame %zu S%dT%d updated buffers %s"), PicNum, LayerId.spatial_layer_id, LayerId.temporal_layer_id, *BitArray.ToString()), TEXT("LibVpx"))
1443 Иначе
1445   Вызывает check(NumSpatialLayers == 1)
1446   Вызывает check(NumTemporalLayers == 1)
1449   Записывает в RefBuf[0] значение FrameBuf
```

<a id="sym-205682"></a>

## TVideoEncoderLibVpxVP9::SetReferences

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1454 · function

```
vpx_svc_ref_frame_config_t TVideoEncoderLibVpxVP9::SetReferences(TArray<FScalableVideoController::FLayerFrameConfig> & InLayerFrames)
```

AST · строки 1454–1491

```
1456 Объявляет — vpx_svc_ref_frame_config_t RefConfig = {};
1457 Перебор — for (const FScalableVideoController::FLayerFrameConfig& LayerFrame : InLayerFrames)
1459   Объявляет — const auto& Buffers = LayerFrame.GetBuffers();
1460   Вызывает check(Buffers.Num() <= 3)
1461   Объявляет — int Sid = LayerFrame.GetSpatialId();
1462   Если (!Buffers.IsEmpty())
1464     Записывает в RefConfig.lst_fb_idx[Sid] значение Buffers[0].Id
1465     Записывает в RefConfig.reference_last[Sid] значение Buffers[0].bReferenced
1466     Если (Buffers[0].bUpdated)
1468       Обновляет RefConfig.update_buffer_slot[Sid] операцией |= с (1 << Buffers[0].Id)
1471   Если (Buffers.Num() > 1)
1473     Записывает в RefConfig.gld_fb_idx[Sid] значение Buffers[1].Id
1474     Записывает в RefConfig.reference_golden[Sid] значение Buffers[1].bReferenced
1475     Если (Buffers[1].bUpdated)
1477       Обновляет RefConfig.update_buffer_slot[Sid] операцией |= с (1 << Buffers[1].Id)
1480   Если (Buffers.Num() > 2)
1482     Записывает в RefConfig.alt_fb_idx[Sid] значение Buffers[2].Id
1483     Записывает в RefConfig.reference_alt_ref[Sid] значение Buffers[2].bReferenced
1484     Если (Buffers[2].bUpdated)
1486       Обновляет RefConfig.update_buffer_slot[Sid] операцией |= с (1 << Buffers[2].Id)
1490 Возвращает RefConfig
```

<a id="sym-205683"></a>

## TVideoEncoderLibVpxVP9::SetReferences

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1494 · function

```
vpx_svc_ref_frame_config_t TVideoEncoderLibVpxVP9::SetReferences(bool bIsKeyPic,int FirstActiveSpatialLayerId)
```

AST · строки 1494–1594

```
1497 Вызывает check(Gof.NumFramesInGof <= Video::MaxTemporalStreams)
1499 Объявляет — vpx_svc_ref_frame_config_t RefConfig;
1500 Вызывает memset(&RefConfig, 0, sizeof(vpx_svc_ref_frame_config_t))
1502 Объявляет — const size_t NumTemporalRefs = FMath::Max(1, NumTemporalLayers - 1);
1503 Объявляет — const bool bIsInterLayerPredAllowed = InterLayerPrediction == EInterLayerPrediction::On || (InterLayerPrediction == EInterLayerPrediction::OnKeyPicture && bIsKeyPic);
1504 Объявляет — TOptional<int> LastUpdatedBufIdx;
1515 Цикл — for (int sl_idx = FirstActiveSpatialLayerId; sl_idx < NumActiveSpatialLayers; ++sl_idx)
1517   Объявляет — const size_t CurrPicNum = bIsKeyPic ? 0 : PicsSinceKey + 1;
1518   Объявляет — const size_t GofIdx = CurrPicNum % Gof.NumFramesInGof;
1520   Если (!bIsKeyPic)
1523     Объявляет — uint8_t RefBufIdx[Video::MaxTemporalStreams] = { 0, 0, 0, 1 };
1524     Объявляет — const int BufIdx = sl_idx * NumTemporalRefs + RefBufIdx[GofIdx];
1528     Вызывает check(BufIdx < 7)
1530     Объявляет — const int PidDiff = CurrPicNum - RefBuf[BufIdx].PicNum;
1532     Объявляет — const bool bSameSpatialLayer = RefBuf[BufIdx].SpatialLayerId == sl_idx;
1533     Объявляет — bool bCorrectPid = false;
1534     Если (bIsFlexibleMode)
1536       Записывает в bCorrectPid значение PidDiff > 0 && PidDiff < 30
1538     Иначе
1541       Вызывает check(Gof.NumRefPics[GofIdx] == 1)
1542       Записывает в bCorrectPid значение PidDiff == Gof.PidDiff[GofIdx][0]
1545     Если (bSameSpatialLayer && bCorrectPid)
1547       Записывает в RefConfig.lst_fb_idx[sl_idx] значение BufIdx
1548       Записывает в RefConfig.reference_last[sl_idx] значение 1
1550     Иначе
1555       Вызывает check(bIsInterLayerPredAllowed && sl_idx > FirstActiveSpatialLayerId)
1559   Если (bIsInterLayerPredAllowed && sl_idx > FirstActiveSpatialLayerId)
1562     Вызывает check(LastUpdatedBufIdx.IsSet())
1563     Записывает в RefConfig.gld_fb_idx[sl_idx] значение *LastUpdatedBufIdx
1564     Записывает в RefConfig.reference_golden[sl_idx] значение 1
1566   Иначе
1568     Вызывает check(RefConfig.reference_last[sl_idx] != 0 || sl_idx == FirstActiveSpatialLayerId || InterLayerPrediction == EInterLayerPrediction::Off)
1571   Вызывает LastUpdatedBufIdx.Reset()
1573   Если (Gof.TemporalIdx[GofIdx] < NumTemporalLayers - 1 || NumTemporalLayers == 1)
1575     Объявляет — uint8_t UpdBufIdx[Video::MaxTemporalStreams] = { 0, 0, 1, 0 };
1576     Записывает в LastUpdatedBufIdx значение sl_idx * NumTemporalRefs + UpdBufIdx[GofIdx]
1580     Вызывает check(*LastUpdatedBufIdx < 7)
1582   Иначе
1582     Если (bIsInterLayerPredAllowed)
1584       Записывает в LastUpdatedBufIdx значение 7
1587   Если (LastUpdatedBufIdx)
1589     Записывает в RefConfig.update_buffer_slot[sl_idx] значение 1 << *LastUpdatedBufIdx
1593 Возвращает RefConfig
```

<a id="sym-205684"></a>

## TVideoEncoderLibVpxVP9::SetSvcRates

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1597 · function

```
bool TVideoEncoderLibVpxVP9::SetSvcRates(FVideoEncoderConfigLibVpx const & Config,const FVideoBitrateAllocation & Allocation)
```

AST · строки 1597–1743

```
1599 Объявляет — TTuple<size_t, size_t> CurrentLayers = GetActiveLayers(Allocation);
1600 Объявляет — TTuple<size_t, size_t> NewLayers = GetActiveLayers(Allocation);
1602 Объявляет — const bool bLayerActivationRequiresKeyFrame = InterLayerPrediction == EInterLayerPrediction::Off || InterLayerPrediction == EInterLayerPrediction::OnKeyPicture;
1603 Объявляет — const bool bLowerLayersEnabled = NewLayers.Get<0>() < CurrentLayers.Get<0>();
1604 Объявляет — const bool bHigherLayersEnabled = NewLayers.Get<1>() > CurrentLayers.Get<1>();
1605 Объявляет — const bool bDisabledLayers = NewLayers.Get<0>() > CurrentLayers.Get<0>() || NewLayers.Get<1>() < CurrentLayers.Get<1>();
1607 Если (bLowerLayersEnabled || (bHigherLayersEnabled && bLayerActivationRequiresKeyFrame))
1609   Записывает в bForceKeyFrame значение true
1612 Если (CurrentLayers != NewLayers)
1614   Записывает в bSsInfoNeeded значение true
1617 Записывает в VpxConfig->rc_target_bitrate значение Allocation.GetSumBps() / 1000
1619 Если (ExplicitlyConfiguredSpatialLayers(Config))
1621   Цикл — for (size_t sl_idx = 0; sl_idx < NumSpatialLayers; ++sl_idx)
1623     Объявляет — const bool bWasLayerActive = (VpxConfig->ss_target_bitrate[sl_idx] > 0);
1624     Записывает в VpxConfig->ss_target_bitrate[sl_idx] значение Allocation.GetSpatialLayerSumBitrate(sl_idx) / 1000
1626     Цикл — for (size_t tl_idx = 0; tl_idx < NumTemporalLayers; ++tl_idx)
1628       Записывает в VpxConfig->layer_target_bitrate[sl_idx * NumTemporalLayers + tl_idx] значение Allocation.GetTemporalLayerSumBitrate(sl_idx, tl_idx) / 1000
1631   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("VpxConfig->ss_target_bitrate = [ %d, %d, %d ]"), VpxConfig->ss_target_bitrate[0], VpxConfig->ss_target_bitrate[1], VpxConfig->ss_target_bitrate[2]), TEXT("LibVpx"))
1633 Иначе
1635   Объявляет — float RateRatio[VPX_MAX_LAYERS] = { 0 };
1636   Объявляет — float Total = 0;
1637   Цикл — for (int i = 0; i < NumSpatialLayers; ++i)
1639     Если (SvcParams->scaling_factor_num[i] <= 0 || SvcParams->scaling_factor_den[i] <= 0)
1641       Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Scaling factors not specified!"), TEXT("LibVpx"))
1642       Возвращает false
1644     Записывает в RateRatio[i] значение static_cast<float>(SvcParams->scaling_factor_num[i]) / SvcParams->scaling_factor_den[i]
1645     Обновляет Total операцией += с RateRatio[i]
1648   Цикл — for (int i = 0; i < NumSpatialLayers; ++i)
1650     Вызывает check(Total > 0)
1651     Записывает в VpxConfig->ss_target_bitrate[i] значение static_cast<unsigned int>(VpxConfig->rc_target_bitrate * RateRatio[i] / Total)
1652     Если (NumTemporalLayers == 1)
1654       Записывает в VpxConfig->layer_target_bitrate[i] значение VpxConfig->ss_target_bitrate[i]
1656     Иначе
1656       Если (NumTemporalLayers == 2)
1658         Записывает в VpxConfig->layer_target_bitrate[i * NumTemporalLayers] значение VpxConfig->ss_target_bitrate[i] * 2 / 3
1659         Записывает в VpxConfig->layer_target_bitrate[i * NumTemporalLayers + 1] значение VpxConfig->ss_target_bitrate[i]
1661       Иначе
1661         Если (NumTemporalLayers == 3)
1663           Записывает в VpxConfig->layer_target_bitrate[i * NumTemporalLayers] значение VpxConfig->ss_target_bitrate[i] / 2
1664           Записывает в VpxConfig->layer_target_bitrate[i * NumTemporalLayers + 1] значение VpxConfig->layer_target_bitrate[i * NumTemporalLayers] + (VpxConfig->ss_target_bitrate[i] / Video::MaxTemporalStreams)
1665           Записывает в VpxConfig->layer_target_bitrate[i * NumTemporalLayers + 2] значение VpxConfig->ss_target_bitrate[i]
1667         Иначе
1669           Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Unsupported number of temporal layers: %d"), NumTemporalLayers), TEXT("LibVpx"))
1670           Возвращает false
1675 Записывает в NumActiveSpatialLayers значение 0
1676 Записывает в FirstActiveLayer значение 0
1677 Объявляет — bool bSeenActiveLayer = false;
1678 Объявляет — bool bExpectNoMoreActiveLayers = false;
1679 Цикл — for (int i = 0; i < NumSpatialLayers; ++i)
1681   Если (VpxConfig->ss_target_bitrate[i] > 0)
1683     Если (bExpectNoMoreActiveLayers)
1686       Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Only middle layer is deactivated"), TEXT("LibVpx"))
1688     Если (!bSeenActiveLayer)
1690       Записывает в FirstActiveLayer значение i
1692     Записывает в NumActiveSpatialLayers значение i + 1
1693     Записывает в bSeenActiveLayer значение true
1695   Иначе
1697     Записывает в bExpectNoMoreActiveLayers значение bSeenActiveLayer
1701 Если (bSeenActiveLayer && PerformanceFlags.bUsePerLayerSpeed)
1703   Объявляет — bool bDenoiserOn = this->AppliedConfig.bDenoisingOn && PerformanceFlagsBySpatialIndex[NumActiveSpatialLayers - 1].bAllowDenoising;
1704   Вызывает ::vpx_codec_control(Encoder.Get(), VP9E_SET_NOISE_SENSITIVITY, bDenoiserOn ? 1 : 0)
1707 Если (bHigherLayersEnabled && !bForceKeyFrame)
1711   Цикл — for (size_t i = 0; i < NumSpatialLayers; ++i)
1713     Записывает в SvcDropFrame->framedrop_thresh[i] значение 0
1715   Записывает в bForceAllActiveLayers значение true
1718 Если (SvcController)
1720   Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
1724     Объявляет — int PreviousBitrateKbps = 0;
1725     Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
1727       Объявляет — int AccumulatedBitrateKbps = VpxConfig->layer_target_bitrate[Sid * NumTemporalLayers + Tid];
1728       Объявляет — int SingleLayerBitrateKbps = AccumulatedBitrateKbps - PreviousBitrateKbps;
1729       Вызывает check(SingleLayerBitrateKbps >= 0)
1730       Вызывает CurrentBitrateAllocation.SetBitrate(Sid, Tid, SingleLayerBitrateKbps * 1000)
1731       Записывает в PreviousBitrateKbps значение AccumulatedBitrateKbps
1734   Вызывает SvcController->OnRatesUpdated(CurrentBitrateAllocation)
1736 Иначе
1738   Записывает в CurrentBitrateAllocation значение Allocation
1740 Записывает в bVpxConfigChanged значение true
1742 Возвращает true
```

<a id="sym-205685"></a>

## TVideoEncoderLibVpxVP9::ExplicitlyConfiguredSpatialLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1746 · function

```
bool TVideoEncoderLibVpxVP9::ExplicitlyConfiguredSpatialLayers(FVideoEncoderConfigLibVpx const & Config) const
```

AST · строки 1746–1751

```
1750 Возвращает Config.SpatialLayers[0].TargetBitrate > 0
```

<a id="sym-205686"></a>

## TVideoEncoderLibVpxVP9::UpdatePerformanceFlags

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1754 · function

```
void TVideoEncoderLibVpxVP9::UpdatePerformanceFlags(FVideoEncoderConfigLibVpx const & Config)
```

AST · строки 1754–1785

```
1756 Объявляет — TSortedMap<int, FParameterSet> ParamsByResolution;
1757 Записывает в ParamsByResolution значение PerformanceFlags.SettingsByResolution
1759 Объявляет — const auto FindSpeed = [&ParamsByResolution](int MinPixelCount) { check(!(ParamsByResolution.Num() == 0)); TArray<int> ResolutionArray; ParamsByResolution.GenerateKeyArray(ResolutionArray); size_t Index = Algo::UpperBound(ResolutionArray, MinPixelCount); if (Index > 0) { --Index; } return ParamsByResolution[ResolutionArray[Index]]; };
1772 Вызывает PerformanceFlagsBySpatialIndex.Empty()
1774 Если (bIsSvc)
1776   Цикл — for (int si = 0; si < NumSpatialLayers; ++si)
1778     Вызывает PerformanceFlagsBySpatialIndex.Add(FindSpeed(Config.SpatialLayers[si].Width * Config.SpatialLayers[si].Height))
1781 Иначе
1783   Вызывает PerformanceFlagsBySpatialIndex.Add(FindSpeed(Config.Width * Config.Height))
```

<a id="sym-205687"></a>

## TVideoEncoderLibVpxVP9::UpdatePerformanceFlags::__anonbd95e42b0202

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1759 · function

```
TVideoEncoderLibVpxVP9::UpdatePerformanceFlags::__anonbd95e42b0202(int MinPixelCount)
```

Лямбда AST · строки 1759–1771

```
1759 Захват лямбды — [&ParamsByResolution]
1760 Вызывает check(!(ParamsByResolution.Num() == 0))
1762 Объявляет — TArray<int> ResolutionArray;
1763 Вызывает ParamsByResolution.GenerateKeyArray(ResolutionArray)
1764 Объявляет — size_t Index = Algo::UpperBound(ResolutionArray, MinPixelCount);
1765 Если (Index > 0)
1767   Операция — --Index
1770 Возвращает ParamsByResolution[ResolutionArray[Index]]
```

<a id="sym-205688"></a>

## TVideoEncoderLibVpxVP9::MaybeRewrapRawWithFormat

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1788 · function

```
void TVideoEncoderLibVpxVP9::MaybeRewrapRawWithFormat(const vpx_img_fmt Format)
```

AST · строки 1788–1801

```
1790 Если (!RawImage.IsValid())
1792   Записывает в RawImage значение TUniquePtr<vpx_image_t, LibVpxUtil::FImageDeleter>(::vpx_img_wrap(nullptr, Format, this->AppliedConfig.Width, this->AppliedConfig.Height, 1, nullptr), LibVpxUtil::FImageDeleter())
1794 Иначе
1794   Если (RawImage->fmt != Format)
1797     Вызывает ::vpx_img_free(RawImage.Get())
1798     Записывает в RawImage значение TUniquePtr<vpx_image_t, LibVpxUtil::FImageDeleter>(::vpx_img_wrap(nullptr, Format, this->AppliedConfig.Width, this->AppliedConfig.Height, 1, nullptr), LibVpxUtil::FImageDeleter())
```

<a id="sym-205689"></a>

## TVideoEncoderLibVpxVP9::GetActiveLayers

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Encoders/VideoEncoderLibVpxVP9.hpp, строка 1804 · function

```
TTuple<size_t,size_t> TVideoEncoderLibVpxVP9::GetActiveLayers(const FVideoBitrateAllocation & Allocation)
```

AST · строки 1804–1819

```
1806 Цикл — for (size_t sl_idx = 0; sl_idx < Video::MaxSpatialLayers; ++sl_idx)
1808   Если (Allocation.GetSpatialLayerSumBitrate(sl_idx) > 0)
1810     Объявляет — size_t LastLayer = sl_idx + 1;
1811     Цикл с условием — while (LastLayer < Video::MaxSpatialLayers && Allocation.GetSpatialLayerSumBitrate(LastLayer) > 0)
1813       Операция — ++LastLayer
1815     Возвращает MakeTuple(sl_idx, LastLayer)
1818 Возвращает { 0, 0 }
```

<a id="sym-205690"></a>

## LibVpxUtil::FImageDeleter::operator ()

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Util/LibVpxUtil.h, строка 12 · function

```
void LibVpxUtil::FImageDeleter::operator ()(vpx_image_t * Image) const
```

AST · строки 12–15

```
14 Вызывает ::vpx_img_free(Image)
```

<a id="sym-205691"></a>

## LibVpxUtil::FCodecContextDeleter::operator ()

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Util/LibVpxUtil.h, строка 20 · function

```
void LibVpxUtil::FCodecContextDeleter::operator ()(vpx_codec_ctx_t * Context) const
```

AST · строки 20–23

```
22 Вызывает ::vpx_codec_destroy(Context)
```

<a id="sym-205692"></a>

## LibVpxUtil::CopyI420

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Util/LibVpxUtil.h, строка 26 · prototype

```
void LibVpxUtil::CopyI420(const uint8_t * RESTRICT SrcY,int SrcStrideY,const uint8_t * RESTRICT SrcU,int SrcStrideU,const uint8_t * RESTRICT SrcV,int SrcStrideV,uint8_t * RESTRICT DstY,int DstStrideY,uint8_t * RESTRICT DstU,int DstStrideU,uint8_t * RESTRICT DstV,int DstStrideV,int Width,int Height)
```

[Разбор связанной реализации](symbols-0206.md#sym-205531)

<a id="sym-205693"></a>

## LibVpxUtil::CopyPlane

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/Public/Video/Util/LibVpxUtil.h, строка 41 · prototype

```
void LibVpxUtil::CopyPlane(const uint8_t * RESTRICT SrcY,int SrcStrideY,uint8_t * RESTRICT DstY,int DstStrideY,int Width,int Height)
```

[Разбор связанной реализации](symbols-0206.md#sym-205532)

<a id="sym-205694"></a>

## FNVCodecModule::StartupModule

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/NVCodecsModule.cpp, строка 11 · function

```
void FNVCodecModule::StartupModule()
```

AST · строки 11–24

```
13 Если (FApp::CanEverRender())
15   Объявляет — FCUDAModule& Module = FModuleManager::LoadModuleChecked<FCUDAModule>("CUDA");
17   Вызывает Module.OnPostCUDAInit.AddLambda([]() { FAVDevice::GetHardwareDevice()->SetContext<FVideoContextCUDA>( MakeShared<FVideoContextCUDA>( FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())); })
```

<a id="sym-205695"></a>

## FNVCodecModule::StartupModule::__anonfeb2f8c80102

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/NVCodecsModule.cpp, строка 18 · function

```
FNVCodecModule::StartupModule::__anonfeb2f8c80102()
```

Лямбда AST · строки 18–22

```
17 Захват лямбды — []
19 Вызывает FAVDevice::GetHardwareDevice()->SetContext<FVideoContextCUDA>( MakeShared<FVideoContextCUDA>( FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
```

<a id="sym-205696"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/NVCodecsModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FNVCodecModule,NVCodecs)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205697"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 11 · prototype

```
REGISTER_TYPEID(FVideoContextCUDA)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205698"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 12 · prototype

```
REGISTER_TYPEID(FVideoResourceCUDA)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205699"></a>

## ConvertFormat

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 14 · function

```
TAVResult<CUarray_format> ConvertFormat(EVideoFormat Format)
```

AST · строки 14–26

```
16 Выбор ветви — switch (Format)
18   Ветка EVideoFormat::R8
19   Ветка EVideoFormat::BGRA
20     Возвращает CU_AD_FORMAT_UNSIGNED_INT8
21   Ветка EVideoFormat::G16
22     Возвращает CU_AD_FORMAT_UNSIGNED_INT16
23   Ветка default
24     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("EVideoFormat format %d is not supported"), EnumToUnderlyingType(Format)), TEXT("CUDA"))
```

<a id="sym-205700"></a>

## FVideoContextCUDA::FVideoContextCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 28 · function

```
FVideoContextCUDA::FVideoContextCUDA(CUcontext const & Raw)
```

AST · строки 28–31

```
29 Инициализирует — : Raw(Raw)
30 Пустое тело функции.
```

<a id="sym-205701"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 33 · function

```
FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUarray Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST · строки 33–37

```
34 Инициализирует — : TVideoResource(Device, Layout, Descriptor) , Raw(Raw)
36 Пустое тело функции.
```

<a id="sym-205702"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 39 · function

```
FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUDA_EXTERNAL_MEMORY_HANDLE_DESC const & ExternalResourceDesc,CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC const & ExternalFenceDesc,FAVLayout const & Layout,FVideoDescriptor const & Descriptor,uint64 FenceValue)
```

AST · строки 39–100

```
40 Инициализирует — : TVideoResource(Device, Layout, Descriptor) , SemaphoreValue(FenceValue)
43 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
46 Объявляет — CUresult Result = FCUDAModule::CUDA().cuImportExternalMemory(&ExternalArray, &ExternalResourceDesc);
47 Если (Result != CUDA_SUCCESS)
49   Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("Failed to import external memory"), TEXT("CUDA"), Result)
51   Завершает вызов без значения
56 Записывает в ExternalSemaphore значение NULL
57 Если (ExternalFenceDesc.handle.fd || ExternalFenceDesc.handle.win32.handle != nullptr)
59   Объявляет — CUresult Result = FCUDAModule::CUDA().cuImportExternalSemaphore(&ExternalSemaphore, &ExternalFenceDesc);
60   Если (Result != CUDA_SUCCESS)
62     Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("Failed to import external semaphore"), TEXT("CUDA"), Result)
64     Завершает вызов без значения
70 Объявляет — CUDA_EXTERNAL_MEMORY_MIPMAPPED_ARRAY_DESC MipmapDesc = {};
71 Записывает в MipmapDesc.numLevels значение 1
72 Записывает в MipmapDesc.offset значение Layout.Offset
73 Записывает в MipmapDesc.arrayDesc.Width значение GetRawDescriptor().Width
74 Записывает в MipmapDesc.arrayDesc.Height значение GetRawDescriptor().Height
75 Записывает в MipmapDesc.arrayDesc.Depth значение 0
76 Записывает в MipmapDesc.arrayDesc.NumChannels значение GetRawDescriptor().GetNumChannels()
77 Записывает в MipmapDesc.arrayDesc.Format значение ConvertFormat(GetRawDescriptor().Format)
78 Записывает в MipmapDesc.arrayDesc.Flags значение CUDA_ARRAY3D_SURFACE_LDST
80 Объявляет — CUresult Result = FCUDAModule::CUDA().cuExternalMemoryGetMappedMipmappedArray(&MipArray, ExternalArray, &MipmapDesc);
81 Если (Result != CUDA_SUCCESS)
83   Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("Failed to bind mipmappedArray"), TEXT("CUDA"), Result)
85   Завершает вызов без значения
90 Объявляет — CUresult Result = FCUDAModule::CUDA().cuMipmappedArrayGetLevel(&MaxMipArray, MipArray, 0);
91 Если (Result != CUDA_SUCCESS)
93   Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("Failed to bind to mip 0"), TEXT("CUDA"), Result)
95   Завершает вызов без значения
99 Записывает в Raw значение MaxMipArray
```

<a id="sym-205703"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 102 · function

```
FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUDA_EXTERNAL_MEMORY_HANDLE_DESC const & ExternalResourceDesc,CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC const & ExternalFenceDesc,TSharedRef<FVideoResource> const & ExternalResource,uint64 FenceValue)
```

AST · строки 102–105

```
103 Инициализирует — : FVideoResourceCUDA(Device, ExternalResourceDesc, ExternalFenceDesc, ExternalResource->GetLayout(), ExternalResource->GetDescriptor(), FenceValue)
104 Пустое тело функции.
```

<a id="sym-205704"></a>

## FVideoResourceCUDA::~FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 107 · function

```
FVideoResourceCUDA::~FVideoResourceCUDA()
```

AST · строки 107–146

```
109 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
111 Если (MaxMipArray != nullptr)
113   Объявляет — CUresult const Result = FCUDAModule::CUDA().cuArrayDestroy(MaxMipArray);
114   Если (Result != CUDA_SUCCESS)
116     Вызывает FAVResult::Log(EAVResult::ErrorUnmapping, TEXT("Failed to destroy array"), TEXT("CUDA"), Result)
120 Если (MipArray != nullptr)
122   Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMipmappedArrayDestroy(MipArray);
123   Если (Result != CUDA_SUCCESS)
125     Вызывает FAVResult::Log(EAVResult::ErrorUnmapping, TEXT("Failed to destroy mipmaps"), TEXT("CUDA"), Result)
129 Если (ExternalArray != nullptr)
131   Объявляет — CUresult const Result = FCUDAModule::CUDA().cuDestroyExternalMemory(ExternalArray);
132   Если (Result != CUDA_SUCCESS)
134     Вызывает FAVResult::Log(EAVResult::ErrorUnmapping, TEXT("Failed to clean up external memory"), TEXT("CUDA"), Result)
138 Если (ExternalSemaphore != nullptr)
140   Объявляет — CUresult const Result = FCUDAModule::CUDA().cuDestroyExternalSemaphore(ExternalSemaphore);
141   Если (Result != CUDA_SUCCESS)
143     Вызывает FAVResult::Log(EAVResult::ErrorUnmapping, TEXT("Failed to destroy external semaphore"), TEXT("CUDA"), Result)
```

<a id="sym-205705"></a>

## FVideoResourceCUDA::Validate

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 148 · function

```
FAVResult FVideoResourceCUDA::Validate() const
```

AST · строки 148–156

```
150 Если (Raw == nullptr)
152   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("CUDA"))
155 Возвращает EAVResult::Success
```

<a id="sym-205706"></a>

## FVideoResourceCUDA::ReadData

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 158 · function

```
FAVResult FVideoResourceCUDA::ReadData(TArray64<uint8> & OutData) const
```

AST · строки 158–182

```
160 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
162 Вызывает OutData.SetNumUninitialized(GetDescriptor().GetSizeInBytes())
166 Объявляет — CUDA_MEMCPY2D CopyParams = {};
167 Записывает в CopyParams.srcMemoryType значение CU_MEMORYTYPE_ARRAY
168 Записывает в CopyParams.srcArray значение Raw
169 Записывает в CopyParams.dstMemoryType значение CU_MEMORYTYPE_HOST
170 Записывает в CopyParams.dstHost значение OutData.GetData()
171 Записывает в CopyParams.WidthInBytes значение GetRawDescriptor().Width * (GetDescriptor().Format == EVideoFormat::P010 ? 2 : 1)
172 Записывает в CopyParams.Height значение GetRawDescriptor().Height
174 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMemcpy2D(&CopyParams);
175 Если (Result != CUDA_SUCCESS)
177   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to copy host memory for read"), TEXT("CUDA"), Result)
181 Возвращает EAVResult::Success
```

<a id="sym-205707"></a>

## FVideoResourceCUDA::CopyFrom

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 184 · function

```
FAVResult FVideoResourceCUDA::CopyFrom(CUdeviceptr Source,uint32 MapPitch)
```

AST · строки 184–199

```
186 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
189 Объявляет — CUDA_MEMCPY2D CopyParams = CreateCopyFromParams(Source, MapPitch);
191 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMemcpy2D(&CopyParams);
192 Если (Result != CUDA_SUCCESS)
194   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to copy from device ptr to external memory"), TEXT("CUDA"), Result)
198 Возвращает EAVResult::Success
```

<a id="sym-205708"></a>

## FVideoResourceCUDA::CopyFromAsync

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 201 · function

```
FAVResult FVideoResourceCUDA::CopyFromAsync(CUdeviceptr Source,uint32 MapPitch)
```

AST · строки 201–238

```
203 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
206 Объявляет — CUstream cuStream;
207 Вызывает FCUDAModule::CUDA().cuStreamCreate(&cuStream, CU_STREAM_DEFAULT)
210 Объявляет — CUDA_MEMCPY2D CopyParams = CreateCopyFromParams(Source, MapPitch);
212 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMemcpy2DAsync(&CopyParams, cuStream);
213 Если (Result != CUDA_SUCCESS)
215   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to copy from device ptr to external memory"), TEXT("CUDA"), Result)
220 Если (ExternalSemaphore)
222   Объявляет — CUDA_EXTERNAL_SEMAPHORE_SIGNAL_PARAMS params = {};
223   Записывает в params.params.fence.value значение SemaphoreValue + 1
225   Вызывает FCUDAModule::CUDA().cuSignalExternalSemaphoresAsync(&ExternalSemaphore, &params, 1, cuStream)
230 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuStreamDestroy(cuStream);
231 Если (Result != CUDA_SUCCESS)
233   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to destroy stream"), TEXT("CUDA"), Result)
237 Возвращает EAVResult::Success
```

<a id="sym-205709"></a>

## FVideoResourceCUDA::CopyTo

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 240 · function

```
FAVResult FVideoResourceCUDA::CopyTo(CUdeviceptr Target,uint32 MapPitch)
```

AST · строки 240–255

```
242 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
245 Объявляет — CUDA_MEMCPY2D CopyParams = CreateCopyToParams(Target, MapPitch);
247 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMemcpy2D(&CopyParams);
248 Если (Result != CUDA_SUCCESS)
250   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to copy from external memory to device ptr"), TEXT("CUDA"), Result)
254 Возвращает EAVResult::Success
```

<a id="sym-205710"></a>

## FVideoResourceCUDA::CopyToAsync

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 257 · function

```
FAVResult FVideoResourceCUDA::CopyToAsync(CUdeviceptr Target,uint32 MapPitch)
```

AST · строки 257–294

```
259 Объявляет — FCUDAContextScope const ContextGuard(GetContext()->Raw);
262 Объявляет — CUstream cuStream;
263 Вызывает FCUDAModule::CUDA().cuStreamCreate(&cuStream, CU_STREAM_DEFAULT)
266 Объявляет — CUDA_MEMCPY2D CopyParams = CreateCopyToParams(Target, MapPitch);
268 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuMemcpy2DAsync(&CopyParams, cuStream);
269 Если (Result != CUDA_SUCCESS)
271   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to copy from external memory to device ptr"), TEXT("CUDA"), Result)
276 Если (ExternalSemaphore)
278   Объявляет — CUDA_EXTERNAL_SEMAPHORE_SIGNAL_PARAMS params = {};
279   Записывает в params.params.fence.value значение SemaphoreValue + 1
281   Вызывает FCUDAModule::CUDA().cuSignalExternalSemaphoresAsync(&ExternalSemaphore, &params, 1, cuStream)
286 Объявляет — CUresult const Result = FCUDAModule::CUDA().cuStreamDestroy(cuStream);
287 Если (Result != CUDA_SUCCESS)
289   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to destroy stream"), TEXT("CUDA"), Result)
293 Возвращает EAVResult::Success
```

<a id="sym-205711"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 298 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<FVideoResourceD3D11> const & InResource)
```

AST · строки 298–323

```
300 Если (InResource.IsValid())
302   Если (InResource->GetDevice()->HasContext<FVideoContextCUDA>())
304     Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC ExternalDesc = {};
305     Записывает в ExternalDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_RESOURCE_KMT
306     Записывает в ExternalDesc.handle.win32.name значение nullptr
307     Записывает в ExternalDesc.handle.win32.handle значение InResource->GetSharedHandle()
308     Записывает в ExternalDesc.size значение InResource->GetOffset() + InResource->GetSize()
309     Обновляет ExternalDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
312     Объявляет — CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC ExternalFenceDesc = {};
314     Записывает в OutResource значение MakeShared<FVideoResourceCUDA>(InResource->GetDevice(), ExternalDesc, ExternalFenceDesc, InResource.ToSharedRef())
316     Возвращает OutResource->Validate()
319   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No CUDA context found"), TEXT("CUDA"))
322 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("CUDA"))
```

<a id="sym-205712"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 326 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<FVideoResourceD3D12> const & InResource)
```

AST · строки 326–366

```
328 Если (InResource.IsValid())
330   Если (InResource->GetDevice()->HasContext<FVideoContextCUDA>())
334     Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC ExternalResouceDesc = {};
335     Если (InResource->GetHeap().IsValid())
337       Записывает в ExternalResouceDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP
338       Записывает в ExternalResouceDesc.handle.win32.name значение nullptr
339       Записывает в ExternalResouceDesc.handle.win32.handle значение InResource->GetHeapSharedHandle()
340       Записывает в ExternalResouceDesc.size значение static_cast<unsigned long long>(InResource->GetSizeInBytes())
341       Обновляет ExternalResouceDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
343     Иначе
345       Записывает в ExternalResouceDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE
346       Записывает в ExternalResouceDesc.handle.win32.name значение nullptr
347       Записывает в ExternalResouceDesc.handle.win32.handle значение InResource->GetResourceSharedHandle()
348       Записывает в ExternalResouceDesc.size значение static_cast<unsigned long long>(InResource->GetSizeInBytes())
349       Обновляет ExternalResouceDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
352     Объявляет — CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC ExternalFenceDesc = {};
353     Записывает в ExternalFenceDesc.type значение CU_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE
354     Записывает в ExternalFenceDesc.handle.win32.name значение nullptr
355     Записывает в ExternalFenceDesc.handle.win32.handle значение InResource->GetFenceSharedHandle()
357     Записывает в OutResource значение MakeShared<FVideoResourceCUDA>(InResource->GetDevice(), ExternalResouceDesc, ExternalFenceDesc, InResource.ToSharedRef(), InResource->GetFenceValue())
359     Возвращает OutResource->Validate()
362   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No CUDA context found"), TEXT("CUDA"))
365 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("CUDA"))
```

<a id="sym-205713"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Private/Video/Resources/VideoResourceCUDA.cpp, строка 371 · function

```
DLLEXPORT FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<FVideoResourceVulkan> const & InResource)
```

AST · строки 371–409

```
373 Если (InResource.IsValid())
375   Если (InResource->GetDevice()->HasContext<FVideoContextCUDA>())
377     Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC ExternalDesc = {};
378     Записывает в ExternalDesc.size значение InResource->GetOffset() + InResource->GetMemorySize()
380     Ветка препроцессора — #if PLATFORM_WINDOWS
381       Записывает в ExternalDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32
382       Записывает в ExternalDesc.handle.win32.name значение nullptr
383       Записывает в ExternalDesc.handle.win32.handle значение InResource->GetSharedHandle()
384       Ветка препроцессора — #else
385         Записывает в ExternalDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD
386         Записывает в ExternalDesc.handle.fd значение InResource->GetSharedHandle()
389     Объявляет — CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC ExternalFenceDesc = {};
391     Ветка препроцессора — #if PLATFORM_WINDOWS
392       Записывает в ExternalFenceDesc.type значение CU_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_WIN32
393       Записывает в ExternalDesc.handle.win32.name значение nullptr
394       Записывает в ExternalFenceDesc.handle.win32.handle значение InResource->GetFenceSharedHandle()
395       Ветка препроцессора — #else
396         Записывает в ExternalFenceDesc.type значение CU_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD
397         Записывает в ExternalFenceDesc.handle.fd значение InResource->GetFenceSharedHandle()
400     Записывает в OutResource значение MakeShared<FVideoResourceCUDA>(InResource->GetDevice(), ExternalDesc, ExternalFenceDesc, InResource.ToSharedRef())
402     Возвращает OutResource->Validate()
405   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No CUDA context found"), TEXT("CUDA"))
408 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Input resource is not valid"), TEXT("CUDA"))
```

<a id="sym-205714"></a>

## FCUDAContextScope::FCUDAContextScope

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 15 · function

```
FCUDAContextScope::FCUDAContextScope(CUcontext Context)
```

AST · строки 15–18

```
17 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(Context)
```

<a id="sym-205715"></a>

## FCUDAContextScope::~FCUDAContextScope

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 20 · function

```
FCUDAContextScope::~FCUDAContextScope()
```

AST · строки 20–23

```
22 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(nullptr)
```

<a id="sym-205716"></a>

## FVideoContextCUDA::FVideoContextCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 31 · prototype

```
UE_API FVideoContextCUDA::FVideoContextCUDA(CUcontext const & Raw)
```

[Разбор связанной реализации](symbols-0206.md#sym-205700)

<a id="sym-205717"></a>

## FVideoResourceCUDA::GetRaw

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 46 · function

```
CUarray FVideoResourceCUDA::GetRaw() const
```

AST · строки 46–46

```
46 Возвращает Raw
```

<a id="sym-205718"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 48 · prototype

```
UE_API FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUarray Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0206.md#sym-205701)

<a id="sym-205719"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 49 · prototype

```
UE_API FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUDA_EXTERNAL_MEMORY_HANDLE_DESC const & ExternalResourceDesc,CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC const & ExternalFenceDesc,FAVLayout const & Layout,FVideoDescriptor const & Descriptor,uint64 FenceValue=0)
```

[Разбор связанной реализации](symbols-0206.md#sym-205702)

<a id="sym-205720"></a>

## FVideoResourceCUDA::FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 50 · prototype

```
UE_API FVideoResourceCUDA::FVideoResourceCUDA(TSharedRef<FAVDevice> const & Device,CUDA_EXTERNAL_MEMORY_HANDLE_DESC const & ExternalResourceDesc,CUDA_EXTERNAL_SEMAPHORE_HANDLE_DESC const & ExternalFenceDesc,TSharedRef<FVideoResource> const & ExternalResource,uint64 FenceValue=0)
```

[Разбор связанной реализации](symbols-0206.md#sym-205703)

<a id="sym-205721"></a>

## FVideoResourceCUDA::~FVideoResourceCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 51 · prototype

```
UE_API FVideoResourceCUDA::~FVideoResourceCUDA()
```

[Разбор связанной реализации](symbols-0206.md#sym-205704)

<a id="sym-205722"></a>

## FVideoResourceCUDA::Validate

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 53 · prototype

```
UE_API FAVResult FVideoResourceCUDA::Validate() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205705)

<a id="sym-205723"></a>

## FVideoResourceCUDA::ReadData

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 55 · prototype

```
UE_API FAVResult FVideoResourceCUDA::ReadData(TArray64<uint8> & OutData) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205706)

<a id="sym-205724"></a>

## FVideoResourceCUDA::CopyFrom

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 57 · prototype

```
UE_API FAVResult FVideoResourceCUDA::CopyFrom(CUdeviceptr Target,uint32 MapPitch)
```

[Разбор связанной реализации](symbols-0206.md#sym-205707)

<a id="sym-205725"></a>

## FVideoResourceCUDA::CopyFromAsync

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 58 · prototype

```
UE_API FAVResult FVideoResourceCUDA::CopyFromAsync(CUdeviceptr Target,uint32 MapPitch)
```

[Разбор связанной реализации](symbols-0206.md#sym-205708)

<a id="sym-205726"></a>

## FVideoResourceCUDA::CopyTo

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 60 · prototype

```
UE_API FAVResult FVideoResourceCUDA::CopyTo(CUdeviceptr Source,uint32 MapPitch)
```

[Разбор связанной реализации](symbols-0206.md#sym-205709)

<a id="sym-205727"></a>

## FVideoResourceCUDA::CopyToAsync

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 61 · prototype

```
UE_API FAVResult FVideoResourceCUDA::CopyToAsync(CUdeviceptr Source,uint32 MapPitch)
```

[Разбор связанной реализации](symbols-0206.md#sym-205710)

<a id="sym-205728"></a>

## FVideoResourceCUDA::CreateCopyFromParams

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 64 · function

```
CUDA_MEMCPY2D FVideoResourceCUDA::CreateCopyFromParams(CUdeviceptr Source,uint32 SourcePitch)
```

AST · строки 64–76

```
66 Объявляет — CUDA_MEMCPY2D CopyParams = {};
67 Записывает в CopyParams.srcMemoryType значение CU_MEMORYTYPE_DEVICE
68 Записывает в CopyParams.srcDevice значение Source
69 Записывает в CopyParams.srcPitch значение SourcePitch
70 Записывает в CopyParams.dstMemoryType значение CU_MEMORYTYPE_ARRAY
71 Записывает в CopyParams.dstArray значение Raw
72 Записывает в CopyParams.WidthInBytes значение GetRawDescriptor().Width * (GetDescriptor().Format == EVideoFormat::P010 ? 2 : 1)
73 Записывает в CopyParams.Height значение GetRawDescriptor().Height
75 Возвращает CopyParams
```

<a id="sym-205729"></a>

## FVideoResourceCUDA::CreateCopyToParams

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 78 · function

```
CUDA_MEMCPY2D FVideoResourceCUDA::CreateCopyToParams(CUdeviceptr Target,uint32 TargetPitch)
```

AST · строки 78–90

```
80 Объявляет — CUDA_MEMCPY2D CopyParams = {};
81 Записывает в CopyParams.srcMemoryType значение CU_MEMORYTYPE_ARRAY
82 Записывает в CopyParams.srcArray значение Raw
83 Записывает в CopyParams.dstMemoryType значение CU_MEMORYTYPE_DEVICE
84 Записывает в CopyParams.dstDevice значение Target
85 Записывает в CopyParams.dstPitch значение TargetPitch
86 Записывает в CopyParams.WidthInBytes значение GetRawDescriptor().Width * (GetDescriptor().Format == EVideoFormat::P010 ? 2 : 1)
87 Записывает в CopyParams.Height значение GetRawDescriptor().Height
89 Возвращает CopyParams
```

<a id="sym-205730"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 96 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<class FVideoResourceD3D11> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205731"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 99 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<class FVideoResourceD3D12> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205732"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/Public/Video/Resources/VideoResourceCUDA.h, строка 104 · prototype

```
FAVResult FAVExtension::TransformResource(TSharedPtr<FVideoResourceCUDA> & OutResource,TSharedPtr<class FVideoResourceVulkan> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-205733"></a>

## FNVCodecRHIModule::StartupModule

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecsRHI/Private/NVCodecRHIModule.cpp, строка 16 · function

```
void FNVCodecRHIModule::StartupModule()
```

AST · строки 16–42

```
18 Если (FApp::CanEverRender())
20   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { bool bExceedsMinimumDriverVersion = false; if (IsRHIDeviceNVIDIA()) { FString RequiredDriverVersion; #if PLATFORM_WINDOWS RequiredDriverVersion = TEXT("531.61"); #elif PLATFORM_LINUX RequiredDriverVersion = TEXT("530.41"); #endif bExceedsMinimumDriverVersion = FDriverVersion(GRHIAdapterUserDriverVersion) >= FDriverVersion(RequiredDriverVersion); if (!bExceedsMinimumDriverVersion) { FAVResult::Log(EAVResult::Error, FString::Printf(TEXT("Detected driver version (%s) is older than required (%s). Please update your drivers!"), *GRHIAdapterUserDriverVersion, *RequiredDriverVersion)); } } const_cast<FNVDEC&>(FAPI::Get<FNVDEC>()).bHasCompatibleGPU = IsRHIDeviceNVIDIA() && bExceedsMinimumDriverVersion; const_cast<FNVENC&>(FAPI::Get<FNVENC>()).bHasCompatibleGPU = IsRHIDeviceNVIDIA() && bExceedsMinimumDriverVersion; })
```

<a id="sym-205734"></a>

## FNVCodecRHIModule::StartupModule::__anonc6c89c9b0102

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecsRHI/Private/NVCodecRHIModule.cpp, строка 20 · function

```
FNVCodecRHIModule::StartupModule::__anonc6c89c9b0102()
```

Лямбда AST · строки 20–40

```
20 Захват лямбды — []
21 Объявляет — bool bExceedsMinimumDriverVersion = false;
22 Если (IsRHIDeviceNVIDIA())
24   Объявляет — FString RequiredDriverVersion;
25   Ветка препроцессора — #if PLATFORM_WINDOWS
26     Записывает в RequiredDriverVersion значение TEXT("531.61")
27     Ветка препроцессора — #elif PLATFORM_LINUX
28       Записывает в RequiredDriverVersion значение TEXT("530.41")
31   Записывает в bExceedsMinimumDriverVersion значение FDriverVersion(GRHIAdapterUserDriverVersion) >= FDriverVersion(RequiredDriverVersion)
32   Если (!bExceedsMinimumDriverVersion)
34     Вызывает FAVResult::Log(EAVResult::Error, FString::Printf(TEXT("Detected driver version (%s) is older than required (%s). Please update your drivers!"), *GRHIAdapterUserDriverVersion, *RequiredDriverVersion))
38 Записывает в const_cast<FNVDEC&>(FAPI::Get<FNVDEC>()).bHasCompatibleGPU значение IsRHIDeviceNVIDIA() && bExceedsMinimumDriverVersion
39 Записывает в const_cast<FNVENC&>(FAPI::Get<FNVENC>()).bHasCompatibleGPU значение IsRHIDeviceNVIDIA() && bExceedsMinimumDriverVersion
```

<a id="sym-205735"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecsRHI/Private/NVCodecRHIModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FNVCodecRHIModule,NVCodecsRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205736"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDEC.cpp, строка 10 · prototype

```
REGISTER_TYPEID(FNVDEC)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205737"></a>

## FNVDEC::FNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDEC.cpp, строка 28 · function

```
FNVDEC::FNVDEC()
```

AST · строки 28–87

```
30 Ветка препроцессора — #if PLATFORM_WINDOWS
32   Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
34     Завершает вызов без значения
39 Вызывает FMemory::Memzero(static_cast<NV_DECODE_API_FUNCTION_LIST*>(this), sizeof(NV_DECODE_API_FUNCTION_LIST))
42 Ветка препроцессора — #if PLATFORM_WINDOWS
43   Объявляет — static TCHAR const* DllName = TEXT("nvcuvid.dll");
44   Ветка препроцессора — #elif PLATFORM_LINUX
45     Объявляет — static TCHAR const* DllName = TEXT("libnvcuvid.so.1");
46     Ветка препроцессора — #else
47       Объявляет — static TCHAR const* DllName = nullptr;
50 Если (DllName != nullptr)
52   Записывает в DllHandle значение FPlatformProcess::GetDllHandle(DllName)
53   Если (DllHandle != nullptr)
55     Объявляет — bool bAllFunctionsLoaded = true;
56     Вызывает LOAD_FROM_DLL(cuvidCreateDecoder)
57     Вызывает LOAD_FROM_DLL(cuvidParseVideoData)
58     Вызывает LOAD_FROM_DLL(cuvidCreateVideoParser)
59     Вызывает LOAD_FROM_DLL(cuvidDestroyVideoParser)
60     Вызывает LOAD_FROM_DLL(cuvidCtxLockCreate)
61     Вызывает LOAD_FROM_DLL(cuvidCtxLockDestroy)
62     Вызывает LOAD_FROM_DLL(cuvidDecodePicture)
63     Вызывает LOAD_FROM_DLL(cuvidGetDecoderCaps)
64     Вызывает LOAD_FROM_DLL(cuvidGetDecodeStatus)
65     Вызывает LOAD_FROM_DLL(cuvidReconfigureDecoder)
66     Вызывает LOAD_FROM_DLL(cuvidDestroyDecoder)
67     Вызывает LOAD_FROM_DLL64(cuvidMapVideoFrame)
68     Вызывает LOAD_FROM_DLL64(cuvidUnmapVideoFrame)
70     Если (bAllFunctionsLoaded)
72       Завершает вызов без значения
75     Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
76     Записывает в DllHandle значение nullptr
78   Иначе
80     Вызывает FAVResult::Log(EAVResult::Unknown, TEXT("Failed to get NVDEC dll handle. NVDEC module will not be available."), TEXT("NVDEC"))
83 Иначе
85   Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to get NVDEC dll name. NVDEC module will not be available."), TEXT("NVDEC"))
```

<a id="sym-205738"></a>

## FNVDEC::IsValid

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDEC.cpp, строка 89 · function

```
bool FNVDEC::IsValid() const
```

AST · строки 89–92

```
91 Возвращает DllHandle != nullptr && bHasCompatibleGPU
```

<a id="sym-205739"></a>

## FNVDEC::GetErrorString

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDEC.cpp, строка 94 · function

```
FString FNVDEC::GetErrorString(CUresult ErrorCode) const
```

AST · строки 94–106

```
96 Объявляет — char const* LastError = nullptr;
98 Вызывает FCUDAModule::CUDA().cuGetErrorString(ErrorCode, &LastError)
100 Если (LastError)
102   Возвращает FString::Format(TEXT("error {0} ('{1}')"), { ErrorCode, UTF8_TO_TCHAR(LastError) })
105 Возвращает FString("Error getting error string! Is CUDA configured correctly?")
```

<a id="sym-205740"></a>

## FNVDECModule::StartupModule

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 16 · function

```
void FNVDECModule::StartupModule()
```

AST с фрагментами · строки 16–95

```
18 Объявляет — TFunction<bool(TSharedRef<FAVDevice> const&, cudaVideoCodec)> CheckCodecSupport = [](TSharedRef<FAVDevice> const& Device, cudaVideoCodec Codec) { if(!Device->HasContext<FVideoContextCUDA>() || !FAPI::Get<FNVDEC>().IsValid()) { return false; } FCUDAContextScope const ContextGuard(Device->GetContext<FVideoContextCUDA>()->Raw); CUVIDDECODECAPS CapsToQuery; memset(&CapsToQuery, 0, sizeof(CapsToQuery)); CapsToQuery.eCodecType = Codec; CapsToQuery.eChromaFormat = cudaVideoChromaFormat_420; // TODO (william.belcher): Should we query 10bit support? CapsToQuery.nBitDepthMinus8 = 0; CUresult const Result = FAPI::Get<FNVDEC>().cuvidGetDecoderCaps(&CapsToQuery); if (Result != CUDA_SUCCESS) { FAVResult::Log(EAVResult::Warning, TEXT("Failed to query for NVDEC capability"), TEXT("NVDEC"), Result); return false; } return CapsToQuery.bIsSupported > 0; };
45 Вызывает FVideoDecoder ::RegisterPermutationsOf<FVideoDecoderNVDEC> ::With< FVideoResourceCUDA, #if PLATFORM_WINDOWS FVideoResourceD3D11, FVideoResourceD3D12, #endif FVideoResourceVulkan> ::And<FVideoDecoderConfigNVDEC, FVideoDecoderConfigH264>( [CheckCodecSupport](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_H264); return FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
62 Вызывает FVideoDecoder ::RegisterPermutationsOf<FVideoDecoderNVDEC> ::With< FVideoResourceCUDA, #if PLATFORM_WINDOWS FVideoResourceD3D11, FVideoResourceD3D12, #endif FVideoResourceVulkan> ::And<FVideoDecoderConfigNVDEC, FVideoDecoderConfigH265>( [CheckCodecSupport](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_HEVC); return FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
79 Вызывает FVideoDecoder ::RegisterPermutationsOf<FVideoDecoderNVDEC> ::With< FVideoResourceCUDA, #if PLATFORM_WINDOWS FVideoResourceD3D11, FVideoResourceD3D12, #endif FVideoResourceVulkan> ::And<FVideoDecoderConfigNVDEC, FVideoDecoderConfigAV1>( [CheckCodecSupport](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_AV1); return FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
```

<a id="sym-205741"></a>

## FNVDECModule::StartupModule::__anon5aa34ffe0102

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 18 · function

```
FNVDECModule::StartupModule::__anon5aa34ffe0102(TSharedRef<FAVDevice> const& Device, cudaVideoCodec Codec)
```

Лямбда AST · строки 18–43

```
18 Захват лямбды — []
19 Если (!Device->HasContext<FVideoContextCUDA>() || !FAPI::Get<FNVDEC>().IsValid())
21   Возвращает false
24 Объявляет — FCUDAContextScope const ContextGuard(Device->GetContext<FVideoContextCUDA>()->Raw);
26 Объявляет — CUVIDDECODECAPS CapsToQuery;
27 Вызывает memset(&CapsToQuery, 0, sizeof(CapsToQuery))
29 Записывает в CapsToQuery.eCodecType значение Codec
30 Записывает в CapsToQuery.eChromaFormat значение cudaVideoChromaFormat_420
32 Записывает в CapsToQuery.nBitDepthMinus8 значение 0
34 Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidGetDecoderCaps(&CapsToQuery);
35 Если (Result != CUDA_SUCCESS)
37   Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to query for NVDEC capability"), TEXT("NVDEC"), Result)
39   Возвращает false
42 Возвращает CapsToQuery.bIsSupported > 0
```

<a id="sym-205742"></a>

## FNVDECModule::StartupModule::__anon5aa34ffe0202

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 56 · function

```
FNVDECModule::StartupModule::__anon5aa34ffe0202(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [CheckCodecSupport]
57 Объявляет — static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_H264);
59 Возвращает FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205743"></a>

## FNVDECModule::StartupModule::__anon5aa34ffe0302

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 73 · function

```
FNVDECModule::StartupModule::__anon5aa34ffe0302(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 73–77

```
72 Захват лямбды — [CheckCodecSupport]
74 Объявляет — static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_HEVC);
76 Возвращает FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205744"></a>

## FNVDECModule::StartupModule::__anon5aa34ffe0402

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 90 · function

```
FNVDECModule::StartupModule::__anon5aa34ffe0402(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — [CheckCodecSupport]
91 Объявляет — static bool bSupportsCodec = CheckCodecSupport(NewDevice, cudaVideoCodec_AV1);
93 Возвращает FAPI::Get<FNVDEC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205745"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/NVDECModule.cpp, строка 98 · prototype

```
IMPLEMENT_MODULE(FNVDECModule,NVDEC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205746"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigNVDEC)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205747"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 8 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,FVideoDecoderConfig const & InConfig)
```

AST · строки 8–14

```
10 Записывает в OutConfig.Preset значение InConfig.Preset
11 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
13 Возвращает EAVResult::Success
```

<a id="sym-205748"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 17 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfig & OutConfig,FVideoDecoderConfigNVDEC const & InConfig)
```

AST · строки 17–23

```
19 Записывает в OutConfig.Preset значение InConfig.Preset
20 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
22 Возвращает EAVResult::Success
```

<a id="sym-205749"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 26 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,FVideoDecoderConfigH264 const & InConfig)
```

AST · строки 26–31

```
28 Записывает в OutConfig.CodecType значение cudaVideoCodec_H264
30 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigNVDEC, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205750"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 34 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,FVideoDecoderConfigH265 const & InConfig)
```

AST · строки 34–39

```
36 Записывает в OutConfig.CodecType значение cudaVideoCodec_HEVC
38 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigNVDEC, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205751"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/Configs/VideoDecoderConfigNVDEC.cpp, строка 42 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,FVideoDecoderConfigAV1 const & InConfig)
```

AST · строки 42–47

```
44 Записывает в OutConfig.CodecType значение cudaVideoCodec_AV1
46 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigNVDEC, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205752"></a>

## Internal::HandleVideoSequenceCallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 12 · function

```
int Internal::HandleVideoSequenceCallback(void * UserData,CUVIDEOFORMAT * VideoFormat)
```

AST · строки 12–15

```
14 Возвращает static_cast<FVideoDecoderNVDEC*>(UserData)->HandleVideoSequence(VideoFormat)
```

<a id="sym-205753"></a>

## Internal::HandlePictureDCodecallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 17 · function

```
int Internal::HandlePictureDCodecallback(void * UserData,CUVIDPICPARAMS * PicParams)
```

AST · строки 17–20

```
19 Возвращает static_cast<FVideoDecoderNVDEC*>(UserData)->HandlePictureDecode(PicParams)
```

<a id="sym-205754"></a>

## Internal::HandlePictureDisplayCallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 22 · function

```
int Internal::HandlePictureDisplayCallback(void * UserData,CUVIDPARSERDISPINFO * DispInfo)
```

AST · строки 22–25

```
24 Возвращает static_cast<FVideoDecoderNVDEC*>(UserData)->HandlePictureDisplay(DispInfo)
```

<a id="sym-205755"></a>

## FVideoDecoderNVDEC::~FVideoDecoderNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 28 · function

```
FVideoDecoderNVDEC::~FVideoDecoderNVDEC()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Close()
```

<a id="sym-205756"></a>

## FVideoDecoderNVDEC::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 33 · function

```
bool FVideoDecoderNVDEC::IsOpen() const
```

AST · строки 33–36

```
35 Возвращает bIsOpen
```

<a id="sym-205757"></a>

## FVideoDecoderNVDEC::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 38 · function

```
FAVResult FVideoDecoderNVDEC::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 38–68

```
40 Вызывает Close()
42 Вызывает TVideoDecoder::Open(NewDevice, NewInstance)
44 Записывает в bIsOpen значение true
46 Объявляет — CUVIDPARSERPARAMS VideoParserParameters = {};
47 Объявляет — FVideoDecoderConfigNVDEC const& PendingConfig = GetPendingConfig();
48 Записывает в VideoParserParameters.CodecType значение PendingConfig.CodecType
49 Записывает в VideoParserParameters.ulMaxNumDecodeSurfaces значение 1
51 Записывает в VideoParserParameters.ulMaxDisplayDelay значение 0
52 Записывает в VideoParserParameters.pUserData значение this
53 Записывает в VideoParserParameters.pfnSequenceCallback значение Internal::HandleVideoSequenceCallback
54 Записывает в VideoParserParameters.pfnDecodePicture значение Internal::HandlePictureDCodecallback
55 Записывает в VideoParserParameters.pfnDisplayPicture значение Internal::HandlePictureDisplayCallback
57 Если (FAPI::Get<FNVDEC>().cuvidCreateVideoParser(&Parser, &VideoParserParameters) != CUDA_SUCCESS)
59   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create parser"), TEXT("NVDEC"))
62 Если (FAPI::Get<FNVDEC>().cuvidCtxLockCreate(&CtxLock, GetDevice()->GetContext<FVideoContextCUDA>()->Raw) != CUDA_SUCCESS)
64   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to context lock decoder"), TEXT("NVDEC"))
67 Возвращает EAVResult::Success
```

<a id="sym-205758"></a>

## FVideoDecoderNVDEC::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 70 · function

```
void FVideoDecoderNVDEC::Close()
```

AST · строки 70–110

```
72 Если (Decoder != nullptr)
74   Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
76   Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidDestroyDecoder(Decoder);
77   Если (Result != CUDA_SUCCESS)
79     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy NVDEC decoder"), TEXT("NVDEC"), Result)
82   Записывает в Decoder значение nullptr
85 Если (Parser != nullptr)
87   Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
89   Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidDestroyVideoParser(Parser);
90   Если (Result != CUDA_SUCCESS)
92     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy NVDEC parser"), TEXT("NVDEC"), Result)
98 Если (IsOpen())
100   Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
102   Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidCtxLockDestroy(CtxLock);
103   Если (Result != CUDA_SUCCESS)
105     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy NVDEC context lock"), TEXT("NVDEC"), Result)
109 Записывает в bIsOpen значение false
```

<a id="sym-205759"></a>

## FVideoDecoderNVDEC::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 112 · function

```
bool FVideoDecoderNVDEC::IsInitialized() const
```

AST · строки 112–115

```
114 Возвращает IsOpen() && Decoder != nullptr
```

<a id="sym-205760"></a>

## FVideoDecoderNVDEC::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 121 · function

```
FAVResult FVideoDecoderNVDEC::ApplyConfig()
```

AST · строки 121–187

```
123 Если (IsOpen())
125   Объявляет — FVideoDecoderConfigNVDEC const& PendingConfig = GetPendingConfig();
126   Если (AppliedConfig != PendingConfig)
128     Если (IsInitialized())
131       Если (AppliedConfig.OutputFormat == PendingConfig.OutputFormat && AppliedConfig.ChromaFormat == PendingConfig.ChromaFormat)
134         Объявляет — bool bResChange = AppliedConfig.ulWidth != PendingConfig.ulWidth || AppliedConfig.ulHeight != PendingConfig.ulHeight;
136         Если (bResChange)
138           Объявляет — CUVIDRECONFIGUREDECODERINFO ReconfigParams = { 0 };
140           Записывает в ReconfigParams.ulWidth значение PendingConfig.ulWidth
141           Записывает в ReconfigParams.ulHeight значение PendingConfig.ulHeight
143           Записывает в ReconfigParams.display_area.bottom значение PendingConfig.display_area.bottom
144           Записывает в ReconfigParams.display_area.top значение PendingConfig.display_area.top
145           Записывает в ReconfigParams.display_area.left значение PendingConfig.display_area.left
146           Записывает в ReconfigParams.display_area.right значение PendingConfig.display_area.right
147           Записывает в ReconfigParams.ulTargetWidth значение PendingConfig.ulWidth
148           Записывает в ReconfigParams.ulTargetHeight значение PendingConfig.ulHeight
149           Записывает в ReconfigParams.ulNumDecodeSurfaces значение PendingConfig.ulNumDecodeSurfaces
151           Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
152           Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidReconfigureDecoder(Decoder, &ReconfigParams);
153           Если (Result != CUDA_SUCCESS)
155             Возвращает FAVResult(EAVResult::Error, TEXT("Failed to reconfigure decoder"), TEXT("NVDEC"), Result)
159       Иначе
161         Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
162         Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidDestroyDecoder(Decoder);
163         Если (Result != CUDA_SUCCESS)
165           Возвращает FAVResult(EAVResult::ErrorDestroying, TEXT("Failed to destroy NVDEC decoder"), TEXT("NVDEC"), Result)
168         Записывает в Decoder значение nullptr
172     Если (!IsInitialized())
174       Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
175       Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidCreateDecoder(&Decoder, &const_cast<FVideoDecoderConfigNVDEC&>(PendingConfig));
176       Если (Result != CUDA_SUCCESS)
178         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create decoder"), TEXT("NVDEC"), Result)
183   Возвращает TVideoDecoder::ApplyConfig()
186 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("NVDEC"))
```

<a id="sym-205761"></a>

## FVideoDecoderNVDEC::GetCapability

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 189 · function

```
bool FVideoDecoderNVDEC::GetCapability(CUVIDDECODECAPS & CapsToQuery) const
```

AST · строки 189–207

```
191 Если (IsOpen())
193   Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
195   Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidGetDecoderCaps(&CapsToQuery);
196   Если (Result != CUDA_SUCCESS)
198     Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to query for NVDEC capability"), TEXT("NVDEC"), Result)
200     Возвращает false
203   Возвращает CapsToQuery.bIsSupported > 0
206 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("NVDEC"))
```

<a id="sym-205762"></a>

## FVideoDecoderNVDEC::SendPacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 209 · function

```
FAVResult FVideoDecoderNVDEC::SendPacket(FVideoPacket const & Packet)
```

AST · строки 209–236

```
211 Если (!IsOpen())
213   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("NVDEC"))
216 Объявляет — CUVIDSOURCEDATAPACKET CUPacket = {0};
217 Записывает в CUPacket.payload значение Packet.DataPtr.Get()
218 Записывает в CUPacket.payload_size значение Packet.DataSize
219 Записывает в CUPacket.flags значение CUVID_PKT_TIMESTAMP
222 Обновляет CUPacket.flags операцией |= с CUVID_PKT_ENDOFPICTURE
223 Записывает в CUPacket.timestamp значение 0
224 Если (!Packet.DataPtr.Get() || Packet.DataSize == 0)
226   Обновляет CUPacket.flags операцией |= с CUVID_PKT_ENDOFSTREAM
229 Объявляет — CUresult const CUResult = FAPI::Get<FNVDEC>().cuvidParseVideoData(Parser, &CUPacket);
230 Если (CUResult != CUDA_SUCCESS)
232   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse video data"), TEXT("NVDEC"), CUResult)
235 Возвращает EAVResult::Success
```

<a id="sym-205763"></a>

## FVideoDecoderNVDEC::ReceiveFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 238 · function

```
FAVResult FVideoDecoderNVDEC::ReceiveFrame(TResolvableVideoResource<FVideoResourceCUDA> & InOutResource)
```

AST · строки 238–325

```
240 Если (IsOpen())
242   Объявляет — FFrame Frame;
243   Если (Frames.Peek(Frame))
245     Объявляет — FCUDAContextScope const ContextGuard(GetDevice()->GetContext<FVideoContextCUDA>()->Raw);
247     Объявляет — CUresult Result = CUDA_SUCCESS;
248     Объявляет — CUVIDGETDECODESTATUS DecodeStatus = { };
250     Тело цикла — do
252       Записывает в Result значение FAPI::Get<FNVDEC>().cuvidGetDecodeStatus(Decoder, Frame.SurfaceIndex, &DecodeStatus)
253       Если (Result != CUDA_SUCCESS)
255         Возвращает FAVResult(EAVResult::Error, TEXT("Could not retrieve decoder status"), TEXT("NVDEC"))
257       Вызывает FPlatformProcess::Sleep(0.5f / 1000.0f)
250     Условие продолжения — (DecodeStatus.decodeStatus == cuvidDecodeStatus_InProgress)
260     Если (DecodeStatus.decodeStatus < cuvidDecodeStatus_Success)
262       Возвращает FAVResult(EAVResult::PendingInput, TEXT("Send more frames"), TEXT("NVDEC"), DecodeStatus.decodeStatus)
265     Вызывает Frames.Pop()
266     Операция — --FramesCount
268     Если (DecodeStatus.decodeStatus > cuvidDecodeStatus_Success)
270       Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Error when decoding frame"), TEXT("NVDEC"), DecodeStatus.decodeStatus)
274     Объявляет — CUdeviceptr MapSurface = 0;
275     Объявляет — uint32 MapPitch = 0;
277     Записывает в Result значение FAPI::Get<FNVDEC>().cuvidMapVideoFrame(Decoder, Frame.SurfaceIndex, &MapSurface, &MapPitch, &Frame.MapParams)
278     Если (Result != CUDA_SUCCESS)
280       Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to map decoded frame"), TEXT("NVDEC"), Result)
283     Объявляет — FVideoDescriptor ResourceDescriptor = {};
284     Выбор ветви — switch (Frame.SurfaceFormat)
286       Ветка cudaVideoSurfaceFormat_NV12
287         Записывает в ResourceDescriptor значение FVideoDescriptor(EVideoFormat::NV12, Frame.Width, Frame.Height)
288         Выходит из ближайшего цикла или switch — break;
289       Ветка cudaVideoSurfaceFormat_P016
290         Записывает в ResourceDescriptor значение FVideoDescriptor(EVideoFormat::P010, Frame.Width, Frame.Height)
291         Выходит из ближайшего цикла или switch — break;
292       Ветка cudaVideoSurfaceFormat_YUV444
293         Записывает в ResourceDescriptor значение FVideoDescriptor(EVideoFormat::YUV444, Frame.Width, Frame.Height)
294         Выходит из ближайшего цикла или switch — break;
295       Ветка cudaVideoSurfaceFormat_YUV444_16Bit
296         Записывает в ResourceDescriptor значение FVideoDescriptor(EVideoFormat::YUV444_16, Frame.Width, Frame.Height)
297         Выходит из ближайшего цикла или switch — break;
298       Ветка default
299         Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Currently do not support the recieved OutputFormat (%d)"), Frame.SurfaceFormat))
302     Если (!InOutResource.Resolve(GetDevice(), ResourceDescriptor))
304       Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Failed to resolve frame resource"), TEXT("NVDEC"))
308     Вызывает InOutResource->CopyFrom(MapSurface, MapPitch)
312     Записывает в Result значение FAPI::Get<FNVDEC>().cuvidUnmapVideoFrame(Decoder, MapSurface)
313     Если (Result != CUDA_SUCCESS)
315       Возвращает FAVResult(EAVResult::ErrorUnmapping, TEXT("Failed to unmap decoded frame"), TEXT("NVDEC"), Result)
318     Возвращает EAVResult::Success
321   Возвращает EAVResult::PendingInput
324 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("NVDEC"))
```

<a id="sym-205764"></a>

## FVideoDecoderNVDEC::HandleVideoSequence

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 327 · function

```
int FVideoDecoderNVDEC::HandleVideoSequence(CUVIDEOFORMAT * VideoFormat)
```

AST · строки 327–387

```
329 Объявляет — int NumDecodeSurfaces = VideoFormat->min_num_decode_surfaces;
331 Объявляет — CUVIDDECODECAPS DecodeCaps;
332 Вызывает memset(&DecodeCaps, 0, sizeof(DecodeCaps))
334 Записывает в DecodeCaps.eCodecType значение VideoFormat->codec
335 Записывает в DecodeCaps.eChromaFormat значение VideoFormat->chroma_format
336 Записывает в DecodeCaps.nBitDepthMinus8 значение VideoFormat->bit_depth_luma_minus8
338 Если (!GetCapability(DecodeCaps))
340   Вызывает FAVResult::Log(EAVResult::ErrorUnsupported, TEXT("Codec not supported on this GPU"), TEXT("NVDEC"))
341   Возвращает NumDecodeSurfaces
344 Если ((VideoFormat->coded_width > DecodeCaps.nMaxWidth) || (VideoFormat->coded_height > DecodeCaps.nMaxHeight))
346   Вызывает FAVResult::Log(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Resolution: %dx%d\nMax Supported Resolution: %dx%d\n Resolution not supported on this GPU"), VideoFormat->coded_width, VideoFormat->coded_height, DecodeCaps.nMaxWidth, DecodeCaps.nMaxHeight), TEXT("NVDEC"))
347   Возвращает NumDecodeSurfaces
350 Если ((VideoFormat->coded_width >> 4) * (VideoFormat->coded_height >> 4) > DecodeCaps.nMaxMBCount)
352   Вызывает FAVResult::Log(EAVResult::ErrorUnsupported, FString::Printf(TEXT("MBCount: %d\nMax Supported mbcnt: %d\n MBCount not supported on this GPU"), (VideoFormat->coded_width >> 4) * (VideoFormat->coded_height >> 4), DecodeCaps.nMaxMBCount), TEXT("NVDEC"))
353   Возвращает NumDecodeSurfaces
356 Объявляет — FVideoDecoderConfigNVDEC& PendingConfig = EditPendingConfig();
357 Записывает в PendingConfig.CodecType значение VideoFormat->codec
358 Записывает в PendingConfig.ChromaFormat значение VideoFormat->chroma_format
359 Записывает в PendingConfig.OutputFormat значение VideoFormat->bit_depth_luma_minus8 ? cudaVideoSurfaceFormat_P016 : cudaVideoSurfaceFormat_NV12
360 Записывает в PendingConfig.bitDepthMinus8 значение VideoFormat->bit_depth_luma_minus8
361 Записывает в PendingConfig.DeinterlaceMode значение cudaVideoDeinterlaceMode_Weave
362 Записывает в PendingConfig.ulNumOutputSurfaces значение 2
364 Записывает в PendingConfig.ulCreationFlags значение cudaVideoCreate_PreferCUVID
365 Записывает в PendingConfig.ulNumDecodeSurfaces значение NumDecodeSurfaces
366 Записывает в PendingConfig.vidLock значение CtxLock
367 Записывает в PendingConfig.ulWidth значение VideoFormat->coded_width
368 Записывает в PendingConfig.ulHeight значение VideoFormat->coded_height
372 Записывает в PendingConfig.ulMaxWidth значение DecodeCaps.nMaxWidth
373 Записывает в PendingConfig.ulMaxHeight значение DecodeCaps.nMaxHeight
376 Записывает в PendingConfig.ulTargetWidth значение VideoFormat->coded_width
377 Записывает в PendingConfig.ulTargetHeight значение VideoFormat->coded_height
379 Объявляет — FAVResult Result = ApplyConfig();
380 Если (Result.IsNotSuccess())
382   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to apply decoder config"), TEXT("NVDEC"), Result)
383   Возвращает 0
386 Возвращает NumDecodeSurfaces
```

<a id="sym-205765"></a>

## FVideoDecoderNVDEC::HandlePictureDecode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 389 · function

```
int FVideoDecoderNVDEC::HandlePictureDecode(CUVIDPICPARAMS * PicParams)
```

AST · строки 389–398

```
391 Объявляет — CUresult const Result = FAPI::Get<FNVDEC>().cuvidDecodePicture(Decoder, PicParams);
392 Если (Result != CUDA_SUCCESS)
394   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to decode frame"), TEXT("NVDEC"), Result)
395   Возвращает 0
397 Возвращает 1
```

<a id="sym-205766"></a>

## FVideoDecoderNVDEC::HandlePictureDisplay

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Private/Video/Decoders/VideoDecoderNVDEC.cpp, строка 400 · function

```
int FVideoDecoderNVDEC::HandlePictureDisplay(CUVIDPARSERDISPINFO * DispInfo)
```

AST · строки 400–413

```
402 Объявляет — CUVIDPROCPARAMS VideoProcessingParameters = {};
403 Записывает в VideoProcessingParameters.progressive_frame значение DispInfo->progressive_frame
404 Записывает в VideoProcessingParameters.second_field значение DispInfo->repeat_first_field + 1
405 Записывает в VideoProcessingParameters.top_field_first значение DispInfo->top_field_first
406 Записывает в VideoProcessingParameters.unpaired_field значение DispInfo->repeat_first_field < 0
407 Записывает в VideoProcessingParameters.output_stream значение 0
409 Вызывает Frames.Enqueue({ DispInfo->picture_index, AppliedConfig.ulTargetWidth, AppliedConfig.ulTargetHeight, GetAppliedConfig().OutputFormat, VideoProcessingParameters })
410 Операция — ++FramesCount
412 Возвращает 0
```

<a id="sym-205767"></a>

## FNVDEC::FNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/NVDEC.h, строка 63 · prototype

```
FNVDEC::FNVDEC()
```

[Разбор связанной реализации](symbols-0206.md#sym-205737)

<a id="sym-205768"></a>

## FNVDEC::IsValid

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/NVDEC.h, строка 65 · prototype

```
bool FNVDEC::IsValid() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205738)

<a id="sym-205769"></a>

## FNVDEC::GetErrorString

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/NVDEC.h, строка 67 · prototype

```
FString FNVDEC::GetErrorString(CUresult ErrorCode) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205739)

<a id="sym-205770"></a>

## FVideoDecoderConfigNVDEC::FVideoDecoderConfigNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 23 · function

```
FVideoDecoderConfigNVDEC::FVideoDecoderConfigNVDEC(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 23–37

```
24 Инициализирует — : CUVIDDECODECREATEINFO({}) , FAVConfig(Preset)
28 Записывает в ulMaxWidth значение 4096
29 Записывает в ulMaxHeight значение 4096
32 Записывает в ulCreationFlags значение cudaVideoCreate_PreferCUVID
34 Записывает в ulNumOutputSurfaces значение 1
35 Записывает в ulTargetWidth значение 1920
36 Записывает в ulTargetHeight значение 1080
```

<a id="sym-205771"></a>

## FVideoDecoderConfigNVDEC::FVideoDecoderConfigNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 39 · function

```
FVideoDecoderConfigNVDEC::FVideoDecoderConfigNVDEC(FVideoDecoderConfigNVDEC const & Other)
```

AST · строки 39–42

```
41 Записывает в *this значение Other
```

<a id="sym-205772"></a>

## FVideoDecoderConfigNVDEC::operator =

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 44 · function

```
FVideoDecoderConfigNVDEC & FVideoDecoderConfigNVDEC::operator =(FVideoDecoderConfigNVDEC const & Other)
```

Границы Ctags · строки 44–49

```
46 Вызывает FMemory::Memcpy(*this, Other)
48 Возвращает *this
```

<a id="sym-205773"></a>

## FVideoDecoderConfigNVDEC::operator ==

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 51 · function

```
bool FVideoDecoderConfigNVDEC::operator ==(FVideoDecoderConfigNVDEC const & Other) const
```

AST · строки 51–54

```
53 Возвращает FMemory::Memcmp(this, &Other, sizeof(FVideoDecoderConfigNVDEC)) == 0
```

<a id="sym-205774"></a>

## FVideoDecoderConfigNVDEC::operator !=

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 56 · function

```
bool FVideoDecoderConfigNVDEC::operator !=(FVideoDecoderConfigNVDEC const & Other) const
```

AST · строки 56–59

```
58 Возвращает !(*this == Other)
```

<a id="sym-205775"></a>

## FVideoDecoderConfigNVDEC::Parse

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 61 · function

```
FAVResult FVideoDecoderConfigNVDEC::Parse(TSharedRef<FAVInstance> const & Instance,FVideoPacket const & Packet,TArray<FParsedPicture> & OutPictures)
```

AST · строки 61–61

```
61 Возвращает EAVResult::Error
```

<a id="sym-205776"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 68 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,struct FVideoDecoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205777"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 71 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoDecoderConfig & OutConfig,FVideoDecoderConfigNVDEC const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205778"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 74 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,struct FVideoDecoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205779"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 77 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,struct FVideoDecoderConfigH265 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205780"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/Configs/VideoDecoderConfigNVDEC.h, строка 80 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigNVDEC & OutConfig,struct FVideoDecoderConfigAV1 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205781"></a>

## FVideoDecoderNVDEC::FVideoDecoderNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 38 · prototype

```
FVideoDecoderNVDEC::FVideoDecoderNVDEC()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205782"></a>

## FVideoDecoderNVDEC::~FVideoDecoderNVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 39 · prototype

```
UE_API FVideoDecoderNVDEC::~FVideoDecoderNVDEC()
```

[Разбор связанной реализации](symbols-0206.md#sym-205755)

<a id="sym-205783"></a>

## FVideoDecoderNVDEC::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 41 · prototype

```
UE_API bool FVideoDecoderNVDEC::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205756)

<a id="sym-205784"></a>

## FVideoDecoderNVDEC::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 42 · prototype

```
UE_API FAVResult FVideoDecoderNVDEC::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205757)

<a id="sym-205785"></a>

## FVideoDecoderNVDEC::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 43 · prototype

```
UE_API void FVideoDecoderNVDEC::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205758)

<a id="sym-205786"></a>

## FVideoDecoderNVDEC::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 45 · prototype

```
UE_API bool FVideoDecoderNVDEC::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205759)

<a id="sym-205787"></a>

## FVideoDecoderNVDEC::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 47 · prototype

```
UE_API FAVResult FVideoDecoderNVDEC::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205760)

<a id="sym-205788"></a>

## FVideoDecoderNVDEC::GetCapability

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 49 · prototype

```
UE_API bool FVideoDecoderNVDEC::GetCapability(CUVIDDECODECAPS & CapsToQuery) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205761)

<a id="sym-205789"></a>

## FVideoDecoderNVDEC::SendPacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 51 · prototype

```
UE_API FAVResult FVideoDecoderNVDEC::SendPacket(FVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0206.md#sym-205762)

<a id="sym-205790"></a>

## FVideoDecoderNVDEC::ReceiveFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 53 · prototype

```
UE_API FAVResult FVideoDecoderNVDEC::ReceiveFrame(TResolvableVideoResource<FVideoResourceCUDA> & InOutResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205763)

<a id="sym-205791"></a>

## FVideoDecoderNVDEC::HandleVideoSequence

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 56 · prototype

```
UE_API int FVideoDecoderNVDEC::HandleVideoSequence(CUVIDEOFORMAT * VideoFormat)
```

[Разбор связанной реализации](symbols-0206.md#sym-205764)

<a id="sym-205792"></a>

## FVideoDecoderNVDEC::HandlePictureDecode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 57 · prototype

```
UE_API int FVideoDecoderNVDEC::HandlePictureDecode(CUVIDPICPARAMS * PicParams)
```

[Разбор связанной реализации](symbols-0206.md#sym-205765)

<a id="sym-205793"></a>

## FVideoDecoderNVDEC::HandlePictureDisplay

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 58 · prototype

```
UE_API int FVideoDecoderNVDEC::HandlePictureDisplay(CUVIDPARSERDISPINFO * DispInfo)
```

[Разбор связанной реализации](symbols-0206.md#sym-205766)

<a id="sym-205794"></a>

## Internal::HandleVideoSequenceCallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 63 · prototype

```
int Internal::HandleVideoSequenceCallback(void * UserData,CUVIDEOFORMAT * VideoFormat)
```

[Разбор связанной реализации](symbols-0206.md#sym-205752)

<a id="sym-205795"></a>

## Internal::HandlePictureDecodeCallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 64 · prototype

```
int Internal::HandlePictureDecodeCallback(void * UserData,CUVIDPICPARAMS * PicParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-205796"></a>

## Internal::HandlePictureDisplayCallback

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/Public/Video/Decoders/VideoDecoderNVDEC.h, строка 65 · prototype

```
int Internal::HandlePictureDisplayCallback(void * UserData,CUVIDPARSERDISPINFO * DispInfo)
```

[Разбор связанной реализации](symbols-0206.md#sym-205754)

<a id="sym-205797"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENC.cpp, строка 11 · prototype

```
REGISTER_TYPEID(FNVENC)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205798"></a>

## FNVENC::FNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENC.cpp, строка 16 · function

```
FNVENC::FNVENC()
```

AST · строки 16–69

```
18 Ветка препроцессора — #if PLATFORM_WINDOWS
20   Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
22     Завершает вызов без значения
27 Вызывает FMemory::Memzero(static_cast<NV_ENCODE_API_FUNCTION_LIST*>(this), sizeof(NV_ENCODE_API_FUNCTION_LIST))
30 Ветка препроцессора — #if PLATFORM_WINDOWS
31   Ветка препроцессора — #if defined _WIN64
32     Объявляет — static TCHAR const* DllName = TEXT("nvEncodeAPI64.dll");
33     Ветка препроцессора — #else
34       Объявляет — static TCHAR const* DllName = TEXT("nvEncodeAPI.dll");
36   Ветка препроцессора — #elif PLATFORM_LINUX
37     Объявляет — static TCHAR const* DllName = TEXT("libnvidia-encode.so.1");
38     Ветка препроцессора — #else
39       Объявляет — static TCHAR const* DllName = nullptr;
42 Если (DllName != nullptr)
44   Записывает в DllHandle значение FPlatformProcess::GetDllHandle(DllName)
46   Если (DllHandle != nullptr)
48     Если (NVENCAPIPROC NvEncodeAPICreateInstanceFunc = (NVENCAPIPROC)(FPlatformProcess::GetDllExport(DllHandle, TEXT("NvEncodeAPICreateInstance"))))
50       Записывает в version значение NV_ENCODE_API_FUNCTION_LIST_VER
52       Если (NvEncodeAPICreateInstanceFunc(this) == NV_ENC_SUCCESS)
54         Завершает вызов без значения
58     Записывает в DllHandle значение nullptr
60   Иначе
62     Вызывает FAVResult::Log(EAVResult::Unknown, TEXT("Failed to get NVENC dll handle. NVENC module will not be available."), TEXT("NVENC"))
65 Иначе
67   Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to get NVENC dll name. NVENC module will not be available."), TEXT("NVENC"))
```

<a id="sym-205799"></a>

## FNVENC::IsValid

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENC.cpp, строка 71 · function

```
bool FNVENC::IsValid() const
```

AST · строки 71–74

```
73 Возвращает DllHandle != nullptr && bHasCompatibleGPU
```

<a id="sym-205800"></a>

## FNVENC::GetErrorString

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENC.cpp, строка 76 · function

```
FString FNVENC::GetErrorString(void * Encoder,NVENCSTATUS ForStatus) const
```

AST · строки 76–85

```
78 Объявляет — char const* LastError = nvEncGetLastErrorString(Encoder);
79 Если (LastError)
81   Возвращает FString::Format(TEXT("error {0} ('{1}')"), { ForStatus, UTF8_TO_TCHAR(LastError) })
84 Возвращает FString("Error getting error string! Is NVENC configured correctly?")
```

<a id="sym-205801"></a>

## __anon1e4205520111::GetDeviceFromContext

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 21 · function

```
void * __anon1e4205520111::GetDeviceFromContext(TSharedPtr<TVideoContext> const & Context)
```

AST · строки 21–25

```
23 Операция — static_assert(TAlwaysFalse<TVideoContext>, "Unsupported context type");
24 Возвращает nullptr
```

<a id="sym-205802"></a>

## __anon1e4205520111::GetDeviceFromContext

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 28 · function

```
void * __anon1e4205520111::GetDeviceFromContext(TSharedPtr<FVideoContextCUDA> const & Context)
```

AST · строки 28–31

```
30 Возвращает Context->Raw
```

<a id="sym-205803"></a>

## __anon1e4205520111::GetDeviceFromContext

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 35 · function

```
void * __anon1e4205520111::GetDeviceFromContext(TSharedPtr<FVideoContextD3D11> const & Context)
```

Возвращает результат Context->Device.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Context->Device.GetReference()
```

<a id="sym-205804"></a>

## __anon1e4205520111::GetDeviceFromContext

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 41 · function

```
void * __anon1e4205520111::GetDeviceFromContext(TSharedPtr<FVideoContextD3D12> const & Context)
```

Возвращает результат Context->Device.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Context->Device.GetReference()
```

<a id="sym-205805"></a>

## __anon1e4205520111::GetNVENCDeviceType

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 48 · function

```
NV_ENC_DEVICE_TYPE __anon1e4205520111::GetNVENCDeviceType()
```

AST · строки 48–58

```
50 Если (std::is_same_v<TVideoContext, FVideoContextCUDA>)
52   Возвращает NV_ENC_DEVICE_TYPE_CUDA
54 Иначе
56   Возвращает NV_ENC_DEVICE_TYPE_DIRECTX
```

<a id="sym-205806"></a>

## __anon1e4205520111::CheckCodecSupport

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 61 · function

```
bool __anon1e4205520111::CheckCodecSupport(TSharedRef<FAVDevice> const & Device,GUID CodecGUID)
```

AST с фрагментами · строки 61–119

```
63 Объявляет — void* Encoder = nullptr;
65 Операция — ON_SCOPE_EXIT { if (Encoder) { FAPI::Get<FNVENC>().nvEncDestroyEncoder(Encoder); } }
73 Если (!Device->HasContext<TVideoContext>())
75   Возвращает false
78 Если (!FAPI::Get<FNVENC>().IsValid())
80   Возвращает false
83 Вызывает NV_ENC_STRUCT(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, SessionParams)
84 Записывает в SessionParams.apiVersion значение NVENCAPI_VERSION
85 Записывает в SessionParams.deviceType значение GetNVENCDeviceType<TVideoContext>()
86 Записывает в SessionParams.device значение GetDeviceFromContext(Device->GetContext<TVideoContext>())
87 Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncOpenEncodeSessionEx(&const_cast<NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS&>(SessionParams), &Encoder);
88 Если (Result != NV_ENC_SUCCESS)
90   Возвращает false
93 Объявляет — uint32 Count = 0;
94 Записывает в Result значение FAPI::Get<FNVENC>().nvEncGetEncodeGUIDCount(Encoder, &Count)
95 Если (Result != NV_ENC_SUCCESS || Count == 0)
97   Возвращает false
100 Объявляет — TArray<GUID> GUIDs;
101 Вызывает GUIDs.SetNumZeroed(Count)
102 Записывает в Result значение FAPI::Get<FNVENC>().nvEncGetEncodeGUIDs(Encoder, GUIDs.GetData(), Count, &Count)
103 Если (Result != NV_ENC_SUCCESS)
105   Возвращает false
108 Объявляет — bool bSupported = false;
109 Цикл — for (uint32 i = 0; i < Count; i++)
111   Если (!FMemory::Memcmp(&GUIDs[i], &CodecGUID, sizeof(GUID)))
113     Записывает в bSupported значение true
114     Выходит из ближайшего цикла или switch — break;
118 Возвращает bSupported
```

<a id="sym-205807"></a>

## FNVENCModule::StartupModule

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 125 · function

```
void FNVENCModule::StartupModule()
```

AST · строки 125–305

```
128 Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceVulkan> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH264>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_H264_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
143 Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceVulkan> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH265>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_HEVC_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
158 Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceVulkan> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigAV1>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_AV1_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
175 Ветка препроцессора — #if AVCODECS_USE_D3D
176   Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D11> ::With<FVideoResourceD3D11> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH264>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_H264_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec; })
188   Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D11> ::With<FVideoResourceD3D11> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH265>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_HEVC_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec; })
200   Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D11> ::With<FVideoResourceD3D11> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigAV1>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_AV1_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec; })
213   Объявляет — static bool bD3D12UsesCUDA = false;
214   Вызывает GConfig->GetBool(TEXT("AVCodecs.NvEnc"), TEXT("D3D12UsesCUDA"), bD3D12UsesCUDA, GGameIni)
215   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("AVCodecs.NvEnc.D3D12UsesCUDA="), bD3D12UsesCUDA)
216   Если (bD3D12UsesCUDA)
219     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH264>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_H264_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
234     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH265>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_HEVC_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
249     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCCUDA> ::With< FVideoResourceCUDA, FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigAV1>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_AV1_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec; })
263   Иначе
268     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D12> ::With<FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH264>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_H264_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec; })
280     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D12> ::With<FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigH265>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_HEVC_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec; })
292     Вызывает FVideoEncoder ::RegisterPermutationsOf<FVideoEncoderNVENCD3D12> ::With<FVideoResourceD3D12> ::And<FVideoEncoderConfigNVENC, FVideoEncoderConfigAV1>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // static local because we don't want to constantly create new encoder sessions every time we query codec support static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_AV1_GUID); return FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec; })
```

<a id="sym-205808"></a>

## FNVENCModule::StartupModule::__anon1e4205520202

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 135 · function

```
FNVENCModule::StartupModule::__anon1e4205520202(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — []
137 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_H264_GUID);
139 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205809"></a>

## FNVENCModule::StartupModule::__anon1e4205520302

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 150 · function

```
FNVENCModule::StartupModule::__anon1e4205520302(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — []
152 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_HEVC_GUID);
154 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205810"></a>

## FNVENCModule::StartupModule::__anon1e4205520402

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 165 · function

```
FNVENCModule::StartupModule::__anon1e4205520402(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — []
167 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_AV1_GUID);
169 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205811"></a>

## FNVENCModule::StartupModule::__anon1e4205520502

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 181 · function

```
FNVENCModule::StartupModule::__anon1e4205520502(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — []
183 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_H264_GUID);
185 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec
```

<a id="sym-205812"></a>

## FNVENCModule::StartupModule::__anon1e4205520602

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 193 · function

```
FNVENCModule::StartupModule::__anon1e4205520602(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 193–198

```
192 Захват лямбды — []
195 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_HEVC_GUID);
197 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec
```

<a id="sym-205813"></a>

## FNVENCModule::StartupModule::__anon1e4205520702

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 205 · function

```
FNVENCModule::StartupModule::__anon1e4205520702(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — []
207 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D11>(NewDevice, NV_ENC_CODEC_AV1_GUID);
209 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D11>() && bSupportsCodec
```

<a id="sym-205814"></a>

## FNVENCModule::StartupModule::__anon1e4205520802

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 226 · function

```
FNVENCModule::StartupModule::__anon1e4205520802(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 226–231

```
225 Захват лямбды — []
228 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_H264_GUID);
230 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205815"></a>

## FNVENCModule::StartupModule::__anon1e4205520902

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 241 · function

```
FNVENCModule::StartupModule::__anon1e4205520902(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 241–246

```
240 Захват лямбды — []
243 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_HEVC_GUID);
245 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205816"></a>

## FNVENCModule::StartupModule::__anon1e4205520a02

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 256 · function

```
FNVENCModule::StartupModule::__anon1e4205520a02(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — []
258 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextCUDA>(NewDevice, NV_ENC_CODEC_AV1_GUID);
260 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextCUDA>() && bSupportsCodec
```

<a id="sym-205817"></a>

## FNVENCModule::StartupModule::__anon1e4205520b02

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 273 · function

```
FNVENCModule::StartupModule::__anon1e4205520b02(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 273–278

```
272 Захват лямбды — []
275 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_H264_GUID);
277 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec
```

<a id="sym-205818"></a>

## FNVENCModule::StartupModule::__anon1e4205520c02

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 285 · function

```
FNVENCModule::StartupModule::__anon1e4205520c02(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 285–290

```
284 Захват лямбды — []
287 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_HEVC_GUID);
289 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec
```

<a id="sym-205819"></a>

## FNVENCModule::StartupModule::__anon1e4205520d02

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 297 · function

```
FNVENCModule::StartupModule::__anon1e4205520d02(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 297–302

```
296 Захват лямбды — []
299 Объявляет — static bool bSupportsCodec = ::CheckCodecSupport<FVideoContextD3D12>(NewDevice, NV_ENC_CODEC_AV1_GUID);
301 Возвращает FAPI::Get<FNVENC>().IsValid() && NewDevice->HasContext<FVideoContextD3D12>() && bSupportsCodec
```

<a id="sym-205820"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/NVENCModule.cpp, строка 308 · prototype

```
IMPLEMENT_MODULE(FNVENCModule,NVENC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205821"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 9 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigNVENC)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205822"></a>

## FVideoEncoderConfigNVENC::ConvertRateControlMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 11 · function

```
TAVResult<NV_ENC_PARAMS_RC_MODE> FVideoEncoderConfigNVENC::ConvertRateControlMode(ERateControlMode Mode)
```

AST · строки 11–24

```
13 Выбор ветви — switch (Mode)
15   Ветка ERateControlMode::ConstQP
16     Возвращает NV_ENC_PARAMS_RC_CONSTQP
17   Ветка ERateControlMode::VBR
18     Возвращает NV_ENC_PARAMS_RC_VBR
19   Ветка ERateControlMode::CBR
20     Возвращает NV_ENC_PARAMS_RC_CBR
21   Ветка default
22     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Rate control mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("NVENC"))
```

<a id="sym-205823"></a>

## FVideoEncoderConfigNVENC::ConvertRateControlMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 26 · function

```
TAVResult<ERateControlMode> FVideoEncoderConfigNVENC::ConvertRateControlMode(NV_ENC_PARAMS_RC_MODE Mode)
```

AST · строки 26–39

```
28 Выбор ветви — switch (Mode)
30   Ветка NV_ENC_PARAMS_RC_CONSTQP
31     Возвращает ERateControlMode::ConstQP
32   Ветка NV_ENC_PARAMS_RC_VBR
33     Возвращает ERateControlMode::VBR
34   Ветка NV_ENC_PARAMS_RC_CBR
35     Возвращает ERateControlMode::CBR
36   Ветка default
37     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Rate control mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("NVENC"))
```

<a id="sym-205824"></a>

## FVideoEncoderConfigNVENC::ConvertMultipassMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 41 · function

```
TAVResult<NV_ENC_MULTI_PASS> FVideoEncoderConfigNVENC::ConvertMultipassMode(EMultipassMode Mode)
```

AST · строки 41–54

```
43 Выбор ветви — switch (Mode)
45   Ветка EMultipassMode::Disabled
46     Возвращает NV_ENC_MULTI_PASS_DISABLED
47   Ветка EMultipassMode::Quarter
48     Возвращает NV_ENC_TWO_PASS_QUARTER_RESOLUTION
49   Ветка EMultipassMode::Full
50     Возвращает NV_ENC_TWO_PASS_FULL_RESOLUTION
51   Ветка default
52     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Multipass mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("NVENC"))
```

<a id="sym-205825"></a>

## FVideoEncoderConfigNVENC::ConvertMultipassMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 56 · function

```
TAVResult<EMultipassMode> FVideoEncoderConfigNVENC::ConvertMultipassMode(NV_ENC_MULTI_PASS Mode)
```

AST · строки 56–69

```
58 Выбор ветви — switch (Mode)
60   Ветка NV_ENC_MULTI_PASS_DISABLED
61     Возвращает EMultipassMode::Disabled
62   Ветка NV_ENC_TWO_PASS_QUARTER_RESOLUTION
63     Возвращает EMultipassMode::Quarter
64   Ветка NV_ENC_TWO_PASS_FULL_RESOLUTION
65     Возвращает EMultipassMode::Full
66   Ветка default
67     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Multipass mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("NVENC"))
```

<a id="sym-205826"></a>

## FVideoEncoderConfigNVENC::ConvertFormat

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 71 · function

```
TAVResult<NV_ENC_BUFFER_FORMAT> FVideoEncoderConfigNVENC::ConvertFormat(EVideoFormat const & Format)
```

AST · строки 71–88

```
73 Выбор ветви — switch (Format)
75   Ветка EVideoFormat::BGRA
76     Возвращает NV_ENC_BUFFER_FORMAT::NV_ENC_BUFFER_FORMAT_ARGB
77   Ветка EVideoFormat::ABGR10
78     Возвращает NV_ENC_BUFFER_FORMAT::NV_ENC_BUFFER_FORMAT_ARGB10
79   Ветка EVideoFormat::NV12
80     Возвращает NV_ENC_BUFFER_FORMAT::NV_ENC_BUFFER_FORMAT_NV12
81   Ветка EVideoFormat::P010
82     Возвращает NV_ENC_BUFFER_FORMAT::NV_ENC_BUFFER_FORMAT_YUV420_10BIT
83   Ветка default
84     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Pixel format %d is not supported"), EnumToUnderlyingType(Format)), TEXT("NVENC"))
```

<a id="sym-205827"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 94 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,FVideoEncoderConfig const & InConfig)
```

AST · строки 94–180

```
96 Записывает в OutConfig.Preset значение InConfig.Preset
97 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
99 Записывает в OutConfig.frameRateNum значение InConfig.TargetFramerate > 0 ? InConfig.TargetFramerate : 60
100 Записывает в OutConfig.encodeWidth значение OutConfig.darWidth = InConfig.Width
101 Записывает в OutConfig.maxEncodeWidth значение FMath::Max(OutConfig.maxEncodeWidth, OutConfig.encodeWidth)
102 Записывает в OutConfig.encodeHeight значение OutConfig.darHeight = InConfig.Height
103 Записывает в OutConfig.maxEncodeHeight значение FMath::Max(OutConfig.maxEncodeHeight, OutConfig.encodeHeight)
105 Выбор ветви — switch (InConfig.Preset)
107   Ветка EAVPreset::Lossless
108     Записывает в OutConfig.tuningInfo значение NV_ENC_TUNING_INFO_LOSSLESS
109     Выходит из ближайшего цикла или switch — break;
110   Ветка EAVPreset::HighQuality
111     Записывает в OutConfig.tuningInfo значение NV_ENC_TUNING_INFO_HIGH_QUALITY
112     Выходит из ближайшего цикла или switch — break;
113   Ветка EAVPreset::LowQuality
114     Записывает в OutConfig.tuningInfo значение NV_ENC_TUNING_INFO_LOW_LATENCY
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
117   Ветка EAVPreset::UltraLowQuality
118     Записывает в OutConfig.tuningInfo значение NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY
119     Выходит из ближайшего цикла или switch — break;
122 Объявляет — float QPRange = !memcmp(&OutConfig.encodeGUID, &NV_ENC_CODEC_AV1_GUID, sizeof(GUID)) ? 255.0f : 51.0f;
123 Объявляет — uint32_t const MinQP = (1.0f - (InConfig.MaxQuality / 100.0f)) * QPRange;
124 Объявляет — uint32_t const MaxQP = (1.0f - (InConfig.MinQuality / 100.0f)) * QPRange;
126 Объявляет — ERateControlMode ActualRateControlMode = InConfig.Preset == EAVPreset::Lossless ? ERateControlMode::ConstQP : InConfig.RateControlMode;
127 Объявляет — TAVResult<NV_ENC_PARAMS_RC_MODE> const ConvertedRateControlMode = FVideoEncoderConfigNVENC::ConvertRateControlMode(ActualRateControlMode);
128 Если (ConvertedRateControlMode.IsNotSuccess())
130   Возвращает ConvertedRateControlMode
133 Объявляет — TAVResult<NV_ENC_MULTI_PASS> const ConvertedMultipassMode = FVideoEncoderConfigNVENC::ConvertMultipassMode(InConfig.MultipassMode);
134 Если (ConvertedMultipassMode.IsNotSuccess())
136   Возвращает ConvertedMultipassMode
139 Объявляет — NV_ENC_RC_PARAMS& RateControlParams = OutConfig.encodeConfig->rcParams;
140 Записывает в RateControlParams.rateControlMode значение ConvertedRateControlMode
141 Записывает в RateControlParams.averageBitRate значение InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET
142 Записывает в RateControlParams.maxBitRate значение InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX
143 Записывает в RateControlParams.multiPass значение ConvertedMultipassMode
144 Записывает в RateControlParams.minQP значение { MinQP, MinQP, MinQP }
145 Записывает в RateControlParams.maxQP значение { MaxQP, MaxQP, MaxQP }
146 Записывает в RateControlParams.constQP значение RateControlParams.maxQP
147 Записывает в RateControlParams.enableMinQP значение InConfig.MaxQuality < 100
148 Записывает в RateControlParams.enableMaxQP значение InConfig.MinQuality > 0
149 Записывает в RateControlParams.enableAQ значение 1
150 Если (ActualRateControlMode == ERateControlMode::CBR)
152   Записывает в RateControlParams.vbvBufferSize значение RateControlParams.averageBitRate / (InConfig.TargetFramerate > 0 ? InConfig.TargetFramerate : 60)
153   Записывает в RateControlParams.vbvInitialDelay значение RateControlParams.vbvBufferSize
157 Если (!FMemory::Memcmp(&OutConfig.encodeGUID, &NV_ENC_CODEC_H264_GUID, sizeof(GUID)))
159   Если (InConfig.KeyframeInterval > 0)
161     Записывает в OutConfig.encodeConfig->encodeCodecConfig.h264Config.idrPeriod значение InConfig.KeyframeInterval
164 Иначе
164   Если (!FMemory::Memcmp(&OutConfig.encodeGUID, &NV_ENC_CODEC_HEVC_GUID, sizeof(GUID)))
166     Если (InConfig.KeyframeInterval > 0)
168       Записывает в OutConfig.encodeConfig->encodeCodecConfig.hevcConfig.idrPeriod значение InConfig.KeyframeInterval
171   Иначе
171     Если (!FMemory::Memcmp(&OutConfig.encodeGUID, &NV_ENC_CODEC_AV1_GUID, sizeof(GUID)))
173       Если (InConfig.KeyframeInterval > 0)
175         Записывает в OutConfig.encodeConfig->encodeCodecConfig.av1Config.idrPeriod значение InConfig.KeyframeInterval
179 Возвращает EAVResult::Success
```

<a id="sym-205828"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 183 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfig & OutConfig,FVideoEncoderConfigNVENC const & InConfig)
```

AST · строки 183–225

```
185 Записывает в OutConfig.Preset значение InConfig.Preset
186 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
188 Записывает в OutConfig.TargetFramerate значение InConfig.frameRateNum
189 Записывает в OutConfig.Width значение InConfig.encodeWidth
190 Записывает в OutConfig.Height значение InConfig.encodeHeight
192 Объявляет — NV_ENC_RC_PARAMS& RateControlParams = InConfig.encodeConfig->rcParams;
193 Объявляет — float QPRange = !memcmp(&InConfig.encodeGUID, &NV_ENC_CODEC_AV1_GUID, sizeof(GUID)) ? 255.0f : 51.0f;
194 Записывает в OutConfig.MinQuality значение static_cast<int32>((1.0f - (RateControlParams.maxQP.qpIntra / QPRange)) * 100.0f)
195 Записывает в OutConfig.MaxQuality значение static_cast<int32>((1.0f - (RateControlParams.minQP.qpIntra / QPRange)) * 100.0f)
196 Записывает в OutConfig.TargetBitrate значение RateControlParams.averageBitRate == DEFAULT_BITRATE_TARGET ? -1 : RateControlParams.averageBitRate
197 Записывает в OutConfig.MaxBitrate значение RateControlParams.maxBitRate == DEFAULT_BITRATE_MAX ? -1 : RateControlParams.maxBitRate
199 Объявляет — TAVResult<ERateControlMode> const ConvertedRateControlMode = FVideoEncoderConfigNVENC::ConvertRateControlMode(RateControlParams.rateControlMode);
200 Если (ConvertedRateControlMode.IsNotSuccess())
202   Возвращает ConvertedRateControlMode
205 Записывает в OutConfig.RateControlMode значение ConvertedRateControlMode
207 Объявляет — TAVResult<EMultipassMode> const ConvertedMultipassMode = FVideoEncoderConfigNVENC::ConvertMultipassMode(RateControlParams.multiPass);
208 Если (ConvertedMultipassMode.IsNotSuccess())
210   Возвращает ConvertedMultipassMode
213 Записывает в OutConfig.MultipassMode значение ConvertedMultipassMode
215 Если (!FMemory::Memcmp(&InConfig.encodeGUID, &NV_ENC_CODEC_H264_GUID, sizeof(GUID)))
217   Записывает в OutConfig.KeyframeInterval значение InConfig.encodeConfig->encodeCodecConfig.h264Config.idrPeriod
219 Иначе
219   Если (!FMemory::Memcmp(&InConfig.encodeGUID, &NV_ENC_CODEC_HEVC_GUID, sizeof(GUID)))
221     Записывает в OutConfig.KeyframeInterval значение InConfig.encodeConfig->encodeCodecConfig.hevcConfig.idrPeriod
224 Возвращает EAVResult::Success
```

<a id="sym-205829"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 228 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,FVideoEncoderConfigH264 const & InConfig)
```

AST · строки 228–348

```
236 Объявляет — static auto const ConvertProfile = [](EH264Profile Profile) -> TAVResult<GUID> { switch (Profile) { case EH264Profile::Auto: return NV_ENC_CODEC_PROFILE_AUTOSELECT_GUID; case EH264Profile::Baseline: return NV_ENC_H264_PROFILE_BASELINE_GUID; case EH264Profile::Main: return NV_ENC_H264_PROFILE_MAIN_GUID; case EH264Profile::High: return NV_ENC_H264_PROFILE_HIGH_GUID; case EH264Profile::ProgressiveHigh: return NV_ENC_H264_PROFILE_PROGRESSIVE_HIGH_GUID; case EH264Profile::ConstrainedHigh: return NV_ENC_H264_PROFILE_CONSTRAINED_HIGH_GUID; case EH264Profile::High10: return NV_ENC_HEVC_PROFILE_MAIN10_GUID; case EH264Profile::StereoHigh: return NV_ENC_H264_PROFILE_STEREO_GUID; case EH264Profile::High444: return NV_ENC_H264_PROFILE_HIGH_444_GUID; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC")); } };
262 Записывает в OutConfig.encodeGUID значение NV_ENC_CODEC_H264_GUID
264 Объявляет — TAVResult<GUID> const ConvertedProfileGUID = ConvertProfile(InConfig.Profile);
265 Если (ConvertedProfileGUID.IsNotSuccess())
267   Возвращает ConvertedProfileGUID
270 Записывает в OutConfig.encodeConfig->profileGUID значение ConvertedProfileGUID
271 Записывает в OutConfig.encodeConfig->rcParams.version значение NV_ENC_RC_PARAMS_VER
273 Объявляет — NV_ENC_CONFIG_H264& OutH264Config = OutConfig.encodeConfig->encodeCodecConfig.h264Config;
274 Записывает в OutH264Config.chromaFormatIDC значение 1
275 Записывает в OutH264Config.enableFillerDataInsertion значение InConfig.bFillData ? 1 : 0
277 Объявляет — static auto const ConvertAdaptiveTransformMode = [](EH264AdaptiveTransformMode TransformMode) -> TAVResult<NV_ENC_H264_ADAPTIVE_TRANSFORM_MODE> { switch (TransformMode) { case EH264AdaptiveTransformMode::Auto: return NV_ENC_H264_ADAPTIVE_TRANSFORM_AUTOSELECT; case EH264AdaptiveTransformMode::Disable: return NV_ENC_H264_ADAPTIVE_TRANSFORM_DISABLE; case EH264AdaptiveTransformMode::Enable: return NV_ENC_H264_ADAPTIVE_TRANSFORM_ENABLE; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 transform mode %d is not supported"), EnumToUnderlyingType(TransformMode)), TEXT("NVENC")); } };
291 Объявляет — TAVResult<NV_ENC_H264_ADAPTIVE_TRANSFORM_MODE> const ConvertedAdaptiveTransformMode = ConvertAdaptiveTransformMode(InConfig.AdaptiveTransformMode);
292 Если (ConvertedAdaptiveTransformMode.IsNotSuccess())
294   Возвращает ConvertedAdaptiveTransformMode
297 Записывает в OutH264Config.adaptiveTransformMode значение ConvertedAdaptiveTransformMode
299 Объявляет — static auto const ConvertEntropyCodingMode = [](EH264EntropyCodingMode EntropyCodingMode) -> TAVResult<NV_ENC_H264_ENTROPY_CODING_MODE> { switch (EntropyCodingMode) { case EH264EntropyCodingMode::Auto: return NV_ENC_H264_ENTROPY_CODING_MODE_AUTOSELECT; case EH264EntropyCodingMode::CABAC: return NV_ENC_H264_ENTROPY_CODING_MODE_CABAC; case EH264EntropyCodingMode::CAVLC: return NV_ENC_H264_ENTROPY_CODING_MODE_CAVLC; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 entropy coding mode %d is not supported"), EnumToUnderlyingType(EntropyCodingMode)), TEXT("NVENC")); } };
313 Объявляет — TAVResult<NV_ENC_H264_ENTROPY_CODING_MODE> const ConvertedEntropyCodingMode = ConvertEntropyCodingMode(InConfig.EntropyCodingMode);
314 Если (ConvertedEntropyCodingMode.IsNotSuccess())
316   Возвращает ConvertedEntropyCodingMode
319 Записывает в OutH264Config.entropyCodingMode значение ConvertedEntropyCodingMode
321 Если (InConfig.RateControlMode == ERateControlMode::CBR && InConfig.bFillData)
324   Записывает в OutH264Config.outputPictureTimingSEI значение 1
328 Записывает в OutH264Config.repeatSPSPPS значение InConfig.RepeatSPSPPS
332 Записывает в OutH264Config.sliceMode значение 0
333 Записывает в OutH264Config.sliceModeData значение 0
336 Записывает в OutH264Config.outputFramePackingSEI значение 1
337 Записывает в OutH264Config.outputRecoveryPointSEI значение 1
340 Если (InConfig.IntraRefreshPeriodFrames > 0)
342   Записывает в OutH264Config.enableIntraRefresh значение 1
343   Записывает в OutH264Config.intraRefreshPeriod значение InConfig.IntraRefreshPeriodFrames
344   Записывает в OutH264Config.intraRefreshCnt значение InConfig.IntraRefreshCountFrames
347 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigNVENC, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205830"></a>

## FAVExtension::TransformConfig::__anond78821590102

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 236 · function

```
TAVResult<GUID> FAVExtension::TransformConfig::__anond78821590102(EH264Profile Profile)
```

Лямбда AST · строки 236–260

```
236 Захват лямбды — []
237 Выбор ветви — switch (Profile)
239   Ветка EH264Profile::Auto
240     Возвращает NV_ENC_CODEC_PROFILE_AUTOSELECT_GUID
241   Ветка EH264Profile::Baseline
242     Возвращает NV_ENC_H264_PROFILE_BASELINE_GUID
243   Ветка EH264Profile::Main
244     Возвращает NV_ENC_H264_PROFILE_MAIN_GUID
245   Ветка EH264Profile::High
246     Возвращает NV_ENC_H264_PROFILE_HIGH_GUID
247   Ветка EH264Profile::ProgressiveHigh
248     Возвращает NV_ENC_H264_PROFILE_PROGRESSIVE_HIGH_GUID
249   Ветка EH264Profile::ConstrainedHigh
250     Возвращает NV_ENC_H264_PROFILE_CONSTRAINED_HIGH_GUID
251   Ветка EH264Profile::High10
252     Возвращает NV_ENC_HEVC_PROFILE_MAIN10_GUID
253   Ветка EH264Profile::StereoHigh
254     Возвращает NV_ENC_H264_PROFILE_STEREO_GUID
255   Ветка EH264Profile::High444
256     Возвращает NV_ENC_H264_PROFILE_HIGH_444_GUID
257   Ветка default
258     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC"))
```

<a id="sym-205831"></a>

## FAVExtension::TransformConfig::__anond78821590202

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 277 · function

```
TAVResult<NV_ENC_H264_ADAPTIVE_TRANSFORM_MODE> FAVExtension::TransformConfig::__anond78821590202(EH264AdaptiveTransformMode TransformMode)
```

Лямбда AST · строки 277–289

```
277 Захват лямбды — []
278 Выбор ветви — switch (TransformMode)
280   Ветка EH264AdaptiveTransformMode::Auto
281     Возвращает NV_ENC_H264_ADAPTIVE_TRANSFORM_AUTOSELECT
282   Ветка EH264AdaptiveTransformMode::Disable
283     Возвращает NV_ENC_H264_ADAPTIVE_TRANSFORM_DISABLE
284   Ветка EH264AdaptiveTransformMode::Enable
285     Возвращает NV_ENC_H264_ADAPTIVE_TRANSFORM_ENABLE
286   Ветка default
287     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 transform mode %d is not supported"), EnumToUnderlyingType(TransformMode)), TEXT("NVENC"))
```

<a id="sym-205832"></a>

## FAVExtension::TransformConfig::__anond78821590302

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 299 · function

```
TAVResult<NV_ENC_H264_ENTROPY_CODING_MODE> FAVExtension::TransformConfig::__anond78821590302(EH264EntropyCodingMode EntropyCodingMode)
```

Лямбда AST · строки 299–311

```
299 Захват лямбды — []
300 Выбор ветви — switch (EntropyCodingMode)
302   Ветка EH264EntropyCodingMode::Auto
303     Возвращает NV_ENC_H264_ENTROPY_CODING_MODE_AUTOSELECT
304   Ветка EH264EntropyCodingMode::CABAC
305     Возвращает NV_ENC_H264_ENTROPY_CODING_MODE_CABAC
306   Ветка EH264EntropyCodingMode::CAVLC
307     Возвращает NV_ENC_H264_ENTROPY_CODING_MODE_CAVLC
308   Ветка default
309     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 entropy coding mode %d is not supported"), EnumToUnderlyingType(EntropyCodingMode)), TEXT("NVENC"))
```

<a id="sym-205833"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 351 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,FVideoEncoderConfigH265 const & InConfig)
```

AST · строки 351–427

```
360 Объявляет — static auto const ConvertProfile = [](EH265Profile Profile) -> TAVResult<GUID> { switch (Profile) { case EH265Profile::Auto: case EH265Profile::Main: return NV_ENC_HEVC_PROFILE_MAIN_GUID; case EH265Profile::Main10: return NV_ENC_HEVC_PROFILE_MAIN10_GUID; case EH265Profile::Main12: return NV_ENC_HEVC_PROFILE_FREXT_GUID; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H265 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC")); } };
375 Записывает в OutConfig.encodeGUID значение NV_ENC_CODEC_HEVC_GUID
377 Объявляет — TAVResult<GUID> const ConvertedProfileGUID = ConvertProfile(InConfig.Profile);
378 Если (ConvertedProfileGUID.IsNotSuccess())
380   Возвращает ConvertedProfileGUID
383 Записывает в OutConfig.encodeConfig->profileGUID значение ConvertedProfileGUID
384 Записывает в OutConfig.encodeConfig->rcParams.version значение NV_ENC_RC_PARAMS_VER
386 Объявляет — NV_ENC_CONFIG_HEVC& OutH265Config = OutConfig.encodeConfig->encodeCodecConfig.hevcConfig;
387 Записывает в OutH265Config.chromaFormatIDC значение 1
388 Записывает в OutH265Config.enableFillerDataInsertion значение InConfig.bFillData ? 1 : 0
390 Если (InConfig.RateControlMode == ERateControlMode::CBR && InConfig.bFillData)
393   Записывает в OutH265Config.outputPictureTimingSEI значение 1
397 Записывает в OutH265Config.repeatSPSPPS значение InConfig.RepeatSPSPPS
401 Записывает в OutH265Config.sliceMode значение 0
402 Записывает в OutH265Config.sliceModeData значение 0
404 Выбор ветви — switch (InConfig.Profile)
406   Ветка EH265Profile::Main
407   Ветка default
408     Записывает в OutH265Config.pixelBitDepthMinus8 значение 0
409     Выходит из ближайшего цикла или switch — break;
410   Ветка EH265Profile::Main10
411     Записывает в OutH265Config.pixelBitDepthMinus8 значение 2
412     Выходит из ближайшего цикла или switch — break;
413   Ветка EH265Profile::Main12
414     Записывает в OutH265Config.pixelBitDepthMinus8 значение 4
415     Выходит из ближайшего цикла или switch — break;
419 Если (InConfig.IntraRefreshPeriodFrames > 0)
421   Записывает в OutH265Config.enableIntraRefresh значение 1
422   Записывает в OutH265Config.intraRefreshPeriod значение InConfig.IntraRefreshPeriodFrames
423   Записывает в OutH265Config.intraRefreshCnt значение InConfig.IntraRefreshCountFrames
426 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigNVENC, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205834"></a>

## FAVExtension::TransformConfig::__anond78821590402

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 360 · function

```
TAVResult<GUID> FAVExtension::TransformConfig::__anond78821590402(EH265Profile Profile)
```

Лямбда AST · строки 360–373

```
360 Захват лямбды — []
361 Выбор ветви — switch (Profile)
363   Ветка EH265Profile::Auto
364   Ветка EH265Profile::Main
365     Возвращает NV_ENC_HEVC_PROFILE_MAIN_GUID
366   Ветка EH265Profile::Main10
367     Возвращает NV_ENC_HEVC_PROFILE_MAIN10_GUID
368   Ветка EH265Profile::Main12
369     Возвращает NV_ENC_HEVC_PROFILE_FREXT_GUID
370   Ветка default
371     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H265 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC"))
```

<a id="sym-205835"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 430 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,FVideoEncoderConfigAV1 const & InConfig)
```

AST · строки 430–488

```
432 Объявляет — static auto const ConvertProfile = [](EAV1Profile Profile) -> TAVResult<GUID> { switch (Profile) { case EAV1Profile::Auto: case EAV1Profile::Main: return NV_ENC_AV1_PROFILE_MAIN_GUID; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("AV1 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC")); } };
443 Записывает в OutConfig.encodeGUID значение NV_ENC_CODEC_AV1_GUID
445 Объявляет — TAVResult<GUID> const ConvertedProfileGUID = ConvertProfile(InConfig.Profile);
446 Если (ConvertedProfileGUID.IsNotSuccess())
448   Возвращает ConvertedProfileGUID
451 Записывает в OutConfig.encodeConfig->profileGUID значение ConvertedProfileGUID
452 Записывает в OutConfig.encodeConfig->rcParams.version значение NV_ENC_RC_PARAMS_VER
454 Объявляет — NV_ENC_CONFIG_AV1& OutAV1Config = OutConfig.encodeConfig->encodeCodecConfig.av1Config;
455 Записывает в OutAV1Config.chromaFormatIDC значение 1
457 Если (InConfig.RateControlMode == ERateControlMode::CBR && InConfig.bFillData)
459   Записывает в OutAV1Config.enableBitstreamPadding значение InConfig.bFillData ? 1 : 0
463 Записывает в OutAV1Config.repeatSeqHdr значение InConfig.RepeatSeqHdr
465 Записывает в OutAV1Config.level значение NV_ENC_LEVEL_AV1_AUTOSELECT
466 Записывает в OutAV1Config.colorPrimaries значение NV_ENC_VUI_COLOR_PRIMARIES_UNSPECIFIED
467 Записывает в OutAV1Config.transferCharacteristics значение NV_ENC_VUI_TRANSFER_CHARACTERISTIC_UNSPECIFIED
468 Записывает в OutAV1Config.matrixCoefficients значение NV_ENC_VUI_MATRIX_COEFFS_UNSPECIFIED
470 Выбор ветви — switch (InConfig.Profile)
472   Ветка EAV1Profile::Auto
473   Ветка EAV1Profile::Main
474   Ветка default
475     Записывает в OutAV1Config.pixelBitDepthMinus8 значение 0
476     Выходит из ближайшего цикла или switch — break;
480 Если (InConfig.IntraRefreshPeriodFrames > 0)
482   Записывает в OutAV1Config.enableIntraRefresh значение 1
483   Записывает в OutAV1Config.intraRefreshPeriod значение InConfig.IntraRefreshPeriodFrames
484   Записывает в OutAV1Config.intraRefreshCnt значение InConfig.IntraRefreshCountFrames
487 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigNVENC, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205836"></a>

## FAVExtension::TransformConfig::__anond78821590502

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/Configs/VideoEncoderConfigNVENC.cpp, строка 432 · function

```
TAVResult<GUID> FAVExtension::TransformConfig::__anond78821590502(EAV1Profile Profile)
```

Лямбда AST · строки 432–441

```
432 Захват лямбды — []
433 Выбор ветви — switch (Profile)
435   Ветка EAV1Profile::Auto
436   Ветка EAV1Profile::Main
437     Возвращает NV_ENC_AV1_PROFILE_MAIN_GUID
438   Ветка default
439     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("AV1 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("NVENC"))
```

<a id="sym-205837"></a>

## FEncoderNVENC::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 6 · function

```
FAVResult FEncoderNVENC::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance,NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS & SessionParams)
```

AST · строки 6–22

```
8 Вызывает Close()
10 Записывает в SessionDeviceType значение SessionParams.deviceType
11 Записывает в SessionDevice значение SessionParams.device
13 Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncOpenEncodeSessionEx(&const_cast<NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS&>(SessionParams), &Encoder);
14 Если (Result != NV_ENC_SUCCESS)
16   Вызывает Close()
18   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create encoder"), TEXT("NVENC"), Result)
21 Возвращает EAVResult::Success
```

<a id="sym-205838"></a>

## FEncoderNVENC::ReOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 24 · function

```
FAVResult FEncoderNVENC::ReOpen()
```

AST · строки 24–43

```
26 Вызывает Close()
28 Вызывает NV_ENC_STRUCT(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, SessionParams)
29 Записывает в SessionParams.apiVersion значение NVENCAPI_VERSION
31 Записывает в SessionParams.deviceType значение SessionDeviceType
32 Записывает в SessionParams.device значение SessionDevice
34 Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncOpenEncodeSessionEx(&const_cast<NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS&>(SessionParams), &Encoder);
35 Если (Result != NV_ENC_SUCCESS)
37   Вызывает Close()
39   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to re-create encoder"), TEXT("NVENC-CUDA"), Result)
42 Возвращает EAVResult::Success
```

<a id="sym-205839"></a>

## FEncoderNVENC::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 45 · function

```
FAVResult FEncoderNVENC::ApplyConfig(FVideoEncoderConfigNVENC const & AppliedConfig,FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 45–123

```
47 Если (IsOpen())
50   Если (AppliedConfig != PendingConfig)
53     Вызывает SetMaxResolution(PendingConfig)
55     Если (PendingConfig.encodeWidth > MaxDeviceEncodeWidth || PendingConfig.encodeHeight > MaxDeviceEncodeHeight)
58       Возвращает FAVResult(EAVResult::Error, TEXT("Encoder pending resolution exceeds device max capabilities"))
60     Если (PendingConfig.encodeWidth > PendingConfig.maxEncodeWidth || PendingConfig.encodeHeight > PendingConfig.maxEncodeHeight)
63       Возвращает FAVResult(EAVResult::Error, TEXT("Encoder pending resolution exceeds configuration max resolution"))
66     Если (IsInitialized())
69       Если (AppliedConfig.enablePTD == PendingConfig.enablePTD && AppliedConfig.enableEncodeAsync == PendingConfig.enableEncodeAsync && AppliedConfig.encodeConfig->gopLength == PendingConfig.encodeConfig->gopLength && AppliedConfig.encodeConfig->frameIntervalP == PendingConfig.encodeConfig->frameIntervalP && AppliedConfig.encodeConfig->encodeCodecConfig.h264Config.idrPeriod == PendingConfig.encodeConfig->encodeCodecConfig.h264Config.idrPeriod && AppliedConfig.maxEncodeWidth == PendingConfig.maxEncodeWidth && AppliedConfig.maxEncodeHeight == PendingConfig.maxEncodeHeight && PendingConfig.encodeWidth <= PendingConfig.maxEncodeWidth && PendingConfig.encodeHeight <= PendingConfig.maxEncodeHeight)
79         Вызывает NV_ENC_STRUCT(NV_ENC_RECONFIGURE_PARAMS, ReconfigureParams)
80         Вызывает FMemory::Memcpy(&ReconfigureParams.reInitEncodeParams, &static_cast<NV_ENC_INITIALIZE_PARAMS const&>(PendingConfig), sizeof(NV_ENC_INITIALIZE_PARAMS))
81         Записывает в ReconfigureParams.forceIDR значение AppliedConfig.encodeWidth != PendingConfig.encodeWidth || AppliedConfig.encodeHeight != PendingConfig.encodeHeight
83         Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncReconfigureEncoder(Encoder, &ReconfigureParams);
84         Если (Result != NV_ENC_SUCCESS)
86           Возвращает FAVResult(EAVResult::Error, TEXT("Failed to update encoder configuration"), TEXT("NVENC"), Result)
89       Иначе
91         Объявляет — FAVResult const Result = ReOpen();
92         Если (Result.IsNotSuccess())
94           Возвращает Result
99     Если (!IsInitialized())
102       Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncInitializeEncoder(Encoder, &const_cast<FVideoEncoderConfigNVENC&>(PendingConfig));
103       Если (Result != NV_ENC_SUCCESS)
105         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize encoder"), TEXT("NVENC"), Result)
110       Объявляет — FAVResult const Result = OnPostInitialization(PendingConfig);
111       Если (Result.IsNotSuccess())
113         Возвращает Result
119   Возвращает EAVResult::Success
122 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC"))
```

<a id="sym-205840"></a>

## FEncoderNVENC::GetCapability

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 125 · function

```
int FEncoderNVENC::GetCapability(GUID EncodeGUID,NV_ENC_CAPS CapsToQuery) const
```

AST · строки 125–146

```
127 Если (IsOpen())
129   Объявляет — int CapsValue = 0;
131   Вызывает NV_ENC_STRUCT(NV_ENC_CAPS_PARAM, CapsParam)
132   Записывает в CapsParam.capsToQuery значение CapsToQuery
134   Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncGetEncodeCaps(Encoder, EncodeGUID, &CapsParam, &CapsValue);
135   Если (Result != NV_ENC_SUCCESS)
137     Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Failed to query for capability %d"), CapsToQuery), TEXT("NVENC"), Result)
139     Возвращает 0
142   Возвращает CapsValue
145 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC"))
```

<a id="sym-205841"></a>

## FEncoderNVENC::GetMaxDeviceEncodeResolution

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 148 · function

```
void FEncoderNVENC::GetMaxDeviceEncodeResolution(const FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 148–159

```
150 Если (IsOpen())
152   Если (!bHasMaxDeviceResolution)
154     Записывает в MaxDeviceEncodeWidth значение static_cast<uint32>(GetCapability(PendingConfig.encodeGUID, NV_ENC_CAPS_WIDTH_MAX))
155     Записывает в MaxDeviceEncodeHeight значение static_cast<uint32>(GetCapability(PendingConfig.encodeGUID, NV_ENC_CAPS_HEIGHT_MAX))
156     Записывает в bHasMaxDeviceResolution значение true
```

<a id="sym-205842"></a>

## FEncoderNVENC::SetMaxResolution

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 161 · function

```
void FEncoderNVENC::SetMaxResolution(FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 161–170

```
163 Если (IsOpen())
165   Вызывает GetMaxDeviceEncodeResolution(PendingConfig)
167   Записывает в PendingConfig.maxEncodeWidth значение bHasMaxDeviceResolution ? MaxDeviceEncodeWidth : PendingConfig.maxEncodeWidth
168   Записывает в PendingConfig.maxEncodeHeight значение bHasMaxDeviceResolution ? MaxDeviceEncodeHeight : PendingConfig.maxEncodeHeight
```

<a id="sym-205843"></a>

## FEncoderNVENC::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 172 · function

```
FAVResult FEncoderNVENC::SendFrame(NV_ENC_PIC_PARAMS & Input,NV_ENC_LOCK_BITSTREAM & BitstreamLock)
```

AST · строки 172–224

```
174 Если (IsOpen())
176   Если (Input.encodePicFlags & NV_ENC_PIC_FLAG_EOS)
178     Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncEncodePicture(Encoder, &Input);
179     Если (Result != NV_ENC_SUCCESS)
181       Возвращает FAVResult(EAVResult::Error, TEXT("Error encoding end-of-stream picture"), TEXT("NVENC"), Result)
184     Возвращает EAVResult::Success
186   Иначе
189     Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncEncodePicture(Encoder, &Input);
190     Если (Result != NV_ENC_SUCCESS)
192       Возвращает FAVResult(EAVResult::Error, TEXT("Error encoding picture"), TEXT("NVENC"), Result)
195     Записывает в Result значение FAPI::Get<FNVENC>().nvEncLockBitstream(Encoder, &BitstreamLock)
196     Если (Result != NV_ENC_SUCCESS)
198       Возвращает FAVResult(EAVResult::ErrorLocking, TEXT("Failed to lock output bitstream"), TEXT("NVENC"), Result)
201     Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[BitstreamLock.bitstreamSizeInBytes]);
202     Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), BitstreamLock.bitstreamBufferPtr, BitstreamLock.bitstreamSizeInBytes)
204     Вызывает Packets.Enqueue( FVideoPacket( CopiedData, BitstreamLock.bitstreamSizeInBytes, BitstreamLock.outputTimeStamp, BitstreamLock.frameIdx, BitstreamLock.frameAvgQP, (BitstreamLock.pictureType & NV_ENC_PIC_TYPE_IDR) != 0))
213     Записывает в Result значение FAPI::Get<FNVENC>().nvEncUnlockBitstream(Encoder, BitstreamLock.outputBitstream)
214     Если (Result != NV_ENC_SUCCESS)
216       Возвращает FAVResult(EAVResult::ErrorUnlocking, TEXT("Failed to unlock output buffer"), TEXT("NVENC"))
219     Возвращает EAVResult::Success
223 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC"))
```

<a id="sym-205844"></a>

## FEncoderNVENC::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 226 · function

```
FAVResult FEncoderNVENC::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 226–239

```
228 Если (IsOpen())
230   Если (Packets.Dequeue(OutPacket))
232     Возвращает EAVResult::Success
235   Возвращает EAVResult::PendingInput
238 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC"))
```

<a id="sym-205845"></a>

## FEncoderNVENC::RegisterResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 241 · function

```
FAVResult FEncoderNVENC::RegisterResource(NV_ENC_REGISTER_RESOURCE & OutRegisterResource,NV_ENC_INPUT_RESOURCE_TYPE ResourceType,NV_ENC_BUFFER_FORMAT ResourceFormat,void * Resource,uint32 Width,uint32 Height,uint32 Stride,NV_ENC_BUFFER_USAGE BufferUsage)
```

AST · строки 241–258

```
243 Записывает в OutRegisterResource.resourceType значение ResourceType
244 Записывает в OutRegisterResource.resourceToRegister значение Resource
245 Записывает в OutRegisterResource.width значение Width
246 Записывает в OutRegisterResource.height значение Height
247 Записывает в OutRegisterResource.pitch значение Stride
248 Записывает в OutRegisterResource.bufferFormat значение ResourceFormat
249 Записывает в OutRegisterResource.bufferUsage значение BufferUsage
251 Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncRegisterResource(Encoder, &OutRegisterResource);
252 Если (Result != NV_ENC_SUCCESS)
254   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to register frame resource"), TEXT("NVENC"), Result)
257 Возвращает EAVResult::Success
```

<a id="sym-205846"></a>

## FEncoderNVENC::UnregisterResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 260 · function

```
FAVResult FEncoderNVENC::UnregisterResource(NV_ENC_REGISTERED_PTR RegisteredResource)
```

AST · строки 260–272

```
262 Если (RegisteredResource != nullptr)
264   Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncUnregisterResource(Encoder, RegisteredResource);
265   Если (Result != NV_ENC_SUCCESS)
267     Возвращает FAVResult(EAVResult::ErrorUnmapping, TEXT("Failed to unregister frame resource"), TEXT("NVENC"), Result)
271 Возвращает EAVResult::Success
```

<a id="sym-205847"></a>

## FEncoderNVENC::MapResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 274 · function

```
FAVResult FEncoderNVENC::MapResource(NV_ENC_MAP_INPUT_RESOURCE & OutMapResource,NV_ENC_REGISTERED_PTR RegisteredResource)
```

AST · строки 274–285

```
276 Записывает в OutMapResource.registeredResource значение RegisteredResource
278 Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncMapInputResource(Encoder, &OutMapResource);
279 Если (Result != NV_ENC_SUCCESS)
281   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to map frame resource"), TEXT("NVENC"), Result)
284 Возвращает EAVResult::Success
```

<a id="sym-205848"></a>

## FEncoderNVENC::UnmapResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 287 · function

```
FAVResult FEncoderNVENC::UnmapResource(NV_ENC_INPUT_PTR MappedResource)
```

AST · строки 287–299

```
289 Если (MappedResource != nullptr)
291   Объявляет — NVENCSTATUS Result = FAPI::Get<FNVENC>().nvEncUnmapInputResource(Encoder, MappedResource);
292   Если (Result != NV_ENC_SUCCESS)
294     Возвращает FAVResult(EAVResult::ErrorUnmapping, TEXT("Failed to unmap frame resource"), TEXT("NVENC"), Result)
298 Возвращает EAVResult::Success
```

<a id="sym-205849"></a>

## AVUtils::AVGetComErrorDescription

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENC.cpp, строка 305 · function

```
const FString AVUtils::AVGetComErrorDescription(HRESULT Res)
```

AST · строки 305–323

```
307 Объявляет — const uint32 BufSize = 4096;
308 Объявляет — WIDECHAR Buffer[4096];
309 Если (::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Res, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), Buffer, sizeof(Buffer) / sizeof(*Buffer), nullptr))
317   Возвращает Buffer
319 Иначе
321   Возвращает TEXT("[cannot find error description]")
```

<a id="sym-205850"></a>

## FVideoEncoderNVENCCUDA::~FVideoEncoderNVENCCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 6 · function

```
FVideoEncoderNVENCCUDA::~FVideoEncoderNVENCCUDA()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает Close()
```

<a id="sym-205851"></a>

## FVideoEncoderNVENCCUDA::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 11 · function

```
FAVResult FVideoEncoderNVENCCUDA::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 11–23

```
13 Вызывает Close()
15 Вызывает TVideoEncoder::Open(NewDevice, NewInstance)
17 Вызывает NV_ENC_STRUCT(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, SessionParams)
18 Записывает в SessionParams.apiVersion значение NVENCAPI_VERSION
19 Записывает в SessionParams.deviceType значение NV_ENC_DEVICE_TYPE_CUDA
20 Записывает в SessionParams.device значение GetDevice()->GetContext<FVideoContextCUDA>()->Raw
22 Возвращает FEncoderNVENC::Open(NewDevice, NewInstance, SessionParams)
```

<a id="sym-205852"></a>

## FVideoEncoderNVENCCUDA::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 25 · function

```
void FVideoEncoderNVENCCUDA::Close()
```

AST · строки 25–51

```
27 Если (IsOpen())
29   Если (Buffer != nullptr)
31     Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncDestroyBitstreamBuffer(Encoder, Buffer);
32     Если (Result != NV_ENC_SUCCESS)
34       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy output buffer"), TEXT("NVENC-CUDA"), Result)
37     Записывает в Buffer значение nullptr
40   Если (Encoder != nullptr)
42     Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncDestroyEncoder(Encoder);
43     Если (Result != NV_ENC_SUCCESS)
45       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder"), TEXT("NVENC-CUDA"), Result)
48     Записывает в Encoder значение nullptr
```

<a id="sym-205853"></a>

## FVideoEncoderNVENCCUDA::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 53 · function

```
bool FVideoEncoderNVENCCUDA::IsOpen() const
```

Результат определяет оператор != для левого операнда Encoder и правого операнда nullptr.

AST · строки 53–56

```
55 Возвращает Encoder != nullptr
```

<a id="sym-205854"></a>

## FVideoEncoderNVENCCUDA::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 58 · function

```
FAVResult FVideoEncoderNVENCCUDA::ApplyConfig()
```

AST · строки 58–67

```
60 Объявляет — FAVResult Result = FEncoderNVENC::ApplyConfig(AppliedConfig, EditPendingConfig());
61 Если (Result.IsNotSuccess())
63   Возвращает Result
66 Возвращает TVideoEncoder::ApplyConfig()
```

<a id="sym-205855"></a>

## FVideoEncoderNVENCCUDA::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 69 · function

```
bool FVideoEncoderNVENCCUDA::IsInitialized() const
```

AST · строки 69–72

```
71 Возвращает IsOpen() && Buffer != nullptr
```

<a id="sym-205856"></a>

## FVideoEncoderNVENCCUDA::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 74 · function

```
FAVResult FVideoEncoderNVENCCUDA::SendFrame(TSharedPtr<FVideoResourceCUDA> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST с фрагментами · строки 74–178

```
76 Если (!IsOpen())
78   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC-CUDA"))
81 Объявляет — FAVResult AVResult = ApplyConfig();
82 Если (AVResult.IsNotSuccess())
84   Возвращает AVResult
88 Вызывает NV_ENC_STRUCT(NV_ENC_REGISTER_RESOURCE, InputRegisterResource)
89 Вызывает NV_ENC_STRUCT(NV_ENC_MAP_INPUT_RESOURCE, InputMapResource)
90 Вызывает NV_ENC_STRUCT(NV_ENC_PIC_PARAMS, Picture)
92 Операция — ON_SCOPE_EXIT { if (FAVResult UnmapResult = UnmapResource(InputMapResource.mappedResource); UnmapResult.IsNotSuccess()) { UnmapResult.Log(); } if (FAVResult UnregisterResult = UnregisterResource(InputRegisterResource.registeredResource); UnregisterResult.IsNotSuccess()) { UnregisterResult.Log(); } }
105 Вызывает NV_ENC_STRUCT(NV_ENC_LOCK_BITSTREAM, BitstreamLock)
106 Записывает в BitstreamLock.outputBitstream значение Buffer
108 Если (Resource.IsValid())
110   Объявляет — TAVResult<NV_ENC_BUFFER_FORMAT> const ConvertedPixelFormat = FVideoEncoderConfigNVENC::ConvertFormat(Resource->GetFormat());
111   Если (ConvertedPixelFormat.IsNotSuccess())
113     Возвращает ConvertedPixelFormat
116   Вызывает DebugDumpFrame(Resource, Timestamp)
118   Записывает в AVResult значение RegisterResource( InputRegisterResource, NV_ENC_INPUT_RESOURCE_TYPE_CUDAARRAY, // ResourceType ConvertedPixelFormat, // ResourceFormat Resource->GetRaw(), // Resource Resource->GetWidth(), // Width Resource->GetHeight(), // Height Resource->GetStride(), // Stride NV_ENC_INPUT_IMAGE // BufferUsage )
128   Если (AVResult.IsNotSuccess())
130     Возвращает AVResult
133   Записывает в AVResult значение MapResource(InputMapResource, InputRegisterResource.registeredResource)
134   Если (AVResult.IsNotSuccess())
136     Возвращает AVResult
139   Записывает в Picture.inputWidth значение InputRegisterResource.width
140   Записывает в Picture.inputHeight значение InputRegisterResource.height
141   Записывает в Picture.inputPitch значение InputRegisterResource.pitch
142   Записывает в Picture.inputBuffer значение InputMapResource.mappedResource
143   Записывает в Picture.bufferFmt значение InputMapResource.mappedBufferFmt
144   Записывает в Picture.pictureStruct значение NV_ENC_PIC_STRUCT_FRAME
145   Записывает в Picture.inputTimeStamp значение Timestamp
146   Записывает в Picture.outputBitstream значение Buffer
148   Если (bForceKeyframe)
150     Обновляет Picture.encodePicFlags операцией |= с NV_ENC_PIC_FLAG_FORCEIDR
153 Иначе
155   Записывает в Picture.encodePicFlags значение NV_ENC_PIC_FLAG_EOS
158 Если (Resource.IsValid())
160   Вызывает Resource->Lock()
163 Записывает в AVResult значение FEncoderNVENC::SendFrame(Picture, BitstreamLock)
165 Если (Resource.IsValid())
167   Вызывает Resource->Unlock()
170 Если (AVResult.IsNotSuccess())
173   Вызывает AVResult.Log()
177 Возвращает AVResult
```

<a id="sym-205857"></a>

## FVideoEncoderNVENCCUDA::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 180 · function

```
FAVResult FVideoEncoderNVENCCUDA::ReceivePacket(FVideoPacket & OutPacket)
```

Возвращает результат FEncoderNVENC::ReceivePacket с аргументами OutPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает FEncoderNVENC::ReceivePacket(OutPacket)
```

<a id="sym-205858"></a>

## FVideoEncoderNVENCCUDA::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 185 · function

```
FAVResult FVideoEncoderNVENCCUDA::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 185–198

```
187 Вызывает NV_ENC_STRUCT(NV_ENC_CREATE_BITSTREAM_BUFFER, CreateBuffer)
189 Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncCreateBitstreamBuffer(Encoder, &CreateBuffer);
190 Если (Result != NV_ENC_SUCCESS)
192   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create output buffer"), TEXT("NVENC-CUDA"), Result)
195 Записывает в Buffer значение CreateBuffer.bitstreamBuffer
197 Возвращает FAVResult(EAVResult::Success, TEXT("Created output bitstream buffer."), TEXT("NVENC-CUDA"))
```

<a id="sym-205859"></a>

## FVideoEncoderNVENCCUDA::DebugDumpFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCCUDA.cpp, строка 200 · function

```
void FVideoEncoderNVENCCUDA::DebugDumpFrame(TSharedPtr<FVideoResourceCUDA> const & Resource,uint32 Timestamp)
```

AST · строки 200–215

```
203 Ветка препроцессора — #if DEBUG_DUMP_TO_DISK
205   Объявляет — TArray64<uint8> OutData;
207   Вызывает Resource->ReadData(OutData)
209   Объявляет — FString SaveName = FString::Printf(TEXT("%s/DumpInput/image%05d.%s"), *FPaths::ProjectSavedDir(), Timestamp, ConvertedPixelFormat == NV_ENC_BUFFER_FORMAT_NV12 ? TEXT("nv12") : TEXT("p016"));
211   Вызывает FFileHelper::SaveArrayToFile(OutData, *SaveName)
```

<a id="sym-205860"></a>

## CreateD3D11Device

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 14 · function

```
FAVResult CreateD3D11Device(TSharedRef<FAVDevice> const & InDevice,TRefCountPtr<ID3D11Device> & OutEncoderDevice,TRefCountPtr<ID3D11DeviceContext> & OutEncoderDeviceContext)
```

AST · строки 14–50

```
16 Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
17 Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
19 Объявляет — HRESULT Result = InDevice->GetContext<FVideoContextD3D11>()->Device->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference());
20 Если (Result != S_OK)
22   Возвращает FAVResult(EAVResult::Fatal, FString::Printf(TEXT("ID3D11Device::QueryInterface() failed 0x%X - %s."), (uint32)Result, *AVUtils::AVGetComErrorDescription(Result)), TEXT("NVENC-D3D11"))
24 Иначе
24   Если ((Result = DXGIDevice->GetAdapter(Adapter.GetInitReference())) != S_OK)
26     Возвращает FAVResult(EAVResult::Fatal, FString::Printf(TEXT("DXGIDevice::GetAdapter() failed 0x%X - %s."), (uint32)Result, *AVUtils::AVGetComErrorDescription(Result)), TEXT("NVENC-D3D11"))
29 Объявляет — uint32 DeviceFlags = 0;
30 Объявляет — D3D_FEATURE_LEVEL FeatureLevel = D3D_FEATURE_LEVEL_11_0;
31 Объявляет — D3D_FEATURE_LEVEL ActualFeatureLevel;
33 Если ((Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, OutEncoderDevice.GetInitReference(), &ActualFeatureLevel, OutEncoderDeviceContext.GetInitReference())) != S_OK)
46   Возвращает FAVResult(EAVResult::Fatal, FString::Printf(TEXT("D3D11CreateDevice() failed 0x%X - %s."), (uint32)Result, *AVUtils::AVGetComErrorDescription(Result)), TEXT("NVENC-D3D11"))
49 Возвращает FAVResult(EAVResult::Success, TEXT("Created D3D11 device for NVENC."), TEXT("NVENC-D3D11"))
```

<a id="sym-205861"></a>

## FVideoEncoderNVENCD3D11::~FVideoEncoderNVENCD3D11

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 52 · function

```
FVideoEncoderNVENCD3D11::~FVideoEncoderNVENCD3D11()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Close()
```

<a id="sym-205862"></a>

## FVideoEncoderNVENCD3D11::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 57 · function

```
FAVResult FVideoEncoderNVENCD3D11::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 57–78

```
59 Вызывает Close()
61 Объявляет — FAVResult Result = CreateD3D11Device(NewDevice, EncoderDevice, EncoderDeviceContext);
64 Если (Result.IsNotSuccess())
66   Возвращает Result
69 Вызывает TVideoEncoder::Open(NewDevice, NewInstance)
71 Вызывает NV_ENC_STRUCT(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, SessionParams)
72 Записывает в SessionParams.apiVersion значение NVENCAPI_VERSION
73 Записывает в SessionParams.deviceType значение NV_ENC_DEVICE_TYPE_DIRECTX
74 Записывает в SessionParams.device значение EncoderDevice
77 Возвращает FEncoderNVENC::Open(NewDevice, NewInstance, SessionParams)
```

<a id="sym-205863"></a>

## FVideoEncoderNVENCD3D11::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 80 · function

```
void FVideoEncoderNVENCD3D11::Close()
```

AST · строки 80–106

```
82 Если (IsOpen())
84   Если (Buffer != nullptr)
86     Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncDestroyBitstreamBuffer(Encoder, Buffer);
87     Если (Result != NV_ENC_SUCCESS)
89       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy output buffer"), TEXT("NVENC-D3D11"), Result)
92     Записывает в Buffer значение nullptr
95   Если (Encoder != nullptr)
97     Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncDestroyEncoder(Encoder);
98     Если (Result != NV_ENC_SUCCESS)
100       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder"), TEXT("NVENC-D3D11"), Result)
103     Записывает в Encoder значение nullptr
```

<a id="sym-205864"></a>

## FVideoEncoderNVENCD3D11::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 108 · function

```
bool FVideoEncoderNVENCD3D11::IsOpen() const
```

Результат определяет оператор != для левого операнда Encoder и правого операнда nullptr.

AST · строки 108–111

```
110 Возвращает Encoder != nullptr
```

<a id="sym-205865"></a>

## FVideoEncoderNVENCD3D11::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 113 · function

```
bool FVideoEncoderNVENCD3D11::IsInitialized() const
```

AST · строки 113–116

```
115 Возвращает IsOpen() && Buffer != nullptr
```

<a id="sym-205866"></a>

## FVideoEncoderNVENCD3D11::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 118 · function

```
FAVResult FVideoEncoderNVENCD3D11::ApplyConfig()
```

AST · строки 118–127

```
120 Объявляет — FAVResult Result = FEncoderNVENC::ApplyConfig(AppliedConfig, EditPendingConfig());
121 Если (Result.IsNotSuccess())
123   Возвращает Result
126 Возвращает TVideoEncoder::ApplyConfig()
```

<a id="sym-205867"></a>

## FVideoEncoderNVENCD3D11::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 129 · function

```
FAVResult FVideoEncoderNVENCD3D11::SendFrame(TSharedPtr<FVideoResourceD3D11> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST с фрагментами · строки 129–240

```
131 Если (!IsOpen())
133   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC-D3D11"))
136 Объявляет — FAVResult AVResult = ApplyConfig();
137 Если (AVResult.IsNotSuccess())
139   Возвращает AVResult
142 Объявляет — TRefCountPtr<ID3D11Texture2D>& Tex = const_cast<TRefCountPtr<ID3D11Texture2D>&>(Resource->GetRaw());
145 Объявляет — HRESULT HResult = EncoderDevice->OpenSharedResource(Resource->GetSharedHandle(), __uuidof(ID3D11Texture2D), (void**)(Tex.GetInitReference()));
146 Если (HResult != S_OK)
148   Возвращает FAVResult(EAVResult::Fatal, TEXT("Failed to open shared handle."), TEXT("NVENC-D3D11"), HResult)
152 Вызывает NV_ENC_STRUCT(NV_ENC_REGISTER_RESOURCE, InputRegisterResource)
153 Вызывает NV_ENC_STRUCT(NV_ENC_MAP_INPUT_RESOURCE, InputMapResource)
154 Вызывает NV_ENC_STRUCT(NV_ENC_PIC_PARAMS, Picture)
156 Операция — ON_SCOPE_EXIT { if (FAVResult UnmapResult = UnmapResource(InputMapResource.mappedResource); UnmapResult.IsNotSuccess()) { UnmapResult.Log(); } if (FAVResult UnregisterResult = UnregisterResource(InputRegisterResource.registeredResource); UnregisterResult.IsNotSuccess()) { UnregisterResult.Log(); } }
169 Вызывает NV_ENC_STRUCT(NV_ENC_LOCK_BITSTREAM, BitstreamLock)
170 Записывает в BitstreamLock.outputBitstream значение Buffer
172 Если (Resource.IsValid())
174   Объявляет — TAVResult<NV_ENC_BUFFER_FORMAT> const ConvertedPixelFormat = FVideoEncoderConfigNVENC::ConvertFormat(Resource->GetFormat());
175   Если (ConvertedPixelFormat.IsNotSuccess())
177     Возвращает ConvertedPixelFormat
180   Записывает в AVResult значение RegisterResource( InputRegisterResource, NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX, // ResourceType ConvertedPixelFormat, // ResourceFormat Resource->GetRaw(), // Resource Resource->GetWidth(), // Width Resource->GetHeight(), // Height Resource->GetStride(), // Stride NV_ENC_INPUT_IMAGE // BufferUsage )
190   Если (AVResult.IsNotSuccess())
192     Возвращает AVResult
195   Записывает в AVResult значение MapResource(InputMapResource, InputRegisterResource.registeredResource)
196   Если (AVResult.IsNotSuccess())
198     Возвращает AVResult
201   Записывает в Picture.inputWidth значение InputRegisterResource.width
202   Записывает в Picture.inputHeight значение InputRegisterResource.height
203   Записывает в Picture.inputPitch значение InputRegisterResource.pitch
204   Записывает в Picture.inputBuffer значение InputMapResource.mappedResource
205   Записывает в Picture.bufferFmt значение InputMapResource.mappedBufferFmt
206   Записывает в Picture.pictureStruct значение NV_ENC_PIC_STRUCT_FRAME
207   Записывает в Picture.inputTimeStamp значение Timestamp
208   Записывает в Picture.outputBitstream значение Buffer
210   Если (bForceKeyframe)
212     Обновляет Picture.encodePicFlags операцией |= с NV_ENC_PIC_FLAG_FORCEIDR
215 Иначе
217   Записывает в Picture.encodePicFlags значение NV_ENC_PIC_FLAG_EOS
220 Если (Resource.IsValid())
222   Вызывает Resource->Lock()
225 Записывает в AVResult значение FEncoderNVENC::SendFrame(Picture, BitstreamLock)
227 Если (Resource.IsValid())
229   Вызывает Resource->Unlock()
232 Если (AVResult.IsNotSuccess())
235   Вызывает AVResult.Log()
239 Возвращает AVResult
```

<a id="sym-205868"></a>

## FVideoEncoderNVENCD3D11::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 242 · function

```
FAVResult FVideoEncoderNVENCD3D11::ReceivePacket(FVideoPacket & OutPacket)
```

Возвращает результат FEncoderNVENC::ReceivePacket с аргументами OutPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FEncoderNVENC::ReceivePacket(OutPacket)
```

<a id="sym-205869"></a>

## FVideoEncoderNVENCD3D11::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D11.cpp, строка 247 · function

```
FAVResult FVideoEncoderNVENCD3D11::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 247–260

```
249 Вызывает NV_ENC_STRUCT(NV_ENC_CREATE_BITSTREAM_BUFFER, CreateBuffer)
251 Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncCreateBitstreamBuffer(Encoder, &CreateBuffer);
252 Если (Result != NV_ENC_SUCCESS)
254   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create output buffer"), TEXT("NVENC-D3D11"), Result)
257 Записывает в Buffer значение CreateBuffer.bitstreamBuffer
259 Возвращает FAVResult(EAVResult::Success, TEXT("Created output bitstream buffer."), TEXT("NVENC-D3D11"))
```

<a id="sym-205870"></a>

## CreateD3D12Fence

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 7 · function

```
FAVResult CreateD3D12Fence(TSharedRef<FAVDevice> const & InDevice,TRefCountPtr<ID3D12Fence> & OutFence)
```

AST · строки 7–18

```
9 Объявляет — TRefCountPtr<ID3D12Device> D3D12Device = InDevice->GetContext<FVideoContextD3D12>()->Device;
11 Объявляет — HRESULT Result;
12 Если ((Result = D3D12Device->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(OutFence.GetInitReference()))) != S_OK)
14   Возвращает FAVResult(EAVResult::Fatal, FString::Printf(TEXT("CreateD3D12Fence() failed 0x%X - %s."), (uint32)Result, *AVUtils::AVGetComErrorDescription(Result)), TEXT("NVENC-D3D12"))
17 Возвращает FAVResult(EAVResult::Success, TEXT("Created additional D3D12 resources for NVENC."), TEXT("NVENC-D3D12"))
```

<a id="sym-205871"></a>

## FVideoEncoderNVENCD3D12::~FVideoEncoderNVENCD3D12

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 20 · function

```
FVideoEncoderNVENCD3D12::~FVideoEncoderNVENCD3D12()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Close()
```

<a id="sym-205872"></a>

## FVideoEncoderNVENCD3D12::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 25 · function

```
FAVResult FVideoEncoderNVENCD3D12::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 25–49

```
27 Вызывает Close()
29 Объявляет — FAVResult Result = CreateD3D12Fence(NewDevice, InputFence);
30 Если (Result.IsNotSuccess())
32   Возвращает Result
35 Записывает в Result значение CreateD3D12Fence(NewDevice, OutputFence)
36 Если (Result.IsNotSuccess())
38   Возвращает Result
41 Вызывает TVideoEncoder::Open(NewDevice, NewInstance)
43 Вызывает NV_ENC_STRUCT(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, SessionParams)
44 Записывает в SessionParams.apiVersion значение NVENCAPI_VERSION
45 Записывает в SessionParams.deviceType значение NV_ENC_DEVICE_TYPE_DIRECTX
46 Записывает в SessionParams.device значение NewDevice->GetContext<FVideoContextD3D12>()->Device
48 Возвращает FEncoderNVENC::Open(NewDevice, NewInstance, SessionParams)
```

<a id="sym-205873"></a>

## FVideoEncoderNVENCD3D12::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 51 · function

```
void FVideoEncoderNVENCD3D12::Close()
```

AST · строки 51–66

```
53 Если (IsOpen())
55   Если (Encoder != nullptr)
57     Объявляет — NVENCSTATUS const Result = FAPI::Get<FNVENC>().nvEncDestroyEncoder(Encoder);
58     Если (Result != NV_ENC_SUCCESS)
60       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder"), TEXT("NVENC-D3D11"), Result)
63     Записывает в Encoder значение nullptr
```

<a id="sym-205874"></a>

## FVideoEncoderNVENCD3D12::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 68 · function

```
bool FVideoEncoderNVENCD3D12::IsOpen() const
```

Результат определяет оператор != для левого операнда Encoder и правого операнда nullptr.

AST · строки 68–71

```
70 Возвращает Encoder != nullptr
```

<a id="sym-205875"></a>

## FVideoEncoderNVENCD3D12::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 73 · function

```
bool FVideoEncoderNVENCD3D12::IsInitialized() const
```

AST · строки 73–76

```
75 Возвращает IsOpen() && OutputBitstreamResource.IsValid()
```

<a id="sym-205876"></a>

## FVideoEncoderNVENCD3D12::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 78 · function

```
FAVResult FVideoEncoderNVENCD3D12::ApplyConfig()
```

AST · строки 78–87

```
80 Объявляет — FAVResult Result = FEncoderNVENC::ApplyConfig(AppliedConfig, EditPendingConfig());
81 Если (Result.IsNotSuccess())
83   Возвращает Result
86 Возвращает TVideoEncoder::ApplyConfig()
```

<a id="sym-205877"></a>

## FVideoEncoderNVENCD3D12::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 89 · function

```
FAVResult FVideoEncoderNVENCD3D12::SendFrame(TSharedPtr<FVideoResourceD3D12> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST с фрагментами · строки 89–260

```
91 Если (!IsOpen())
93   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("NVENC-D3D12"))
97 Объявляет — FVideoEncoderConfigNVENC& PendingConfig = EditPendingConfig();
99 Объявляет — TAVResult<NV_ENC_BUFFER_FORMAT> const ConvertedPixelFormat = FVideoEncoderConfigNVENC::ConvertFormat(Resource->GetFormat());
100 Если (ConvertedPixelFormat.IsNotSuccess())
102   Возвращает ConvertedPixelFormat
105 Если (ConvertedPixelFormat != NV_ENC_BUFFER_FORMAT_ARGB)
107   Возвращает FAVResult(EAVResult::ErrorUnsupported, TEXT("DX12 resources must be of the format DXGI_FORMAT_B8G8R8A8_UNORM"), TEXT("NVENC"))
110 Записывает в PendingConfig.bufferFormat значение ConvertedPixelFormat
112 Объявляет — FAVResult AVResult = ApplyConfig();
113 Если (AVResult.IsNotSuccess())
115   Возвращает AVResult
119 Объявляет — FAVResult AVResult = EAVResult::Success;
122 Вызывает NV_ENC_STRUCT(NV_ENC_REGISTER_RESOURCE, InputRegisterResource)
123 Вызывает NV_ENC_STRUCT(NV_ENC_MAP_INPUT_RESOURCE, InputMapResource)
124 Вызывает NV_ENC_STRUCT(NV_ENC_REGISTER_RESOURCE, OutputRegisterResource)
125 Вызывает NV_ENC_STRUCT(NV_ENC_MAP_INPUT_RESOURCE, OutputMapResource)
127 Операция — ON_SCOPE_EXIT { // Unmap and unregister input resources if (FAVResult UnmapResult = UnmapResource(InputMapResource.mappedResource); UnmapResult.IsNotSuccess()) { UnmapResult.Log(); } if (FAVResult UnregisterResult = UnregisterResource(InputRegisterResource.registeredResource); UnregisterResult.IsNotSuccess()) { UnregisterResult.Log(); } // Unmap and unregister output resources if (FAVResult UnmapResult = UnmapResource(OutputMapResource.mappedResource); UnmapResult.IsNotSuccess()) { UnmapResult.Log(); } if (FAVResult UnregisterResult = UnregisterResource(OutputRegisterResource.registeredResource); UnregisterResult.IsNotSuccess()) { UnregisterResult.Log(); } }
153 Вызывает NV_ENC_STRUCT(NV_ENC_INPUT_RESOURCE_D3D12, InputResource)
154 Если (Resource.IsValid())
156   Записывает в AVResult значение RegisterResource( InputRegisterResource, NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX, // ResourceType NV_ENC_BUFFER_FORMAT_ARGB, // ResourceFormat Resource->GetResource(), // Resource Resource->GetWidth(), // Width Resource->GetHeight(), // Height 0, // Stride NV_ENC_INPUT_IMAGE // BufferUsage )
166   Если (AVResult.IsNotSuccess())
168     Возвращает AVResult
171   Записывает в AVResult значение MapResource(InputMapResource, InputRegisterResource.registeredResource)
172   Если (AVResult.IsNotSuccess())
174     Возвращает AVResult
177   Записывает в InputResource.inputFencePoint.pFence значение InputFence.GetReference()
178   Записывает в InputResource.pInputBuffer значение InputMapResource.mappedResource
179   Записывает в InputResource.inputFencePoint.waitValue значение InputFenceVal
180   Записывает в InputResource.inputFencePoint.bWait значение true
183 Вызывает FPlatformAtomics::InterlockedIncrement(&OutputFenceVal)
186 Вызывает NV_ENC_STRUCT(NV_ENC_OUTPUT_RESOURCE_D3D12, OutputResource)
188 Записывает в AVResult значение RegisterResource( OutputRegisterResource, NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX, // ResourceType NV_ENC_BUFFER_FORMAT_U8, // ResourceFormat OutputBitstreamResource.GetReference(), // Resource Align(AppliedConfig.encodeWidth * AppliedConfig.encodeHeight * 4 * 2, 4), // Width 1, // Height 0, // Stride NV_ENC_OUTPUT_BITSTREAM // BufferUsage )
198 Если (AVResult.IsNotSuccess())
200   Возвращает AVResult
203 Записывает в AVResult значение MapResource(OutputMapResource, OutputRegisterResource.registeredResource)
204 Если (AVResult.IsNotSuccess())
206   Возвращает AVResult
209 Записывает в OutputResource.outputFencePoint.pFence значение OutputFence.GetReference()
210 Записывает в OutputResource.pOutputBuffer значение OutputMapResource.mappedResource
211 Записывает в OutputResource.outputFencePoint.signalValue значение OutputFenceVal
212 Записывает в OutputResource.outputFencePoint.bSignal значение true
215 Вызывает NV_ENC_STRUCT(NV_ENC_PIC_PARAMS, Picture)
216 Если (Resource.IsValid())
218   Записывает в Picture.pictureStruct значение NV_ENC_PIC_STRUCT_FRAME
219   Записывает в Picture.inputTimeStamp значение Timestamp
220   Записывает в Picture.inputBuffer значение &InputResource
221   Записывает в Picture.bufferFmt значение InputMapResource.mappedBufferFmt
222   Записывает в Picture.inputWidth значение InputRegisterResource.width
223   Записывает в Picture.inputHeight значение InputRegisterResource.height
224   Записывает в Picture.outputBitstream значение &OutputResource
225   Записывает в Picture.completionEvent значение nullptr
227   Если (bForceKeyframe)
229     Обновляет Picture.encodePicFlags операцией |= с NV_ENC_PIC_FLAG_FORCEIDR
232 Иначе
234   Записывает в Picture.encodePicFlags значение NV_ENC_PIC_FLAG_EOS
237 Если (Resource.IsValid())
239   Вызывает Resource->Lock()
242 Вызывает NV_ENC_STRUCT(NV_ENC_LOCK_BITSTREAM, BitstreamLock)
243 Записывает в BitstreamLock.outputBitstream значение &OutputResource
245 Записывает в AVResult значение FEncoderNVENC::SendFrame(Picture, BitstreamLock)
247 Если (Resource.IsValid())
249   Вызывает Resource->Unlock()
252 Если (AVResult.IsNotSuccess())
255   Вызывает AVResult.Log()
259 Возвращает AVResult
```

<a id="sym-205878"></a>

## FVideoEncoderNVENCD3D12::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 262 · function

```
FAVResult FVideoEncoderNVENCD3D12::ReceivePacket(FVideoPacket & OutPacket)
```

Возвращает результат FEncoderNVENC::ReceivePacket с аргументами OutPacket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FEncoderNVENC::ReceivePacket(OutPacket)
```

<a id="sym-205879"></a>

## FVideoEncoderNVENCD3D12::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Private/Video/Encoders/VideoEncoderNVENCD3D12.cpp, строка 267 · function

```
FAVResult FVideoEncoderNVENCD3D12::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 267–296

```
269 Объявляет — TRefCountPtr<ID3D12Device> D3D12Device = GetDevice()->GetContext<FVideoContextD3D12>()->Device;
271 Объявляет — D3D12_HEAP_PROPERTIES HeapProps = {};
272 Записывает в HeapProps.Type значение D3D12_HEAP_TYPE_READBACK
273 Записывает в HeapProps.CPUPageProperty значение D3D12_CPU_PAGE_PROPERTY_UNKNOWN
274 Записывает в HeapProps.MemoryPoolPreference значение D3D12_MEMORY_POOL_UNKNOWN
276 Объявляет — D3D12_RESOURCE_DESC ResourceDesc = {};
277 Записывает в ResourceDesc.Dimension значение D3D12_RESOURCE_DIMENSION_BUFFER
278 Записывает в ResourceDesc.Alignment значение 0
279 Записывает в ResourceDesc.Width значение Align(PendingConfig.encodeWidth * PendingConfig.encodeHeight * 4 * 2, 4)
280 Записывает в ResourceDesc.Height значение 1
281 Записывает в ResourceDesc.DepthOrArraySize значение 1
282 Записывает в ResourceDesc.MipLevels значение 1
283 Записывает в ResourceDesc.Format значение DXGI_FORMAT_UNKNOWN
284 Записывает в ResourceDesc.SampleDesc.Count значение 1
285 Записывает в ResourceDesc.SampleDesc.Quality значение 0
286 Записывает в ResourceDesc.Layout значение D3D12_TEXTURE_LAYOUT_ROW_MAJOR
287 Записывает в ResourceDesc.Flags значение D3D12_RESOURCE_FLAG_NONE
289 Объявляет — HRESULT Result;
290 Если ((Result = D3D12Device->CreateCommittedResource(&HeapProps, D3D12_HEAP_FLAG_NONE, &ResourceDesc, D3D12_RESOURCE_STATE_COPY_DEST, nullptr, IID_PPV_ARGS(OutputBitstreamResource.GetInitReference()))) != S_OK)
292   Возвращает FAVResult(EAVResult::Fatal, FString::Printf(TEXT("CreateCommittedResource() failed 0x%X - %s."), (uint32)Result, *AVUtils::AVGetComErrorDescription(Result)), TEXT("NVENC-D3D12"))
295 Возвращает FAVResult(EAVResult::Success, TEXT("Created additional D3D12 resources for NVENC."), TEXT("NVENC-D3D12"))
```

<a id="sym-205880"></a>

## FNVENC::FNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/NVENC.h, строка 31 · prototype

```
FNVENC::FNVENC()
```

[Разбор связанной реализации](symbols-0206.md#sym-205798)

<a id="sym-205881"></a>

## FNVENC::IsValid

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/NVENC.h, строка 33 · prototype

```
bool FNVENC::IsValid() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205799)

<a id="sym-205882"></a>

## FNVENC::GetErrorString

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/NVENC.h, строка 35 · prototype

```
FString FNVENC::GetErrorString(void * Encoder,NVENCSTATUS ForStatus) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205800)

<a id="sym-205883"></a>

## FVideoEncoderConfigNVENC::ConvertRateControlMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 15 · prototype

```
UE_API TAVResult<NV_ENC_PARAMS_RC_MODE> FVideoEncoderConfigNVENC::ConvertRateControlMode(ERateControlMode Mode)
```

[Разбор связанной реализации](symbols-0206.md#sym-205822)

<a id="sym-205884"></a>

## FVideoEncoderConfigNVENC::ConvertRateControlMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 16 · prototype

```
UE_API TAVResult<ERateControlMode> FVideoEncoderConfigNVENC::ConvertRateControlMode(NV_ENC_PARAMS_RC_MODE Mode)
```

[Разбор связанной реализации](symbols-0206.md#sym-205823)

<a id="sym-205885"></a>

## FVideoEncoderConfigNVENC::ConvertMultipassMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 17 · prototype

```
UE_API TAVResult<NV_ENC_MULTI_PASS> FVideoEncoderConfigNVENC::ConvertMultipassMode(EMultipassMode Mode)
```

[Разбор связанной реализации](symbols-0206.md#sym-205824)

<a id="sym-205886"></a>

## FVideoEncoderConfigNVENC::ConvertMultipassMode

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 18 · prototype

```
UE_API TAVResult<EMultipassMode> FVideoEncoderConfigNVENC::ConvertMultipassMode(NV_ENC_MULTI_PASS Mode)
```

[Разбор связанной реализации](symbols-0206.md#sym-205825)

<a id="sym-205887"></a>

## FVideoEncoderConfigNVENC::ConvertFormat

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 19 · prototype

```
UE_API TAVResult<NV_ENC_BUFFER_FORMAT> FVideoEncoderConfigNVENC::ConvertFormat(EVideoFormat const & Format)
```

[Разбор связанной реализации](symbols-0206.md#sym-205826)

<a id="sym-205888"></a>

## FVideoEncoderConfigNVENC::FVideoEncoderConfigNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 25 · function

```
FVideoEncoderConfigNVENC::FVideoEncoderConfigNVENC()
```

AST · строки 25–50

```
26 Инициализирует — : FAVConfig() , NV_ENC_INITIALIZE_PARAMS({})
29 Записывает в version значение NV_ENC_INITIALIZE_PARAMS_VER
30 Записывает в presetGUID значение NV_ENC_PRESET_P1_GUID
31 Записывает в frameRateNum значение 60
32 Записывает в frameRateDen значение 1
33 Записывает в enablePTD значение 1
34 Записывает в reportSliceOffsets значение 0
35 Записывает в enableSubFrameWrite значение 0
36 Записывает в maxEncodeWidth значение 0
37 Записывает в maxEncodeHeight значение 0
39 Записывает в Config.version значение NV_ENC_CONFIG_VER
40 Записывает в encodeConfig значение &Config
43 Записывает в Config.gopLength значение -1
44 Записывает в Config.frameIntervalP значение 1
45 Записывает в Config.frameFieldMode значение NV_ENC_PARAMS_FRAME_FIELD_MODE_FRAME
46 Записывает в Config.mvPrecision значение NV_ENC_MV_PRECISION_QUARTER_PEL
47 Записывает в Config.rcParams.constQP значение { 28, 31, 25 }
48 Записывает в Config.rcParams.lowDelayKeyFrameScale значение 1
49 Записывает в Config.rcParams.multiPass значение NV_ENC_TWO_PASS_QUARTER_RESOLUTION
```

<a id="sym-205889"></a>

## FVideoEncoderConfigNVENC::FVideoEncoderConfigNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 52 · function

```
FVideoEncoderConfigNVENC::FVideoEncoderConfigNVENC(FVideoEncoderConfigNVENC const & Other)
```

AST · строки 52–55

```
54 Записывает в *this значение Other
```

<a id="sym-205890"></a>

## FVideoEncoderConfigNVENC::operator =

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 57 · function

```
FVideoEncoderConfigNVENC & FVideoEncoderConfigNVENC::operator =(FVideoEncoderConfigNVENC const & Other)
```

Границы Ctags · строки 57–65

```
59 Вызывает FMemory::Memcpy(*this, Other)
60 Записывает в encodeConfig значение &Config
62 Вызывает FMemory::Memcpy(Config, Other.Config)
64 Возвращает *this
```

<a id="sym-205891"></a>

## FVideoEncoderConfigNVENC::operator ==

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 67 · function

```
bool FVideoEncoderConfigNVENC::operator ==(FVideoEncoderConfigNVENC const & Other) const
```

AST · строки 67–86

```
73 Объявляет — NV_ENC_CONFIG* const TempEncodeConfig = encodeConfig;
74 Записывает в const_cast<FVideoEncoderConfigNVENC*>(this)->encodeConfig значение Other.encodeConfig
79 Объявляет — bool const IsEqual = FMemory::Memcmp(this, &Other, sizeof(FVideoEncoderConfigNVENC)) == 0 && FMemory::Memcmp(TempEncodeConfig, Other.encodeConfig, sizeof(NV_ENC_CONFIG)) == 0;
83 Записывает в const_cast<FVideoEncoderConfigNVENC*>(this)->encodeConfig значение TempEncodeConfig
85 Возвращает IsEqual
```

<a id="sym-205892"></a>

## FVideoEncoderConfigNVENC::operator !=

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 88 · function

```
bool FVideoEncoderConfigNVENC::operator !=(FVideoEncoderConfigNVENC const & Other) const
```

AST · строки 88–91

```
90 Возвращает !(*this == Other)
```

<a id="sym-205893"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 95 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,struct FVideoEncoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205894"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 98 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoEncoderConfig & OutConfig,FVideoEncoderConfigNVENC const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205895"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 101 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,struct FVideoEncoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205896"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 104 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,struct FVideoEncoderConfigH265 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205897"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/Configs/VideoEncoderConfigNVENC.h, строка 107 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigNVENC & OutConfig,struct FVideoEncoderConfigAV1 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-205898"></a>

## AVUtils::AVGetComErrorDescription

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 22 · prototype

```
const FString AVUtils::AVGetComErrorDescription(HRESULT Res)
```

[Разбор связанной реализации](symbols-0206.md#sym-205849)

<a id="sym-205899"></a>

## FEncoderNVENC::SetMaxResolution

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 36 · prototype

```
void FEncoderNVENC::SetMaxResolution(FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205842)

<a id="sym-205900"></a>

## FEncoderNVENC::GetMaxDeviceEncodeResolution

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 37 · prototype

```
void FEncoderNVENC::GetMaxDeviceEncodeResolution(const FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205841)

<a id="sym-205901"></a>

## FEncoderNVENC::FEncoderNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 40 · prototype

```
FEncoderNVENC::FEncoderNVENC()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205902"></a>

## FEncoderNVENC::~FEncoderNVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 41 · prototype

```
FEncoderNVENC::~FEncoderNVENC()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205903"></a>

## FEncoderNVENC::ReOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 50 · prototype

```
FAVResult FEncoderNVENC::ReOpen()
```

[Разбор связанной реализации](symbols-0206.md#sym-205838)

<a id="sym-205904"></a>

## FEncoderNVENC::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 51 · prototype

```
FAVResult FEncoderNVENC::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance,NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS & EncoderSessionParams)
```

[Разбор связанной реализации](symbols-0206.md#sym-205837)

<a id="sym-205905"></a>

## FEncoderNVENC::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 52 · prototype

```
FAVResult FEncoderNVENC::ApplyConfig(FVideoEncoderConfigNVENC const & AppliedConfig,FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205839)

<a id="sym-205906"></a>

## FEncoderNVENC::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 53 · prototype

```
FAVResult FEncoderNVENC::SendFrame(NV_ENC_PIC_PARAMS & Input,NV_ENC_LOCK_BITSTREAM & BitstreamLock)
```

[Разбор связанной реализации](symbols-0206.md#sym-205843)

<a id="sym-205907"></a>

## FEncoderNVENC::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 54 · prototype

```
FAVResult FEncoderNVENC::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205844)

<a id="sym-205908"></a>

## FEncoderNVENC::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 57 · prototype

```
bool FEncoderNVENC::IsOpen() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205909"></a>

## FEncoderNVENC::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 58 · prototype

```
void FEncoderNVENC::Close()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205910"></a>

## FEncoderNVENC::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 59 · prototype

```
bool FEncoderNVENC::IsInitialized() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-205911"></a>

## FEncoderNVENC::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 60 · function

```
FAVResult FEncoderNVENC::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

AST · строки 60–60

```
60 Возвращает EAVResult::Success
```

<a id="sym-205912"></a>

## FEncoderNVENC::RegisterResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 63 · prototype

```
FAVResult FEncoderNVENC::RegisterResource(NV_ENC_REGISTER_RESOURCE & OutRegisterResource,NV_ENC_INPUT_RESOURCE_TYPE ResourceType,NV_ENC_BUFFER_FORMAT ResourceFormat,void * Resource,uint32 Width,uint32 Height,uint32 Stride,NV_ENC_BUFFER_USAGE BufferUsage)
```

[Разбор связанной реализации](symbols-0206.md#sym-205845)

<a id="sym-205913"></a>

## FEncoderNVENC::UnregisterResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 64 · prototype

```
FAVResult FEncoderNVENC::UnregisterResource(NV_ENC_REGISTERED_PTR RegisteredResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205846)

<a id="sym-205914"></a>

## FEncoderNVENC::MapResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 65 · prototype

```
FAVResult FEncoderNVENC::MapResource(NV_ENC_MAP_INPUT_RESOURCE & OutMapResource,NV_ENC_REGISTERED_PTR RegisteredResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205847)

<a id="sym-205915"></a>

## FEncoderNVENC::UnmapResource

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 66 · prototype

```
FAVResult FEncoderNVENC::UnmapResource(NV_ENC_INPUT_PTR MappedResource)
```

[Разбор связанной реализации](symbols-0206.md#sym-205848)

<a id="sym-205916"></a>

## FEncoderNVENC::GetCapability

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 68 · prototype

```
int FEncoderNVENC::GetCapability(GUID EncodeGUID,NV_ENC_CAPS CapsToQuery) const
```

[Разбор связанной реализации](symbols-0206.md#sym-205840)

<a id="sym-205917"></a>

## FVideoEncoderNVENCCUDA::FVideoEncoderNVENCCUDA

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 80 · prototype

```
FVideoEncoderNVENCCUDA::FVideoEncoderNVENCCUDA()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205918"></a>

## FVideoEncoderNVENCCUDA::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 84 · prototype

```
FAVResult FVideoEncoderNVENCCUDA::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205851)

Комментарий исходника

```
Begin TVideoEncoder interface
```

<a id="sym-205919"></a>

## FVideoEncoderNVENCCUDA::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 85 · prototype

```
void FVideoEncoderNVENCCUDA::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205852)

<a id="sym-205920"></a>

## FVideoEncoderNVENCCUDA::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 86 · prototype

```
bool FVideoEncoderNVENCCUDA::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205853)

<a id="sym-205921"></a>

## FVideoEncoderNVENCCUDA::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 87 · prototype

```
FAVResult FVideoEncoderNVENCCUDA::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205854)

<a id="sym-205922"></a>

## FVideoEncoderNVENCCUDA::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 88 · prototype

```
FAVResult FVideoEncoderNVENCCUDA::SendFrame(TSharedPtr<FVideoResourceCUDA> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205856)

<a id="sym-205923"></a>

## FVideoEncoderNVENCCUDA::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 89 · prototype

```
FAVResult FVideoEncoderNVENCCUDA::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205857)

<a id="sym-205924"></a>

## FVideoEncoderNVENCCUDA::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 93 · prototype

```
bool FVideoEncoderNVENCCUDA::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205855)

Комментарий исходника

```
Begin FEncoderNVENC interface
```

<a id="sym-205925"></a>

## FVideoEncoderNVENCCUDA::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 94 · prototype

```
FAVResult FVideoEncoderNVENCCUDA::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205858)

<a id="sym-205926"></a>

## FVideoEncoderNVENCCUDA::DebugDumpFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 98 · prototype

```
void FVideoEncoderNVENCCUDA::DebugDumpFrame(TSharedPtr<FVideoResourceCUDA> const & Resource,uint32 Timestamp)
```

[Разбор связанной реализации](symbols-0206.md#sym-205859)

<a id="sym-205927"></a>

## FVideoEncoderNVENCD3D11::FVideoEncoderNVENCD3D11

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 114 · prototype

```
FVideoEncoderNVENCD3D11::FVideoEncoderNVENCD3D11()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205928"></a>

## FVideoEncoderNVENCD3D11::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 118 · prototype

```
FAVResult FVideoEncoderNVENCD3D11::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205862)

Комментарий исходника

```
Begin TVideoEncoder interface
```

<a id="sym-205929"></a>

## FVideoEncoderNVENCD3D11::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 119 · prototype

```
void FVideoEncoderNVENCD3D11::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205863)

<a id="sym-205930"></a>

## FVideoEncoderNVENCD3D11::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 120 · prototype

```
bool FVideoEncoderNVENCD3D11::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205864)

<a id="sym-205931"></a>

## FVideoEncoderNVENCD3D11::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 121 · prototype

```
FAVResult FVideoEncoderNVENCD3D11::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205866)

<a id="sym-205932"></a>

## FVideoEncoderNVENCD3D11::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 122 · prototype

```
FAVResult FVideoEncoderNVENCD3D11::SendFrame(TSharedPtr<FVideoResourceD3D11> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205867)

<a id="sym-205933"></a>

## FVideoEncoderNVENCD3D11::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 123 · prototype

```
FAVResult FVideoEncoderNVENCD3D11::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205868)

<a id="sym-205934"></a>

## FVideoEncoderNVENCD3D11::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 127 · prototype

```
bool FVideoEncoderNVENCD3D11::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205865)

Комментарий исходника

```
Begin FEncoderNVENC interface
```

<a id="sym-205935"></a>

## FVideoEncoderNVENCD3D11::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 128 · prototype

```
FAVResult FVideoEncoderNVENCD3D11::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205869)

<a id="sym-205936"></a>

## FVideoEncoderNVENCD3D12::FVideoEncoderNVENCD3D12

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 147 · prototype

```
FVideoEncoderNVENCD3D12::FVideoEncoderNVENCD3D12()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205937"></a>

## FVideoEncoderNVENCD3D12::Open

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 151 · prototype

```
FAVResult FVideoEncoderNVENCD3D12::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0206.md#sym-205872)

Комментарий исходника

```
Begin TVideoEncoder interface
```

<a id="sym-205938"></a>

## FVideoEncoderNVENCD3D12::Close

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 152 · prototype

```
void FVideoEncoderNVENCD3D12::Close()
```

[Разбор связанной реализации](symbols-0206.md#sym-205873)

<a id="sym-205939"></a>

## FVideoEncoderNVENCD3D12::IsOpen

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 153 · prototype

```
bool FVideoEncoderNVENCD3D12::IsOpen() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205874)

<a id="sym-205940"></a>

## FVideoEncoderNVENCD3D12::ApplyConfig

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 154 · prototype

```
FAVResult FVideoEncoderNVENCD3D12::ApplyConfig()
```

[Разбор связанной реализации](symbols-0206.md#sym-205876)

<a id="sym-205941"></a>

## FVideoEncoderNVENCD3D12::SendFrame

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 155 · prototype

```
FAVResult FVideoEncoderNVENCD3D12::SendFrame(TSharedPtr<FVideoResourceD3D12> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0206.md#sym-205877)

<a id="sym-205942"></a>

## FVideoEncoderNVENCD3D12::ReceivePacket

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 156 · prototype

```
FAVResult FVideoEncoderNVENCD3D12::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0206.md#sym-205878)

<a id="sym-205943"></a>

## FVideoEncoderNVENCD3D12::IsInitialized

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 160 · prototype

```
bool FVideoEncoderNVENCD3D12::IsInitialized() const
```

[Разбор связанной реализации](symbols-0206.md#sym-205875)

Комментарий исходника

```
Begin FEncoderNVENC interface
```

<a id="sym-205944"></a>

## FVideoEncoderNVENCD3D12::OnPostInitialization

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/Public/Video/Encoders/VideoEncoderNVENC.h, строка 161 · prototype

```
FAVResult FVideoEncoderNVENCD3D12::OnPostInitialization(FVideoEncoderConfigNVENC & PendingConfig)
```

[Разбор связанной реализации](symbols-0206.md#sym-205879)

<a id="sym-205945"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VT.cpp, строка 17 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END REGISTER_TYPEID(FVT)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205946"></a>

## __anon69a6ed030111::IsIoSurfaceAvailable

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VT.cpp, строка 22 · function

```
bool __anon69a6ed030111::IsIoSurfaceAvailable()
```

AST · строки 22–45

```
24 Ветка препроцессора — #if PLATFORM_MAC
28   Объявляет — io_service_t Service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOSurfaceRoot"));
29   Если (!Service)
31     Вызывает FAVResult::Log(EAVResult::Warning, TEXT("Failed to get IOSurfaceRoot service"))
32     Возвращает false
34   Объявляет — io_connect_t Connect = IO_OBJECT_NULL;
35   Объявляет — kern_return_t KernResult = IOServiceOpen(Service, mach_task_self(), 0, &Connect);
36   Вызывает IOObjectRelease(Service)
37   Если (KernResult != KERN_SUCCESS)
39     Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("IOServiceOpen Failed to open IOSurfaceRoot with: [%d]"), static_cast<int>(KernResult)))
40     Возвращает false
42   Вызывает IOServiceClose(Connect)
44 Возвращает true
```

<a id="sym-205947"></a>

## FVT::FVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VT.cpp, строка 48 · function

```
FVT::FVT()
```

AST · строки 48–50

```
48 Инициализирует — : bIsIoSurfaceAvailable(IsIoSurfaceAvailable())
49 Пустое тело функции.
```

<a id="sym-205948"></a>

## FVT::IsValid

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VT.cpp, строка 52 · function

```
bool FVT::IsValid() const
```

AST · строки 52–55

```
54 Возвращает bHasCompatibleGPU && bIsIoSurfaceAvailable
```

<a id="sym-205949"></a>

## FVTModule::StartupModule

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 24 · function

```
void FVTModule::StartupModule()
```

AST · строки 24–140

```
26 Объявляет — TFunction<bool(TSharedRef<FAVDevice> const&, const TCHAR*)> CheckCodecSupport = [](TSharedRef<FAVDevice> const& Device, const TCHAR* Codec) { CFArrayRef EncoderList = NULL; bool bSupportsHardware = false; OSStatus Status = VTCopyVideoEncoderList(NULL, &EncoderList); if (Status != 0) { return false; } CFStringRef TargetCodec = CFStringCreateWithCString(kCFAllocatorDefault, TCHAR_TO_ANSI(Codec), kCFStringEncodingUTF8); if (!TargetCodec) { if (EncoderList) { CFRelease(EncoderList); } return false; } CFIndex EncoderCount = CFArrayGetCount(EncoderList); for (CFIndex i = 0; i < EncoderCount; i++) { CFDictionaryRef EncoderDict = (CFDictionaryRef)CFArrayGetValueAtIndex(EncoderList, i); if (EncoderDict) { CFStringRef EncoderCodec = (CFStringRef)CFDictionaryGetValue(EncoderDict, kVTVideoEncoderList_CodecName); if (!EncoderCodec) { continue; } CFComparisonResult CompareResult = CFStringCompare(EncoderCodec, TargetCodec, 0); if (CompareResult != kCFCompareEqualTo) { continue; } CFBooleanRef bIsHardware = (CFBooleanRef)CFDictionaryGetValue(EncoderDict, kVTVideoEncoderList_IsHardwareAccelerated); bSupportsHardware |= bIsHardware ? (bool)CFBooleanGetValue(bIsHardware) : false; } } if (EncoderList) { CFRelease(EncoderList); } if (TargetCodec) { CFRelease(TargetCodec); } return bSupportsHardware; };
82 Вызывает FVideoEncoder::RegisterPermutationsOf<TVideoEncoderVT<FVideoResourceMetal>> ::With<FVideoResourceMetal> ::And<FVideoEncoderConfigVT, FVideoEncoderConfigH264>( [CheckCodecSupport](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && (CheckCodecSupport(NewDevice, TEXT("H.264")) || CheckCodecSupport(NewDevice, TEXT("avc1"))); return bSupportsCodec; })
92 Вызывает FVideoEncoder::RegisterPermutationsOf<TVideoEncoderVT<FVideoResourceMetal>> ::With<FVideoResourceMetal> ::And<FVideoEncoderConfigVT, FVideoEncoderConfigH265>( [CheckCodecSupport](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && CheckCodecSupport(NewDevice, TEXT("HEVC")); return bSupportsCodec; })
102 Ветка препроцессора — #if PLATFORM_MAC
104   Вызывает VTRegisterSupplementalVideoDecoderIfAvailable(kCMVideoCodecType_VP9)
107 Вызывает FVideoDecoder::RegisterPermutationsOf<FVideoDecoderVT> ::With<FVideoResourceMetal> ::And<FVideoDecoderConfigVT, FVideoDecoderConfigH264>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // IsValid must be called before VTIsHardwareDecodeSupported as it needs IOSurface support static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_H264); return bSupportsCodec; })
118 Вызывает FVideoDecoder::RegisterPermutationsOf<FVideoDecoderVT> ::With<FVideoResourceMetal> ::And<FVideoDecoderConfigVT, FVideoDecoderConfigH265>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // IsValid must be called before VTIsHardwareDecodeSupported as it needs IOSurface support static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_HEVC); return bSupportsCodec; })
129 Вызывает FVideoDecoder::RegisterPermutationsOf<FVideoDecoderVT> ::With<FVideoResourceMetal> ::And<FVideoDecoderConfigVT, FVideoDecoderConfigVP9>( [](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { // IsValid must be called before VTIsHardwareDecodeSupported as it needs IOSurface support static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_VP9); return bSupportsCodec; })
```

<a id="sym-205950"></a>

## FVTModule::StartupModule::__anon7f52855a0102

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 26 · function

```
FVTModule::StartupModule::__anon7f52855a0102(TSharedRef<FAVDevice> const& Device, const TCHAR* Codec)
```

Лямбда AST · строки 26–80

```
26 Захват лямбды — []
27 Объявляет — CFArrayRef EncoderList = NULL;
28 Объявляет — bool bSupportsHardware = false;
30 Объявляет — OSStatus Status = VTCopyVideoEncoderList(NULL, &EncoderList);
31 Если (Status != 0)
33   Возвращает false
36 Объявляет — CFStringRef TargetCodec = CFStringCreateWithCString(kCFAllocatorDefault, TCHAR_TO_ANSI(Codec), kCFStringEncodingUTF8);
37 Если (!TargetCodec)
39   Если (EncoderList)
41     Вызывает CFRelease(EncoderList)
43   Возвращает false
46 Объявляет — CFIndex EncoderCount = CFArrayGetCount(EncoderList);
47 Цикл — for (CFIndex i = 0; i < EncoderCount; i++)
49   Объявляет — CFDictionaryRef EncoderDict = (CFDictionaryRef)CFArrayGetValueAtIndex(EncoderList, i);
50   Если (EncoderDict)
52     Объявляет — CFStringRef EncoderCodec = (CFStringRef)CFDictionaryGetValue(EncoderDict, kVTVideoEncoderList_CodecName);
53     Если (!EncoderCodec)
55       Переходит к следующей итерации — continue;
58     Объявляет — CFComparisonResult CompareResult = CFStringCompare(EncoderCodec, TargetCodec, 0);
59     Если (CompareResult != kCFCompareEqualTo)
61       Переходит к следующей итерации — continue;
64     Объявляет — CFBooleanRef bIsHardware = (CFBooleanRef)CFDictionaryGetValue(EncoderDict, kVTVideoEncoderList_IsHardwareAccelerated);
65     Обновляет bSupportsHardware операцией |= с bIsHardware ? (bool)CFBooleanGetValue(bIsHardware) : false
69 Если (EncoderList)
71   Вызывает CFRelease(EncoderList)
74 Если (TargetCodec)
76   Вызывает CFRelease(TargetCodec)
79 Возвращает bSupportsHardware
```

<a id="sym-205951"></a>

## FVTModule::StartupModule::__anon7f52855a0202

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 86 · function

```
FVTModule::StartupModule::__anon7f52855a0202(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [CheckCodecSupport]
87 Объявляет — static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && (CheckCodecSupport(NewDevice, TEXT("H.264")) || CheckCodecSupport(NewDevice, TEXT("avc1")));
89 Возвращает bSupportsCodec
```

<a id="sym-205952"></a>

## FVTModule::StartupModule::__anon7f52855a0302

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 96 · function

```
FVTModule::StartupModule::__anon7f52855a0302(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [CheckCodecSupport]
97 Объявляет — static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && CheckCodecSupport(NewDevice, TEXT("HEVC"));
99 Возвращает bSupportsCodec
```

<a id="sym-205953"></a>

## FVTModule::StartupModule::__anon7f52855a0402

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 111 · function

```
FVTModule::StartupModule::__anon7f52855a0402(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
113 Объявляет — static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_H264);
115 Возвращает bSupportsCodec
```

<a id="sym-205954"></a>

## FVTModule::StartupModule::__anon7f52855a0502

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 122 · function

```
FVTModule::StartupModule::__anon7f52855a0502(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 122–127

```
121 Захват лямбды — []
124 Объявляет — static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_HEVC);
126 Возвращает bSupportsCodec
```

<a id="sym-205955"></a>

## FVTModule::StartupModule::__anon7f52855a0602

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 133 · function

```
FVTModule::StartupModule::__anon7f52855a0602(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — []
135 Объявляет — static bool bSupportsCodec = FAPI::Get<FVT>().IsValid() && VTIsHardwareDecodeSupported(kCMVideoCodecType_VP9);
137 Возвращает bSupportsCodec
```

<a id="sym-205956"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/VTCodecsModule.cpp, строка 143 · prototype

```
IMPLEMENT_MODULE(FVTModule,VTCodecs)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-205957"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 10 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigVT)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205958"></a>

## FVideoDecoderConfigVT::ConvertFormat

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 12 · function

```
TAVResult<OSType> FVideoDecoderConfigVT::ConvertFormat(EVideoFormat const & Format)
```

AST · строки 12–25

```
14 Выбор ветви — switch (Format)
16   Ветка EVideoFormat::BGRA
17     Возвращает kCVPixelFormatType_32RGBA
18   Ветка EVideoFormat::ABGR10
19     Возвращает kCVPixelFormatType_ARGB2101010LEPacked
20   Ветка EVideoFormat::NV12
21     Возвращает kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
22   Ветка default
23     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Pixel format %d is not supported"), EnumToUnderlyingType(Format)), TEXT("NVENC"))
```

<a id="sym-205959"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 29 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,FVideoDecoderConfig const & InConfig)
```

AST · строки 29–32

```
31 Возвращает EAVResult::Success
```

<a id="sym-205960"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 35 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfig & OutConfig,FVideoDecoderConfigVT const & InConfig)
```

AST · строки 35–38

```
37 Возвращает EAVResult::Success
```

<a id="sym-205961"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 41 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,FVideoDecoderConfigH264 const & InConfig)
```

AST · строки 41–46

```
43 Записывает в OutConfig.Codec значение kCMVideoCodecType_H264
45 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigVT, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205962"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 49 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,FVideoDecoderConfigH265 const & InConfig)
```

AST · строки 49–54

```
51 Записывает в OutConfig.Codec значение kCMVideoCodecType_HEVC
53 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigVT, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205963"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigVT.cpp, строка 57 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigVT & OutConfig,FVideoDecoderConfigVP9 const & InConfig)
```

AST · строки 57–62

```
59 Записывает в OutConfig.Codec значение kCMVideoCodecType_VP9
61 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigVT, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-205964"></a>

## Internal::VTDecompressionOutputCallback

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 25 · function

```
void Internal::VTDecompressionOutputCallback(void * Decoder,void * Params,OSStatus Status,VTDecodeInfoFlags InfoFlags,CVImageBufferRef ImageBuffer,CMTime Timestamp,CMTime Duration)
```

AST · строки 25–28

```
27 Вызывает static_cast<FVideoDecoderVT*>(Decoder)->HandleFrame(Params, Status, InfoFlags, ImageBuffer, Timestamp, Duration)
```

<a id="sym-205965"></a>

## FVideoDecoderVT::~FVideoDecoderVT

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 31 · function

```
FVideoDecoderVT::~FVideoDecoderVT()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Close()
```

<a id="sym-205966"></a>

## FVideoDecoderVT::IsOpen

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 36 · function

```
bool FVideoDecoderVT::IsOpen() const
```

AST · строки 36–39

```
38 Возвращает bIsOpen
```

<a id="sym-205967"></a>

## FVideoDecoderVT::Open

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 41 · function

```
FAVResult FVideoDecoderVT::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 41–54

```
43 Вызывает Close()
45 Вызывает TVideoDecoder<FVideoResourceMetal, FVideoDecoderConfigVT>::Open(NewDevice, NewInstance)
47 Записывает в MemoryPool значение CMMemoryPoolCreate(nullptr)
49 Записывает в FrameCount значение 0
51 Записывает в bIsOpen значение true
53 Возвращает EAVResult::Success
```

<a id="sym-205968"></a>

## FVideoDecoderVT::Close

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 56 · function

```
void FVideoDecoderVT::Close()
```

AST · строки 56–67

```
58 Вызывает DestroyDecompressionSession()
60 Если (MemoryPool)
62   Вызывает CMMemoryPoolInvalidate(MemoryPool)
63   Вызывает CFRelease(MemoryPool)
66 Записывает в bIsOpen значение false
```

<a id="sym-205969"></a>

## FVideoDecoderVT::DestroyDecompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 69 · function

```
void FVideoDecoderVT::DestroyDecompressionSession()
```

AST · строки 69–77

```
71 Если (Decoder)
73   Вызывает VTDecompressionSessionInvalidate(Decoder)
74   Вызывает CFRelease(Decoder)
75   Записывает в Decoder значение nullptr
```

<a id="sym-205970"></a>

## FVideoDecoderVT::ConfigureDecompressionSession

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 79 · function

```
void FVideoDecoderVT::ConfigureDecompressionSession()
```

Передаёт управление VTSessionSetProperty с аргументами Decoder, kVTDecompressionPropertyKey_RealTime, kCFBooleanTrue. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает VTSessionSetProperty(Decoder, kVTDecompressionPropertyKey_RealTime, kCFBooleanTrue)
```

<a id="sym-205971"></a>

## FVideoDecoderVT::IsInitialized

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 84 · function

```
bool FVideoDecoderVT::IsInitialized() const
```

Результат определяет оператор != для левого операнда Decoder и правого операнда nullptr.

AST · строки 84–87

```
86 Возвращает Decoder != nullptr
```

<a id="sym-205972"></a>

## FVideoDecoderVT::ApplyConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 89 · function

```
FAVResult FVideoDecoderVT::ApplyConfig()
```

AST · строки 89–152

```
91 Если (IsOpen())
93   Объявляет — FVideoDecoderConfigVT const& PendingConfig = this->GetPendingConfig();
94   Если (this->AppliedConfig != PendingConfig)
96     Если (IsInitialized())
100       Если (Decoder)
102         Вызывает DestroyDecompressionSession()
103         Вызывает FAVResult::Log(EAVResult::Success, TEXT("Re-initializing decoding session"), TEXT("VT"))
107     Если (!IsInitialized())
109       Если (!PendingConfig.VideoFormat)
111         Возвращает FAVResult(EAVResult::PendingInput)
116       Объявляет — CFMutableDictionaryRef SourceAttributes = CFDictionaryCreateMutable(kCFAllocatorDefault, 3, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
117       Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferOpenGLCompatibilityKey, kCFBooleanTrue)
118       Объявляет — CFDictionaryRef IOSurfaceValue = CFDictionaryCreate(kCFAllocatorDefault, nullptr, nullptr, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
119       Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferIOSurfacePropertiesKey, IOSurfaceValue)
121       Объявляет — int64 PixelType = kCVPixelFormatType_32BGRA;
122       Объявляет — CFNumberRef PixelFormat = CFNumberCreate(nullptr, kCFNumberLongType, &PixelType);
123       Вызывает CFDictionarySetValue(SourceAttributes, kCVPixelBufferPixelFormatTypeKey, PixelFormat)
125       Вызывает CONDITIONAL_RELEASE(IOSurfaceValue)
126       Вызывает CONDITIONAL_RELEASE(PixelFormat)
128       Объявляет — VTDecompressionOutputCallbackRecord Record = { Internal::VTDecompressionOutputCallback, this };
134       Объявляет — OSStatus Result = VTDecompressionSessionCreate(kCFAllocatorDefault, PendingConfig.VideoFormat, nullptr, SourceAttributes, &Record, &Decoder);
136       Вызывает CONDITIONAL_RELEASE(SourceAttributes)
138       Если (Result != 0)
140         Вызывает DestroyDecompressionSession()
141         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create VTDecompressionSession"), TEXT("VT"), Result)
144       Вызывает ConfigureDecompressionSession()
148   Возвращает TVideoDecoder<FVideoResourceMetal, FVideoDecoderConfigVT>::ApplyConfig()
151 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("VT"))
```

<a id="sym-205973"></a>

## FVideoDecoderVT::SendPacket

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 154 · function

```
FAVResult FVideoDecoderVT::SendPacket(FVideoPacket const & Packet)
```

AST · строки 154–242

```
156 Если (IsOpen())
160   Объявляет — FVideoDecoderConfigVT& PendingConfig = this->EditPendingConfig();
162   Объявляет — CMVideoFormatDescriptionRef InputFormat = nullptr;
163   Если (PendingConfig.Codec == kCMVideoCodecType_H264)
165     Записывает в InputFormat значение NaluRewriter::CreateH264VideoFormatDescription(Packet.DataPtr.Get(), Packet.DataSize)
167   Иначе
167     Если (PendingConfig.Codec == kCMVideoCodecType_HEVC)
169       Записывает в InputFormat значение NaluRewriter::CreateH265VideoFormatDescription(Packet.DataPtr.Get(), Packet.DataSize)
171     Иначе
171       Если (PendingConfig.Codec == kCMVideoCodecType_VP9)
173         Записывает в InputFormat значение NaluRewriter::CreateVP9VideoFormatDescription(Packet.DataPtr.Get(), Packet.DataSize)
175       Иначе
177         Возвращает FAVResult(EAVResult::Error, TEXT("Unsupported codec"), TEXT("VT"))
180   Если (InputFormat && (!this->AppliedConfig.VideoFormat || !CMFormatDescriptionEqual(InputFormat, this->AppliedConfig.VideoFormat)))
182     Вызывает PendingConfig.SetVideoFormat(InputFormat)
185   Объявляет — FAVResult AVResult = ApplyConfig();
186   Вызывает CONDITIONAL_RELEASE(InputFormat)
187   Если (AVResult.IsNotSuccess())
189     Возвращает AVResult
192   Если (!this->AppliedConfig.VideoFormat)
194     Возвращает FAVResult(EAVResult::WarningInvalidState, TEXT("Missing video format. Frame with sps/pps required."), TEXT("VT"))
197   Объявляет — CMSampleBufferRef SampleBuffer = nullptr;
198   Если (this->AppliedConfig.Codec == kCMVideoCodecType_H264)
200     Если (!NaluRewriter::H264AnnexBBufferToCMSampleBuffer(Packet.DataPtr.Get(), Packet.DataSize, this->AppliedConfig.VideoFormat, &SampleBuffer, MemoryPool))
202       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to get SampleBuffer"), TEXT("VT"))
205   Иначе
205     Если (this->AppliedConfig.Codec == kCMVideoCodecType_HEVC)
207       Если (!NaluRewriter::H265AnnexBBufferToCMSampleBuffer(Packet.DataPtr.Get(), Packet.DataSize, this->AppliedConfig.VideoFormat, &SampleBuffer, MemoryPool))
209         Возвращает FAVResult(EAVResult::Error, TEXT("Failed to get SampleBuffer"), TEXT("VT"))
212     Иначе
212       Если (this->AppliedConfig.Codec == kCMVideoCodecType_VP9)
214         Если (!NaluRewriter::VP9BufferToCMSampleBuffer(Packet.DataPtr.Get(), Packet.DataSize, this->AppliedConfig.VideoFormat, &SampleBuffer, MemoryPool))
216           Возвращает FAVResult(EAVResult::Error, TEXT("Failed to get SampleBuffer"), TEXT("VT"))
219       Иначе
221         Возвращает FAVResult(EAVResult::Error, TEXT("Unsupported codec"), TEXT("VT"))
224   Если (SampleBuffer == nullptr)
226     Возвращает FAVResult(EAVResult::Error, TEXT("SampleBuffer is nullptr"), TEXT("VT"))
229   Объявляет — OSStatus Result = VTDecompressionSessionDecodeFrame(Decoder, SampleBuffer, 0, nullptr, nullptr);
231   Вызывает CFRelease(SampleBuffer)
233   Если (Result != 0)
235     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to decode frame"), TEXT("VT"), Result)
238   Возвращает EAVResult::Success
241 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("VT"))
```

<a id="sym-205974"></a>

## FVideoDecoderVT::ReceiveFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 244 · function

```
FAVResult FVideoDecoderVT::ReceiveFrame(TResolvableVideoResource<FVideoResourceMetal> & InOutResource)
```

AST · строки 244–268

```
246 Если (IsOpen())
248   Если (Frames.Peek())
250     Объявляет — TSharedPtr<FFrame> Frame = *Frames.Peek();
251     Вызывает Frames.Pop()
253     Объявляет — size_t Width = CVPixelBufferGetWidth(Frame->ImageBuffer);
254     Объявляет — size_t Height = CVPixelBufferGetHeight(Frame->ImageBuffer);
256     Если (!InOutResource.Resolve(this->GetDevice(), FVideoDescriptor(EVideoFormat::BGRA, Width, Height)))
258       Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Failed to resolve frame resource"), TEXT("VT"))
261     Возвращает InOutResource->CopyFrom(Frame->ImageBuffer)
264   Возвращает EAVResult::PendingInput
267 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("VT"))
```

<a id="sym-205975"></a>

## FVideoDecoderVT::HandleFrame

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Decoders/VideoDecoderVT.cpp, строка 270 · function

```
FAVResult FVideoDecoderVT::HandleFrame(void * Params,OSStatus Status,VTDecodeInfoFlags InfoFlags,CVImageBufferRef ImageBuffer,CMTime Timestamp,CMTime Duration)
```

AST · строки 270–292

```
272 Если (IsOpen())
274   Если (Status != 0)
276     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to decode"), TEXT("VT"), Status)
279   Если (!ImageBuffer)
281     Возвращает FAVResult(EAVResult::Error, TEXT("No output image buffer"), TEXT("VT"), Status)
285   Объявляет — TSharedPtr<FFrame> Frame = MakeShareable(new FFrame(ImageBuffer, Timestamp, Duration));
286   Вызывает Frames.Enqueue(Frame)
288   Возвращает EAVResult::Success
291 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("VT"))
```

<a id="sym-205976"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 8 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigVT)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-205977"></a>

## FVideoEncoderConfigVT::ConvertFormat

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 13 · function

```
TAVResult<OSType> FVideoEncoderConfigVT::ConvertFormat(EVideoFormat const & Format)
```

AST · строки 13–26

```
15 Выбор ветви — switch (Format)
17   Ветка EVideoFormat::BGRA
18     Возвращает kCVPixelFormatType_32RGBA
19   Ветка EVideoFormat::ABGR10
20     Возвращает kCVPixelFormatType_ARGB2101010LEPacked
21   Ветка EVideoFormat::NV12
22     Возвращает kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
23   Ветка default
24     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Pixel format %d is not supported"), EnumToUnderlyingType(Format)), TEXT("VT"))
```

<a id="sym-205978"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 29 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,FVideoEncoderConfig const & InConfig)
```

AST · строки 29–43

```
31 Записывает в OutConfig.Width значение InConfig.Width
32 Записывает в OutConfig.Height значение InConfig.Height
33 Записывает в OutConfig.Preset значение InConfig.Preset
34 Записывает в OutConfig.FrameRate значение InConfig.TargetFramerate
35 Записывает в OutConfig.TargetBitrate значение InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET
36 Записывает в OutConfig.MaxBitrate значение InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX
37 Записывает в OutConfig.RateControlMode значение InConfig.RateControlMode
38 Записывает в OutConfig.MinQuality значение InConfig.MinQuality
39 Записывает в OutConfig.MaxQuality значение InConfig.MaxQuality
40 Записывает в OutConfig.KeyframeInterval значение InConfig.KeyframeInterval > 0 ? InConfig.KeyframeInterval : 0
42 Возвращает EAVResult::Success
```

<a id="sym-205979"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 46 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfig & OutConfig,FVideoEncoderConfigVT const & InConfig)
```

AST · строки 46–60

```
48 Записывает в OutConfig.Width значение InConfig.Width
49 Записывает в OutConfig.Height значение InConfig.Height
50 Записывает в OutConfig.Preset значение InConfig.Preset
51 Записывает в OutConfig.TargetFramerate значение InConfig.FrameRate
52 Записывает в OutConfig.TargetBitrate значение InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET
53 Записывает в OutConfig.MaxBitrate значение InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX
54 Записывает в OutConfig.RateControlMode значение InConfig.RateControlMode
55 Записывает в OutConfig.MinQuality значение InConfig.MinQuality
56 Записывает в OutConfig.MaxQuality значение InConfig.MaxQuality
57 Записывает в OutConfig.KeyframeInterval значение InConfig.KeyframeInterval > 0 ? InConfig.KeyframeInterval : 0
59 Возвращает EAVResult::Success
```

<a id="sym-205980"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 63 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,FVideoEncoderConfigH264 const & InConfig)
```

AST · строки 63–116

```
65 Записывает в OutConfig.Codec значение kCMVideoCodecType_H264
67 Объявляет — static auto const ConvertEntropyCodingMode = [](EH264EntropyCodingMode EntropyCodingMode) -> TAVResult<CFStringRef> { switch (EntropyCodingMode) { case EH264EntropyCodingMode::Auto: return nullptr; case EH264EntropyCodingMode::CABAC: return kVTH264EntropyMode_CABAC; case EH264EntropyCodingMode::CAVLC: return kVTH264EntropyMode_CAVLC; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 entropy coding mode %d is not supported"), EnumToUnderlyingType(EntropyCodingMode)), TEXT("VT")); } };
82 Объявляет — TAVResult<CFStringRef> const ConvertedEntropyCodingMode = ConvertEntropyCodingMode(InConfig.EntropyCodingMode);
83 Если (ConvertedEntropyCodingMode.IsNotSuccess())
85   Возвращает ConvertedEntropyCodingMode
88 Записывает в OutConfig.EntropyCodingMode значение ConvertedEntropyCodingMode
90 Объявляет — static auto const ConvertProfile = [](EH264Profile Profile) -> TAVResult<CFStringRef> { switch (Profile) { case EH264Profile::Baseline: return kVTProfileLevel_H264_Baseline_AutoLevel; case EH264Profile::Main: return kVTProfileLevel_H264_Main_AutoLevel; case EH264Profile::High: return kVTProfileLevel_H264_High_AutoLevel; case EH264Profile::ConstrainedHigh: return kVTProfileLevel_H264_ConstrainedHigh_AutoLevel; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), Profile), TEXT("VT")); } };
107 Объявляет — TAVResult<CFStringRef> const ConvertedProfile = ConvertProfile(InConfig.Profile);
108 Если (ConvertedProfile.IsNotSuccess())
110   Возвращает ConvertedProfile
113 Записывает в OutConfig.Profile значение ConvertedProfile.ReturnValue
115 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigVT, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205981"></a>

## FAVExtension::TransformConfig::__anon256515900102

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 68 · function

```
TAVResult<CFStringRef> FAVExtension::TransformConfig::__anon256515900102(EH264EntropyCodingMode EntropyCodingMode)
```

Лямбда AST · строки 68–80

```
67 Захват лямбды — []
69 Выбор ветви — switch (EntropyCodingMode)
71   Ветка EH264EntropyCodingMode::Auto
72     Возвращает nullptr
73   Ветка EH264EntropyCodingMode::CABAC
74     Возвращает kVTH264EntropyMode_CABAC
75   Ветка EH264EntropyCodingMode::CAVLC
76     Возвращает kVTH264EntropyMode_CAVLC
77   Ветка default
78     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 entropy coding mode %d is not supported"), EnumToUnderlyingType(EntropyCodingMode)), TEXT("VT"))
```

<a id="sym-205982"></a>

## FAVExtension::TransformConfig::__anon256515900202

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 91 · function

```
TAVResult<CFStringRef> FAVExtension::TransformConfig::__anon256515900202(EH264Profile Profile)
```

Лямбда AST · строки 91–105

```
90 Захват лямбды — []
92 Выбор ветви — switch (Profile)
94   Ветка EH264Profile::Baseline
95     Возвращает kVTProfileLevel_H264_Baseline_AutoLevel
96   Ветка EH264Profile::Main
97     Возвращает kVTProfileLevel_H264_Main_AutoLevel
98   Ветка EH264Profile::High
99     Возвращает kVTProfileLevel_H264_High_AutoLevel
100   Ветка EH264Profile::ConstrainedHigh
101     Возвращает kVTProfileLevel_H264_ConstrainedHigh_AutoLevel
102   Ветка default
103     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), Profile), TEXT("VT"))
```

<a id="sym-205983"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 119 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigVT & OutConfig,FVideoEncoderConfigH265 const & InConfig)
```

AST · строки 119–147

```
121 Объявляет — static auto const ConvertProfile = [](EH265Profile Profile) -> TAVResult<CFStringRef> { switch (Profile) { case EH265Profile::Main: return kVTProfileLevel_HEVC_Main_AutoLevel; case EH265Profile::Main10: return kVTProfileLevel_HEVC_Main10_AutoLevel; case EH265Profile::Main422_10: return kVTProfileLevel_HEVC_Main42210_AutoLevel; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H265 profile %d is not supported"), Profile), TEXT("VT")); } };
136 Записывает в OutConfig.Codec значение kCMVideoCodecType_HEVC
138 Объявляет — TAVResult<CFStringRef> const ConvertedProfile = ConvertProfile(InConfig.Profile);
139 Если (ConvertedProfile.IsNotSuccess())
141   Возвращает ConvertedProfile
144 Записывает в OutConfig.Profile значение ConvertedProfile.ReturnValue
146 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigVT, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-205984"></a>

## FAVExtension::TransformConfig::__anon256515900302

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigVT.cpp, строка 122 · function

```
TAVResult<CFStringRef> FAVExtension::TransformConfig::__anon256515900302(EH265Profile Profile)
```

Лямбда AST · строки 122–134

```
121 Захват лямбды — []
123 Выбор ветви — switch (Profile)
125   Ветка EH265Profile::Main
126     Возвращает kVTProfileLevel_HEVC_Main_AutoLevel
127   Ветка EH265Profile::Main10
128     Возвращает kVTProfileLevel_HEVC_Main10_AutoLevel
129   Ветка EH265Profile::Main422_10
130     Возвращает kVTProfileLevel_HEVC_Main42210_AutoLevel
131   Ветка default
132     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H265 profile %d is not supported"), Profile), TEXT("VT"))
```

<a id="sym-205985"></a>

## Internal::VTCompressionOutputCallback

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Encoders/VideoEncoderVT.cpp, строка 8 · function

```
void Internal::VTCompressionOutputCallback(void * Encoder,void * Params,OSStatus Status,VTEncodeInfoFlags InfoFlags,CMSampleBufferRef SampleBuffer)
```

AST · строки 8–11

```
10 Вызывает static_cast<TVideoEncoderVT<FVideoResourceMetal>*>(Encoder)->HandlePacket(Params, Status, InfoFlags, SampleBuffer)
```

<a id="sym-205986"></a>

## NaluRewriter::H264CMSampleBufferToAnnexBBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 25 · function

```
bool NaluRewriter::H264CMSampleBufferToAnnexBBuffer(CMSampleBufferRef avcc_sample_buffer,bool is_keyframe,TArray<uint8> & annexb_buffer)
```

AST · строки 25–131

```
27 Вызывает check(avcc_sample_buffer)
30 Объявляет — CMVideoFormatDescriptionRef description = CMSampleBufferGetFormatDescription(avcc_sample_buffer);
31 Если (description == nullptr)
33   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get sample buffer's description"), TEXT("VT"))
34   Возвращает false
38 Объявляет — int nalu_header_size = 0;
39 Объявляет — size_t param_set_count = 0;
40 Объявляет — OSStatus status = CMVideoFormatDescriptionGetH264ParameterSetAtIndex(description, 0, nullptr, nullptr, &param_set_count, &nalu_header_size);
41 Если (status != 0)
43   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get parameter set"), TEXT("VT"))
44   Возвращает false
46 Вызывает check(nalu_header_size == kAvccHeaderByteSize)
47 Вызывает check(param_set_count == 2)
50 Вызывает annexb_buffer.SetNum(0, EAllowShrinking::No)
53 Если (is_keyframe)
55   Объявляет — size_t param_set_size = 0;
56   Объявляет — const uint8* param_set = nullptr;
57   Цикл — for (size_t i = 0; i < param_set_count; ++i)
59     Записывает в status значение CMVideoFormatDescriptionGetH264ParameterSetAtIndex(description, i, &param_set, &param_set_size, nullptr, nullptr)
60     Если (status != 0)
62       Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get parameter set"), TEXT("VT"))
63       Возвращает false
67     Вызывает annexb_buffer.Append(kAnnexBHeaderBytes, sizeof(kAnnexBHeaderBytes))
68     Вызывает annexb_buffer.Append(reinterpret_cast<const uint8*>(param_set), param_set_size)
73 Объявляет — CMBlockBufferRef block_buffer = CMSampleBufferGetDataBuffer(avcc_sample_buffer);
74 Если (block_buffer == nullptr)
76   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get sample buffer's block buffer"), TEXT("VT"))
77   Возвращает false
80 Объявляет — CMBlockBufferRef contiguous_buffer = nullptr;
82 Если (!CMBlockBufferIsRangeContiguous(block_buffer, 0, 0))
84   Записывает в status значение CMBlockBufferCreateContiguous(nullptr, block_buffer, nullptr, nullptr, 0, 0, 0, &contiguous_buffer)
85   Если (status != 0)
87     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to flatten non-contiguous block buffer"), TEXT("VT"))
88     Возвращает false
91 Иначе
93   Записывает в contiguous_buffer значение block_buffer
95   Вызывает CFRetain(contiguous_buffer)
96   Записывает в block_buffer значение nullptr
100 Объявляет — char* data_ptr = nullptr;
101 Объявляет — size_t block_buffer_size = CMBlockBufferGetDataLength(contiguous_buffer);
102 Записывает в status значение CMBlockBufferGetDataPointer(contiguous_buffer, 0, nullptr, nullptr, &data_ptr)
103 Если (status != 0)
105   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get block buffer data"), TEXT("VT"))
106   Вызывает CFRelease(contiguous_buffer)
107   Возвращает false
109 Объявляет — size_t bytes_remaining = block_buffer_size;
110 Цикл с условием — while (bytes_remaining > 0)
115   Вызывает check(bytes_remaining > (size_t)nalu_header_size)
116   Объявляет — uint32_t* uint32_data_ptr = reinterpret_cast<uint32_t*>(data_ptr);
117   Объявляет — uint32_t packet_size = CFSwapInt32BigToHost(*uint32_data_ptr);
119   Вызывает annexb_buffer.Append(kAnnexBHeaderBytes, sizeof(kAnnexBHeaderBytes))
120   Вызывает annexb_buffer.Append(reinterpret_cast<uint8*>(data_ptr + (size_t)nalu_header_size), packet_size)
122   Объявляет — size_t bytes_written = packet_size + sizeof(kAnnexBHeaderBytes);
123   Обновляет bytes_remaining операцией -= с bytes_written
124   Обновляет data_ptr операцией += с bytes_written
127 Вызывает check(bytes_remaining == (size_t)0)
129 Вызывает CFRelease(contiguous_buffer)
130 Возвращает true
```

<a id="sym-205987"></a>

## NaluRewriter::H264AnnexBBufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 133 · function

```
bool NaluRewriter::H264AnnexBBufferToCMSampleBuffer(const uint8 * annexb_buffer,size_t annexb_buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

AST · строки 133–226

```
135 Вызывает check(annexb_buffer)
136 Вызывает check(out_sample_buffer)
137 Вызывает check(video_format)
138 Записывает в *out_sample_buffer значение nullptr
140 Объявляет — AnnexBBufferReader reader(annexb_buffer, annexb_buffer_size);
141 Если (reader.SeekToNextNaluOfType(H264::ENaluType::SequenceParameterSet))
144   Объявляет — const uint8* data;
145   Объявляет — size_t data_len;
146   Если (!reader.ReadNalu(&data, &data_len))
148     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read SPS"), TEXT("VT"))
149     Возвращает false
151   Если (!reader.ReadNalu(&data, &data_len))
153     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read PPS"), TEXT("VT"))
154     Возвращает false
157 Иначе
160   Вызывает reader.SeekToStart()
164 Объявляет — CMBlockBufferRef block_buffer = nullptr;
165 Объявляет — CFAllocatorRef block_allocator = CMMemoryPoolGetAllocator(memory_pool);
166 Объявляет — OSStatus status = CMBlockBufferCreateWithMemoryBlock(kCFAllocatorDefault, nullptr, reader.BytesRemainingForAVC(), block_allocator, nullptr, 0, reader.BytesRemainingForAVC(), kCMBlockBufferAssureMemoryNowFlag, &block_buffer);
167 Если (status != kCMBlockBufferNoErr)
169   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to allocate block buffer"), TEXT("VT"))
170   Возвращает false
174 Объявляет — CMBlockBufferRef contiguous_buffer = nullptr;
175 Если (!CMBlockBufferIsRangeContiguous(block_buffer, 0, 0))
177   Записывает в status значение CMBlockBufferCreateContiguous(kCFAllocatorDefault, block_buffer, block_allocator, nullptr, 0, 0, 0, &contiguous_buffer)
178   Если (status != noErr)
180     Вызывает CFRelease(block_buffer)
181     Возвращает false
184 Иначе
186   Записывает в contiguous_buffer значение block_buffer
187   Записывает в block_buffer значение nullptr
191 Объявляет — size_t block_buffer_size = 0;
192 Объявляет — char* data_ptr = nullptr;
193 Записывает в status значение CMBlockBufferGetDataPointer(contiguous_buffer, 0, nullptr, &block_buffer_size, &data_ptr)
194 Если (status != kCMBlockBufferNoErr)
196   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to flatten non-contiguous block buffer"), TEXT("VT"))
197   Вызывает CFRelease(contiguous_buffer)
198   Возвращает false
200 Вызывает check(block_buffer_size == reader.BytesRemainingForAVC())
203 Объявляет — AvccBufferWriter writer(reinterpret_cast<uint8*>(data_ptr), block_buffer_size);
204 Цикл с условием — while (reader.BytesRemaining() > 0)
206   Объявляет — const uint8* nalu_data_ptr = nullptr;
207   Объявляет — size_t nalu_data_size = 0;
208   Если (reader.ReadNalu(&nalu_data_ptr, &nalu_data_size))
210     Вызывает writer.WriteNalu(nalu_data_ptr, nalu_data_size)
215 Записывает в status значение CMSampleBufferCreate(kCFAllocatorDefault, contiguous_buffer, true, nullptr, nullptr, video_format, 1, 0, nullptr, 0, nullptr, out_sample_buffer)
217 Если (status != noErr)
219   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to create sample buffer"), TEXT("VT"))
220   Вызывает CFRelease(contiguous_buffer)
221   Возвращает false
224 Вызывает CFRelease(contiguous_buffer)
225 Возвращает true
```

<a id="sym-205988"></a>

## NaluRewriter::CreateH264VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 228 · function

```
CMVideoFormatDescriptionRef NaluRewriter::CreateH264VideoFormatDescription(const uint8 * annexb_buffer,size_t annexb_buffer_size)
```

AST · строки 228–258

```
230 Объявляет — const uint8* param_set_ptrs[2] = {};
231 Объявляет — size_t param_set_sizes[2] = {};
232 Объявляет — AnnexBBufferReader reader(annexb_buffer, annexb_buffer_size);
234 Если (!reader.SeekToNextNaluOfType(H264::ENaluType::SequenceParameterSet))
236   Возвращает nullptr
238 Если (!reader.ReadNalu(&param_set_ptrs[0], &param_set_sizes[0]))
240   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read SPS"), TEXT("VT"))
241   Возвращает nullptr
243 Если (!reader.ReadNalu(&param_set_ptrs[1], &param_set_sizes[1]))
245   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read PPS"), TEXT("VT"))
246   Возвращает nullptr
250 Объявляет — CMVideoFormatDescriptionRef description = nullptr;
251 Объявляет — OSStatus status = CMVideoFormatDescriptionCreateFromH264ParameterSets(kCFAllocatorDefault, 2, param_set_ptrs, param_set_sizes, 4, &description);
252 Если (status != noErr)
254   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to create video format description"), TEXT("VT"))
255   Возвращает nullptr
257 Возвращает description
```

<a id="sym-205989"></a>

## NaluRewriter::H265CMSampleBufferToAnnexBBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 260 · function

```
bool NaluRewriter::H265CMSampleBufferToAnnexBBuffer(CMSampleBufferRef hvcc_sample_buffer,bool is_keyframe,TArray<uint8> & annexb_buffer)
```

AST · строки 260–368

```
262 Вызывает check(hvcc_sample_buffer)
265 Объявляет — CMVideoFormatDescriptionRef description = CMSampleBufferGetFormatDescription(hvcc_sample_buffer);
266 Если (description == nullptr)
268   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get sample buffer's description"), TEXT("VT"))
269   Возвращает false
273 Объявляет — int nalu_header_size = 0;
274 Объявляет — size_t param_set_count = 0;
275 Объявляет — OSStatus status = CMVideoFormatDescriptionGetHEVCParameterSetAtIndex(description, 0, nullptr, nullptr, &param_set_count, &nalu_header_size);
276 Если (status != 0)
278   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get parameter set"), TEXT("VT"))
279   Возвращает false
282 Вызывает check(nalu_header_size == kAvccHeaderByteSize)
283 Вызывает check(param_set_count == 3)
286 Вызывает annexb_buffer.SetNum(0, EAllowShrinking::No)
289 Если (is_keyframe)
291   Объявляет — size_t param_set_size = 0;
292   Объявляет — const uint8* param_set = nullptr;
293   Цикл — for (size_t i = 0; i < param_set_count; ++i)
295     Записывает в status значение CMVideoFormatDescriptionGetHEVCParameterSetAtIndex(description, i, &param_set, &param_set_size, nullptr, nullptr)
296     Если (status != 0)
298       Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get parameter set"), TEXT("VT"))
299       Возвращает false
302     Вызывает annexb_buffer.Append(kAnnexBHeaderBytes, sizeof(kAnnexBHeaderBytes))
303     Вызывает annexb_buffer.Append(reinterpret_cast<const uint8*>(param_set), param_set_size)
308 Объявляет — CMBlockBufferRef block_buffer = CMSampleBufferGetDataBuffer(hvcc_sample_buffer);
309 Если (block_buffer == nullptr)
311   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get sample buffer's block buffer"), TEXT("VT"))
312   Возвращает false
315 Объявляет — CMBlockBufferRef contiguous_buffer = nullptr;
317 Если (!CMBlockBufferIsRangeContiguous(block_buffer, 0, 0))
319   Записывает в status значение CMBlockBufferCreateContiguous(nullptr, block_buffer, nullptr, nullptr, 0, 0, 0, &contiguous_buffer)
320   Если (status != 0)
322     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to flatten non-contiguous block buffer"), TEXT("VT"))
323     Возвращает false
326 Иначе
328   Записывает в contiguous_buffer значение block_buffer
330   Вызывает CFRetain(contiguous_buffer)
331   Записывает в block_buffer значение nullptr
335 Объявляет — char* data_ptr = nullptr;
336 Объявляет — size_t block_buffer_size = CMBlockBufferGetDataLength(contiguous_buffer);
337 Записывает в status значение CMBlockBufferGetDataPointer(contiguous_buffer, 0, nullptr, nullptr, &data_ptr)
338 Если (status != 0)
340   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get block buffer data"), TEXT("VT"))
341   Вызывает CFRelease(contiguous_buffer)
342   Возвращает false
345 Объявляет — size_t bytes_remaining = block_buffer_size;
346 Цикл с условием — while (bytes_remaining > 0)
351   Вызывает check(bytes_remaining >= (size_t)nalu_header_size)
352   Объявляет — uint32_t* uint32_data_ptr = reinterpret_cast<uint32_t*>(data_ptr);
353   Объявляет — uint32_t packet_size = CFSwapInt32BigToHost(*uint32_data_ptr);
355   Вызывает annexb_buffer.Append(kAnnexBHeaderBytes, sizeof(kAnnexBHeaderBytes))
356   Вызывает annexb_buffer.Append(reinterpret_cast<uint8*>(data_ptr + (size_t)nalu_header_size), packet_size)
358   Объявляет — size_t bytes_written = packet_size + sizeof(kAnnexBHeaderBytes);
359   Обновляет bytes_remaining операцией -= с bytes_written
360   Обновляет data_ptr операцией += с bytes_written
363 Вызывает check(bytes_remaining == (size_t)0)
365 Вызывает CFRelease(contiguous_buffer)
367 Возвращает true
```

<a id="sym-205990"></a>

## NaluRewriter::H265AnnexBBufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 370 · function

```
bool NaluRewriter::H265AnnexBBufferToCMSampleBuffer(const uint8 * annexb_buffer,size_t annexb_buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

AST · строки 370–467

```
372 Вызывает check(annexb_buffer)
373 Вызывает check(out_sample_buffer)
374 Вызывает check(video_format)
375 Записывает в *out_sample_buffer значение nullptr
377 Объявляет — AnnexBBufferReader reader(annexb_buffer, annexb_buffer_size, false);
378 Если (reader.SeekToNextNaluOfType(H265::ENaluType::VPS_NUT))
381   Объявляет — const uint8* data;
382   Объявляет — size_t data_len;
383   Если (!reader.ReadNalu(&data, &data_len))
385     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read VPS"), TEXT("VT"))
386     Возвращает false
388   Если (!reader.ReadNalu(&data, &data_len))
390     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read SPS"), TEXT("VT"))
391     Возвращает false
393   Если (!reader.ReadNalu(&data, &data_len))
395     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read PPS"), TEXT("VT"))
396     Возвращает false
399 Иначе
402   Вызывает reader.SeekToStart()
406 Объявляет — CMBlockBufferRef block_buffer = nullptr;
407 Объявляет — CFAllocatorRef block_allocator = CMMemoryPoolGetAllocator(memory_pool);
408 Объявляет — OSStatus status = CMBlockBufferCreateWithMemoryBlock(kCFAllocatorDefault, nullptr, reader.BytesRemaining(), block_allocator, nullptr, 0, reader.BytesRemaining(), kCMBlockBufferAssureMemoryNowFlag, &block_buffer);
409 Если (status != kCMBlockBufferNoErr)
411   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to create block buffer"), TEXT("VT"))
412   Возвращает false
416 Объявляет — CMBlockBufferRef contiguous_buffer = nullptr;
417 Если (!CMBlockBufferIsRangeContiguous(block_buffer, 0, 0))
419   Записывает в status значение CMBlockBufferCreateContiguous(kCFAllocatorDefault, block_buffer, block_allocator, nullptr, 0, 0, 0, &contiguous_buffer)
420   Если (status != noErr)
422     Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to flatten non-contiguous buffer"), TEXT("VT"))
423     Вызывает CFRelease(block_buffer)
424     Возвращает false
427 Иначе
429   Записывает в contiguous_buffer значение block_buffer
430   Записывает в block_buffer значение nullptr
434 Объявляет — size_t block_buffer_size = 0;
435 Объявляет — char* data_ptr = nullptr;
436 Записывает в status значение CMBlockBufferGetDataPointer(contiguous_buffer, 0, nullptr, &block_buffer_size, &data_ptr)
437 Если (status != kCMBlockBufferNoErr)
439   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to get block buffer data ptr"), TEXT("VT"))
440   Вызывает CFRelease(contiguous_buffer)
441   Возвращает false
443 Вызывает check(block_buffer_size == reader.BytesRemaining())
446 Объявляет — AvccBufferWriter writer(reinterpret_cast<uint8*>(data_ptr), block_buffer_size);
447 Цикл с условием — while (reader.BytesRemaining() > 0)
449   Объявляет — const uint8* nalu_data_ptr = nullptr;
450   Объявляет — size_t nalu_data_size = 0;
451   Если (reader.ReadNalu(&nalu_data_ptr, &nalu_data_size))
453     Вызывает writer.WriteNalu(nalu_data_ptr, nalu_data_size)
458 Записывает в status значение CMSampleBufferCreate(kCFAllocatorDefault, contiguous_buffer, true, nullptr, nullptr, video_format, 1, 0, nullptr, 0, nullptr, out_sample_buffer)
459 Если (status != noErr)
461   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to create sample buffer"), TEXT("VT"))
462   Вызывает CFRelease(contiguous_buffer)
463   Возвращает false
465 Вызывает CFRelease(contiguous_buffer)
466 Возвращает true
```

<a id="sym-205991"></a>

## NaluRewriter::CreateH265VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 469 · function

```
CMVideoFormatDescriptionRef NaluRewriter::CreateH265VideoFormatDescription(const uint8 * annexb_buffer,size_t annexb_buffer_size)
```

AST · строки 469–508

```
471 Объявляет — const uint8* param_set_ptrs[3] = {};
472 Объявляет — size_t param_set_sizes[3] = {};
473 Объявляет — AnnexBBufferReader reader(annexb_buffer, annexb_buffer_size, false);
475 Если (!reader.SeekToNextNaluOfType(H265::ENaluType::VPS_NUT))
477   Возвращает nullptr
480 Если (!reader.ReadNalu(&param_set_ptrs[0], &param_set_sizes[0]))
482   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read VPS"), TEXT("VT"))
483   Возвращает nullptr
486 Если (!reader.ReadNalu(&param_set_ptrs[1], &param_set_sizes[1]))
488   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read SPS"), TEXT("VT"))
489   Возвращает nullptr
492 Если (!reader.ReadNalu(&param_set_ptrs[2], &param_set_sizes[2]))
494   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to read PPS"), TEXT("VT"))
495   Возвращает nullptr
499 Объявляет — CMVideoFormatDescriptionRef description = nullptr;
500 Объявляет — OSStatus status = CMVideoFormatDescriptionCreateFromHEVCParameterSets(kCFAllocatorDefault, 3, param_set_ptrs, param_set_sizes, 4, nullptr, &description);
501 Если (status != noErr)
503   Вызывает FAVResult::Log(EAVResult::Error, TEXT("Failed to create video format description"), TEXT("VT"))
504   Возвращает nullptr
507 Возвращает description
```

<a id="sym-205992"></a>

## NaluRewriter::VP9BufferToCMSampleBuffer

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 510 · function

```
bool NaluRewriter::VP9BufferToCMSampleBuffer(const uint8 * buffer,size_t buffer_size,CMVideoFormatDescriptionRef video_format,CMSampleBufferRef * out_sample_buffer,CMMemoryPoolRef memory_pool)
```

AST · строки 510–540

```
512 Вызывает check(buffer)
513 Вызывает check(out_sample_buffer)
514 Записывает в *out_sample_buffer значение nullptr
516 Объявляет — CMBlockBufferRef block_buffer = nullptr;
517 Объявляет — CFAllocatorRef block_allocator = CMMemoryPoolGetAllocator(memory_pool);
518 Объявляет — OSStatus status = CMBlockBufferCreateWithMemoryBlock(kCFAllocatorDefault, NULL, buffer_size, block_allocator, NULL, 0, buffer_size, kCMBlockBufferAssureMemoryNowFlag, &block_buffer);
519 Если (status != kCMBlockBufferNoErr)
520   Вызывает FAVResult::Log(EAVResult::Error, TEXT("VP9BufferToCMSampleBuffer CMBlockBufferCreateWithMemoryBlock failed"), TEXT("VT"))
521   Возвращает false
524 Записывает в status значение CMBlockBufferReplaceDataBytes(buffer, block_buffer, 0, buffer_size)
525 Если (status != noErr)
527   Вызывает FAVResult::Log(EAVResult::Error, TEXT("VP9BufferToCMSampleBuffer CMBlockBufferReplaceDataBytes failed"), TEXT("VT"))
528   Возвращает false
531 Записывает в status значение CMSampleBufferCreate(kCFAllocatorDefault, block_buffer, true, nullptr, nullptr, video_format, 1, 0, nullptr, 0, nullptr, out_sample_buffer)
532 Если (status != noErr)
534   Вызывает FAVResult::Log(EAVResult::Error, TEXT("VP9BufferToCMSampleBuffer CMSampleBufferCreate failed"), TEXT("VT"))
535   Возвращает false
538 Вызывает CFRelease(block_buffer)
539 Возвращает true
```

<a id="sym-205993"></a>

## NaluRewriter::CreateVP9VideoFormatDescription

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 542 · function

```
CMVideoFormatDescriptionRef NaluRewriter::CreateVP9VideoFormatDescription(const uint8 * rtp_buffer,size_t rtp_buffer_size)
```

AST · строки 542–624

```
545 Объявляет — FVideoDecoderConfigVP9 VP9;
547 Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[rtp_buffer_size]);
548 Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), rtp_buffer, rtp_buffer_size)
550 Объявляет — VP9::Header_t Header;
551 Если (VP9.Parse(FVideoPacket(CopiedData, rtp_buffer_size, 0, 0, 0, false), Header) != EAVResult::Success)
553   Вызывает FAVResult::Log(EAVResult::Error, TEXT("CreateVP9VideoFormatDescription failed to parse VP9 bitstream"), TEXT("VT"))
554   Возвращает nullptr
557 Если (Header.frame_width_minus_1 <= 0)
559   Возвращает nullptr
562 Объявляет — const size_t VPCodecConfigurationContentsSize = 12;
564 Объявляет — uint8 ChromaSubSampling = 1;
565 Выбор ветви — switch(Header.sub_sampling)
567   Ветка VP9::ESubSampling::k444
568     Записывает в ChromaSubSampling значение 3
569     Выходит из ближайшего цикла или switch — break;
570   Ветка VP9::ESubSampling::k440
571     Записывает в ChromaSubSampling значение 1
572     Выходит из ближайшего цикла или switch — break;
573   Ветка VP9::ESubSampling::k422
574     Записывает в ChromaSubSampling значение 2
575     Выходит из ближайшего цикла или switch — break;
576   Ветка VP9::ESubSampling::k420
577     Записывает в ChromaSubSampling значение 1
578     Выходит из ближайшего цикла или switch — break;
581 Объявляет — uint8 BitDepthChromaAndRange = (0xF & static_cast<uint8>(Header.bit_depth.Value)) << 4 | (0x7 & ChromaSubSampling) << 1 | (0x1 & static_cast<uint8>(Header.color_range.Value));
583 Объявляет — uint8 Record[VPCodecConfigurationContentsSize];
584 Вызывает memset((void*)Record, 0, VPCodecConfigurationContentsSize)
586 Записывает в Record[0] значение 1
588 Записывает в Record[4] значение ((Header.profile_high_bit << 1) + Header.profile_low_bit)
590 Записывает в Record[5] значение 10
592 Записывает в Record[6] значение BitDepthChromaAndRange
594 Записывает в Record[7] значение 2
596 Записывает в Record[8] значение 2
598 Записывает в Record[9] значение 2
600 Объявляет — CFDataRef Data = CFDataCreate(kCFAllocatorDefault, Record, VPCodecConfigurationContentsSize);
602 Объявляет — CFMutableDictionaryRef AvcInfo = CFDictionaryCreateMutable(kCFAllocatorDefault, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
604 Вызывает CFDictionarySetValue(AvcInfo, CFSTR("vpcC"), Data)
606 Объявляет — CFMutableDictionaryRef ConfigInfo = CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
607 Вызывает CFDictionarySetValue(ConfigInfo, kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms, AvcInfo)
609 Вызывает CONDITIONAL_RELEASE(Data)
610 Вызывает CONDITIONAL_RELEASE(AvcInfo)
612 Объявляет — CMVideoFormatDescriptionRef FormatDescription = nullptr;
613 Объявляет — OSStatus Status = CMVideoFormatDescriptionCreate(kCFAllocatorDefault, kCMVideoCodecType_VP9, Header.frame_width_minus_1 + 1, Header.frame_height_minus_1 + 1, ConfigInfo, &FormatDescription);
614 Если (Status != noErr)
616   Вызывает FAVResult::Log(EAVResult::Error, TEXT("CreateVP9VideoFormatDescription failed to create video format description"), TEXT("VT"), Status)
617   Вызывает CONDITIONAL_RELEASE(ConfigInfo)
618   Возвращает nullptr
619 Операция — ;
621 Вызывает CONDITIONAL_RELEASE(ConfigInfo)
623 Возвращает FormatDescription
```

<a id="sym-205994"></a>

## NaluRewriter::AnnexBBufferReader::AnnexBBufferReader

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 626 · function

```
NaluRewriter::AnnexBBufferReader::AnnexBBufferReader(const uint8 * annexb_buffer,size_t length,bool isH264)
```

Границы Ctags · строки 626–651

```
629 Вызывает check(annexb_buffer)
631 Если (isH264)
633   Объявляет — TArray<H264::FNaluH264> FoundNalus;
634   Объявляет — FAVResult Result = H264::FindNALUs(FVideoPacket(MakeShareable<uint8>(const_cast<uint8*>(annexb_buffer), FFakeDeleter()), length, 0, 0, 0, false), FoundNalus);
636   Перебор — for(H264::FNaluH264& Nal : FoundNalus)
638     Вызывает offsets_.Add({ Nal.Start, Nal.Start + Nal.StartCodeSize, Nal.Size })
641 Иначе
643   Объявляет — TArray<H265::FNaluH265> FoundNalus;
644   Объявляет — FAVResult Result = H265::FindNALUs(FVideoPacket(MakeShareable<uint8>(const_cast<uint8*>(annexb_buffer), FFakeDeleter()), length, 0, 0, 0, false), FoundNalus);
646   Перебор — for(H265::FNaluH265& Nal : FoundNalus)
648     Вызывает offsets_.Add({ Nal.Start, Nal.Start + Nal.StartCodeSize, Nal.Size })
```

<a id="sym-205995"></a>

## NaluRewriter::AnnexBBufferReader::~AnnexBBufferReader

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 653 · prototype

```
NaluRewriter::AnnexBBufferReader::~AnnexBBufferReader()
```

Явное объявление · строки 653–653

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-205996"></a>

## NaluRewriter::AnnexBBufferReader::ReadNalu

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 655 · function

```
bool NaluRewriter::AnnexBBufferReader::ReadNalu(const uint8 ** out_nalu,size_t * out_length)
```

Границы Ctags · строки 655–672

```
657 Вызывает check(out_nalu)
658 Вызывает check(out_length)
660 Записывает в *out_nalu значение nullptr
661 Записывает в *out_length значение 0
663 Если (!offset_)
664   Возвращает false
667 Записывает в *out_nalu значение start_ + offset_->payload_start_offset
668 Записывает в *out_length значение offset_->payload_size
669 Операция — ++offset_
671 Возвращает true
```

<a id="sym-205997"></a>

## NaluRewriter::AnnexBBufferReader::BytesRemaining

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 674 · function

```
size_t NaluRewriter::AnnexBBufferReader::BytesRemaining() const
```

Границы Ctags · строки 674–681

```
676 Если (!offset_)
678   Возвращает 0
680 Возвращает length_ - offset_->start_offset
```

<a id="sym-205998"></a>

## NaluRewriter::AnnexBBufferReader::BytesRemainingForAVC

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 683 · function

```
size_t NaluRewriter::AnnexBBufferReader::BytesRemainingForAVC() const
```

Границы Ctags · строки 683–698

```
685 Если (!offset_)
687   Возвращает 0
690 Объявляет — auto iterator = offset_;
691 Объявляет — size_t size = 0;
692 Цикл с условием — while (iterator)
694   Обновляет size операцией += с kAvccHeaderByteSize + iterator->payload_size
695   Операция — iterator++
697 Возвращает size
```

<a id="sym-205999"></a>

## NaluRewriter::AnnexBBufferReader::SeekToStart

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 700 · function

```
void NaluRewriter::AnnexBBufferReader::SeekToStart()
```

Передаёт управление offset_.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 700–703

```
702 Вызывает offset_.Reset()
```

<a id="sym-206000"></a>

## NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/Private/Video/Util/NaluRewriter.cpp, строка 705 · function

```
bool NaluRewriter::AnnexBBufferReader::SeekToNextNaluOfType(UE::AVCodecCore::H264::ENaluType type)
```

Границы Ctags · строки 705–719

```
707 Цикл — for (; offset_; ++offset_)
709   Если (offset_->payload_size < 1)
711     Переходит к следующей итерации — continue;
713   Если (ParseH264NaluType(*(start_ + offset_->payload_start_offset)) == type)
715     Возвращает true
718 Возвращает false
```

