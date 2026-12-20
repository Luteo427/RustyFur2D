# Записи 656001–657000

[По модулям](README.md) · [Предыдущий том](symbols-0656.md) · [Следующий том](symbols-0658.md)

<a id="sym-656001"></a>

## TConsumableAudioBuffer::TConsumableAudioBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1494 · function

```
TConsumableAudioBuffer::TConsumableAudioBuffer()
```

AST · строки 1494–1496

```
1495 Инициализирует — : DataReady(false)
1496 Пустое тело функции.
```

<a id="sym-656002"></a>

## TConsumableAudioBuffer::MarkReady

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1498 · function

```
void TConsumableAudioBuffer::MarkReady()
```

Выполняет присваивание DataReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1498–1498

```
1498 Записывает в DataReady значение true
```

<a id="sym-656003"></a>

## TConsumableAudioBuffer::MarkConsumed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1499 · function

```
void TConsumableAudioBuffer::MarkConsumed()
```

Выполняет присваивание DataReady из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1499–1499

```
1499 Записывает в DataReady значение false
```

<a id="sym-656004"></a>

## TConsumableAudioBuffer::IsDataReady

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1500 · function

```
bool TConsumableAudioBuffer::IsDataReady()
```

AST · строки 1500–1500

```
1500 Возвращает DataReady
```

<a id="sym-656005"></a>

## TAudioBuffer::_UseSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1508 · function

```
bool TAudioBuffer::_UseSIMD()
```

AST · строки 1508–1511

```
1510 Возвращает !UE_BUILD_DEBUG || SIMD_IN_DEBUG
```

<a id="sym-656006"></a>

## TAudioBuffer::_SaturateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1514 · function

```
bool TAudioBuffer::_SaturateSIMD(float InMinValue,float InMaxValue)
```

AST · строки 1514–1580

```
1516 Объявляет — VectorRegister4Float VecLow = VectorSetFloat1(InMinValue);
1517 Объявляет — VectorRegister4Float VecHigh = VectorSetFloat1(InMaxValue);
1518 Объявляет — VectorRegister4Float VecOrig;
1519 Объявляет — VectorRegister4Float VecNew;
1520 Объявляет — bool OutClipped = false;
1521 Если (GetIsInterleaved())
1523   Цикл — for (int32 n = 0; n < NumValidFrames * NumValidChannels; n += 4)
1525     Записывает в VecOrig значение VectorLoadAligned(&MyData[0][n])
1526     Записывает в VecNew значение VectorMin(VectorMax(VecOrig, VecLow), VecHigh)
1527     Записывает в VecOrig значение VectorSubtract(VecOrig, VecNew)
1528     Если (VectorMaskBits(VectorCompareNE(VecOrig, GlobalVectorConstants::FloatZero)))
1530       Записывает в OutClipped значение true
1532     Вызывает VectorStoreAligned(VecNew, &MyData[0][n])
1534   Цикл — for (int32 n = NumValidFrames - (NumValidFrames % 4); n < NumValidFrames; ++n)
1536     Если (MyData[0][n] < InMinValue)
1538       Записывает в MyData[0][n] значение InMinValue
1539       Записывает в OutClipped значение true
1541     Иначе
1541       Если (MyData[0][n] > InMaxValue)
1543         Записывает в MyData[0][n] значение InMaxValue
1544         Записывает в OutClipped значение true
1548 Иначе
1550   Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
1552     Объявляет — float* OutChannel = MyData[ch];
1553     Цикл — for (int32 n = 0; n < NumValidFrames; n += 4)
1555       Записывает в VecOrig значение VectorLoadAligned(&OutChannel[n])
1556       Записывает в VecNew значение VectorMin(VectorMax(VecOrig, VecLow), VecHigh)
1557       Записывает в VecOrig значение VectorSubtract(VecOrig, VecNew)
1558       Если (VectorMaskBits(VectorCompareNE(VecOrig, GlobalVectorConstants::FloatZero)))
1560         Записывает в OutClipped значение true
1562       Вызывает VectorStoreAligned(VecNew, &OutChannel[n])
1564     Цикл — for (int32 n = NumValidFrames - (NumValidFrames % 4); n < NumValidFrames; ++n)
1566       Если (OutChannel[n] < InMinValue)
1568         Записывает в OutChannel[n] значение InMinValue
1569         Записывает в OutClipped значение true
1571       Иначе
1571         Если (OutChannel[n] > InMaxValue)
1573           Записывает в OutChannel[n] значение InMaxValue
1574           Записывает в OutClipped значение true
1579 Возвращает OutClipped
```

<a id="sym-656007"></a>

## TAudioBuffer::_ScaleSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1583 · function

```
void TAudioBuffer::_ScaleSIMD(float InFactor)
```

AST · строки 1583–1598

```
1585 Объявляет — VectorRegister4Float factorVec = VectorSetFloat1(InFactor);
1586 Цикл — for (int32 ch = 0; ch < NumValidChannels; ++ch)
1588   Объявляет — float* OutChannel = MyData[ch];
1589   Цикл — for (int32 n = 0; n < NumValidFrames; n += 4)
1591     Вызывает VectorStoreAligned(VectorMultiply(VectorLoadAligned(&OutChannel[n]), factorVec), &OutChannel[n])
1593   Цикл — for (int32 n = NumValidFrames - (NumValidFrames % 4); n < NumValidFrames; ++n)
1595     Обновляет OutChannel[n] операцией *= с InFactor
```

<a id="sym-656008"></a>

## TAudioBuffer::_CopySIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1601 · function

```
void TAudioBuffer::_CopySIMD(const TAudioBuffer<float> & Other,float InGain,float InMin,float InMax)
```

AST · строки 1601–1644

```
1603 Вызывает check(GetIsInterleaved() == Other.GetIsInterleaved())
1605 Объявляет — int32 InNumChannels = GetNumValidChannels();
1606 Объявляет — int32 InNumFrames = GetNumValidFrames();
1607 Объявляет — VectorRegister4Float InGainVec = VectorSetFloat1(InGain);
1608 Объявляет — VectorRegister4Float InMinVec = VectorSetFloat1(InMin);
1609 Объявляет — VectorRegister4Float InMaxVec = VectorSetFloat1(InMax);
1611 Объявляет — bool DeleteBuffers = (GetCleanupMode() == EAudioBufferCleanupMode::Delete && Other.GetCleanupMode() == EAudioBufferCleanupMode::Delete);
1612 Если ((InNumChannels == 1) || GetIsInterleaved() || DeleteBuffers)
1614   Объявляет — const float* in = Other.GetValidChannelData(0);
1615   Объявляет — float* out = MyData[0];
1616   Объявляет — int32 TotalFrames = InNumFrames * InNumChannels;
1617   Цикл — for (int32 frame = 0; frame < TotalFrames; ++frame)
1619     Вызывает VectorStoreAligned(VectorMin(VectorMax(VectorMultiply(VectorLoadAligned(&in[frame]), InGainVec), InMinVec), InMaxVec), &out[frame])
1621   Цикл — for (int32 frame = TotalFrames - (TotalFrames % 4); frame < TotalFrames; ++frame)
1623     Объявляет — float val = InGain * in[frame];
1624     Записывает в out[frame] значение (val > InMax) ? InMax : ((val < InMin) ? InMin : val)
1627 Иначе
1629   Цикл — for (int32 channel = 0; channel < InNumChannels; ++channel)
1631     Объявляет — const float* in = Other.GetValidChannelData(channel);
1632     Объявляет — float* out = MyData[channel];
1633     Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame)
1635       Вызывает VectorStoreAligned(VectorMin(VectorMax(VectorMultiply(VectorLoadAligned(&in[frame]), InGainVec), InMinVec), InMaxVec), &out[frame])
1637     Цикл — for (int32 frame = InNumFrames - (InNumFrames % 4); frame < InNumFrames; ++frame)
1639       Объявляет — float val = InGain * in[frame];
1640       Записывает в out[frame] значение (val > InMax) ? InMax : ((val < InMin) ? InMin : val)
```

<a id="sym-656009"></a>

## TAudioBuffer::_AccumulateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1647 · function

```
void TAudioBuffer::_AccumulateSIMD(float ** InputData,int32 InNumChannels,int32 InNumFrames)
```

AST · строки 1647–1667

```
1652 Записывает в InNumFrames значение InNumFrames >> 2
1653 Цикл — for (int32 ich = 0; ich < InNumChannels; ++ich)
1655   Объявляет — float* in = InputData[ich];
1656   Объявляет — float* out = GetValidChannelData(ich);
1657   Цикл — for (int32 frame = 0; frame < InNumFrames; ++frame)
1659     Объявляет — VectorRegister4Float inSamples = VectorLoadAligned(in);
1660     Объявляет — VectorRegister4Float outSamples = VectorLoadAligned(out);
1661     Записывает в outSamples значение VectorAdd(inSamples, outSamples)
1662     Вызывает VectorStoreAligned(outSamples, out)
1663     Обновляет in операцией += с 4
1664     Обновляет out операцией += с 4
```

<a id="sym-656010"></a>

## TAudioBuffer::_MultiplyAccumulateSIMD

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBuffer.h, строка 1670 · function

```
void TAudioBuffer::_MultiplyAccumulateSIMD(const TAudioBuffer<float> & Other,float InGain,float InGainDelta)
```

AST · строки 1670–1695

```
1672 Вызывает check(!GetIsInterleaved() && !Other.GetIsInterleaved())
1674 Объявляет — int32 InNumChannels = GetNumValidChannels();
1675 Объявляет — int32 InNumFrames = GetNumValidFrames();
1677 Объявляет — VectorRegister4Float InGainMultVec = MakeVectorRegisterFloat(1.0f, 2.0f, 3.0f, 4.0f);
1678 Объявляет — VectorRegister4Float InGainDeltaVec = VectorSetFloat1(InGainDelta);
1679 Объявляет — VectorRegister4Float InGainOriginalVec = VectorSetFloat1(InGain);
1681 Цикл — for (int32 ch = 0; ch < InNumChannels; ++ch)
1683   Объявляет — const float* in = Other.GetValidChannelData(ch);
1684   Объявляет — float* out = GetValidChannelData(ch);
1685   Цикл — for (int32 frame = 0; frame < InNumFrames; frame += 4)
1687     Объявляет — VectorRegister4Float GainsVec = VectorAdd(VectorMultiply(InGainDeltaVec, VectorAdd(VectorSetFloat1((float)frame), InGainMultVec)), InGainOriginalVec);
1688     Вызывает VectorStoreAligned(VectorAdd(VectorMultiply(VectorLoadAligned(&in[frame]), GainsVec), VectorLoadAligned(&out[frame])), &out[frame])
1690   Цикл — for (int32 frame = InNumFrames - (InNumFrames % 4); frame < InNumFrames; ++frame)
1692     Обновляет out[frame] операцией += с in[frame] * (InGain + InGainDelta * frame)
```

<a id="sym-656011"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioBufferConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656012"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 22 · prototype

```
UE_API FAudioBufferConfig::FAudioBufferConfig()
```

[Разбор связанной реализации](symbols-0656.md#sym-655269)

<a id="sym-656013"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 23 · prototype

```
UE_API FAudioBufferConfig::FAudioBufferConfig(int32 InNumChannels,int32 InNumFrames,float InSampleRate=0.0f,bool InInterleaved=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655270)

<a id="sym-656014"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 24 · prototype

```
UE_API FAudioBufferConfig::FAudioBufferConfig(EAudioBufferChannelLayout InChannelLayout,int32 InNumFrames,float InSampleRate=0.0f,bool InInterleaved=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655271)

<a id="sym-656015"></a>

## FAudioBufferConfig::FAudioBufferConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 25 · prototype

```
UE_API FAudioBufferConfig::FAudioBufferConfig(EAudioBufferChannelLayout InChannelLayout,int32 InNumChannels,int32 InNumFrames,float InSampleRate=0.0f,bool InInterleaved=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655272)

<a id="sym-656016"></a>

## FAudioBufferConfig::GetNumTotalSamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 27 · prototype

```
UE_API int32 FAudioBufferConfig::GetNumTotalSamples() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655273)

<a id="sym-656017"></a>

## FAudioBufferConfig::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 28 · prototype

```
UE_API float FAudioBufferConfig::GetSampleRate() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655274)

<a id="sym-656018"></a>

## FAudioBufferConfig::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 29 · prototype

```
UE_API void FAudioBufferConfig::SetSampleRate(float InSamplesPerSecond)
```

[Разбор связанной реализации](symbols-0656.md#sym-655275)

<a id="sym-656019"></a>

## FAudioBufferConfig::GetNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 31 · function

```
int32 FAudioBufferConfig::GetNumChannels() const
```

AST · строки 31–31

```
31 Возвращает NumChannels
```

<a id="sym-656020"></a>

## FAudioBufferConfig::SetNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 32 · prototype

```
UE_API void FAudioBufferConfig::SetNumChannels(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0656.md#sym-655276)

<a id="sym-656021"></a>

## FAudioBufferConfig::GetNumFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 34 · function

```
int32 FAudioBufferConfig::GetNumFrames() const
```

AST · строки 34–34

```
34 Возвращает NumFrames
```

<a id="sym-656022"></a>

## FAudioBufferConfig::SetNumFrames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 35 · prototype

```
UE_API void FAudioBufferConfig::SetNumFrames(int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655277)

<a id="sym-656023"></a>

## FAudioBufferConfig::GetInterleavedConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 37 · prototype

```
UE_API FAudioBufferConfig FAudioBufferConfig::GetInterleavedConfig() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655278)

<a id="sym-656024"></a>

## FAudioBufferConfig::GetDeinterleavedConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 39 · prototype

```
UE_API FAudioBufferConfig FAudioBufferConfig::GetDeinterleavedConfig() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655279)

<a id="sym-656025"></a>

## FAudioBufferConfig::GetIsInterleaved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 41 · function

```
bool FAudioBufferConfig::GetIsInterleaved() const
```

AST · строки 41–41

```
41 Возвращает Interleaved
```

<a id="sym-656026"></a>

## FAudioBufferConfig::GetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 43 · function

```
EAudioBufferChannelLayout FAudioBufferConfig::GetChannelLayout() const
```

AST · строки 43–43

```
43 Возвращает ChannelLayout
```

<a id="sym-656027"></a>

## FAudioBufferConfig::SetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 44 · prototype

```
UE_API void FAudioBufferConfig::SetChannelLayout(EAudioBufferChannelLayout InChannelLayout)
```

[Разбор связанной реализации](symbols-0656.md#sym-655280)

<a id="sym-656028"></a>

## FAudioBufferConfig::GetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 46 · function

```
uint32 FAudioBufferConfig::GetChannelMask() const
```

AST · строки 46–46

```
46 Возвращает ChannelMask
```

<a id="sym-656029"></a>

## FAudioBufferConfig::SetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 47 · prototype

```
UE_API void FAudioBufferConfig::SetChannelMask(uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-0656.md#sym-655281)

<a id="sym-656030"></a>

## FAudioBufferConfig::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConfig.h, строка 49 · prototype

```
UE_API bool FAudioBufferConfig::operator ==(const FAudioBufferConfig &) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655282)

<a id="sym-656031"></a>

## HarmonixDsp::FAudioBuffer::GetNumChannelsInChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConstants.h, строка 101 · function

```
int32 HarmonixDsp::FAudioBuffer::GetNumChannelsInChannelLayout(EAudioBufferChannelLayout ChannelLayout)
```

AST · строки 101–117

```
103 Выбор ветви — switch (ChannelLayout)
105   Ветка EAudioBufferChannelLayout::Raw
105     Возвращает kMaxChannelsInAudioBuffer
106   Ветка EAudioBufferChannelLayout::Mono
106     Возвращает 1
107   Ветка EAudioBufferChannelLayout::Stereo
107     Возвращает 2
108   Ветка EAudioBufferChannelLayout::StereoPointOne
108     Возвращает 3
109   Ветка EAudioBufferChannelLayout::Quad
109     Возвращает 6
110   Ветка EAudioBufferChannelLayout::QuadPointOne
110     Возвращает 6
111   Ветка EAudioBufferChannelLayout::Five
111     Возвращает 6
112   Ветка EAudioBufferChannelLayout::FivePointOne
112     Возвращает 6
113   Ветка EAudioBufferChannelLayout::SevenPointOne
113     Возвращает 8
114   Ветка EAudioBufferChannelLayout::AmbisonicOrderOne
114     Возвращает 4
115   Ветка default
115     Возвращает 0
```

<a id="sym-656032"></a>

## HarmonixDsp::FAudioBuffer::GetDefaultChannelLayoutForChannelCount

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConstants.h, строка 119 · function

```
EAudioBufferChannelLayout HarmonixDsp::FAudioBuffer::GetDefaultChannelLayoutForChannelCount(uint32 ChannelCount)
```

AST · строки 119–134

```
121 Выбор ветви — switch (ChannelCount)
123   Ветка 0
123     Возвращает EAudioBufferChannelLayout::UnsupportedFormat
124   Ветка 1
124     Возвращает EAudioBufferChannelLayout::Mono
125   Ветка 2
125     Возвращает EAudioBufferChannelLayout::Stereo
126   Ветка 3
126     Возвращает EAudioBufferChannelLayout::StereoPointOne
127   Ветка 4
127     Возвращает EAudioBufferChannelLayout::Quad
128   Ветка 5
128     Возвращает EAudioBufferChannelLayout::Five
129   Ветка 6
129     Возвращает EAudioBufferChannelLayout::FivePointOne
130   Ветка 7
130     Возвращает EAudioBufferChannelLayout::UnsupportedFormat
131   Ветка 8
131     Возвращает EAudioBufferChannelLayout::SevenPointOne
132   Ветка default
132     Возвращает EAudioBufferChannelLayout::UnsupportedFormat
```

<a id="sym-656033"></a>

## HarmonixDsp::FAudioBuffer::GetChannelMaskForNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioBufferConstants.h, строка 136 · function

```
ESpeakerMask::Type HarmonixDsp::FAudioBuffer::GetChannelMaskForNumChannels(uint32 NumChannels)
```

Границы Ctags · строки 136–152

```
138 Выбор ветви — switch (NumChannels)
140   Ветка 1
140     Возвращает ESpeakerMask::UnspecifiedMono
141   Ветка 2
141     Возвращает ESpeakerMask::Stereo
142   Ветка 3
142     Возвращает ESpeakerMask::FiveDotZero
143   Ветка 6
143     Возвращает ESpeakerMask::FiveDotOne
144   Ветка 8
144     Возвращает ESpeakerMask::SevenDotOne
145   Ветка 4
146     Возвращает ESpeakerMask::AmbisonicAssigned
150 Вызывает checkNoEntry()
151 Возвращает ESpeakerMask::AllSpeakers
```

<a id="sym-656034"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixAudioDataRenderer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656035"></a>

## IAudioDataRenderer::~IAudioDataRenderer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 33 · prototype

```
IAudioDataRenderer::~IAudioDataRenderer()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656036"></a>

## IAudioDataRenderer::SetAudioData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 36 · function

```
void IAudioDataRenderer::SetAudioData(TSharedRef<FSoundWaveProxy> SoundWaveProxy,const FSettings & InSettings)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-656037"></a>

## IAudioDataRenderer::GetAudioData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 39 · function

```
const TSharedPtr<FSoundWaveProxy> IAudioDataRenderer::GetAudioData() const
```

AST · строки 39–39

```
39 Возвращает {}
```

<a id="sym-656038"></a>

## IAudioDataRenderer::SetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 41 · prototype

```
void IAudioDataRenderer::SetSoundWaveData(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655331)

<a id="sym-656039"></a>

## IAudioDataRenderer::GetSoundWaveData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 42 · prototype

```
TSharedPtr<const FSoundWaveData> IAudioDataRenderer::GetSoundWaveData() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655332)

<a id="sym-656040"></a>

## IAudioDataRenderer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 44 · prototype

```
void IAudioDataRenderer::Reset()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656041"></a>

## IAudioDataRenderer::MigrateToSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 47 · prototype

```
void IAudioDataRenderer::MigrateToSampler(const FFusionSampler * InSampler)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656042"></a>

## IAudioDataRenderer::SetFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 49 · prototype

```
void IAudioDataRenderer::SetFrame(uint32 InFrameNum)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656043"></a>

## IAudioDataRenderer::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 51 · prototype

```
double IAudioDataRenderer::Render(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InResampleInc,double InPitchShift,double InSpeed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & InGain)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656044"></a>

## IAudioDataRenderer::RenderUnshifted

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 54 · prototype

```
double IAudioDataRenderer::RenderUnshifted(TAudioBuffer<float> & OutBuffer,double InPos,int32 InMaxFrame,double InInc,const FGainMatrix & InGain)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656045"></a>

## IAudioDataRenderer::CalculateLerpData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioDataRenderer.h, строка 71 · prototype

```
double IAudioDataRenderer::CalculateLerpData(FLerpData * LerpArray,int32 InNumPoints,uint32 InNumOutFrames,double InPos,int32 InMaxFrame,double Inc) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655333)

<a id="sym-656046"></a>

## HarmonixDsp::Log10

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 34 · function

```
float HarmonixDsp::Log10(float Value)
```

Возвращает результат FMath::LogX с аргументами 10.0f, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FMath::LogX(10.0f, Value)
```

<a id="sym-656047"></a>

## HarmonixDsp::Log10

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 39 · function

```
double HarmonixDsp::Log10(double Value)
```

Возвращает результат FMath::LogX с аргументами 10.0, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMath::LogX(10.0, Value)
```

<a id="sym-656048"></a>

## HarmonixDsp::ClampDB

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 44 · function

```
float HarmonixDsp::ClampDB(float dB)
```

Возвращает результат FMath::Clamp с аргументами dB, kDbSilence, kDbMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FMath::Clamp(dB, kDbSilence, kDbMax)
```

<a id="sym-656049"></a>

## HarmonixDsp::DBToLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 49 · function

```
float HarmonixDsp::DBToLinear(float dB)
```

Возвращает результат FMath::Pow с аргументами 10.0f, dB / 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FMath::Pow(10.0f, dB / 20.0f)
```

<a id="sym-656050"></a>

## HarmonixDsp::DBToMidiLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 54 · function

```
int8 HarmonixDsp::DBToMidiLinear(float dB)
```

AST · строки 54–58

```
56 Объявляет — const float Max = static_cast<float>(MAX_int8);
57 Возвращает (int8)(FMath::Pow(10.0f, dB / 40.0f) * Max)
```

<a id="sym-656051"></a>

## HarmonixDsp::LinearToDB

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 60 · function

```
float HarmonixDsp::LinearToDB(float Gain)
```

AST · строки 60–68

```
62 Если (Gain == 0.0f)
64   Возвращает kDbSilence
67 Возвращает 20.0f * Log10(Gain)
```

<a id="sym-656052"></a>

## HarmonixDsp::MidiLinearToDB

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 70 · function

```
float HarmonixDsp::MidiLinearToDB(int8 Level)
```

AST · строки 70–78

```
72 Если (Level == 0)
74   Возвращает kDbSilence
76 Объявляет — const float Max = static_cast<float>(MAX_int8);
77 Возвращает 40.0f * Log10((float)Level / Max)
```

<a id="sym-656053"></a>

## HarmonixDsp::Midi14BitLinearToDB

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 80 · function

```
float HarmonixDsp::Midi14BitLinearToDB(int32 Level)
```

AST · строки 80–88

```
82 Если (Level == 0)
84   Возвращает kDbSilence
86 Объявляет — const float Max = static_cast<float>(MAX_int16 / 2);
87 Возвращает 40.0f * Log10((float)Level / Max)
```

<a id="sym-656054"></a>

## HarmonixDsp::dBFS

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 91 · function

```
float HarmonixDsp::dBFS(float Linear)
```

AST · строки 91–106

```
93 Если (Linear == 0.0f)
95   Возвращает kDbMin
98 Объявляет — float dB = 20.0f * Log10(Linear);
100 Если (dB < kDbMin)
102   Записывает в dB значение kDbMin
105 Возвращает dB
```

<a id="sym-656055"></a>

## HarmonixDsp::FRandSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 109 · function

```
float HarmonixDsp::FRandSample()
```

AST · строки 109–115

```
111 Объявляет — float X = FMath::FRand();
112 Записывает в X значение 2.0f * X - 1.0f
113 Вызывает checkSlow(-1.0f <= X && X <= 1.0f)
114 Возвращает X
```

<a id="sym-656056"></a>

## HarmonixDsp::PanToGainsConstantPower

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 117 · function

```
void HarmonixDsp::PanToGainsConstantPower(float Pan,float & OutLeftGain,float & OutRightGain)
```

AST · строки 117–131

```
119 Объявляет — float NormalizedPan = (Pan + 1.0f) / 2.0f;
120 Обновляет NormalizedPan операцией *= с UE_HALF_PI
121 Записывает в OutLeftGain значение FMath::Cos(NormalizedPan)
122 Записывает в OutRightGain значение FMath::Sin(NormalizedPan)
123 Если (FMath::IsNearlyZero(OutLeftGain, kTinyGain))
125   Записывает в OutLeftGain значение 0.0f
127 Если (FMath::IsNearlyZero(OutRightGain, kTinyGain))
129   Записывает в OutRightGain значение 0.0f
```

<a id="sym-656057"></a>

## HarmonixDsp::MapLinearToDecibelRange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/AudioUtility.h, строка 133 · prototype

```
float HarmonixDsp::MapLinearToDecibelRange(float ValueLinear,float MaxDecibels,float RangeDecibels)
```

[Разбор связанной реализации](symbols-0656.md#sym-655334)

<a id="sym-656058"></a>

## FTypedParameter::FTypedParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 55 · function

```
FTypedParameter::FTypedParameter()
```

AST · строки 55–55

```
55 Инициализирует — : Value(FVariant(int(0)))
55 Пустое тело функции.
```

<a id="sym-656059"></a>

## FTypedParameter::FTypedParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 58 · function

```
FTypedParameter::FTypedParameter(T InValue)
```

AST · строки 58–62

```
60 Операция — static_assert(FromVariantType(TVariantTraits<T>::GetType()) != EParameterType::Invalid);
61 Записывает в Value значение FVariant(InValue)
```

<a id="sym-656060"></a>

## FTypedParameter::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 71 · function

```
T FTypedParameter::GetValue() const
```

AST · строки 71–76

```
73 Вызывает check(GetType() != EParameterType::Invalid)
74 Вызывает check(GetType() != EParameterType::Num)
75 Возвращает Value.GetValue<T>()
```

<a id="sym-656061"></a>

## FTypedParameter::SetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 87 · function

```
void FTypedParameter::SetValue(T InValue)
```

AST · строки 87–93

```
89 Операция — static_assert(FromVariantType(TVariantTraits<T>::GetType()) != EParameterType::Invalid);
90 Объявляет — EParameterType NewType = FromVariantType(TVariantTraits<T>::GetType());
91 Вызывает check(NewType != EParameterType::Invalid)
92 Записывает в Value значение InValue
```

<a id="sym-656062"></a>

## FTypedParameter::IsType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 101 · function

```
bool FTypedParameter::IsType() const
```

AST · строки 101–105

```
103 Объявляет — EParameterType Type = FromVariantType(TVariantTraits<T>::GetType());
104 Возвращает GetType() == Type
```

<a id="sym-656063"></a>

## FTypedParameter::IsType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 112 · function

```
bool FTypedParameter::IsType(EParameterType InType) const
```

AST · строки 112–115

```
114 Возвращает GetType() == InType
```

<a id="sym-656064"></a>

## FTypedParameter::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 118 · function

```
void FTypedParameter::SetType()
```

AST · строки 118–122

```
120 Объявляет — EParameterType Type = FromVariantType(TVariantTraits<T>::GetType());
121 Вызывает SetType(Type)
```

<a id="sym-656065"></a>

## FTypedParameter::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 131 · prototype

```
UE_API void FTypedParameter::SetType(EParameterType Type)
```

[Разбор связанной реализации](symbols-0656.md#sym-655337)

Комментарий исходника

```
Set the type this Parameter represents
will reset the value to the default for the type
only if the type is different

@param Type - the new type
```

<a id="sym-656066"></a>

## FTypedParameter::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 136 · prototype

```
UE_API EParameterType FTypedParameter::GetType() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655336)

Комментарий исходника

```
Gets the type this parameter represents
```

<a id="sym-656067"></a>

## FTypedParameter::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 139 · prototype

```
UE_API bool FTypedParameter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0656.md#sym-655335)

Комментарий исходника

```
custom struct serialization
```

<a id="sym-656068"></a>

## FTypedParameter::FindMappedValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 142 · function

```
bool FTypedParameter::FindMappedValue(const TMap<FName,FTypedParameter> & ParameterMap,FName Name,T & OutValue)
```

AST · строки 142–153

```
144 Если (const FTypedParameter* Parameter = ParameterMap.Find(Name))
146   Если (Parameter->IsType<T>())
148     Записывает в OutValue значение Parameter->GetValue<T>()
149     Возвращает true
152 Возвращает false
```

<a id="sym-656069"></a>

## FTypedParameter::FromVariantType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Containers/TypedParameter.h, строка 157 · function

```
EParameterType FTypedParameter::FromVariantType(EVariantTypes VariantType)
```

AST · строки 157–176

```
159 Выбор ветви — switch (VariantType)
161   Ветка EVariantTypes::Bool
161     Возвращает EParameterType::Bool
162   Ветка EVariantTypes::Double
162     Возвращает EParameterType::Double
163   Ветка EVariantTypes::Float
163     Возвращает EParameterType::Float
164   Ветка EVariantTypes::Int8
164     Возвращает EParameterType::Int8
165   Ветка EVariantTypes::Int16
165     Возвращает EParameterType::Int16
166   Ветка EVariantTypes::Int32
166     Возвращает EParameterType::Int32
167   Ветка EVariantTypes::Int64
167     Возвращает EParameterType::Int64
168   Ветка EVariantTypes::Name
168     Возвращает EParameterType::Name
169   Ветка EVariantTypes::String
169     Возвращает EParameterType::String
170   Ветка EVariantTypes::UInt8
170     Возвращает EParameterType::UInt8
171   Ветка EVariantTypes::UInt16
171     Возвращает EParameterType::UInt16
172   Ветка EVariantTypes::UInt32
172     Возвращает EParameterType::UInt32
173   Ветка EVariantTypes::UInt64
173     Возвращает EParameterType::UInt64
174   Ветка default
174     Возвращает EParameterType::Invalid
```

<a id="sym-656070"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::FBiquadFilterCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 37 · function

```
Harmonix::Dsp::Effects::FBiquadFilterCoefs::FBiquadFilterCoefs(float B0Gain=1.0f)
```

AST · строки 37–44

```
38 Инициализирует — : B0(B0Gain) , B1(0.0f) , B2(0.0f) , A1(0.0f) , A2(0.0f) , SR(1.0f)
44 Пустое тело функции.
```

<a id="sym-656071"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::FBiquadFilterCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 46 · function

```
Harmonix::Dsp::Effects::FBiquadFilterCoefs::FBiquadFilterCoefs(const FBiquadFilterSettings & InSettings,float Fs)
```

AST · строки 46–50

```
48 Записывает в SR значение Fs
49 Вызывает MakeFromSettings(InSettings)
```

<a id="sym-656072"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetMagnitudeResponse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 52 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetMagnitudeResponse(float const * InFrequencies,int32 InNumFreq,float * OutResopnse)
```

[Разбор связанной реализации](symbols-0656.md#sym-655343)

<a id="sym-656073"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 53 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings(const FBiquadFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655344)

<a id="sym-656074"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 54 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeFromSettings(const FBiquadFilterSettings & InSettings,float Fs)
```

AST · строки 54–58

```
56 Записывает в SR значение Fs
57 Вызывает MakeFromSettings(InSettings)
```

<a id="sym-656075"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::Flatten

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 60 · function

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::Flatten()
```

AST · строки 60–67

```
62 Записывает в B0 значение 1
63 Записывает в B1 значение 0
64 Записывает в B2 значение 0
65 Записывает в A1 значение 0
66 Записывает в A2 значение 0
```

<a id="sym-656076"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsNoop

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 69 · function

```
bool Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsNoop() const
```

AST · строки 69–72

```
71 Возвращает B0 == 1 && B1 == 0 && B2 == 0 && A1 == 0 && A2 == 0
```

<a id="sym-656077"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 74 · function

```
bool Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator ==(const FBiquadFilterCoefs & Other) const
```

AST · строки 74–82

```
76 Возвращает (B0 == Other.B0) && (B1 == Other.B1) && (B2 == Other.B2) && (A1 == Other.A1) && (A2 == Other.A2) && (SR == Other.SR)
```

<a id="sym-656078"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 84 · function

```
bool Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator !=(const FBiquadFilterCoefs & Other) const
```

AST · строки 84–87

```
86 Возвращает !(operator==(Other))
```

<a id="sym-656079"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator +

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 89 · function

```
FBiquadFilterCoefs Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator +(const FBiquadFilterCoefs & Other) const
```

AST · строки 89–98

```
91 Объявляет — FBiquadFilterCoefs Result;
92 Записывает в Result.B0 значение B0 + Other.B0
93 Записывает в Result.B1 значение B1 + Other.B1
94 Записывает в Result.B2 значение B2 + Other.B2
95 Записывает в Result.A1 значение A1 + Other.A1
96 Записывает в Result.A2 значение A2 + Other.A2
97 Возвращает Result
```

<a id="sym-656080"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator -

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 100 · function

```
FBiquadFilterCoefs Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator -(const FBiquadFilterCoefs & Other) const
```

AST · строки 100–109

```
102 Объявляет — FBiquadFilterCoefs Result;
103 Записывает в Result.B0 значение B0 - Other.B0
104 Записывает в Result.B1 значение B1 - Other.B1
105 Записывает в Result.B2 значение B2 - Other.B2
106 Записывает в Result.A1 значение A1 - Other.A1
107 Записывает в Result.A2 значение A2 - Other.A2
108 Возвращает Result
```

<a id="sym-656081"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 111 · function

```
FBiquadFilterCoefs Harmonix::Dsp::Effects::FBiquadFilterCoefs::operator *(double Scale) const
```

AST · строки 111–120

```
113 Объявляет — FBiquadFilterCoefs Result;
114 Записывает в Result.B0 значение B0 * Scale
115 Записывает в Result.B1 значение B1 * Scale
116 Записывает в Result.B2 значение B2 * Scale
117 Записывает в Result.A1 значение A1 * Scale
118 Записывает в Result.A2 значение A2 * Scale
119 Возвращает Result
```

<a id="sym-656082"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsStable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 123 · prototype

```
bool Harmonix::Dsp::Effects::FBiquadFilterCoefs::IsStable() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655345)

<a id="sym-656083"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetPoles

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 137 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::GetPoles(TComplex<double> & OutP1,TComplex<double> & OutP2) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655346)

<a id="sym-656084"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 139 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowPassCoefs(float F0,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655347)

<a id="sym-656085"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 140 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighPassCoefs(float F0,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655348)

<a id="sym-656086"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeBandPassCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 141 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeBandPassCoefs(float F0,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655349)

<a id="sym-656087"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakePeakingCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 142 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakePeakingCoefs(float F0,float dbGain,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655350)

<a id="sym-656088"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowShelfCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 143 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeLowShelfCoefs(float F0,float dbGain,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655351)

<a id="sym-656089"></a>

## Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighShelfCoefs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 144 · prototype

```
void Harmonix::Dsp::Effects::FBiquadFilterCoefs::MakeHighShelfCoefs(float F0,float dbGain,float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655352)

<a id="sym-656090"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::TBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 150 · function

```
Harmonix::Dsp::Effects::TBiquadFilter::TBiquadFilter()
```

Передаёт управление ResetState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает ResetState()
```

<a id="sym-656091"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::~TBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 151 · prototype

```
Harmonix::Dsp::Effects::TBiquadFilter::~TBiquadFilter()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656092"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::ResetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 153 · function

```
void Harmonix::Dsp::Effects::TBiquadFilter::ResetState()
```

AST · строки 153–157

```
155 Записывает в FF1 значение 0.0f
156 Записывает в FF2 значение 0.0f
```

<a id="sym-656093"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::Filter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 159 · function

```
float Harmonix::Dsp::Effects::TBiquadFilter::Filter(float In,const FBiquadFilterCoefs & InCoefs)
```

AST · строки 159–178

```
161 Объявляет — T FF0;
162 Объявляет — T Minus_A1 = -InCoefs.A1;
163 Объявляет — T Minus_A2 = -InCoefs.A2;
164 Объявляет — double Out;
166 Записывает в FF0 значение (T)In + Minus_A1 * FF1 + Minus_A2 * FF2
170 Записывает в Out значение InCoefs.B0 * FF0 + InCoefs.B1 * FF1 + InCoefs.B2 * FF2
174 Записывает в FF2 значение FF1
175 Записывает в FF1 значение FF0
177 Возвращает (float)Out
```

<a id="sym-656094"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 180 · function

```
void Harmonix::Dsp::Effects::TBiquadFilter::Process(float const * input,float * output,uint32 InNumSamples,const FBiquadFilterCoefs & InCoefs,double InGain=1.0)
```

AST · строки 180–216

```
185 Объявляет — T IncFF0;
186 Объявляет — T IncFF1 = FF1;
187 Объявляет — T IncFF2 = FF2;
189 Объявляет — double B0 = InCoefs.B0 * InGain;
190 Объявляет — double B1 = InCoefs.B1 * InGain;
191 Объявляет — double B2 = InCoefs.B2 * InGain;
192 Объявляет — T Minus_A1 = -InCoefs.A1;
193 Объявляет — T Minus_A2 = -InCoefs.A2;
194 Объявляет — double Out;
198 Цикл — for (uint32 n = 0; n < InNumSamples; ++n)
200   Записывает в IncFF0 значение (T)input[n] + Minus_A1 * IncFF1 + Minus_A2 * IncFF2
204   Записывает в Out значение B0 * IncFF0 + B1 * IncFF1 + B2 * IncFF2
208   Записывает в output[n] значение (float)Out
210   Записывает в IncFF2 значение IncFF1
211   Записывает в IncFF1 значение IncFF0
214 Записывает в FF1 значение IncFF1
215 Записывает в FF2 значение IncFF2
```

<a id="sym-656095"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::ProcessTransposed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 218 · function

```
void Harmonix::Dsp::Effects::TBiquadFilter::ProcessTransposed(float const * input,float * output,uint32 InNumSamples,const FBiquadFilterCoefs & InCoefs,double InGain=1.0)
```

AST · строки 218–251

```
224 Объявляет — T In;
225 Объявляет — T Out;
226 Объявляет — T d1 = FF1;
227 Объявляет — T d2 = FF2;
228 Объявляет — double B0 = InCoefs.B0 * InGain;
229 Объявляет — double B1 = InCoefs.B1 * InGain;
230 Объявляет — double B2 = InCoefs.B2 * InGain;
231 Объявляет — T minus_A1 = -InCoefs.A1;
232 Объявляет — T minus_A2 = -InCoefs.A2;
239 Цикл — for (uint32 n = 0; n < InNumSamples; ++n)
241   Записывает в In значение (T)input[n]
242   Записывает в Out значение In * B0 + d1
243   Записывает в d1 значение B1 * In + minus_A1 * Out + d2
244   Записывает в d2 значение B2 * In + minus_A2 * Out
246   Записывает в output[n] значение (float)Out
249 Записывает в FF1 значение d1
250 Записывает в FF2 значение d2
```

<a id="sym-656096"></a>

## Harmonix::Dsp::Effects::TBiquadFilter::ProcessInterleaved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 253 · function

```
void Harmonix::Dsp::Effects::TBiquadFilter::ProcessInterleaved(TDynamicStridePtr<float> & input,TDynamicStridePtr<float> & output,int32 InNumSamples,const FBiquadFilterCoefs & InCoefs,double InGain=1.0)
```

AST · строки 253–287

```
259 Объявляет — T IncFF0;
260 Объявляет — T IncFF1 = FF1;
261 Объявляет — T IncFF2 = FF2;
262 Объявляет — double B0 = InCoefs.B0 * InGain;
263 Объявляет — double B1 = InCoefs.B1 * InGain;
264 Объявляет — double B2 = InCoefs.B2 * InGain;
265 Объявляет — T minus_A1 = -InCoefs.A1;
266 Объявляет — T minus_A2 = -InCoefs.A2;
267 Объявляет — double Out;
269 Цикл — for (int32 n = 0; n < InNumSamples; ++n)
271   Записывает в IncFF0 значение (T)input[n] + minus_A1 * IncFF1 + minus_A2 * IncFF2
275   Записывает в Out значение B0 * IncFF0 + B1 * IncFF1 + B2 * IncFF2
279   Записывает в output[n] значение (float)Out
281   Записывает в IncFF2 значение IncFF1
282   Записывает в IncFF1 значение IncFF0
285 Записывает в FF1 значение IncFF1
286 Записывает в FF2 значение IncFF2
```

<a id="sym-656097"></a>

## Harmonix::Dsp::Effects::TMultipassBiquadFilter::TMultipassBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 310 · function

```
Harmonix::Dsp::Effects::TMultipassBiquadFilter::TMultipassBiquadFilter()
```

Передаёт управление ResetState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–310

```
310 Вызывает ResetState()
```

<a id="sym-656098"></a>

## Harmonix::Dsp::Effects::TMultipassBiquadFilter::~TMultipassBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 311 · prototype

```
Harmonix::Dsp::Effects::TMultipassBiquadFilter::~TMultipassBiquadFilter()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656099"></a>

## Harmonix::Dsp::Effects::TMultipassBiquadFilter::ResetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 313 · function

```
void Harmonix::Dsp::Effects::TMultipassBiquadFilter::ResetState()
```

AST · строки 313–316

```
315 Вызывает FMemory::Memset(&History[0], 0, sizeof(T) * Num * 2)
```

<a id="sym-656100"></a>

## Harmonix::Dsp::Effects::TMultipassBiquadFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 318 · function

```
void Harmonix::Dsp::Effects::TMultipassBiquadFilter::Process(float const * input,float * output,uint32 InNumSamples,const FBiquadFilterCoefs & InCoefs,double InGain=1.0,int32 InNumPasses=Num)
```

AST · строки 318–378

```
325 Объявляет — T ff0;
326 Объявляет — T ff1 = History[0];
327 Объявляет — T ff2 = History[1];
328 Объявляет — double B0 = InCoefs.B0 * InGain;
329 Объявляет — double B1 = InCoefs.B1 * InGain;
330 Объявляет — double B2 = InCoefs.B2 * InGain;
331 Объявляет — T minus_A1 = (T)-InCoefs.A1;
332 Объявляет — T minus_A2 = (T)-InCoefs.A2;
333 Объявляет — double Out;
335 Цикл — for (uint32 n = 0; n < InNumSamples; ++n)
337   Записывает в ff0 значение (T)input[n] + minus_A1 * ff1 + minus_A2 * ff2
341   Записывает в Out значение B0 * ff0 + B1 * ff1 + B2 * ff2
345   Записывает в output[n] значение (float)Out
347   Записывает в ff2 значение ff1
348   Записывает в ff1 значение ff0
351 Записывает в History[0] значение ff1
352 Записывает в History[1] значение ff2
354 Цикл — for (int32 i = 1; i < InNumPasses; ++i)
356   Записывает в ff1 значение History[2 * i]
357   Записывает в ff2 значение History[2 * i + 1]
359   Цикл — for (uint32 n = 0; n < InNumSamples; ++n)
361     Записывает в ff0 значение (T)output[n] + minus_A1 * ff1 + minus_A2 * ff2
365     Записывает в Out значение B0 * ff0 + B1 * ff1 + B2 * ff2
369     Записывает в output[n] значение (float)Out
371     Записывает в ff2 значение ff1
372     Записывает в ff1 значение ff0
375   Записывает в History[2 * i] значение ff1
376   Записывает в History[2 * i + 1] значение ff2
```

<a id="sym-656101"></a>

## Harmonix::Dsp::Effects::TMultipassBiquadFilter::ProcessInterleaved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 380 · function

```
void Harmonix::Dsp::Effects::TMultipassBiquadFilter::ProcessInterleaved(TDynamicStridePtr<float> & input,TDynamicStridePtr<float> & output,int32 InNumSamples,const FBiquadFilterCoefs & InCoefs,double InGain=1.0,int32 InNumPasses=Num)
```

AST · строки 380–440

```
387 Объявляет — T ff0;
388 Объявляет — T ff1 = History[0];
389 Объявляет — T ff2 = History[1];
390 Объявляет — double B0 = InCoefs.B0 * InGain;
391 Объявляет — double B1 = InCoefs.B1 * InGain;
392 Объявляет — double B2 = InCoefs.B2 * InGain;
393 Объявляет — T minus_A1 = -InCoefs.A1;
394 Объявляет — T minus_A2 = -InCoefs.A2;
395 Объявляет — double Out;
397 Цикл — for (int32 n = 0; n < InNumSamples; ++n)
399   Записывает в ff0 значение (T)input[n] + minus_A1 * ff1 + minus_A2 * ff2
403   Записывает в Out значение B0 * ff0 + B1 * ff1 + B2 * ff2
407   Записывает в output[n] значение (float)Out
409   Записывает в ff2 значение ff1
410   Записывает в ff1 значение ff0
413 Записывает в History[0] значение ff1
414 Записывает в History[1] значение ff2
416 Цикл — for (int32 i = 1; i < InNumPasses; ++i)
418   Записывает в ff1 значение History[2 * i]
419   Записывает в ff2 значение History[2 * i + 1]
421   Цикл — for (int32 n = 0; n < InNumSamples; ++n)
423     Записывает в ff0 значение (T)output[n] + minus_A1 * ff1 + minus_A2 * ff2
427     Записывает в Out значение B0 * ff0 + B1 * ff1 + B2 * ff2
431     Записывает в output[n] значение (float)Out
433     Записывает в ff2 значение ff1
434     Записывает в ff1 значение ff0
437   Записывает в History[2 * i] значение ff1
438   Записывает в History[2 * i + 1] значение ff2
```

<a id="sym-656102"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::TMultiChannelBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 453 · function

```
Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::TMultiChannelBiquadFilter()
```

AST · строки 453–457

```
455 Вызывает GainRamper.SnapTo(1.0f)
456 Вызывает Flatten(true)
```

<a id="sym-656103"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::~TMultiChannelBiquadFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 459 · prototype

```
Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::~TMultiChannelBiquadFilter()
```

Явное объявление · строки 459–459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656104"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 462 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::Prepare(float InSampleRate,float InRampTimeMs=-1.0f,float InRampCallsPerSec=-1.0f,bool InAdjustRampTimeByOctaves=false)
```

AST · строки 462–494

```
464 Записывает в IsFirstTimeThrough значение true
465 Записывает в SampleRate значение InSampleRate
466 Записывает в AdjustRampTimeByOctaves значение InAdjustRampTimeByOctaves
467 Записывает в RampTimePerOctave значение InRampTimeMs
468 Записывает в MaxFreq значение (SampleRate / 2.0f)
469 Обновляет MaxFreq операцией *= с 0.9f
471 Если (InRampCallsPerSec <= 0.0f)
472   Записывает в InRampCallsPerSec значение kDefaultRampsPerSec
475 Записывает в FramesPerRamp значение 1
476 Цикл с условием — while (FramesPerRamp < int32(SampleRate / InRampCallsPerSec) + 1)
478   Обновляет FramesPerRamp операцией <<= с 1
480 Обновляет FramesPerRamp операцией >>= с 1
482 Записывает в TrueRPS значение float(SampleRate / FramesPerRamp)
484 Если (InRampTimeMs <= 0.0f)
485   Записывает в InRampTimeMs значение kDefaultRampTimeMs
487 Вызывает FreqRamper.SetRampTimeMs(TrueRPS, InRampTimeMs)
488 Вызывает QRamper.SetRampTimeMs(TrueRPS, InRampTimeMs)
489 Вызывает GainRamper.SetRampTimeMs(TrueRPS, InRampTimeMs)
491 Вызывает SnapSettings()
493 Вызывает ApplySettingsFromRampers()
```

<a id="sym-656105"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ProcessInterleaved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 496 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ProcessInterleaved(float * input,float * output,int32 NumSamples,int32 NumChannels,int32 NumActiveChannels,float InGain=1.0f)
```

AST · строки 496–523

```
498 Вызывает check(NumSamples % FramesPerRamp == 0)
499 Вызывает check(FramesPerRamp <= NumSamples)
501 Если (IsFirstTimeThrough)
503   Вызывает SnapSettings()
504   Записывает в IsFirstTimeThrough значение false
507 Объявляет — int32 HopsThisPass = int32(NumSamples / FramesPerRamp);
509 Цикл — for (int32 i = 0; i < HopsThisPass; ++i)
511   Цикл — for (int32 j = 0; j < NumActiveChannels; ++j)
513     Объявляет — TDynamicStridePtr<float> inPtr(&input[j], NumChannels);
514     Объявляет — TDynamicStridePtr<float> outPtr(&output[j], NumChannels);
515     Вызывает FilterStates[j].ProcessInterleaved(inPtr, outPtr, FramesPerRamp, Coefs, GainRamper.GetCurrent() * InGain)
518   Обновляет input операцией += с NumChannels * FramesPerRamp
519   Обновляет output операцией += с NumChannels * FramesPerRamp
521   Вызывает RampSettings()
```

<a id="sym-656106"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ProcessInterleavedInPlace

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 525 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ProcessInterleavedInPlace(float * InOutData,int32 NumSamples,int32 NumChannels,int32 NumActiveChannels,float InGain=1.0f)
```

AST · строки 525–550

```
527 Вызывает check(NumSamples % FramesPerRamp == 0)
528 Вызывает check(FramesPerRamp <= NumSamples)
530 Если (IsFirstTimeThrough)
532   Вызывает SnapSettings()
533   Записывает в IsFirstTimeThrough значение false
536 Объявляет — int32 rampsThisPass = int32(NumSamples / FramesPerRamp);
538 Цикл — for (int32 i = 0; i < rampsThisPass; ++i)
540   Цикл — for (int32 j = 0; j < NumActiveChannels; ++j)
542     Объявляет — TDynamicStridePtr<float> inPtr(&InOutData[j], NumChannels);
543     Вызывает FilterStates[j].ProcessInterleaved(inPtr, inPtr, FramesPerRamp, Coefs, GainRamper.GetCurrent() * InGain)
546   Обновляет InOutData операцией += с NumChannels * FramesPerRamp
548   Вызывает RampSettings()
```

<a id="sym-656107"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SnapSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 552 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SnapSettings()
```

AST · строки 552–558

```
554 Вызывает FreqRamper.SnapToTarget()
555 Вызывает QRamper.SnapToTarget()
556 Вызывает GainRamper.SnapToTarget()
557 Вызывает ApplySettingsFromRampers()
```

<a id="sym-656108"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::Flatten

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 560 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::Flatten(bool Snap)
```

AST · строки 560–573

```
562 Вызывает FreqRamper.SetTarget(20.0f)
563 Вызывает QRamper.SetTarget(1.0f)
564 Вызывает GainRamper.SetTarget(1.0f)
565 Записывает в Settings.Type значение EBiquadFilterType::HighPass
567 Если (Snap)
569   Вызывает SnapSettings()
572 Вызывает UpdateCoefsFromSettings()
```

<a id="sym-656109"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ResetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 575 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ResetState()
```

AST · строки 575–582

```
577 Записывает в IsFirstTimeThrough значение true
578 Цикл — for (int32 i = 0; i < COUNT; ++i)
580   Вызывает FilterStates[i].ResetState()
```

<a id="sym-656110"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 584 · function

```
const FBiquadFilterSettings & Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetSettings() const
```

Границы Ctags · строки 584–584

```
584 Возвращает Settings
```

<a id="sym-656111"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetTargetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 586 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetTargetGain(float InGain,bool Snap)
```

AST · строки 586–605

```
588 Если (Snap)
590   Вызывает GainRamper.SnapTo(InGain)
591   Завершает вызов без значения
594 Если (InGain != GainRamper.GetTarget())
596   Записывает в Settings.DesignedDBGain значение HarmonixDsp::LinearToDB(InGain)
597   Если (AdjustRampTimeByOctaves)
599     Объявляет — float startingDb = HarmonixDsp::LinearToDB(GainRamper.GetCurrent());
600     Объявляет — float rampTime = FMath::Abs((startingDb - Settings.DesignedDBGain) / 6.0f);
601     Вызывает GainRamper.SetRampTimeMs(RampTimePerOctave * rampTime)
603   Вызывает GainRamper.SetTarget(InGain)
```

<a id="sym-656112"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetFreqTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 607 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetFreqTarget(float InTarget)
```

AST · строки 607–623

```
609 Записывает в InTarget значение FMath::Clamp(InTarget, kMinFreq, MaxFreq)
610 Если (InTarget != FreqRamper.GetTarget())
612   Если (AdjustRampTimeByOctaves)
614     Объявляет — float startFreq = FreqRamper.GetCurrent();
615     Если (startFreq != 0.0f && InTarget != 0.0f)
617       Объявляет — float octaves = FMath::Abs(FMath::Log2(InTarget / startFreq));
618       Вызывает FreqRamper.SetRampTimeMs(RampTimePerOctave * octaves)
621   Вызывает FreqRamper.SetTarget(InTarget)
```

<a id="sym-656113"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetQTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 625 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetQTarget(float InTarget)
```

AST · строки 625–640

```
627 Если (InTarget != QRamper.GetTarget())
629   Если (AdjustRampTimeByOctaves)
631     Объявляет — float startQ = QRamper.GetCurrent();
632     Если (startQ != 0.0f && InTarget != 0.0f)
634       Объявляет — float octaves = FMath::Abs(FMath::Log2(InTarget / startQ));
635       Вызывает QRamper.SetRampTimeMs(RampTimePerOctave * octaves)
638   Вызывает QRamper.SetTarget(InTarget)
```

<a id="sym-656114"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 642 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetEnabled(bool InEnabled)
```

Выполняет присваивание Settings.IsEnabled из InEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 642–642

```
642 Записывает в Settings.IsEnabled значение InEnabled
```

<a id="sym-656115"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 643 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetType(EBiquadFilterType InType)
```

Выполняет присваивание Settings.Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 643–643

```
643 Записывает в Settings.Type значение InType
```

<a id="sym-656116"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetGainTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 644 · function

```
float Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetGainTarget()
```

Возвращает результат GainRamper.GetTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает GainRamper.GetTarget()
```

<a id="sym-656117"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetFreqTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 645 · function

```
float Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetFreqTarget()
```

Возвращает результат FreqRamper.GetTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает FreqRamper.GetTarget()
```

<a id="sym-656118"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetQTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 646 · function

```
float Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetQTarget()
```

Возвращает результат QRamper.GetTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает QRamper.GetTarget()
```

<a id="sym-656119"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetIsEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 647 · function

```
bool Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetIsEnabled()
```

AST · строки 647–647

```
647 Возвращает Settings.IsEnabled
```

<a id="sym-656120"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 648 · function

```
EBiquadFilterType Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::GetType()
```

AST · строки 648–648

```
648 Возвращает Settings.Type
```

<a id="sym-656121"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::UpdateCoefsFromSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 651 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::UpdateCoefsFromSettings()
```

AST · строки 651–655

```
653 Объявляет — FBiquadFilterCoefs NewCoefs(Settings, SampleRate);
654 Записывает в Coefs значение NewCoefs
```

<a id="sym-656122"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetSettingsTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 657 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::SetSettingsTarget(const FBiquadFilterSettings & InTarget)
```

AST · строки 657–666

```
659 Вызывает FreqRamper.SetTarget(InTarget.Freq)
660 Вызывает QRamper.SetTarget(InTarget.Q)
661 Записывает в Settings.IsEnabled значение InTarget.IsEnabled
662 Записывает в Settings.Type значение InTarget.Type
663 Записывает в Settings.DesignedDBGain значение InTarget.DesignedDBGain
664 Записывает в Settings.Pad значение InTarget.Pad
665 Вызывает UpdateCoefsFromSettings()
```

<a id="sym-656123"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ApplySettingsFromRampers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 670 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::ApplySettingsFromRampers()
```

AST · строки 670–675

```
672 Записывает в Settings.Freq значение FreqRamper.GetCurrent()
673 Записывает в Settings.Q значение QRamper.GetCurrent()
674 Вызывает UpdateCoefsFromSettings()
```

<a id="sym-656124"></a>

## Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::RampSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/BiquadFilter.h, строка 677 · function

```
void Harmonix::Dsp::Effects::TMultiChannelBiquadFilter::RampSettings()
```

AST · строки 677–687

```
679 Объявляет — bool HasChanged = false;
680 Записывает в HasChanged значение FreqRamper.Ramp() || HasChanged
681 Записывает в HasChanged значение QRamper.Ramp() || HasChanged
682 Записывает в HasChanged значение GainRamper.Ramp() || HasChanged
683 Если (HasChanged)
685   Вызывает ApplySettingsFromRampers()
```

<a id="sym-656125"></a>

## Harmonix::Dsp::Effects::FDelay::FDelay

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 31 · prototype

```
Harmonix::Dsp::Effects::FDelay::FDelay()
```

[Разбор связанной реализации](symbols-0656.md#sym-655354)

<a id="sym-656126"></a>

## Harmonix::Dsp::Effects::FDelay::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 33 · prototype

```
void Harmonix::Dsp::Effects::FDelay::Prepare(float InSampleRate,uint32 InMaxChannels,float InMaxDelayTimeMs)
```

[Разбор связанной реализации](symbols-0656.md#sym-655356)

<a id="sym-656127"></a>

## Harmonix::Dsp::Effects::FDelay::Unprepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 35 · prototype

```
void Harmonix::Dsp::Effects::FDelay::Unprepare()
```

[Разбор связанной реализации](symbols-0656.md#sym-655357)

<a id="sym-656128"></a>

## Harmonix::Dsp::Effects::FDelay::~FDelay

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 37 · prototype

```
Harmonix::Dsp::Effects::FDelay::~FDelay()
```

[Разбор связанной реализации](symbols-0656.md#sym-655355)

<a id="sym-656129"></a>

## Harmonix::Dsp::Effects::FDelay::Clear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 39 · function

```
void Harmonix::Dsp::Effects::FDelay::Clear()
```

AST · строки 39–49

```
42 Если (DelayLineInterleaved.Num() > 0)
44   Вызывает FMemory::Memzero(DelayLineInterleaved.GetData(), DelayLineInterleaved.Num() * sizeof(float))
47 Записывает в DelayPos значение 0
48 Записывает в CanSlamParams значение true
```

<a id="sym-656130"></a>

## Harmonix::Dsp::Effects::FDelay::SetParamsToTargets

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 51 · function

```
void Harmonix::Dsp::Effects::FDelay::SetParamsToTargets()
```

AST · строки 51–60

```
53 Вызывает DelayRamper.SnapToTarget()
54 Вызывает FeedbackRamper.SnapToTarget()
55 Вызывает WetRamper.SnapToTarget()
56 Вызывает DryRamper.SnapToTarget()
58 Вызывает DelaySpreadLeft.SnapToTarget()
59 Вызывает DelaySpreadRight.SnapToTarget()
```

<a id="sym-656131"></a>

## Harmonix::Dsp::Effects::FDelay::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 83 · prototype

```
void Harmonix::Dsp::Effects::FDelay::Process(Audio::FMultichannelBufferView & InOutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655359)

<a id="sym-656132"></a>

## Harmonix::Dsp::Effects::FDelay::CalculateSecsToIdle

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 85 · prototype

```
float Harmonix::Dsp::Effects::FDelay::CalculateSecsToIdle()
```

[Разбор связанной реализации](symbols-0656.md#sym-655388)

<a id="sym-656133"></a>

## Harmonix::Dsp::Effects::FDelay::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 87 · function

```
float Harmonix::Dsp::Effects::FDelay::GetSampleRate() const
```

AST · строки 87–87

```
87 Возвращает SampleRate
```

<a id="sym-656134"></a>

## Harmonix::Dsp::Effects::FDelay::SetDelaySeconds

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 90 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetDelaySeconds(float Seconds)
```

[Разбор связанной реализации](symbols-0656.md#sym-655364)

Комментарий исходника

```
units are either seconds or beats, depending on beat-sync setting
```

<a id="sym-656135"></a>

## Harmonix::Dsp::Effects::FDelay::GetDelaySeconds

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 91 · function

```
float Harmonix::Dsp::Effects::FDelay::GetDelaySeconds() const
```

AST · строки 91–91

```
91 Возвращает DelayTimeSeconds
```

<a id="sym-656136"></a>

## Harmonix::Dsp::Effects::FDelay::SetTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 95 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetTimeSyncOption(ETimeSyncOption Option)
```

[Разбор связанной реализации](symbols-0656.md#sym-655367)

Комментарий исходника

```
in beat-sync mode, delays are specified in beats, not seconds, and the
delay must be notified when the tempo changes.
```

<a id="sym-656137"></a>

## Harmonix::Dsp::Effects::FDelay::GetTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 96 · function

```
ETimeSyncOption Harmonix::Dsp::Effects::FDelay::GetTimeSyncOption() const
```

AST · строки 96–96

```
96 Возвращает TimeSyncOption
```

<a id="sym-656138"></a>

## Harmonix::Dsp::Effects::FDelay::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 98 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetTempo(float Bpm)
```

[Разбор связанной реализации](symbols-0656.md#sym-655365)

<a id="sym-656139"></a>

## Harmonix::Dsp::Effects::FDelay::GetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 99 · function

```
float Harmonix::Dsp::Effects::FDelay::GetTempo() const
```

AST · строки 99–99

```
99 Возвращает TempoBpm
```

<a id="sym-656140"></a>

## Harmonix::Dsp::Effects::FDelay::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 101 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0656.md#sym-655366)

<a id="sym-656141"></a>

## Harmonix::Dsp::Effects::FDelay::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 102 · function

```
float Harmonix::Dsp::Effects::FDelay::GetSpeed() const
```

AST · строки 102–102

```
102 Возвращает Speed
```

<a id="sym-656142"></a>

## Harmonix::Dsp::Effects::FDelay::GetOutputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 104 · function

```
float Harmonix::Dsp::Effects::FDelay::GetOutputGain() const
```

AST · строки 104–104

```
104 Возвращает OutputGain
```

<a id="sym-656143"></a>

## Harmonix::Dsp::Effects::FDelay::SetOutputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 105 · function

```
void Harmonix::Dsp::Effects::FDelay::SetOutputGain(const float InGain)
```

Выполняет присваивание OutputGain из InGain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в OutputGain значение InGain
```

<a id="sym-656144"></a>

## Harmonix::Dsp::Effects::FDelay::SetFeedbackGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 107 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFeedbackGain(float Gain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655368)

<a id="sym-656145"></a>

## Harmonix::Dsp::Effects::FDelay::GetFeedbackGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 108 · prototype

```
float Harmonix::Dsp::Effects::FDelay::GetFeedbackGain() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655369)

<a id="sym-656146"></a>

## Harmonix::Dsp::Effects::FDelay::SetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 110 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetWetGain(float Gain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655370)

<a id="sym-656147"></a>

## Harmonix::Dsp::Effects::FDelay::GetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 111 · prototype

```
float Harmonix::Dsp::Effects::FDelay::GetWetGain() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655371)

<a id="sym-656148"></a>

## Harmonix::Dsp::Effects::FDelay::SetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 113 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetDryGain(float Gain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655372)

<a id="sym-656149"></a>

## Harmonix::Dsp::Effects::FDelay::GetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 114 · prototype

```
float Harmonix::Dsp::Effects::FDelay::GetDryGain() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655373)

<a id="sym-656150"></a>

## Harmonix::Dsp::Effects::FDelay::SetWetFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 116 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetWetFilterEnabled(bool Enabled)
```

[Разбор связанной реализации](symbols-0656.md#sym-655374)

<a id="sym-656151"></a>

## Harmonix::Dsp::Effects::FDelay::GetWetFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 117 · function

```
bool Harmonix::Dsp::Effects::FDelay::GetWetFilterEnabled() const
```

AST · строки 117–117

```
117 Возвращает WetFilters.GetSettings().IsEnabled
```

<a id="sym-656152"></a>

## Harmonix::Dsp::Effects::FDelay::SetFeedbackFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 119 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFeedbackFilterEnabled(bool Enabled)
```

[Разбор связанной реализации](symbols-0656.md#sym-655375)

<a id="sym-656153"></a>

## Harmonix::Dsp::Effects::FDelay::GetFeedbackFilterEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 120 · function

```
bool Harmonix::Dsp::Effects::FDelay::GetFeedbackFilterEnabled() const
```

AST · строки 120–120

```
120 Возвращает FeedbackFilters.GetSettings().IsEnabled
```

<a id="sym-656154"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 122 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFilterFreq(float Freq)
```

[Разбор связанной реализации](symbols-0656.md#sym-655376)

<a id="sym-656155"></a>

## Harmonix::Dsp::Effects::FDelay::GetFilterFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 123 · function

```
float Harmonix::Dsp::Effects::FDelay::GetFilterFreq() const
```

AST · строки 123–123

```
123 Возвращает WetFilters.GetSettings().Freq
```

<a id="sym-656156"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterQ

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 125 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFilterQ(float Q)
```

[Разбор связанной реализации](symbols-0656.md#sym-655377)

<a id="sym-656157"></a>

## Harmonix::Dsp::Effects::FDelay::GetFilterQ

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 126 · function

```
float Harmonix::Dsp::Effects::FDelay::GetFilterQ() const
```

AST · строки 126–126

```
126 Возвращает WetFilters.GetSettings().Q
```

<a id="sym-656158"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 128 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFilterType(EDelayFilterType Type)
```

[Разбор связанной реализации](symbols-0656.md#sym-655378)

<a id="sym-656159"></a>

## Harmonix::Dsp::Effects::FDelay::SetFilterType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 129 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetFilterType(EBiquadFilterType Type)
```

[Разбор связанной реализации](symbols-0656.md#sym-655379)

<a id="sym-656160"></a>

## Harmonix::Dsp::Effects::FDelay::GetFilterType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 130 · function

```
EBiquadFilterType Harmonix::Dsp::Effects::FDelay::GetFilterType() const
```

AST · строки 130–130

```
130 Возвращает WetFilters.GetSettings().Type
```

<a id="sym-656161"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 132 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetLfoEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0656.md#sym-655380)

<a id="sym-656162"></a>

## Harmonix::Dsp::Effects::FDelay::GetLfoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 133 · function

```
bool Harmonix::Dsp::Effects::FDelay::GetLfoEnabled() const
```

AST · строки 133–133

```
133 Возвращает LfoSettings.IsEnabled
```

<a id="sym-656163"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 135 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetLfoTimeSyncOption(ETimeSyncOption Option)
```

[Разбор связанной реализации](symbols-0656.md#sym-655381)

<a id="sym-656164"></a>

## Harmonix::Dsp::Effects::FDelay::GetLfoTimeSyncOption

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 136 · function

```
ETimeSyncOption Harmonix::Dsp::Effects::FDelay::GetLfoTimeSyncOption() const
```

AST · строки 136–136

```
136 Возвращает LfoSyncOption
```

<a id="sym-656165"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 138 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetLfoFreq(float Freq)
```

[Разбор связанной реализации](symbols-0656.md#sym-655382)

<a id="sym-656166"></a>

## Harmonix::Dsp::Effects::FDelay::GetLfoFreq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 139 · function

```
float Harmonix::Dsp::Effects::FDelay::GetLfoFreq() const
```

AST · строки 139–139

```
139 Возвращает LfoSettings.Freq
```

<a id="sym-656167"></a>

## Harmonix::Dsp::Effects::FDelay::SetLfoDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 141 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetLfoDepth(float InDepth)
```

[Разбор связанной реализации](symbols-0656.md#sym-655383)

<a id="sym-656168"></a>

## Harmonix::Dsp::Effects::FDelay::GetLfoDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 142 · prototype

```
float Harmonix::Dsp::Effects::FDelay::GetLfoDepth() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655384)

<a id="sym-656169"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoSpreadLeft

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 144 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetStereoSpreadLeft(float Spread)
```

[Разбор связанной реализации](symbols-0656.md#sym-655385)

<a id="sym-656170"></a>

## Harmonix::Dsp::Effects::FDelay::GetStereoSpreadLeft

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 145 · function

```
float Harmonix::Dsp::Effects::FDelay::GetStereoSpreadLeft() const
```

Возвращает результат DelaySpreadLeft.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает DelaySpreadLeft.GetCurrent()
```

<a id="sym-656171"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoSpreadRight

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 147 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetStereoSpreadRight(float Spread)
```

[Разбор связанной реализации](symbols-0656.md#sym-655386)

<a id="sym-656172"></a>

## Harmonix::Dsp::Effects::FDelay::GetStereoSpreadRight

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 148 · function

```
float Harmonix::Dsp::Effects::FDelay::GetStereoSpreadRight() const
```

Возвращает результат DelaySpreadRight.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает DelaySpreadRight.GetCurrent()
```

<a id="sym-656173"></a>

## Harmonix::Dsp::Effects::FDelay::SetStereoType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 150 · prototype

```
void Harmonix::Dsp::Effects::FDelay::SetStereoType(EDelayStereoType Type)
```

[Разбор связанной реализации](symbols-0656.md#sym-655387)

<a id="sym-656174"></a>

## Harmonix::Dsp::Effects::FDelay::GetStereoType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 151 · function

```
EDelayStereoType Harmonix::Dsp::Effects::FDelay::GetStereoType() const
```

AST · строки 151–151

```
151 Возвращает DelayType
```

<a id="sym-656175"></a>

## Harmonix::Dsp::Effects::FDelay::FreeUpMemory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 161 · prototype

```
void Harmonix::Dsp::Effects::FDelay::FreeUpMemory()
```

[Разбор связанной реализации](symbols-0656.md#sym-655353)

<a id="sym-656176"></a>

## Harmonix::Dsp::Effects::FDelay::ApplyNewParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 163 · prototype

```
void Harmonix::Dsp::Effects::FDelay::ApplyNewParams()
```

[Разбор связанной реализации](symbols-0656.md#sym-655358)

<a id="sym-656177"></a>

## Harmonix::Dsp::Effects::FDelay::RampValues

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 165 · prototype

```
void Harmonix::Dsp::Effects::FDelay::RampValues(int32 FrameNum)
```

[Разбор связанной реализации](symbols-0656.md#sym-655363)

<a id="sym-656178"></a>

## Harmonix::Dsp::Effects::FDelay::GetPongCh

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 166 · prototype

```
int32 Harmonix::Dsp::Effects::FDelay::GetPongCh(int32 ChannelIndex,int32 NumChannels) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655361)

<a id="sym-656179"></a>

## Harmonix::Dsp::Effects::FDelay::ProcessInternal

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Delay.h, строка 168 · prototype

```
void Harmonix::Dsp::Effects::FDelay::ProcessInternal(float const X,const TDynamicStridePtr<float> & DelayLinePtr,FDelayOutput & OutDelay) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655362)

<a id="sym-656180"></a>

## Harmonix::Dsp::Effects::FDistortionV2::FDistortionV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 20 · prototype

```
UE_API Harmonix::Dsp::Effects::FDistortionV2::FDistortionV2(uint32 SampleRate=48000,uint32 MaxRenderBufferSize=128)
```

[Разбор связанной реализации](symbols-0656.md#sym-655389)

<a id="sym-656181"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Setup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 21 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::Setup(uint32 SampleRate,uint32 MaxRenderBufferSize)
```

[Разбор связанной реализации](symbols-0656.md#sym-655390)

<a id="sym-656182"></a>

## Harmonix::Dsp::Effects::FDistortionV2::~FDistortionV2

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 22 · prototype

```
Harmonix::Dsp::Effects::FDistortionV2::~FDistortionV2()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656183"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 24 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::Process(const TArray<TArrayView<const float>> & InBuffer,const TArray<TArrayView<float>> & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655412)

<a id="sym-656184"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetInputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 26 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetInputGainDb(float InGainDb,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655391)

<a id="sym-656185"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetInputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 27 · prototype

```
UE_API float Harmonix::Dsp::Effects::FDistortionV2::GetInputGainDb() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655392)

<a id="sym-656186"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetInputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 29 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetInputGain(float InGain,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655393)

<a id="sym-656187"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetInputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 30 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetInputGain() const
```

AST · строки 30–30

```
30 Возвращает InputGain
```

<a id="sym-656188"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOutputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 32 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetOutputGainDb(float InGainDb,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655394)

<a id="sym-656189"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetOutputGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 33 · prototype

```
UE_API float Harmonix::Dsp::Effects::FDistortionV2::GetOutputGainDb() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655395)

<a id="sym-656190"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOutputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 35 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetOutputGain(float InGain,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655396)

<a id="sym-656191"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetOutputGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 36 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetOutputGain() const
```

AST · строки 36–36

```
36 Возвращает OutputGain
```

<a id="sym-656192"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDryGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 38 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetDryGainDb(float InGainDb,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655397)

<a id="sym-656193"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetDryGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 39 · prototype

```
UE_API float Harmonix::Dsp::Effects::FDistortionV2::GetDryGainDb() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655398)

<a id="sym-656194"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 41 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetDryGain(float InGain,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655399)

<a id="sym-656195"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetDryGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 42 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetDryGain() const
```

AST · строки 42–42

```
42 Возвращает DryGain
```

<a id="sym-656196"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetWetGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 44 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetWetGainDb(float InGainDb,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655400)

<a id="sym-656197"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetWetGainDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 45 · prototype

```
UE_API float Harmonix::Dsp::Effects::FDistortionV2::GetWetGainDb() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655401)

<a id="sym-656198"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 47 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetWetGain(float InGain,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655402)

<a id="sym-656199"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetWetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 48 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetWetGain() const
```

AST · строки 48–48

```
48 Возвращает WetGain
```

<a id="sym-656200"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetMix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 50 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetMix(float Mix,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655403)

<a id="sym-656201"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetDCOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 51 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetDCOffset(float Offset,bool Snap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655404)

<a id="sym-656202"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetDCOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 53 · function

```
float Harmonix::Dsp::Effects::FDistortionV2::GetDCOffset() const
```

AST · строки 53–53

```
53 Возвращает DCAdjust
```

<a id="sym-656203"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 54 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetType(uint8 InType)
```

[Разбор связанной реализации](symbols-0656.md#sym-655406)

<a id="sym-656204"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 55 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetType(EDistortionTypeV2 Type)
```

[Разбор связанной реализации](symbols-0656.md#sym-655405)

<a id="sym-656205"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 56 · function

```
EDistortionTypeV2 Harmonix::Dsp::Effects::FDistortionV2::GetType() const
```

AST · строки 56–56

```
56 Возвращает Type
```

<a id="sym-656206"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetupFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 57 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetupFilter(int32 Index,const FDistortionFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655407)

<a id="sym-656207"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetFilterPasses

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 58 · function

```
int32 Harmonix::Dsp::Effects::FDistortionV2::GetFilterPasses(int32 Index)
```

Возвращает результат индексирования FilterPasses значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FilterPasses.

AST · строки 58–58

```
58 Возвращает FilterPasses[Index]
```

<a id="sym-656208"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetOversample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 59 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetOversample(bool Oversample,int32 RenderBufferSizeFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655408)

<a id="sym-656209"></a>

## Harmonix::Dsp::Effects::FDistortionV2::GetOversample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 60 · function

```
bool Harmonix::Dsp::Effects::FDistortionV2::GetOversample() const
```

AST · строки 60–60

```
60 Возвращает DoOversampling
```

<a id="sym-656210"></a>

## Harmonix::Dsp::Effects::FDistortionV2::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 61 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::SetSampleRate(uint32 SampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655409)

<a id="sym-656211"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Setup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 63 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::Setup(const FDistortionSettingsV2 & Settings,uint32 SampleRate,uint32 RenderBufferSizeFrames,bool Snap)
```

[Разбор связанной реализации](symbols-0656.md#sym-655410)

<a id="sym-656212"></a>

## Harmonix::Dsp::Effects::FDistortionV2::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DistortionV2.h, строка 65 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDistortionV2::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655411)

<a id="sym-656213"></a>

## Harmonix::Dsp::Effects::FDjFilter::FDjFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DjFilter.h, строка 57 · prototype

```
UE_API Harmonix::Dsp::Effects::FDjFilter::FDjFilter(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655413)

<a id="sym-656214"></a>

## Harmonix::Dsp::Effects::FDjFilter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DjFilter.h, строка 59 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDjFilter::Reset(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655414)

<a id="sym-656215"></a>

## Harmonix::Dsp::Effects::FDjFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/DjFilter.h, строка 61 · prototype

```
UE_API void Harmonix::Dsp::Effects::FDjFilter::Process(const Audio::FAlignedFloatBuffer & InBuffer,Audio::FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655417)

<a id="sym-656216"></a>

## Harmonix::Dsp::Effects::FFirFilter::FFirFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 17 · prototype

```
Harmonix::Dsp::Effects::FFirFilter::FFirFilter()
```

[Разбор связанной реализации](symbols-0656.md#sym-655418)

<a id="sym-656217"></a>

## Harmonix::Dsp::Effects::FFirFilter::~FFirFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 19 · prototype

```
Harmonix::Dsp::Effects::FFirFilter::~FFirFilter()
```

[Разбор связанной реализации](symbols-0656.md#sym-655419)

<a id="sym-656218"></a>

## Harmonix::Dsp::Effects::FFirFilter::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 35 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter::Init(const float * InTaps,int32 InTapCount,bool InCopyTaps)
```

[Разбор связанной реализации](symbols-0656.md#sym-655420)

Комментарий исходника

```
Initializes the filter with the specified taps, which must have 
InTapCount elements. 

If InCopyTaps is true, the taps will be copied into a new buffer 
owned by the filter; otherwise, the filter will 
simply store a pointer to the input array.

Any existing tap or history buffers will be freed.

@param InTaps			the array of filter taps
@param InTapCount		the number of filter taps
@param InCopyTaps		whether to copy the taps into a new buffer
```

<a id="sym-656219"></a>

## Harmonix::Dsp::Effects::FFirFilter::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 45 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter::AddData(float * Input,int32 InCount)
```

[Разбор связанной реализации](symbols-0656.md#sym-655421)

Комментарий исходника

```
Adds the specified input data to the filter's history buffer. 
InCount elements will be added to the buffer, starting at the 
current history index.

@param Input			the input data to add
@param InCount		the number of input samples to add
```

<a id="sym-656220"></a>

## Harmonix::Dsp::Effects::FFirFilter::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 53 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter::AddData(float Input)
```

[Разбор связанной реализации](symbols-0656.md#sym-655422)

Комментарий исходника

```
Adds a single data point to the FIR filter, starting at the 
current history index

@param Input			the input data to add
```

<a id="sym-656221"></a>

## Harmonix::Dsp::Effects::FFirFilter::GetSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 60 · prototype

```
float Harmonix::Dsp::Effects::FFirFilter::GetSample()
```

[Разбор связанной реализации](symbols-0656.md#sym-655423)

Комментарий исходника

```
Computes a filtered sample using the FIR filter.

@return the filtered sample
```

<a id="sym-656222"></a>

## Harmonix::Dsp::Effects::FFirFilter::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 65 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655424)

Комментарий исходника

```
Resets the FIR filter.
```

<a id="sym-656223"></a>

## Harmonix::Dsp::Effects::FFirFilter32::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 89 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter32::Init(const float * InTaps,int32 InTapCount,bool InCopyTaps)
```

[Разбор связанной реализации](symbols-0656.md#sym-655425)

Комментарий исходника

```
Initializes the 32-tap FIR filter with the given taps.

@param InTaps			the filter taps
@param InTapCount		the number of filter taps (must be 32)
@param InCopyTaps		whether to copy the taps or not
```

<a id="sym-656224"></a>

## Harmonix::Dsp::Effects::FFirFilter32::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 91 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter32::AddData(float * Input,int32 InCount)
```

[Разбор связанной реализации](symbols-0656.md#sym-655426)

<a id="sym-656225"></a>

## Harmonix::Dsp::Effects::FFirFilter32::AddData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 93 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter32::AddData(float Input)
```

[Разбор связанной реализации](symbols-0656.md#sym-655427)

<a id="sym-656226"></a>

## Harmonix::Dsp::Effects::FFirFilter32::GetSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 95 · prototype

```
float Harmonix::Dsp::Effects::FFirFilter32::GetSample()
```

[Разбор связанной реализации](symbols-0656.md#sym-655428)

<a id="sym-656227"></a>

## Harmonix::Dsp::Effects::FFirFilter32::Upsample4x

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FirFilter.h, строка 104 · prototype

```
void Harmonix::Dsp::Effects::FFirFilter32::Upsample4x(float InSample,float * OutSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655429)

Комментарий исходника

```
Inserts a new input sample to the filter, 
and generates 4 up-sampled output samples

@param InSample		the new input sample to insert to the filter
@param OutSamples		an array of length 4 to store the generated output samples
```

<a id="sym-656228"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixFourBiquads,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-656229"></a>

## Harmonix::Dsp::Effects::FFourBiquads::FFourBiquads

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 17 · function

```
Harmonix::Dsp::Effects::FFourBiquads::FFourBiquads()
```

AST · строки 17–26

```
18 Инициализирует — : B0(VectorSetFloat1(1.0f)) , B1(VectorSetFloat1(0.0f)) , B2(VectorSetFloat1(0.0f)) , A1(VectorSetFloat1(0.0f)) , A2(VectorSetFloat1(0.0f)) , S1(VectorSetFloat1(0.0f)) , S2(VectorSetFloat1(0.0f))
25 Пустое тело функции.
```

<a id="sym-656230"></a>

## Harmonix::Dsp::Effects::FFourBiquads::SetFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 28 · function

```
void Harmonix::Dsp::Effects::FFourBiquads::SetFilter(uint32 Index,float InB0,float InB1,float InB2,float InA1,float InA2)
```

AST · строки 28–48

```
37 Вызывает check(0 <= Index && Index < 4)
38 Если (FMath::Abs(InA2) > 0.9999995f || FMath::Abs(InA1) > 1.9999995f)
40   Вызывает UE_LOGF(LogHarmonixFourBiquads, Log, "SetFilter: filter may become unstable!")
43 Вызывает SetComponent(B0, Index, InB0)
44 Вызывает SetComponent(B1, Index, InB1)
45 Вызывает SetComponent(B2, Index, InB2)
46 Вызывает SetComponent(A1, Index, InA1)
47 Вызывает SetComponent(A2, Index, InA2)
```

<a id="sym-656231"></a>

## Harmonix::Dsp::Effects::FFourBiquads::ProcessOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 50 · function

```
VectorRegister4Float Harmonix::Dsp::Effects::FFourBiquads::ProcessOne(VectorRegister4Float Sample)
```

AST · строки 50–62

```
53 Объявляет — VectorRegister4Float Y;
54 Записывает в Y значение VectorMultiply(B0, Sample)
55 Записывает в Y значение VectorAdd(Y, S1)
56 Записывает в S1 значение VectorMultiply(B1, Sample)
57 Записывает в S1 значение VectorAdd(S1, S2)
58 Записывает в S1 значение VectorSubtract(S1, VectorMultiply(A1, Y))
59 Записывает в S2 значение VectorMultiply(B2, Sample)
60 Записывает в S2 значение VectorSubtract(S2, VectorMultiply(A2, Y))
61 Возвращает Y
```

<a id="sym-656232"></a>

## Harmonix::Dsp::Effects::FFourBiquads::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 64 · function

```
void Harmonix::Dsp::Effects::FFourBiquads::Process(TArray<VectorRegister4Float> & Samples)
```

AST · строки 64–93

```
68 Объявляет — VectorRegister4Float Y, X, S1Temp, S2Temp, B0Temp, B1Temp, B2Temp, A1Temp, A2Temp;
69 Записывает в S1Temp значение S1
70 Записывает в S2Temp значение S2
71 Записывает в B0Temp значение B0
72 Записывает в B1Temp значение B1
73 Записывает в B2Temp значение B2
74 Записывает в A1Temp значение A1
75 Записывает в A2Temp значение A2
77 Объявляет — uint32 numSamps = (uint32)Samples.Num();
78 Цикл — for (uint32 Idx = 0; Idx < numSamps; ++Idx)
80   Записывает в X значение Samples[Idx]
81   Записывает в Y значение VectorMultiply(B0Temp, X)
82   Записывает в Y значение VectorAdd(Y, S1Temp)
83   Записывает в S1Temp значение VectorMultiply(B1Temp, X)
84   Записывает в S1Temp значение VectorAdd(S1Temp, S2Temp)
85   Записывает в S1Temp значение VectorSubtract(S1Temp, VectorMultiply(A1Temp, Y))
86   Записывает в S2Temp значение VectorMultiply(B2Temp, X)
87   Записывает в S2Temp значение VectorSubtract(S2Temp, VectorMultiply(A2Temp, Y))
88   Записывает в Samples[Idx] значение Y
91 Записывает в S1 значение S1Temp
92 Записывает в S2 значение S2Temp
```

<a id="sym-656233"></a>

## Harmonix::Dsp::Effects::FFourBiquads::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 95 · function

```
void Harmonix::Dsp::Effects::FFourBiquads::Process(const float * Input,int32 FrameCount,float ** Output)
```

AST · строки 95–119

```
97 Объявляет — VectorRegister4Float X;
98 Операция — union { VectorRegister4Float Y; float YComponents[4]; }
104 Цикл — for (int32 Idx = 0; Idx < FrameCount; ++Idx)
106   Записывает в X значение VectorSetFloat1(Input[Idx])
107   Записывает в Y значение VectorMultiply(B0, X)
108   Записывает в Y значение VectorAdd(Y, S1)
109   Записывает в S1 значение VectorMultiply(B1, Y)
110   Записывает в S1 значение VectorAdd(S1, S2)
111   Записывает в S1 значение VectorSubtract(S1, VectorMultiply(A1, Y))
112   Записывает в S2 значение VectorMultiply(B2, X)
113   Записывает в S2 значение VectorSubtract(S2, VectorMultiply(A2, Y))
114   Цикл — for (int32 Ch = 0; Ch < 4; Ch++)
116     Записывает в Output[Ch][Idx] значение YComponents[Ch]
```

<a id="sym-656234"></a>

## Harmonix::Dsp::Effects::FFourBiquads::SetComponent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/FourBiquads.h, строка 123 · function

```
void Harmonix::Dsp::Effects::FFourBiquads::SetComponent(VectorRegister4Float & OutVector,uint32 Index,float Value)
```

AST с фрагментами · строки 123–130

```
125 Вызывает check(0 <= Index && Index < 4)
126 Вызывает MS_ALIGN(16)
126 Объявляет — float GCC_ALIGN(16)
126 Операция — StackVector[4]
127 Вызывает VectorStoreAligned(OutVector, StackVector)
128 Записывает в StackVector[Index] значение Value
129 Записывает в OutVector значение VectorLoadAligned(StackVector)
```

<a id="sym-656235"></a>

## FBiquadFilterSettings::FBiquadFilterSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/BiquadFilterSettings.h, строка 45 · function

```
FBiquadFilterSettings::FBiquadFilterSettings()
```

Передаёт управление ResetToDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает ResetToDefaults()
```

<a id="sym-656236"></a>

## FBiquadFilterSettings::FBiquadFilterSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/BiquadFilterSettings.h, строка 46 · function

```
FBiquadFilterSettings::FBiquadFilterSettings(EBiquadFilterType InType,float InFreq,float InQ,float InGain=1.0f,bool InEnabled=true)
```

AST · строки 46–53

```
47 Инициализирует — : IsEnabled(InEnabled) , Type(InType) , Freq(InFreq) , Q(InQ) , DesignedDBGain(InGain)
52 Пустое тело функции.
```

<a id="sym-656237"></a>

## FBiquadFilterSettings::ResetToDefaults

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/BiquadFilterSettings.h, строка 55 · function

```
void FBiquadFilterSettings::ResetToDefaults()
```

AST · строки 55–62

```
57 Записывает в Freq значение 630.0f
58 Записывает в Q значение 1.0f
59 Записывает в IsEnabled значение false
60 Записывает в Type значение EBiquadFilterType::LowPass
61 Записывает в DesignedDBGain значение 0.0f
```

<a id="sym-656238"></a>

## FBiquadFilterSettings::GetMagnitudeResponse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/BiquadFilterSettings.h, строка 64 · prototype

```
void FBiquadFilterSettings::GetMagnitudeResponse(float const * FrequenciesOfInterest,int32 NumFrequencies,float * OutMagnitudeResponse,float Fs)
```

[Разбор связанной реализации](symbols-0656.md#sym-655430)

<a id="sym-656239"></a>

## FBiquadFilterSettings::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/BiquadFilterSettings.h, строка 66 · function

```
bool FBiquadFilterSettings::operator ==(const FBiquadFilterSettings & Other)
```

AST · строки 66–73

```
68 Возвращает Type == Other.Type && IsEnabled == Other.IsEnabled && Freq == Other.Freq && Q == Other.Q && DesignedDBGain == Other.DesignedDBGain
```

<a id="sym-656240"></a>

## FVocoderBandConfig::FVocoderBandConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 34 · function

```
FVocoderBandConfig::FVocoderBandConfig()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-656241"></a>

## FVocoderBandConfig::FVocoderBandConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 36 · function

```
FVocoderBandConfig::FVocoderBandConfig(int32 InBandCount,float InFrequencyRatio,FName InName)
```

AST · строки 36–41

```
37 Инициализирует — : BandCount(InBandCount) , FrequencyRatio(InFrequencyRatio) , Name(InName)
40 Пустое тело функции.
```

<a id="sym-656242"></a>

## FVocoderBandConfig::Get

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 43 · function

```
const FVocoderBandConfig & FVocoderBandConfig::Get(uint8 Index)
```

Границы Ctags · строки 43–47

```
45 Вызывает check(Index >= 0 && Index < (uint8)EVocoderBandConfig::Num)
46 Возвращает sBandConfigs[Index]
```

<a id="sym-656243"></a>

## FVocoderBandConfig::Get

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 49 · function

```
const FVocoderBandConfig & FVocoderBandConfig::Get(EVocoderBandConfig BandConfig)
```

Границы Ctags · строки 49–54

```
51 Объявляет — uint8 Index = (uint8)(BandConfig);
52 Вызывает check(Index >= 0 && Index < (uint8)EVocoderBandConfig::Num)
53 Возвращает sBandConfigs[Index]
```

<a id="sym-656244"></a>

## FVocoderSettings::FVocoderSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 78 · prototype

```
FVocoderSettings::FVocoderSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655431)

<a id="sym-656245"></a>

## FVocoderSettings::GetBandConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/Settings/VocoderSettings.h, строка 131 · function

```
const FVocoderBandConfig & FVocoderSettings::GetBandConfig() const
```

Возвращает результат FVocoderBandConfig::Get с аргументами BandConfig. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 131–131

```
131 Возвращает FVocoderBandConfig::Get(BandConfig)
```

<a id="sym-656246"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::FTapeStopStart

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 27 · prototype

```
Harmonix::Dsp::Effects::FTapeStopStart::FTapeStopStart()
```

[Разбор связанной реализации](symbols-0656.md#sym-655432)

<a id="sym-656247"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 29 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::Prepare(float SampleRate,int32 MaxNumChannels,float MaxDecelerationSeconds)
```

[Разбор связанной реализации](symbols-0656.md#sym-655433)

<a id="sym-656248"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::Clear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 31 · function

```
void Harmonix::Dsp::Effects::FTapeStopStart::Clear()
```

AST · строки 31–36

```
33 Записывает в BufferWritePos значение 0
34 Записывает в BufferReadPos значение 0.0f
35 Вызывает Buffer.ZeroData()
```

<a id="sym-656249"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 38 · prototype

```
EPhase Harmonix::Dsp::Effects::FTapeStopStart::Process(const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655434)

<a id="sym-656250"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SnapState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 40 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::SnapState(EState State)
```

Реализация для этой записи пока не установлена.

<a id="sym-656251"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 41 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::SetState(EState State,float DurationSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-656252"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::GetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 42 · function

```
EState Harmonix::Dsp::Effects::FTapeStopStart::GetState() const
```

AST · строки 42–42

```
42 Возвращает CurrentState
```

<a id="sym-656253"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 43 · function

```
float Harmonix::Dsp::Effects::FTapeStopStart::GetSpeed() const
```

Возвращает результат SRRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает SRRamper.GetCurrent()
```

<a id="sym-656254"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::CheckForStateUpdates

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 46 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::CheckForStateUpdates()
```

[Разбор связанной реализации](symbols-0656.md#sym-655435)

<a id="sym-656255"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SpeedUp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 47 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::SpeedUp(int32 & FrameIndex,const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655438)

<a id="sym-656256"></a>

## Harmonix::Dsp::Effects::FTapeStopStart::SlowDown

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Effects/TapeSS.h, строка 48 · prototype

```
void Harmonix::Dsp::Effects::FTapeStopStart::SlowDown(int32 & FrameIndex,const TArray<const float * > & InChannelData,const TArray<float * > & OutChannelData,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655439)

<a id="sym-656257"></a>

## FAliasFusionVoice::FAliasFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 22 · prototype

```
FAliasFusionVoice::FAliasFusionVoice(FSingletonFusionVoicePool * InPool)
```

[Разбор связанной реализации](symbols-0656.md#sym-655440)

<a id="sym-656258"></a>

## FAliasFusionVoice::FAliasFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 23 · prototype

```
FAliasFusionVoice::FAliasFusionVoice(const FAliasFusionVoice & Other)
```

[Разбор связанной реализации](symbols-0656.md#sym-655441)

<a id="sym-656259"></a>

## FAliasFusionVoice::GetPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 25 · prototype

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FAliasFusionVoice::GetPitchShifter() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655442)

<a id="sym-656260"></a>

## FAliasFusionVoice::GetAdsrStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 27 · prototype

```
Harmonix::Dsp::Modulators::EAdsrStage FAliasFusionVoice::GetAdsrStage() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655443)

<a id="sym-656261"></a>

## FAliasFusionVoice::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 28 · prototype

```
void FAliasFusionVoice::SetPitchOffset(double InNumCents)
```

[Разбор связанной реализации](symbols-0656.md#sym-655444)

<a id="sym-656262"></a>

## FAliasFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 30 · prototype

```
void FAliasFusionVoice::AttackWithTargetNote(uint8 MidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs=0.0f,const char * InFilePath=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655445)

<a id="sym-656263"></a>

## FAliasFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 38 · prototype

```
void FAliasFusionVoice::AttackWithTargetNote(uint8 MidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-656264"></a>

## FAliasFusionVoice::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 46 · prototype

```
uint32 FAliasFusionVoice::Process(uint32 SliceIndex,uint32 SubsliceIndex,float ** Output,uint32 InNumChannels,uint32 InMaxNumSamples,float InSpeed=1.0f,float InTempoBPM=120.0f,bool MaintainPitchWhenSpeedChanges=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655446)

<a id="sym-656265"></a>

## FAliasFusionVoice::IsInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 55 · function

```
bool FAliasFusionVoice::IsInUse() const
```

Результат определяет оператор != для левого операнда State и правого операнда EState::Idle.

AST · строки 55–55

```
55 Возвращает State != EState::Idle
```

<a id="sym-656266"></a>

## FAliasFusionVoice::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 56 · prototype

```
void FAliasFusionVoice::Release()
```

[Разбор связанной реализации](symbols-0656.md#sym-655447)

<a id="sym-656267"></a>

## FAliasFusionVoice::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 57 · prototype

```
void FAliasFusionVoice::FastRelease()
```

[Разбор связанной реализации](symbols-0656.md#sym-655448)

<a id="sym-656268"></a>

## FAliasFusionVoice::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 58 · prototype

```
void FAliasFusionVoice::Kill()
```

[Разбор связанной реализации](symbols-0656.md#sym-655449)

<a id="sym-656269"></a>

## FAliasFusionVoice::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 59 · prototype

```
bool FAliasFusionVoice::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * keyzone=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655450)

<a id="sym-656270"></a>

## FAliasFusionVoice::UsesKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 60 · prototype

```
bool FAliasFusionVoice::UsesKeyzone(const FKeyzoneSettings * keyzone) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655451)

<a id="sym-656271"></a>

## FAliasFusionVoice::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 61 · prototype

```
void FAliasFusionVoice::SetupLfo(uint8 Index,const FLfoSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655452)

<a id="sym-656272"></a>

## FAliasFusionVoice::IsStartingOrRunning

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 63 · function

```
bool FAliasFusionVoice::IsStartingOrRunning() const
```

AST · строки 63–63

```
63 Возвращает State == EState::Starting || State == EState::Running
```

<a id="sym-656273"></a>

## FAliasFusionVoice::GetState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 64 · function

```
EState FAliasFusionVoice::GetState() const
```

AST · строки 64–64

```
64 Возвращает State
```

<a id="sym-656274"></a>

## FAliasFusionVoice::Activate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 66 · prototype

```
void FAliasFusionVoice::Activate(FFusionSampler * InSampler,FMidiVoiceId InVoiceID,FFusionVoice * InRealVoice,FRelinquishHandler Handler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655453)

<a id="sym-656275"></a>

## FAliasFusionVoice::GetRealVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 68 · function

```
FFusionVoice * FAliasFusionVoice::GetRealVoice() const
```

AST · строки 68–68

```
68 Возвращает MyVoice
```

<a id="sym-656276"></a>

## FAliasFusionVoice::ClearVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 69 · function

```
void FAliasFusionVoice::ClearVoice()
```

Выполняет присваивание MyVoice из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в MyVoice значение nullptr
```

<a id="sym-656277"></a>

## FAliasFusionVoice::IsAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 72 · function

```
bool FAliasFusionVoice::IsAlias() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-656278"></a>

## FAliasFusionVoice::IsRendererForAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 73 · function

```
bool FAliasFusionVoice::IsRendererForAlias() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-656279"></a>

## FAliasFusionVoice::HasBeenRelinquished

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/AliasFusionVoice.h, строка 74 · function

```
bool FAliasFusionVoice::HasBeenRelinquished() const
```

Возвращает результат применения оператора ! к RelinquishHandler.

AST · строки 74–74

```
74 Возвращает !RelinquishHandler
```

<a id="sym-656280"></a>

## FFusionPatchUserData::~FFusionPatchUserData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 21 · function

```
FFusionPatchUserData::~FFusionPatchUserData()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-656281"></a>

## FFusionPatchUserData::OnSamplerConnected

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 23 · function

```
void FFusionPatchUserData::OnSamplerConnected(const FFusionSampler * Sampler)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-656282"></a>

## FFusionPatchUserData::OnSamplerDisconnected

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 24 · function

```
void FFusionPatchUserData::OnSamplerDisconnected(const FFusionSampler * Sampler)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-656283"></a>

## FFusionPatchData::FFusionPatchData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 38 · function

```
FFusionPatchData FFusionPatchData::FFusionPatchData()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-656284"></a>

## FFusionPatchData::GetKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 39 · function

```
const TArray<FKeyzoneSettings> & FFusionPatchData::GetKeyzones() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Keyzones
```

<a id="sym-656285"></a>

## FFusionPatchData::GetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 40 · function

```
const FFusionPatchSettings & FFusionPatchData::GetSettings() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Settings
```

<a id="sym-656286"></a>

## FFusionPatchData::InitProxyData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 41 · prototype

```
UE_API void FFusionPatchData::InitProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0656.md#sym-655468)

<a id="sym-656287"></a>

## FFusionPatchData::ConnectSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 43 · prototype

```
UE_API void FFusionPatchData::ConnectSampler(const FFusionSampler * Sampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655469)

<a id="sym-656288"></a>

## FFusionPatchData::DisconnectSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 44 · prototype

```
UE_API void FFusionPatchData::DisconnectSampler(const FFusionSampler * Sampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655470)

<a id="sym-656289"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 76 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnFusionPatchLoadComplete,const class UFusionPatch *,LoadedFusionPatch,EFusionPatchAudioLoadResult,LoadResult)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFusionPatchLoadComplete,const class UFusionPatch *,LoadedFusionPatch,EFusionPatchAudioLoadResult,LoadResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-656290"></a>

## UFusionPatch::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 85 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UFusionPatch::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

Комментарий исходника

```
IAudioProxyDataFactory
```

<a id="sym-656291"></a>

## UFusionPatch::UFusionPatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 89 · prototype

```
UE_API UFusionPatch::UFusionPatch()
```

[Разбор связанной реализации](symbols-0656.md#sym-655455)

<a id="sym-656292"></a>

## UFusionPatch::UpdatePatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 91 · prototype

```
UE_API void UFusionPatch::UpdatePatch(const FFusionPatchData & InPatchData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655460)

<a id="sym-656293"></a>

## UFusionPatch::GetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 93 · function

```
const FFusionPatchSettings & UFusionPatch::GetSettings() const
```

Возвращает результат FusionPatchData.GetSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает FusionPatchData.GetSettings()
```

<a id="sym-656294"></a>

## UFusionPatch::UpdateSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 94 · prototype

```
UE_API void UFusionPatch::UpdateSettings(const FFusionPatchSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655457)

<a id="sym-656295"></a>

## UFusionPatch::GetKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 96 · function

```
const TArray<FKeyzoneSettings> & UFusionPatch::GetKeyzones() const
```

Возвращает результат FusionPatchData.GetKeyzones без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–96

```
96 Возвращает FusionPatchData.GetKeyzones()
```

<a id="sym-656296"></a>

## UFusionPatch::GetNumKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 97 · function

```
int32 UFusionPatch::GetNumKeyzones() const
```

AST · строки 97–97

```
97 Возвращает FusionPatchData.GetKeyzones().Num()
```

<a id="sym-656297"></a>

## UFusionPatch::UpdateKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 98 · prototype

```
UE_API void UFusionPatch::UpdateKeyzones(const TArray<FKeyzoneSettings> & NewKeyzones)
```

[Разбор связанной реализации](symbols-0656.md#sym-655458)

<a id="sym-656298"></a>

## UFusionPatch::GetUserData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 100 · function

```
TSharedPtr<FFusionPatchUserData> UFusionPatch::GetUserData()
```

AST · строки 100–100

```
100 Возвращает FusionPatchData.UserData
```

<a id="sym-656299"></a>

## UFusionPatch::SetUserData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 101 · prototype

```
UE_API void UFusionPatch::SetUserData(TSharedRef<FFusionPatchUserData> UserData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655459)

<a id="sym-656300"></a>

## UFusionPatch::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 113 · prototype

```
UE_API void UFusionPatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655461)

<a id="sym-656301"></a>

## UFusionPatch::PostEditChangeChainProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 114 · prototype

```
UE_API void UFusionPatch::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655462)

<a id="sym-656302"></a>

## UFusionPatch::PostInitProperties

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 115 · prototype

```
UE_API void UFusionPatch::PostInitProperties()
```

[Разбор связанной реализации](symbols-0656.md#sym-655463)

<a id="sym-656303"></a>

## UFusionPatch::GetAssetRegistryTags

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 116 · prototype

```
UE_API void UFusionPatch::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655464)

<a id="sym-656304"></a>

## UFusionPatch::IsDataValid

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 121 · prototype

```
UE_API EDataValidationResult UFusionPatch::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655465)

<a id="sym-656305"></a>

## UFusionPatch::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 125 · prototype

```
UE_API void UFusionPatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0656.md#sym-655466)

<a id="sym-656306"></a>

## UFusionPatch::PostLoad

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 126 · prototype

```
UE_API void UFusionPatch::PostLoad()
```

[Разбор связанной реализации](symbols-0656.md#sym-655467)

<a id="sym-656307"></a>

## UFusionPatch::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionPatch.h, строка 142 · prototype

```
UE_API void UFusionPatch::UpdateRenderableForNonTrivialChange()
```

[Разбор связанной реализации](symbols-0656.md#sym-655456)

<a id="sym-656308"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFusionSampler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656309"></a>

## FFusionSampler::FFusionSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 34 · prototype

```
UE_API FFusionSampler::FFusionSampler(float InSampleRate,bool InUsePitchShifters=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655473)

<a id="sym-656310"></a>

## FFusionSampler::~FFusionSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 35 · prototype

```
UE_API FFusionSampler::~FFusionSampler()
```

[Разбор связанной реализации](symbols-0656.md#sym-655474)

<a id="sym-656311"></a>

## FFusionSampler::ResetPatchRelatedState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 37 · prototype

```
UE_API void FFusionSampler::ResetPatchRelatedState()
```

[Разбор связанной реализации](symbols-0656.md#sym-655507)

<a id="sym-656312"></a>

## FFusionSampler::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 40 · prototype

```
UE_API void FFusionSampler::Prepare(float InSampleRateHz,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer=true)
```

[Разбор связанной реализации](symbols-0656.md#sym-655502)

Комментарий исходника

```
configure this patch
```

<a id="sym-656313"></a>

## FFusionSampler::SetGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 41 · prototype

```
UE_API void FFusionSampler::SetGainTable(const FGainTable * GainTable)
```

[Разбор связанной реализации](symbols-0656.md#sym-655503)

<a id="sym-656314"></a>

## FFusionSampler::GetGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 42 · function

```
const FGainTable * FFusionSampler::GetGainTable()
```

AST · строки 42–42

```
42 Возвращает GainTable
```

<a id="sym-656315"></a>

## FFusionSampler::NoteOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 47 · prototype

```
UE_API void FFusionSampler::NoteOn(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InVelocity,int8 InMidiChannel=0,int32 InEventTick=0,int32 InCurrentTick=0,float InOffsetMs=0.0f)
```

[Разбор связанной реализации](symbols-0656.md#sym-655477)

Комментарий исходника

```
*************************************************************************
These are overrides from VirtualInstrument that deal with MIDI message
handling...
```

<a id="sym-656316"></a>

## FFusionSampler::NoteOnWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 48 · prototype

```
UE_API void FFusionSampler::NoteOnWithFrameOffset(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InVelocity,int8 InMidiChannel=0,int32 InNumFrames=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655479)

<a id="sym-656317"></a>

## FFusionSampler::NoteIsOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 49 · prototype

```
UE_API bool FFusionSampler::NoteIsOn(int8 InMidiNoteNumber,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655481)

<a id="sym-656318"></a>

## FFusionSampler::NoteOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 50 · prototype

```
UE_API void FFusionSampler::NoteOff(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655483)

<a id="sym-656319"></a>

## FFusionSampler::NoteOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 51 · prototype

```
UE_API void FFusionSampler::NoteOffWithFrameOffset(FMidiVoiceId InVoiceId,int8 InMidiNoteNumber,int8 InMidiChannel=0,int32 InNumFrames=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655484)

<a id="sym-656320"></a>

## FFusionSampler::SetExtraPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 52 · prototype

```
UE_API void FFusionSampler::SetExtraPitchBend(float Semitones,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655530)

<a id="sym-656321"></a>

## FFusionSampler::GetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 53 · prototype

```
UE_API float FFusionSampler::GetPitchBend(int8 InMidiChannel=0) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655522)

<a id="sym-656322"></a>

## FFusionSampler::SetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 54 · prototype

```
UE_API void FFusionSampler::SetPitchBend(float Value,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655523)

<a id="sym-656323"></a>

## FFusionSampler::GetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 55 · prototype

```
UE_API void FFusionSampler::GetController(Harmonix::Midi::Constants::EControllerID InController,int8 & OutMsb,int8 & OutLsb,int8 InMidiChannel=0) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655544)

<a id="sym-656324"></a>

## FFusionSampler::SetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 58 · prototype

```
UE_API void FFusionSampler::SetMidiChannelVolume(float InVolume,float InSeconds=0.0f,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655531)

Комментарий исходника

```
Mix Volume (dB) and associated linear gain (0,1]
```

<a id="sym-656325"></a>

## FFusionSampler::GetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 59 · prototype

```
UE_API float FFusionSampler::GetMidiChannelVolume(int8 InMidiChannel=0) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655532)

<a id="sym-656326"></a>

## FFusionSampler::SetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 60 · prototype

```
UE_API void FFusionSampler::SetMidiChannelGain(float InGain,float InSeconds=0.0f,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655534)

<a id="sym-656327"></a>

## FFusionSampler::GetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 61 · prototype

```
UE_API float FFusionSampler::GetMidiChannelGain(int8 InMidiChannel=0) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655535)

<a id="sym-656328"></a>

## FFusionSampler::SetMidiChannelMute

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 62 · prototype

```
UE_API void FFusionSampler::SetMidiChannelMute(bool InMute,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655536)

<a id="sym-656329"></a>

## FFusionSampler::GetMidiChannelMute

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 63 · function

```
bool FFusionSampler::GetMidiChannelMute(int8 InMidiChannel=0) const
```

AST · строки 63–63

```
63 Возвращает MidiChannelMuted
```

<a id="sym-656330"></a>

## FFusionSampler::GetMaxNumVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 65 · prototype

```
UE_API int32 FFusionSampler::GetMaxNumVoices() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655508)

<a id="sym-656331"></a>

## FFusionSampler::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 66 · function

```
int32 FFusionSampler::GetNumVoicesInUse() const
```

AST · строки 66–66

```
66 Возвращает (int32)(ActiveVoices.Num())
```

<a id="sym-656332"></a>

## FFusionSampler::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 67 · prototype

```
UE_API int32 FFusionSampler::GetNumVoicesInUse(FFusionVoice ** vArray) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655511)

<a id="sym-656333"></a>

## FFusionSampler::KillAllVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 68 · prototype

```
UE_API void FFusionSampler::KillAllVoices()
```

[Разбор связанной реализации](symbols-0656.md#sym-655497)

<a id="sym-656334"></a>

## FFusionSampler::AllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 69 · prototype

```
UE_API void FFusionSampler::AllNotesOff()
```

[Разбор связанной реализации](symbols-0656.md#sym-655498)

<a id="sym-656335"></a>

## FFusionSampler::AllNotesOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 70 · prototype

```
UE_API void FFusionSampler::AllNotesOffWithFrameOffset(int32 InNumFrames=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655499)

<a id="sym-656336"></a>

## FFusionSampler::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 73 · prototype

```
UE_API void FFusionSampler::SetSpeed(float Speed,bool MaintainPitch=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655485)

Комментарий исходника

```
Sets modulation and sample playback speed when maintainPitch is false. Otherwise it's 1.0.
```

<a id="sym-656337"></a>

## FFusionSampler::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 76 · function

```
float FFusionSampler::GetSpeed(bool * MaintainPitchOut=nullptr)
```

AST · строки 76–83

```
78 Если (MaintainPitchOut != nullptr)
80   Записывает в *MaintainPitchOut значение MaintainPitchWhenSpeedChanges
82 Возвращает Speed
```

<a id="sym-656338"></a>

## FFusionSampler::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 85 · prototype

```
UE_API void FFusionSampler::SetTempo(float BPM)
```

[Разбор связанной реализации](symbols-0656.md#sym-655486)

<a id="sym-656339"></a>

## FFusionSampler::SetQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 86 · prototype

```
UE_API void FFusionSampler::SetQuarterNote(float QuarterNote)
```

[Разбор связанной реализации](symbols-0656.md#sym-655487)

<a id="sym-656340"></a>

## FFusionSampler::GetQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 87 · function

```
float FFusionSampler::GetQuarterNote() const
```

AST · строки 87–87

```
87 Возвращает CurrentQuarterNote
```

<a id="sym-656341"></a>

## FFusionSampler::GetSubtsreamGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 89 · function

```
float FFusionSampler::GetSubtsreamGain(int32 Index)
```

AST · строки 89–97

```
91 Если (Index >= kMaxSubstreams)
93   Возвращает 1.0f
96 Возвращает SubstreamGain[Index]
```

<a id="sym-656342"></a>

## FFusionSampler::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 99 · prototype

```
UE_API void FFusionSampler::SetSampleRate(float InSampleRateHz)
```

[Разбор связанной реализации](symbols-0656.md#sym-655504)

<a id="sym-656343"></a>

## FFusionSampler::GetSubstreamGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 101 · function

```
float FFusionSampler::GetSubstreamGain(int32 Index) const
```

AST · строки 101–108

```
103 Если (Index >= kMaxSubstreams)
105   Возвращает 1.0f
107 Возвращает SubstreamGain[Index]
```

<a id="sym-656344"></a>

## FFusionSampler::GetActiveKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 111 · prototype

```
UE_API TSet<int32> FFusionSampler::GetActiveKeyzones()
```

[Разбор связанной реализации](symbols-0656.md#sym-655551)

<a id="sym-656345"></a>

## FFusionSampler::SetRawTransposition

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 114 · function

```
void FFusionSampler::SetRawTransposition(int32 SemiTones)
```

Выполняет присваивание Transposition из SemiTones. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Transposition значение SemiTones
```

<a id="sym-656346"></a>

## FFusionSampler::GetRawTransposition

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 115 · function

```
int32 FFusionSampler::GetRawTransposition() const
```

AST · строки 115–115

```
115 Возвращает Transposition
```

<a id="sym-656347"></a>

## FFusionSampler::SetRawPitchMultiplier

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 116 · function

```
void FFusionSampler::SetRawPitchMultiplier(float RawPitch)
```

Выполняет присваивание RawPitchMultiplier из RawPitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в RawPitchMultiplier значение RawPitch
```

<a id="sym-656348"></a>

## FFusionSampler::GetRawPitchMultiplier

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 117 · function

```
float FFusionSampler::GetRawPitchMultiplier() const
```

AST · строки 117–117

```
117 Возвращает RawPitchMultiplier
```

<a id="sym-656349"></a>

## FFusionSampler::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 119 · function

```
void FFusionSampler::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-656350"></a>

## FFusionSampler::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 120 · function

```
int32 FFusionSampler::GetTicksPerQuarterNote() const
```

AST · строки 120–120

```
120 Возвращает TicksPerQuarterNote
```

<a id="sym-656351"></a>

## FFusionSampler::ResetInstrumentStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 126 · prototype

```
UE_API void FFusionSampler::ResetInstrumentStateImpl()
```

[Разбор связанной реализации](symbols-0656.md#sym-655505)

Комментарий исходника

```
*************************************************************************
These are overrides from VirtualInstrument
```

<a id="sym-656352"></a>

## FFusionSampler::ResetMidiStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 127 · prototype

```
UE_API void FFusionSampler::ResetMidiStateImpl()
```

[Разбор связанной реализации](symbols-0656.md#sym-655506)

<a id="sym-656353"></a>

## FFusionSampler::Set7BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 128 · prototype

```
UE_API void FFusionSampler::Set7BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int8 Value,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655546)

<a id="sym-656354"></a>

## FFusionSampler::Set14BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 129 · prototype

```
UE_API void FFusionSampler::Set14BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int16 Value,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655547)

<a id="sym-656355"></a>

## FFusionSampler::SetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 134 · prototype

```
UE_API void FFusionSampler::SetController(Harmonix::Midi::Constants::EControllerID InController,float InValue)
```

[Разбор связанной реализации](symbols-0656.md#sym-655545)

Комментарий исходника

```
NOTE: This next function's InValue is NOT some standard midi value. By the time it is called it is assumed
the units and range of InValue are correct for the given controller id. So, for example, if InController
is MidiConstants::LFO0Frequency than InValue is treated as Hz!
```

<a id="sym-656356"></a>

## FFusionSampler::SetVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 136 · prototype

```
UE_API void FFusionSampler::SetVoicePool(FSharedFusionVoicePoolPtr InPool,bool NoCallbacks)
```

[Разбор связанной реализации](symbols-0656.md#sym-655475)

<a id="sym-656357"></a>

## FFusionSampler::GetVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 137 · function

```
FSharedFusionVoicePoolPtr FFusionSampler::GetVoicePool() const
```

AST · строки 137–137

```
137 Возвращает VoicePool
```

<a id="sym-656358"></a>

## FFusionSampler::VoicePoolWillDestruct

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 138 · prototype

```
UE_API void FFusionSampler::VoicePoolWillDestruct(const FFusionVoicePool * InPool)
```

[Разбор связанной реализации](symbols-0656.md#sym-655476)

<a id="sym-656359"></a>

## FFusionSampler::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 140 · prototype

```
UE_API void FFusionSampler::Process(uint32 InSliceIndex,uint32 InSubSliceIndex,TAudioBuffer<float> & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655543)

<a id="sym-656360"></a>

## FFusionSampler::CanProcessFromWorkerThread

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 141 · function

```
bool FFusionSampler::CanProcessFromWorkerThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-656361"></a>

## FFusionSampler::SetPatch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 143 · prototype

```
UE_API void FFusionSampler::SetPatch(FFusionPatchDataProxy::NodePtr PatchData)
```

[Разбор связанной реализации](symbols-0656.md#sym-655500)

<a id="sym-656362"></a>

## FFusionSampler::GetPatchPath

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 145 · prototype

```
UE_API FString FFusionSampler::GetPatchPath() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655550)

<a id="sym-656363"></a>

## FFusionSampler::ApplyPatchSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 149 · prototype

```
UE_API void FFusionSampler::ApplyPatchSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655501)

Комментарий исходника

```
apply all settings from the patch.
call whenever the patch is set
```

<a id="sym-656364"></a>

## FFusionSampler::SetFineTuneCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 151 · prototype

```
UE_API void FFusionSampler::SetFineTuneCents(float cents)
```

[Разбор связанной реализации](symbols-0656.md#sym-655520)

<a id="sym-656365"></a>

## FFusionSampler::GetFineTuneCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 152 · prototype

```
UE_API float FFusionSampler::GetFineTuneCents() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655521)

<a id="sym-656366"></a>

## FFusionSampler::SetPortamentoMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 161 · prototype

```
UE_API void FFusionSampler::SetPortamentoMode(EPortamentoMode InMode)
```

[Разбор связанной реализации](symbols-0656.md#sym-655513)

<a id="sym-656367"></a>

## FFusionSampler::GetPortamentoMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 162 · prototype

```
UE_API EPortamentoMode FFusionSampler::GetPortamentoMode() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655514)

<a id="sym-656368"></a>

## FFusionSampler::SetIsPortamentoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 163 · prototype

```
UE_API void FFusionSampler::SetIsPortamentoEnabled(bool InEnabled)
```

[Разбор связанной реализации](symbols-0656.md#sym-655512)

<a id="sym-656369"></a>

## FFusionSampler::GetIsPortamentoEnabled

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 164 · function

```
bool FFusionSampler::GetIsPortamentoEnabled() const
```

AST · строки 164–164

```
164 Возвращает IsPortamentoEnabled
```

<a id="sym-656370"></a>

## FFusionSampler::SetPortamentoTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 165 · prototype

```
UE_API void FFusionSampler::SetPortamentoTime(float InTimeSec)
```

[Разбор связанной реализации](symbols-0656.md#sym-655515)

<a id="sym-656371"></a>

## FFusionSampler::GetPortamentoTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 167 · prototype

```
UE_API float FFusionSampler::GetPortamentoTime() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655516)

Комментарий исходника

```
returns time in seconds
```

<a id="sym-656372"></a>

## FFusionSampler::GetCurrentPortamentoPitch

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 168 · prototype

```
UE_API float FFusionSampler::GetCurrentPortamentoPitch() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655517)

<a id="sym-656373"></a>

## FFusionSampler::SetStartPointMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 170 · prototype

```
UE_API void FFusionSampler::SetStartPointMs(float InStartPointOffsetMs)
```

[Разбор связанной реализации](symbols-0656.md#sym-655540)

<a id="sym-656374"></a>

## FFusionSampler::GetStartPointMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 171 · prototype

```
UE_API float FFusionSampler::GetStartPointMs() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655541)

<a id="sym-656375"></a>

## FFusionSampler::SetMaxNumVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 174 · prototype

```
UE_API void FFusionSampler::SetMaxNumVoices(int32)
```

[Разбор связанной реализации](symbols-0656.md#sym-655509)

Комментарий исходника

```
This is a soft limit, so old voices will be released instead of killed
```

<a id="sym-656376"></a>

## FFusionSampler::RelinquishVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 175 · prototype

```
UE_API bool FFusionSampler::RelinquishVoice(FFusionVoice * InVoice)
```

[Разбор связанной реализации](symbols-0656.md#sym-655510)

<a id="sym-656377"></a>

## FFusionSampler::ProcessCallWillProduceSilence

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 177 · function

```
bool FFusionSampler::ProcessCallWillProduceSilence() const
```

AST · строки 177–177

```
177 Возвращает ActiveVoices.Num() == 0
```

<a id="sym-656378"></a>

## FFusionSampler::SetPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 179 · prototype

```
UE_API void FFusionSampler::SetPan(const FPannerDetails & pan)
```

[Разбор связанной реализации](symbols-0656.md#sym-655519)

<a id="sym-656379"></a>

## FFusionSampler::GetPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 180 · prototype

```
UE_API const FPannerDetails & FFusionSampler::GetPan() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655518)

<a id="sym-656380"></a>

## FFusionSampler::GetMinPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 185 · prototype

```
UE_API float FFusionSampler::GetMinPitchBendCents() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655524)

<a id="sym-656381"></a>

## FFusionSampler::SetMinPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 186 · prototype

```
UE_API void FFusionSampler::SetMinPitchBendCents(float Value)
```

[Разбор связанной реализации](symbols-0656.md#sym-655525)

<a id="sym-656382"></a>

## FFusionSampler::GetMaxPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 187 · prototype

```
UE_API float FFusionSampler::GetMaxPitchBendCents() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655526)

<a id="sym-656383"></a>

## FFusionSampler::SetMaxPitchBendCents

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 188 · prototype

```
UE_API void FFusionSampler::SetMaxPitchBendCents(float Value)
```

[Разбор связанной реализации](symbols-0656.md#sym-655527)

<a id="sym-656384"></a>

## FFusionSampler::GetPitchBendFactor

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 192 · prototype

```
UE_API float FFusionSampler::GetPitchBendFactor() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655528)

Комментарий исходника

```
returns the multiplicative factor used to change the rate of sample frame increment
to hit the current pitch bend settings
```

<a id="sym-656385"></a>

## FFusionSampler::GetMidiChannelMuteGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 194 · function

```
float FFusionSampler::GetMidiChannelMuteGain() const
```

Возвращает результат MidiChannelMuteGainRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает MidiChannelMuteGainRamper.GetCurrent()
```

<a id="sym-656386"></a>

## FFusionSampler::GetTrimVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 196 · prototype

```
UE_API float FFusionSampler::GetTrimVolume() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655537)

<a id="sym-656387"></a>

## FFusionSampler::SetTrimVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 197 · prototype

```
UE_API void FFusionSampler::SetTrimVolume(float Value)
```

[Разбор связанной реализации](symbols-0656.md#sym-655538)

<a id="sym-656388"></a>

## FFusionSampler::GetTrimGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 198 · prototype

```
UE_API float FFusionSampler::GetTrimGain() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655539)

<a id="sym-656389"></a>

## FFusionSampler::GetRampedExpression

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 200 · function

```
float FFusionSampler::GetRampedExpression() const
```

Возвращает результат ExpressionGainRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает ExpressionGainRamper.GetCurrent()
```

<a id="sym-656390"></a>

## FFusionSampler::GetRampedPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 201 · function

```
float FFusionSampler::GetRampedPitchBend() const
```

Возвращает результат PitchBendRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает PitchBendRamper.GetCurrent()
```

<a id="sym-656391"></a>

## FFusionSampler::SetMidiExpressionGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 203 · prototype

```
UE_API void FFusionSampler::SetMidiExpressionGain(float InGain,float InSeconds=0.0f,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655533)

<a id="sym-656392"></a>

## FFusionSampler::PrepareToProcess

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 206 · prototype

```
UE_API void FFusionSampler::PrepareToProcess(uint32 numSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655542)

Комментарий исходника

```
Updates time-based state.
```

<a id="sym-656393"></a>

## FFusionSampler::UpdatePitchBendFactor

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 208 · prototype

```
UE_API void FFusionSampler::UpdatePitchBendFactor()
```

[Разбор связанной реализации](symbols-0656.md#sym-655529)

<a id="sym-656394"></a>

## FFusionSampler::UpdateVoiceLfos

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 209 · prototype

```
UE_API void FFusionSampler::UpdateVoiceLfos()
```

[Разбор связанной реализации](symbols-0656.md#sym-655548)

<a id="sym-656395"></a>

## FFusionSampler::ProcessNoteActions

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 212 · prototype

```
UE_API void FFusionSampler::ProcessNoteActions(int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655491)

Комментарий исходника

```
Pending note actions...
```

<a id="sym-656396"></a>

## FFusionSampler::ResetNoteActions

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 213 · prototype

```
UE_API void FFusionSampler::ResetNoteActions(bool ClearNotes)
```

[Разбор связанной реализации](symbols-0656.md#sym-655488)

<a id="sym-656397"></a>

## FFusionSampler::ResetNoteStatus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 214 · prototype

```
UE_API void FFusionSampler::ResetNoteStatus()
```

[Разбор связанной реализации](symbols-0656.md#sym-655490)

<a id="sym-656398"></a>

## FFusionSampler::GatherMatchingKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 218 · prototype

```
UE_API int32 FFusionSampler::GatherMatchingKeyzones(uint8 TransposedNote,uint8 InVelocity,bool IsNoteOn,const TArray<FKeyzoneSettings> & InKeyzones,uint16 * InMatchingZones)
```

[Разбор связанной реализации](symbols-0656.md#sym-655492)

Комментарий исходника

```
internal note on/off functions
only called on audio thread
```

<a id="sym-656399"></a>

## FFusionSampler::StartNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 219 · prototype

```
UE_API int32 FFusionSampler::StartNote(FMidiVoiceId InVoiceId,uint8 InMidiNoteNumber,uint8 InVelocity,bool IsNoteOn,int32 InEventTick,int32 InTriggerTick,float InOffsetMs)
```

[Разбор связанной реализации](symbols-0656.md#sym-655493)

<a id="sym-656400"></a>

## FFusionSampler::StopNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 221 · prototype

```
UE_API TArray<uint8> FFusionSampler::StopNote(FMidiVoiceId InVoiceId,uint8 LastVelocity)
```

[Разбор связанной реализации](symbols-0656.md#sym-655496)

Комментарий исходника

```
Note: StopNote returns a TArray of midi notes that where stopped so the called can check to see if there are any key-off keyzoned that need to be triggered
```

<a id="sym-656401"></a>

## FFusionSampler::TryKeyOnZone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 223 · prototype

```
UE_API bool FFusionSampler::TryKeyOnZone(FMidiVoiceId InVoiceId,uint8 InTriggeredNote,uint8 InTransposedNote,uint8 InVelocity,int32 InEventTick,int32 InTriggerTick,float InOffsetMs,const FKeyzoneSettings * keyzone)
```

[Разбор связанной реализации](symbols-0656.md#sym-655494)

<a id="sym-656402"></a>

## FFusionSampler::UpdateVoicesForEnvelopeOrderChange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 372 · prototype

```
UE_API void FFusionSampler::UpdateVoicesForEnvelopeOrderChange()
```

[Разбор связанной реализации](symbols-0656.md#sym-655549)

<a id="sym-656403"></a>

## FFusionSampler::SetSubstreamMidiGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSampler.h, строка 376 · prototype

```
UE_API void FFusionSampler::SetSubstreamMidiGain(int32 InIndex,uint8 InMidiGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655552)

<a id="sym-656404"></a>

## UFusionSamplerConfig::GetVoiceConfigForPoolName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionSamplerConfig.h, строка 25 · prototype

```
UE_API FFusionVoiceConfig UFusionSamplerConfig::GetVoiceConfigForPoolName(FName PoolName) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655553)

<a id="sym-656405"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFusionVoice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656406"></a>

## FFusionVoiceFixLayout::~FFusionVoiceFixLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 34 · prototype

```
FFusionVoiceFixLayout::~FFusionVoiceFixLayout()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656407"></a>

## FFusionVoice::FFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 41 · prototype

```
FFusionVoice::FFusionVoice()
```

[Разбор связанной реализации](symbols-0656.md#sym-655555)

<a id="sym-656408"></a>

## FFusionVoice::~FFusionVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 42 · prototype

```
FFusionVoice::~FFusionVoice()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656409"></a>

## FFusionVoice::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 44 · prototype

```
void FFusionVoice::Init(FFusionVoicePool * InOwner,uint32 InDebugID)
```

[Разбор связанной реализации](symbols-0656.md#sym-655563)

<a id="sym-656410"></a>

## FFusionVoice::IsWaitingForAttack

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 50 · prototype

```
bool FFusionVoice::IsWaitingForAttack() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655571)

<a id="sym-656411"></a>

## FFusionVoice::IsInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 52 · prototype

```
bool FFusionVoice::IsInUse() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655572)

<a id="sym-656412"></a>

## FFusionVoice::AssignIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 56 · prototype

```
bool FFusionVoice::AssignIDs(FFusionSampler * InSampler,const FKeyzoneSettings * KeyZone,FMidiVoiceId NoteID,FRelinquishHandler Handler,TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> Shifter=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655557)

<a id="sym-656413"></a>

## FFusionVoice::GetPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 58 · function

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FFusionVoice::GetPitchShifter() const
```

AST · строки 58–58

```
58 Возвращает PitchShifter
```

<a id="sym-656414"></a>

## FFusionVoice::GetAdsrStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 60 · function

```
Harmonix::Dsp::Modulators::EAdsrStage FFusionVoice::GetAdsrStage() const
```

Возвращает результат AdsrVolume.GetStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает AdsrVolume.GetStage()
```

<a id="sym-656415"></a>

## FFusionVoice::GetAge

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 62 · function

```
uint32 FFusionVoice::GetAge() const
```

Возвращает результат AdsrVolume.GetAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает AdsrVolume.GetAge()
```

<a id="sym-656416"></a>

## FFusionVoice::GetVoiceID

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 63 · function

```
FMidiVoiceId FFusionVoice::GetVoiceID() const
```

AST · строки 63–63

```
63 Возвращает VoiceID
```

<a id="sym-656417"></a>

## FFusionVoice::GetTriggeredMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 64 · function

```
uint8 FFusionVoice::GetTriggeredMidiNote() const
```

AST · строки 64–64

```
64 Возвращает TriggeredMidiNote
```

<a id="sym-656418"></a>

## FFusionVoice::GetPlaybackPos

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 66 · function

```
double FFusionVoice::GetPlaybackPos() const
```

AST · строки 66–66

```
66 Возвращает SamplePos
```

<a id="sym-656419"></a>

## FFusionVoice::GetEndOfSampleData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 67 · function

```
double FFusionVoice::GetEndOfSampleData() const
```

AST · строки 67–67

```
67 Возвращает EndOfSampleData
```

<a id="sym-656420"></a>

## FFusionVoice::SetRelinquishHandler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 68 · function

```
void FFusionVoice::SetRelinquishHandler(FRelinquishHandler handler)
```

Выполняет присваивание RelinquishHandler из handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в RelinquishHandler значение handler
```

<a id="sym-656421"></a>

## FFusionVoice::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 75 · prototype

```
void FFusionVoice::SetPitchOffset(double numCents)
```

[Разбор связанной реализации](symbols-0656.md#sym-655564)

Комментарий исходника

```
offset the pitch of this voice by a (fractional) number of cents
call this only before calling attack.
@param numCents number of cents to move pitch
```

<a id="sym-656422"></a>

## FFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 78 · prototype

```
void FFusionVoice::AttackWithTargetNote(uint8 InMidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs=0.0f,const char * InFilePath=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655567)

<a id="sym-656423"></a>

## FFusionVoice::AttackWithTargetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 80 · prototype

```
void FFusionVoice::AttackWithTargetNote(uint8 InMidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double InStartPointMs=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-656424"></a>

## FFusionVoice::PlaySampleSlice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 83 · prototype

```
void FFusionVoice::PlaySampleSlice(float start,float end,float seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-656425"></a>

## FFusionVoice::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 86 · prototype

```
uint32 FFusionVoice::Process(uint32 sliceIndex,uint32 subsliceIndex,float ** output,uint32 numChannels,uint32 maxNumSamples,float speed=1.0f,float tempo=120.0f,bool MaintainPitchWhenSpeedChanges=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655577)

Комментарий исходника

```
this function is called on the audio thread to have the voice fill up the given buffer
```

<a id="sym-656426"></a>

## FFusionVoice::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 91 · prototype

```
void FFusionVoice::Release()
```

[Разбор связанной реализации](symbols-0656.md#sym-655560)

Комментарий исходника

```
puts the voice into release stage, which lets it ramp down.
the processor will free up this voice after ramp down
is complete.
```

<a id="sym-656427"></a>

## FFusionVoice::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 95 · prototype

```
void FFusionVoice::FastRelease()
```

[Разбор связанной реализации](symbols-0656.md#sym-655561)

Комментарий исходника

```
ramps down using a microfade to free up the voice as soon as possible
without an audible pop
```

<a id="sym-656428"></a>

## FFusionVoice::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 101 · prototype

```
void FFusionVoice::Kill()
```

[Разбор связанной реализации](symbols-0656.md#sym-655562)

Комментарий исходника

```
kill (and free up) the voice immediately with no ramp down.
this should only be called if the voice is known
to be silent anyway, or you ran out of sample data,
or you have no other choice.
```

<a id="sym-656429"></a>

## FFusionVoice::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 104 · prototype

```
bool FFusionVoice::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * keyzone=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655578)

Комментарий исходника

```
if keyzone is NULL (or not passed in), then all voices with the channel and note id will match
```

<a id="sym-656430"></a>

## FFusionVoice::GetTargetMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 105 · function

```
int32 FFusionVoice::GetTargetMidiNote()
```

Возвращает результат int32 с аргументами TargetMidiNote. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает int32(TargetMidiNote)
```

<a id="sym-656431"></a>

## FFusionVoice::UsesSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 107 · function

```
bool FFusionVoice::UsesSampler(const FFusionSampler * InSampler) const
```

Результат определяет оператор == для левого операнда InSampler и правого операнда MySampler.

AST · строки 107–110

```
109 Возвращает InSampler == MySampler
```

<a id="sym-656432"></a>

## FFusionVoice::GetSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 111 · function

```
FFusionSampler * FFusionVoice::GetSampler()
```

AST · строки 111–111

```
111 Возвращает MySampler
```

<a id="sym-656433"></a>

## FFusionVoice::UsesKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 112 · function

```
bool FFusionVoice::UsesKeyzone(const FKeyzoneSettings * InKeyzone) const
```

Результат определяет оператор == для левого операнда InKeyzone и правого операнда KeyZone.

AST · строки 112–115

```
114 Возвращает InKeyzone == KeyZone
```

<a id="sym-656434"></a>

## FFusionVoice::GetKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 116 · function

```
const FKeyzoneSettings * FFusionVoice::GetKeyzone() const
```

AST · строки 116–116

```
116 Возвращает KeyZone
```

<a id="sym-656435"></a>

## FFusionVoice::GetCombinedAudioLevel

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 118 · function

```
float FFusionVoice::GetCombinedAudioLevel()
```

AST · строки 118–118

```
118 Возвращает MaxAudioLevel
```

<a id="sym-656436"></a>

## FFusionVoice::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 120 · prototype

```
void FFusionVoice::SetupLfo(uint8 Index,const FLfoSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655558)

<a id="sym-656437"></a>

## FFusionVoice::Priority

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 122 · function

```
uint8 FFusionVoice::Priority()
```

Выбирает возвращаемое выражение по условию KeyZone. При истинном условии вычисляется KeyZone->Priority, при ложном — 255.

AST · строки 122–125

```
124 Возвращает KeyZone ? KeyZone->Priority : 255
```

<a id="sym-656438"></a>

## FFusionVoice::SetSampler

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 129 · prototype

```
void FFusionVoice::SetSampler(FFusionSampler * InSampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655565)

Комментарий исходника

```
used by the voice aliasing system if this real voice
is passed around amoung virtual voices...
```

<a id="sym-656439"></a>

## FFusionVoice::SetPitchShiftForMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 131 · prototype

```
void FFusionVoice::SetPitchShiftForMidiNote(uint8 InNote)
```

[Разбор связанной реализации](symbols-0656.md#sym-655566)

<a id="sym-656440"></a>

## FFusionVoice::IsAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 133 · function

```
bool FFusionVoice::IsAlias() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-656441"></a>

## FFusionVoice::IsRendererForAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 134 · function

```
bool FFusionVoice::IsRendererForAlias() const
```

AST · строки 134–134

```
134 Возвращает bIsRendererForAlias
```

<a id="sym-656442"></a>

## FFusionVoice::SetIsRendererForAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 135 · function

```
void FFusionVoice::SetIsRendererForAlias(bool InIsRenderer)
```

Выполняет присваивание bIsRendererForAlias из InIsRenderer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в bIsRendererForAlias значение InIsRenderer
```

<a id="sym-656443"></a>

## FFusionVoice::HasBeenRelinquished

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 136 · function

```
bool FFusionVoice::HasBeenRelinquished() const
```

Возвращает результат применения оператора ! к RelinquishHandler.

AST · строки 136–136

```
136 Возвращает !RelinquishHandler
```

<a id="sym-656444"></a>

## FFusionVoice::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 148 · prototype

```
void FFusionVoice::SetSampleRate(double InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655556)

<a id="sym-656445"></a>

## FFusionVoice::PrepareWithPitchOffsetAndGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 150 · prototype

```
void FFusionVoice::PrepareWithPitchOffsetAndGain(double InPitchOffsetCents,float InGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655569)

<a id="sym-656446"></a>

## FFusionVoice::ApplyModsToFilter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 151 · prototype

```
void FFusionVoice::ApplyModsToFilter(bool forceSet)
```

[Разбор связанной реализации](symbols-0656.md#sym-655574)

<a id="sym-656447"></a>

## FFusionVoice::AggregatePansSetTargetAndRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 152 · prototype

```
void FFusionVoice::AggregatePansSetTargetAndRamp(float InTotalGain,bool InSnap=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655570)

<a id="sym-656448"></a>

## FFusionVoice::ComputeOctaveShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 154 · prototype

```
float FFusionVoice::ComputeOctaveShift()
```

[Разбор связанной реализации](symbols-0656.md#sym-655573)

Комментарий исходника

```
the number of octaves to shuft the filter frequency
```

<a id="sym-656449"></a>

## FFusionVoice::Attack

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 157 · prototype

```
void FFusionVoice::Attack()
```

[Разбор связанной реализации](symbols-0656.md#sym-655559)

Комментарий исходника

```
start the note (call after preparing the voice)
```

<a id="sym-656450"></a>

## FFusionVoice::UpdateFilterSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 159 · prototype

```
void FFusionVoice::UpdateFilterSettings(void * thisPointer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655575)

<a id="sym-656451"></a>

## FFusionVoice::RestoreFilterGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 160 · prototype

```
void FFusionVoice::RestoreFilterGain(void * thisPointer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655576)

<a id="sym-656452"></a>

## FFusionVoice::BuildGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoice.h, строка 162 · prototype

```
void FFusionVoice::BuildGainMatrix(bool InSnap)
```

[Разбор связанной реализации](symbols-0656.md#sym-655568)

<a id="sym-656453"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFusionVoicePool,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656454"></a>

## FFusionVoiceConfig::FFusionVoiceConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 46 · function

```
FFusionVoiceConfig::FFusionVoiceConfig()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-656455"></a>

## FFusionVoiceConfig::FFusionVoiceConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 48 · function

```
FFusionVoiceConfig::FFusionVoiceConfig(uint32 InNumTotalVoices,uint32 InSoftVoiceLimit)
```

AST · строки 48–53

```
51 Инициализирует — : NumTotalVoices(InNumTotalVoices) , SoftVoiceLimit(InSoftVoiceLimit)
53 Пустое тело функции.
```

<a id="sym-656456"></a>

## FFusionVoicePool::GetDefault

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 60 · prototype

```
UE_API FSharedFusionVoicePoolPtr FFusionVoicePool::GetDefault(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655583)

<a id="sym-656457"></a>

## FFusionVoicePool::GetNamedPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 61 · prototype

```
UE_API FSharedFusionVoicePoolPtr FFusionVoicePool::GetNamedPool(FName InPoolName,float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655584)

<a id="sym-656458"></a>

## FFusionVoicePool::Create

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 62 · prototype

```
UE_API FSharedFusionVoicePoolPtr FFusionVoicePool::Create(const FFusionVoiceConfig & InConfig,float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655586)

<a id="sym-656459"></a>

## FFusionVoicePool::FFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 64 · function

```
FFusionVoicePool::FFusionVoicePool(float InSampleRate)
```

AST · строки 64–71

```
65 Инициализирует — : Voices(nullptr) , NumAllocatedVoices(0) , NumVoicesSetting(kDefaultPoolSize) , SoftVoiceLimit(kDefaultPoolSize) , PeakVoiceUsage(0) , SampleRate(InSampleRate)
71 Пустое тело функции.
```

<a id="sym-656460"></a>

## FFusionVoicePool::~FFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 73 · prototype

```
UE_API FFusionVoicePool::~FFusionVoicePool()
```

[Разбор связанной реализации](symbols-0656.md#sym-655587)

<a id="sym-656461"></a>

## FFusionVoicePool::HardAllocatateVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 75 · prototype

```
UE_API void FFusionVoicePool::HardAllocatateVoices()
```

[Разбор связанной реализации](symbols-0656.md#sym-655588)

<a id="sym-656462"></a>

## FFusionVoicePool::ReleaseHardAllocation

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 76 · prototype

```
UE_API void FFusionVoicePool::ReleaseHardAllocation()
```

[Разбор связанной реализации](symbols-0656.md#sym-655589)

<a id="sym-656463"></a>

## FFusionVoicePool::SetIsMultithreading

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 78 · prototype

```
UE_API void FFusionVoicePool::SetIsMultithreading(bool InIsMultithreaded)
```

[Разбор связанной реализации](symbols-0656.md#sym-655590)

<a id="sym-656464"></a>

## FFusionVoicePool::AddClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 81 · prototype

```
UE_API void FFusionVoicePool::AddClient(FFusionSampler * InSampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655591)

Комментарий исходника

```
let the FusionVoicePool know that you will need voices
```

<a id="sym-656465"></a>

## FFusionVoicePool::RemoveClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 84 · prototype

```
UE_API void FFusionVoicePool::RemoveClient(FFusionSampler * InSampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655592)

Комментарий исходника

```
let the FusionVoicePool know that you no longer need voices
```

<a id="sym-656466"></a>

## FFusionVoicePool::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 92 · prototype

```
UE_API uint32 FFusionVoicePool::GetNumVoicesInUse()
```

[Разбор связанной реализации](symbols-0656.md#sym-655593)

<a id="sym-656467"></a>

## FFusionVoicePool::GetNumVoicesAvailable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 100 · function

```
uint32 FFusionVoicePool::GetNumVoicesAvailable()
```

AST · строки 100–100

```
100 Возвращает NumAllocatedVoices
```

<a id="sym-656468"></a>

## FFusionVoicePool::HasVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 102 · prototype

```
UE_API bool FFusionVoicePool::HasVoice(FFusionSampler * InOwner,FMidiVoiceId InVoiceId)
```

[Разбор связанной реализации](symbols-0656.md#sym-655599)

<a id="sym-656469"></a>

## FFusionVoicePool::SetHardVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 108 · prototype

```
UE_API void FFusionVoicePool::SetHardVoiceLimit(uint32 InLimit)
```

[Разбор связанной реализации](symbols-0656.md#sym-655595)

Комментарий исходника

```
The number of voices to allocate for this pool.
@param limit the maximum number of voices that this pool can handle. (the number of voices to allocate)
```

<a id="sym-656470"></a>

## FFusionVoicePool::GetHardVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 113 · function

```
uint32 FFusionVoicePool::GetHardVoiceLimit() const
```

AST · строки 113–113

```
113 Возвращает NumVoicesSetting
```

<a id="sym-656471"></a>

## FFusionVoicePool::SetSoftVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 119 · prototype

```
UE_API void FFusionVoicePool::SetSoftVoiceLimit(uint32 InLimit)
```

[Разбор связанной реализации](symbols-0656.md#sym-655594)

Комментарий исходника

```
The number of voices to allow before automatically releasing excess voices.
@param limit the maximum number of voices to allow before fast-releasing
```

<a id="sym-656472"></a>

## FFusionVoicePool::GetSoftVoiceLimit

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 124 · function

```
uint32 FFusionVoicePool::GetSoftVoiceLimit() const
```

AST · строки 124–124

```
124 Возвращает SoftVoiceLimit
```

<a id="sym-656473"></a>

## FFusionVoicePool::SetFormantVolumeCorrection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 126 · prototype

```
UE_API void FFusionVoicePool::SetFormantVolumeCorrection(float dBperHalfStepUp,float dBperHalfStepDown,float dBMaxUp,float dBMaxDown)
```

[Разбор связанной реализации](symbols-0656.md#sym-655596)

<a id="sym-656474"></a>

## FFusionVoicePool::GetPeakVoiceUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 128 · function

```
uint32 FFusionVoicePool::GetPeakVoiceUsage()
```

AST · строки 128–132

```
130 Вызывает GetNumVoicesInUse()
131 Возвращает PeakVoiceUsage
```

<a id="sym-656475"></a>

## FFusionVoicePool::ResetPeakVoiceUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 134 · function

```
void FFusionVoicePool::ResetPeakVoiceUsage()
```

AST · строки 134–138

```
136 Записывает в PeakVoiceUsage значение 0
137 Вызывает GetNumVoicesInUse()
```

<a id="sym-656476"></a>

## FFusionVoicePool::GetFreeVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 147 · prototype

```
UE_API FFusionVoice * FFusionVoicePool::GetFreeVoice(FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone,TFunction<bool (FFusionVoice *)> Handler,IStretcherAndPitchShifterFactory * PitchShifterFactory,bool AllowAlias=true,bool IsRendererForAlias=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655598)

Комментарий исходника

```
THIS PROBABLY SHOULD BE PRIVATE. IT IS USED BY NOTE ON.
NOT AN IDEAL ARGUMENT SIGNATURE FOR PUBLIC CONSUMPTION.
pass in a channel and note id to assign to the voice.
also pass in the keyzone that the voice should use.
any active voices with a matching set of IDs will be put into release stage.
a voice might get killed (stopped instantly) if there are not enough free voices.
returns null if there is no patch assigned to the channel.
```

<a id="sym-656477"></a>

## FFusionVoicePool::ReleaseShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 156 · prototype

```
UE_API void FFusionVoicePool::ReleaseShifter(TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> InShifter)
```

[Разбор связанной реализации](symbols-0656.md#sym-655597)

<a id="sym-656478"></a>

## FFusionVoicePool::FastReleaseExcessVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 166 · prototype

```
UE_API uint32 FFusionVoicePool::FastReleaseExcessVoices(FFusionSampler * InSampler=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655600)

Комментарий исходника

```
Fast releases voices that have exceeded the soft limit for the pool (or the channel).
If no channel is specified, then voices assigned to any channel are candidates for
being fast-released. If a specific channel is specified, then only voices being used by that
channel may be fast released.
@param channel (optional) restrict the voice candidates for release to the ones uses by a specific channel.
@returns the number of voices currently being used by the pool (or by the specified channel)
```

<a id="sym-656479"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 169 · prototype

```
UE_API void FFusionVoicePool::KillVoices()
```

[Разбор связанной реализации](symbols-0656.md#sym-655601)

Комментарий исходника

```
instantly stops all voices with no release stage
```

<a id="sym-656480"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 171 · prototype

```
UE_API void FFusionVoicePool::KillVoices(const FFusionSampler * InSampler,bool NoCallbacks)
```

[Разбор связанной реализации](symbols-0656.md#sym-655602)

Комментарий исходника

```
void KillVoices(const MultiInstrument*);
```

<a id="sym-656481"></a>

## FFusionVoicePool::KillVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 172 · prototype

```
UE_API void FFusionVoicePool::KillVoices(const FKeyzoneSettings * InKeyzoneSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655603)

<a id="sym-656482"></a>

## FFusionVoicePool::GetVoice

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 174 · prototype

```
UE_API FFusionVoice * FFusionVoicePool::GetVoice(uint32 VoiceIdx)
```

[Разбор связанной реализации](symbols-0656.md#sym-655604)

<a id="sym-656483"></a>

## FFusionVoicePool::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 176 · function

```
float FFusionVoicePool::GetSampleRate() const
```

AST · строки 176–176

```
176 Возвращает SampleRate
```

<a id="sym-656484"></a>

## FFusionVoicePool::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 177 · prototype

```
UE_API void FFusionVoicePool::SetSampleRate(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655580)

<a id="sym-656485"></a>

## FFusionVoicePool::Lock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 179 · prototype

```
UE_API void FFusionVoicePool::Lock()
```

[Разбор связанной реализации](symbols-0656.md#sym-655581)

<a id="sym-656486"></a>

## FFusionVoicePool::Unlock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 180 · prototype

```
UE_API void FFusionVoicePool::Unlock()
```

[Разбор связанной реализации](symbols-0656.md#sym-655582)

<a id="sym-656487"></a>

## FFusionVoicePool::AllocVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 199 · prototype

```
UE_API void FFusionVoicePool::AllocVoices()
```

[Разбор связанной реализации](symbols-0656.md#sym-655605)

<a id="sym-656488"></a>

## FFusionVoicePool::CreateVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 200 · prototype

```
UE_API void FFusionVoicePool::CreateVoices(uint16 InMaxPolyphony)
```

[Разбор связанной реализации](symbols-0656.md#sym-655606)

<a id="sym-656489"></a>

## FFusionVoicePool::CreateShifters

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 201 · prototype

```
UE_API void FFusionVoicePool::CreateShifters()
```

[Разбор связанной реализации](symbols-0656.md#sym-655607)

<a id="sym-656490"></a>

## FFusionVoicePool::FreeVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/FusionVoicePool.h, строка 202 · prototype

```
UE_API void FFusionVoicePool::FreeVoices()
```

[Разбор связанной реализации](symbols-0656.md#sym-655608)

<a id="sym-656491"></a>

## FFusionPatchSettings::FFusionPatchSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/FusionPatchSettings.h, строка 40 · prototype

```
UE_API FFusionPatchSettings::FFusionPatchSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655609)

<a id="sym-656492"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogKeyzoneSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656493"></a>

## FKeyzoneSettings::FKeyzoneSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 45 · prototype

```
UE_API FKeyzoneSettings::FKeyzoneSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655611)

<a id="sym-656494"></a>

## FKeyzoneSettings::FKeyzoneSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 47 · function

```
FKeyzoneSettings::FKeyzoneSettings(const FKeyzoneArgs & InArgs)
```

Передаёт управление ApplyArgs с аргументами InArgs. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает ApplyArgs(InArgs)
```

<a id="sym-656495"></a>

## FKeyzoneSettings::~FKeyzoneSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 52 · prototype

```
UE_API FKeyzoneSettings::~FKeyzoneSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655612)

<a id="sym-656496"></a>

## FKeyzoneSettings::ApplyArgs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 54 · function

```
void FKeyzoneSettings::ApplyArgs(const FKeyzoneArgs & InArgs)
```

AST · строки 54–68

```
56 Записывает в RootNote значение InArgs.RootNote
57 Записывает в MinNote значение InArgs.MinNote
58 Записывает в MaxNote значение InArgs.MaxNote
59 Записывает в MinVelocity значение InArgs.MinVelocity
60 Записывает в MaxVelocity значение InArgs.MaxVelocity
61 Записывает в bUnpitched значение InArgs.bUnpitched
62 Записывает в bVelocityToGain значение InArgs.bVelocityToVolume
64 Записывает в TimeStretchConfig.bMaintainTime значение InArgs.bMaintainTime
65 Записывает в TimeStretchConfig.PitchShifter значение InArgs.PitchShifter
66 Записывает в TimeStretchConfig.bSyncTempo значение InArgs.bSyncTempo
67 Записывает в TimeStretchConfig.OriginalTempo значение InArgs.OriginalTempo
```

<a id="sym-656497"></a>

## FKeyzoneSettings::ContainsNoteAndVelocity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 144 · prototype

```
UE_API bool FKeyzoneSettings::ContainsNoteAndVelocity(uint8 InNote,uint8 InVelocity) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655614)

<a id="sym-656498"></a>

## FKeyzoneSettings::SetVolumeDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 145 · prototype

```
UE_API void FKeyzoneSettings::SetVolumeDb(float Db)
```

[Разбор связанной реализации](symbols-0656.md#sym-655615)

<a id="sym-656499"></a>

## FKeyzoneSettings::GetVolumeDb

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 146 · prototype

```
UE_API float FKeyzoneSettings::GetVolumeDb() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655616)

<a id="sym-656500"></a>

## FKeyzoneSettings::IsSingleton

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 147 · function

```
bool FKeyzoneSettings::IsSingleton() const
```

Результат определяет оператор != для левого операнда SingletonFusionVoicePool и правого операнда nullptr.

AST · строки 147–147

```
147 Возвращает SingletonFusionVoicePool != nullptr
```

<a id="sym-656501"></a>

## FKeyzoneSettings::IsNoteOnZone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 148 · function

```
bool FKeyzoneSettings::IsNoteOnZone() const
```

Возвращает результат применения оператора ! к bIsNoteOffZone.

AST · строки 148–148

```
148 Возвращает !bIsNoteOffZone
```

<a id="sym-656502"></a>

## FKeyzoneSettings::InitProxyData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/Settings/KeyzoneSettings.h, строка 150 · prototype

```
UE_API void FKeyzoneSettings::InitProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0656.md#sym-655613)

<a id="sym-656503"></a>

## FSingletonFusionVoicePool::FSingletonFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 33 · prototype

```
FSingletonFusionVoicePool::FSingletonFusionVoicePool(int32 InMaxInstances,FKeyzoneSettings & InKeyzoneRef)
```

[Разбор связанной реализации](symbols-0656.md#sym-655617)

<a id="sym-656504"></a>

## FSingletonFusionVoicePool::~FSingletonFusionVoicePool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 34 · prototype

```
FSingletonFusionVoicePool::~FSingletonFusionVoicePool()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656505"></a>

## FSingletonFusionVoicePool::AllocateAlias

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 36 · prototype

```
FFusionVoice * FSingletonFusionVoicePool::AllocateAlias(FFusionVoicePool * InPool,FFusionSampler * InSampler,FMidiVoiceId InVoiceID,TFunction<bool (FFusionVoice *)> Handler,IStretcherAndPitchShifterFactory * PitchShifterFactory)
```

[Разбор связанной реализации](symbols-0656.md#sym-655619)

<a id="sym-656506"></a>

## FSingletonFusionVoicePool::IsDriver

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 42 · function

```
bool FSingletonFusionVoicePool::IsDriver(FAliasFusionVoice * InVoice) const
```

Результат определяет оператор == для левого операнда InVoice и правого операнда DriverVoice.

AST · строки 42–42

```
42 Возвращает InVoice == DriverVoice
```

<a id="sym-656507"></a>

## FSingletonFusionVoicePool::SamplerDisconnecting

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 44 · prototype

```
void FSingletonFusionVoicePool::SamplerDisconnecting(const FFusionSampler * Sampler)
```

[Разбор связанной реализации](symbols-0656.md#sym-655618)

<a id="sym-656508"></a>

## FSingletonFusionVoicePool::GetKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 46 · function

```
const FKeyzoneSettings & FSingletonFusionVoicePool::GetKeyzone() const
```

Границы Ctags · строки 46–46

```
46 Возвращает KeyzoneRef
```

<a id="sym-656509"></a>

## FSingletonFusionVoicePool::GetPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 48 · prototype

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> FSingletonFusionVoicePool::GetPitchShifter() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655621)

<a id="sym-656510"></a>

## FSingletonFusionVoicePool::GetAdsrStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 50 · prototype

```
Harmonix::Dsp::Modulators::EAdsrStage FSingletonFusionVoicePool::GetAdsrStage(const FAliasFusionVoice * Requestor) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655622)

<a id="sym-656511"></a>

## FSingletonFusionVoicePool::SetPitchOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 51 · prototype

```
void FSingletonFusionVoicePool::SetPitchOffset(FAliasFusionVoice * Requestor,double NumCents)
```

[Разбор связанной реализации](symbols-0656.md#sym-655623)

<a id="sym-656512"></a>

## FSingletonFusionVoicePool::AttackWithTragetNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 54 · prototype

```
void FSingletonFusionVoicePool::AttackWithTragetNote(FAliasFusionVoice * Requestor,uint8 MidiNoteNumber,float InGain,int32 InEventTick,int32 InTriggerTick,double StartPointMs=0.0f,const char * FilePath=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-656513"></a>

## FSingletonFusionVoicePool::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 73 · prototype

```
void FSingletonFusionVoicePool::FastRelease(FAliasFusionVoice * Requestor)
```

[Разбор связанной реализации](symbols-0656.md#sym-655626)

<a id="sym-656514"></a>

## FSingletonFusionVoicePool::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 74 · prototype

```
void FSingletonFusionVoicePool::Kill(FAliasFusionVoice * Requestor)
```

[Разбор связанной реализации](symbols-0656.md#sym-655627)

<a id="sym-656515"></a>

## FSingletonFusionVoicePool::MatchesIDs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 75 · prototype

```
bool FSingletonFusionVoicePool::MatchesIDs(const FFusionSampler * InSampler,FMidiVoiceId InVoiceID,const FKeyzoneSettings * InKeyzone=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655628)

<a id="sym-656516"></a>

## FSingletonFusionVoicePool::UsesKeyzone

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 80 · prototype

```
bool FSingletonFusionVoicePool::UsesKeyzone(const FKeyzoneSettings * InKeyzone) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655629)

<a id="sym-656517"></a>

## FSingletonFusionVoicePool::SetupLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 82 · prototype

```
void FSingletonFusionVoicePool::SetupLfo(const FAliasFusionVoice * Requestor,int32 Index,const FLfoSettings & InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655630)

<a id="sym-656518"></a>

## FSingletonFusionVoicePool::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 83 · prototype

```
uint32 FSingletonFusionVoicePool::Process(FAliasFusionVoice * Requestor,uint32 SliceIndex,uint32 SubsliceIndex,float ** Output,uint32 InNumChannels,uint32 InMaxNumSamples,float InSpeed=1.0f,float InTempoBPM=120.0f,bool MaintainPitchWhenSpeedChanges=false)
```

[Разбор связанной реализации](symbols-0656.md#sym-655631)

<a id="sym-656519"></a>

## FSingletonFusionVoicePool::GetLock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 94 · function

```
FCriticalSection & FSingletonFusionVoicePool::GetLock()
```

Границы Ctags · строки 94–94

```
94 Возвращает PoolLock
```

<a id="sym-656520"></a>

## FSingletonFusionVoicePool::FCachedVoiceTracker::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 113 · function

```
FCachedVoiceTracker & FSingletonFusionVoicePool::FCachedVoiceTracker::operator =(const FCachedVoiceTracker & Other)
```

Границы Ctags · строки 113–120

```
115 Записывает в Voice значение Other.Voice
116 Записывает в SliceIndex значение Other.SliceIndex
117 Записывает в SubsliceIndex значение Other.SubsliceIndex
118 Записывает в NumFramesLastRendered значение Other.NumFramesLastRendered
119 Возвращает *this
```

<a id="sym-656521"></a>

## FSingletonFusionVoicePool::Relinquish

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/FusionSampler/SingletonFusionVoicePool.h, строка 132 · prototype

```
bool FSingletonFusionVoicePool::Relinquish(FFusionVoice * InVoice)
```

[Разбор связанной реализации](symbols-0656.md#sym-655632)

<a id="sym-656522"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGainMatrix,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656523"></a>

## FGainMatrix::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 21 · prototype

```
void FGainMatrix::Init()
```

[Разбор связанной реализации](symbols-0656.md#sym-655635)

<a id="sym-656524"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 23 · function

```
FGainMatrix::FGainMatrix()
```

AST · строки 23–27

```
25 Вызывает check(((size_t)GainsArray & 0xF) == 0)
26 Вызывает Set(1, 1, EAudioBufferChannelLayout::Raw, ESpeakerMask::UnspecifiedMono, 0.0f)
```

<a id="sym-656525"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 29 · function

```
FGainMatrix::FGainMatrix(EAudioBufferChannelLayout layout)
```

AST · строки 29–33

```
30 Инициализирует — : ChannelMask(0)
32 Вызывает check(((size_t)GainsArray & 0xF) == 0)
```

<a id="sym-656526"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 34 · function

```
FGainMatrix::FGainMatrix(EAudioBufferChannelLayout layout,float InGain)
```

AST · строки 34–39

```
36 Объявляет — using namespace HarmonixDsp;
37 Вызывает check(((size_t)GainsArray & 0xF) == 0)
38 Вызывает Set(FAudioBuffer::kMaxChannelsInAudioBuffer, FAudioBuffer::kMaxChannelsInAudioBuffer, layout, ESpeakerMask::AllSpeakers, InGain)
```

<a id="sym-656527"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 41 · function

```
FGainMatrix::FGainMatrix(int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout)
```

AST · строки 41–45

```
43 Вызывает check(((size_t)GainsArray & 0xF) == 0)
44 Вызывает Set(InNumInChannels, InNumOutChannels, InChannelLayout, ESpeakerMask::AllSpeakers, 0.0f)
```

<a id="sym-656528"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 47 · function

```
FGainMatrix::FGainMatrix(int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout,uint32 InChannelMask)
```

AST · строки 47–51

```
49 Вызывает check(((size_t)GainsArray & 0xF) == 0)
50 Вызывает Set(InNumInChannels, InNumOutChannels, InChannelLayout, InChannelMask, 0.0f)
```

<a id="sym-656529"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 53 · function

```
FGainMatrix::FGainMatrix(int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout,float InGain)
```

AST · строки 53–57

```
55 Вызывает check(((size_t)GainsArray & 0xF) == 0)
56 Вызывает Set(InNumInChannels, InNumOutChannels, InChannelLayout, ESpeakerMask::AllSpeakers, InGain)
```

<a id="sym-656530"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 59 · function

```
FGainMatrix::FGainMatrix(int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout,uint32 InChannelMask,float InGain)
```

AST · строки 59–63

```
61 Вызывает check(((size_t)GainsArray & 0xF) == 0)
62 Вызывает Set(InNumInChannels, InNumOutChannels, InChannelLayout, InChannelMask, InGain)
```

<a id="sym-656531"></a>

## FGainMatrix::GetNumInChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 65 · function

```
int32 FGainMatrix::GetNumInChannels() const
```

AST · строки 65–65

```
65 Возвращает NumInChannels
```

<a id="sym-656532"></a>

## FGainMatrix::GetNumOutChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 66 · function

```
int32 FGainMatrix::GetNumOutChannels() const
```

AST · строки 66–66

```
66 Возвращает NumOutChannels
```

<a id="sym-656533"></a>

## FGainMatrix::GetChannelMask

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 67 · function

```
uint32 FGainMatrix::GetChannelMask() const
```

AST · строки 67–67

```
67 Возвращает ChannelMask
```

<a id="sym-656534"></a>

## FGainMatrix::GetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 68 · function

```
EAudioBufferChannelLayout FGainMatrix::GetChannelLayout() const
```

AST · строки 68–68

```
68 Возвращает ChannelLayout
```

<a id="sym-656535"></a>

## FGainMatrix::SetFromMinusOneToOneSurroundPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 71 · prototype

```
void FGainMatrix::SetFromMinusOneToOneSurroundPan(float InGain,float InPan,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655638)

Комментарий исходника

```
pan -1 to 1
```

<a id="sym-656536"></a>

## FGainMatrix::SetFromPolarDegrees

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 72 · prototype

```
void FGainMatrix::SetFromPolarDegrees(float InGain,float InPan,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655639)

<a id="sym-656537"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 74 · prototype

```
void FGainMatrix::Set(float InGain,float InPanValue,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655641)

Комментарий исходника

```
pan in radians
```

<a id="sym-656538"></a>

## FGainMatrix::SetFromLegacyStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 76 · prototype

```
void FGainMatrix::SetFromLegacyStereo(float InGain,float InPan)
```

[Разбор связанной реализации](symbols-0656.md#sym-655636)

Комментарий исходника

```
pan -1 to 1
```

<a id="sym-656539"></a>

## FGainMatrix::SetFromNewStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 77 · prototype

```
void FGainMatrix::SetFromNewStereo(float InGain,float InPan,float InMax,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655637)

<a id="sym-656540"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 78 · prototype

```
void FGainMatrix::Set(float InGain,ESpeakerChannelAssignment InChannelAssignment,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655640)

<a id="sym-656541"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 79 · prototype

```
void FGainMatrix::Set(float InGain,const FPannerDetails & InPannerDetails,const FGainTable * InGainTable=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655642)

<a id="sym-656542"></a>

## FGainMatrix::Unity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 81 · function

```
const FGainMatrix & FGainMatrix::Unity()
```

Границы Ctags · строки 81–81

```
81 Возвращает *sUnity
```

<a id="sym-656543"></a>

## FGainMatrix::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 83 · function

```
void FGainMatrix::Configure(int32 InNumInChannels,const TAudioBuffer<float> & OutputBuffer)
```

AST · строки 83–89

```
85 Записывает в NumInChannels значение InNumInChannels
86 Записывает в NumOutChannels значение (int32)OutputBuffer.GetNumValidChannels()
87 Записывает в ChannelLayout значение OutputBuffer.GetChannelLayout()
88 Записывает в ChannelMask значение OutputBuffer.GetChannelMask()
```

<a id="sym-656544"></a>

## FGainMatrix::ConfigureForOutputBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 91 · function

```
void FGainMatrix::ConfigureForOutputBuffer(const TAudioBuffer<float> & OutputBuffer)
```

AST · строки 91–96

```
93 Записывает в NumOutChannels значение (int32)OutputBuffer.GetNumValidChannels()
94 Записывает в ChannelLayout значение OutputBuffer.GetChannelLayout()
95 Записывает в ChannelMask значение OutputBuffer.GetChannelMask()
```

<a id="sym-656545"></a>

## FGainMatrix::ApplyToBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 98 · function

```
void FGainMatrix::ApplyToBuffer(float * src,int32 inChannel,float * dest,int32 outChannel,int32 numFrames,bool clear=false) const
```

AST · строки 98–123

```
100 Вызывает checkSlow(inChannel < NumInChannels)
101 Вызывает checkSlow(outChannel < NumOutChannels)
103 Если (GainsArray[inChannel].f[outChannel] <= HarmonixDsp::kTinyGain)
105   Если (clear)
107     Вызывает FMemory::Memset(dest, 0, sizeof(float) * numFrames)
109   Завершает вызов без значения
112 Объявляет — VectorRegister4Float gain = VectorSetFloat1(GainsArray[inChannel].f[outChannel]);
113 Объявляет — VectorRegister4Float sample;
114 Объявляет — int32 slices = numFrames >> 2;
115 Цикл — for (int32 i = 0; i < slices; ++i)
117   Записывает в sample значение VectorLoadAligned(src)
118   Записывает в sample значение VectorMultiply(gain, sample)
119   Вызывает VectorStoreAligned(sample, dest)
120   Обновляет dest операцией += с 4
121   Обновляет src операцией += с 4
```

<a id="sym-656546"></a>

## FGainMatrix::ApplyAndAccumulateToBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 125 · function

```
void FGainMatrix::ApplyAndAccumulateToBuffer(float * src,int32 InChannel,float * dest,int32 OutChannel,int32 InNumFrames) const
```

AST · строки 125–150

```
127 Вызывает checkSlow(InChannel < NumInChannels)
128 Вызывает checkSlow(OutChannel < NumOutChannels)
129 Вызывает checkSlow(src != dest)
131 Если (GainsArray[InChannel].f[OutChannel] <= HarmonixDsp::kTinyGain)
133   Завершает вызов без значения
136 Объявляет — VectorRegister4Float gain = VectorSetFloat1(GainsArray[InChannel].f[OutChannel]);
137 Объявляет — VectorRegister4Float origSample;
138 Объявляет — VectorRegister4Float newSample;
139 Объявляет — int32 slices = InNumFrames >> 2;
140 Цикл — for (int32 i = 0; i < slices; ++i)
142   Записывает в newSample значение VectorLoadAligned(src)
143   Записывает в newSample значение VectorMultiply(gain, newSample)
144   Записывает в origSample значение VectorLoadAligned(dest)
145   Записывает в newSample значение VectorAdd(newSample, origSample)
146   Вызывает VectorStoreAligned(newSample, dest)
147   Обновляет dest операцией += с 4
148   Обновляет src операцией += с 4
```

<a id="sym-656547"></a>

## FGainMatrix::PanSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 152 · function

```
void FGainMatrix::PanSample(float sample,int32 InChannel,float * out,int32 InNumOutChannels)
```

AST · строки 152–164

```
154 Вызывает checkSlow(InNumOutChannels <= NumOutChannels)
155 Цикл — for (int32 ch = 0; ch < InNumOutChannels; ++ch)
157   Если (GainsArray[InChannel].f[ch] <= HarmonixDsp::kTinyGain)
159     Переходит к следующей итерации — continue;
162   Записывает в out[ch] значение sample * GainsArray[InChannel].f[ch]
```

<a id="sym-656548"></a>

## FGainMatrix::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 166 · function

```
FGainMatrix & FGainMatrix::Set(int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout layout,uint32 InChannelMask,float InGain)
```

Границы Ctags с фрагментами · строки 166–178

```
168 Записывает в NumInChannels значение InNumInChannels
169 Записывает в NumOutChannels значение InNumOutChannels
170 Записывает в ChannelLayout значение layout
171 Записывает в ChannelMask значение InChannelMask
172 Фрагмент с неоднозначным синтаксисом — operator=(0.0f)
172 Операция — ;
173 Цикл — for (int32 i = 0; i < NumInChannels; ++i)
175   Записывает в GainsArray[i].f[i % NumOutChannels] значение InGain
177 Возвращает *this
```

<a id="sym-656549"></a>

## FGainMatrix::FGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 180 · function

```
FGainMatrix::FGainMatrix(const FGainMatrix & start,const FGainMatrix & end,float lerpPos)
```

Передаёт управление Lerp с аргументами start, end, lerpPos. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Lerp(start, end, lerpPos)
```

<a id="sym-656550"></a>

## FGainMatrix::Lerp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 185 · function

```
FGainMatrix & FGainMatrix::Lerp(const FGainMatrix & start,const FGainMatrix & end,float lerpPos)
```

Границы Ctags · строки 185–211

```
187 Записывает в NumInChannels значение (start.NumInChannels < end.NumInChannels) ? start.NumInChannels : end.NumInChannels
188 Записывает в NumOutChannels значение (start.NumOutChannels < end.NumOutChannels) ? start.NumOutChannels : end.NumOutChannels
189 Ветка препроцессора — #ifdef HX_SIMD_NONE
190   Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
192     Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
194       Записывает в GainsArray[ich].f[och] значение start.GainsArray[ich].f[och] * (1.0f - lerpPos) + end.GainsArray[ich].f[och] * lerpPos
197   Ветка препроцессора — #else
198     Объявляет — VectorRegister4Float lerpA = VectorSetFloat1(1.0f - lerpPos);
199     Объявляет — VectorRegister4Float lerpB = VectorSetFloat1(lerpPos);
200     Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
202       Объявляет — VectorRegister4Float s = VectorMultiply(start.GainsArray[ich].simd[0], lerpA);
203       Объявляет — VectorRegister4Float e = VectorMultiply(end.GainsArray[ich].simd[0], lerpB);
204       Записывает в GainsArray[ich].simd[0] значение VectorAdd(s, e)
205       Записывает в s значение VectorMultiply(start.GainsArray[ich].simd[1], lerpA)
206       Записывает в e значение VectorMultiply(end.GainsArray[ich].simd[1], lerpB)
207       Записывает в GainsArray[ich].simd[1] значение VectorAdd(s, e)
210 Возвращает *this
```

<a id="sym-656551"></a>

## FGainMatrix::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 213 · function

```
FGainMatrix FGainMatrix::operator *(const FGainMatrix & Other) const
```

AST · строки 213–226

```
215 Объявляет — int32 numIch = (NumInChannels < Other.NumInChannels) ? NumInChannels : Other.NumInChannels;
216 Объявляет — int32 numOch = (NumOutChannels < Other.NumOutChannels) ? NumOutChannels : Other.NumOutChannels;
217 Объявляет — FGainMatrix result(numIch, numOch, ChannelLayout, ChannelMask);
218 Цикл — for (int32 ich = 0; ich < numIch; ++ich)
220   Цикл — for (int32 och = 0; och < numOch; ++och)
222     Записывает в result[ich].f[och] значение GainsArray[ich].f[och] * Other.GainsArray[ich].f[och]
225 Возвращает result
```

<a id="sym-656552"></a>

## FGainMatrix::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 228 · function

```
FGainMatrix FGainMatrix::operator *(const float & m) const
```

AST · строки 228–248

```
230 Объявляет — FGainMatrix result = *this;
231 Ветка препроцессора — #ifdef HX_SIMD_NONE
232   Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
234     Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
236       Записывает в result[ich].f[och] значение GainsArray[ich].f[och] * m
239   Ветка препроцессора — #else
240     Объявляет — VectorRegister4Float g = VectorSetFloat1(m);
241     Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
243       Записывает в result[ich].simd[0] значение VectorMultiply(GainsArray[ich].simd[0], g)
244       Записывает в result[ich].simd[1] значение VectorMultiply(GainsArray[ich].simd[1], g)
247 Возвращает result
```

<a id="sym-656553"></a>

## FGainMatrix::operator *=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 250 · function

```
FGainMatrix & FGainMatrix::operator *=(float gain)
```

Границы Ctags · строки 250–269

```
252 Ветка препроцессора — #ifdef HX_SIMD_NONE
253   Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
255     Цикл — for (int32 och = 0; och < NumOutChannels; ++och)
257       Обновляет GainsArray[ich].f[och] операцией *= с gain
260   Ветка препроцессора — #else
261     Объявляет — VectorRegister4Float g = VectorSetFloat1(gain);
262     Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
264       Записывает в GainsArray[ich].simd[0] значение VectorMultiply(GainsArray[ich].simd[0], g)
265       Записывает в GainsArray[ich].simd[1] значение VectorMultiply(GainsArray[ich].simd[1], g)
268 Возвращает *this
```

<a id="sym-656554"></a>

## FGainMatrix::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 271 · function

```
FGainMatrix & FGainMatrix::operator =(float gain)
```

Границы Ctags · строки 271–290

```
273 Ветка препроцессора — #ifdef HX_SIMD_NONE
274   Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
277     Цикл — for (int32 och = 0; och < kMaxChannelsInAudioBuffer; ++och)
279       Записывает в GainsArray[ich].f[och] значение gain
282   Ветка препроцессора — #else
283     Цикл — for (int32 ich = 0; ich < NumInChannels; ++ich)
285       Записывает в GainsArray[ich].simd[0] значение VectorSetFloat1(gain)
286       Записывает в GainsArray[ich].simd[1] значение VectorSetFloat1(gain)
289 Возвращает *this
```

<a id="sym-656555"></a>

## FGainMatrix::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 293 · function

```
const FChannelGains & FGainMatrix::operator [](int32 index) const
```

Границы Ctags · строки 293–297

```
295 Вызывает checkSlow(index < NumInChannels)
296 Возвращает GainsArray[index]
```

<a id="sym-656556"></a>

## FGainMatrix::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 299 · function

```
FChannelGains & FGainMatrix::operator [](int32 index)
```

Границы Ctags · строки 299–303

```
301 Вызывает checkSlow(index < NumInChannels)
302 Возвращает GainsArray[index]
```

<a id="sym-656557"></a>

## FGainMatrix::SpeakerChannelAssignmentMapsToOneSpeaker

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 305 · prototype

```
bool FGainMatrix::SpeakerChannelAssignmentMapsToOneSpeaker(ESpeakerChannelAssignment InChannelrAssignment,EAudioBufferChannelLayout InChannelLayout)
```

[Разбор связанной реализации](symbols-0656.md#sym-655643)

<a id="sym-656558"></a>

## FGainMatrix::SpeakerChannelAssignmentToChannelIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 306 · prototype

```
int32 FGainMatrix::SpeakerChannelAssignmentToChannelIndex(ESpeakerChannelAssignment InChannelAssignment,EAudioBufferChannelLayout InChannelLayout)
```

[Разбор связанной реализации](symbols-0656.md#sym-655644)

<a id="sym-656559"></a>

## FGainMatrix::SpeakerToStereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 321 · prototype

```
int32 FGainMatrix::SpeakerToStereo(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655645)

<a id="sym-656560"></a>

## FGainMatrix::SpeakerToStereoPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 322 · prototype

```
int32 FGainMatrix::SpeakerToStereoPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655646)

<a id="sym-656561"></a>

## FGainMatrix::SpeakerToQuad

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 323 · prototype

```
int32 FGainMatrix::SpeakerToQuad(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655647)

<a id="sym-656562"></a>

## FGainMatrix::SpeakerToQuadPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 324 · prototype

```
int32 FGainMatrix::SpeakerToQuadPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655648)

<a id="sym-656563"></a>

## FGainMatrix::SpeakerToFive

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 325 · prototype

```
int32 FGainMatrix::SpeakerToFive(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655649)

<a id="sym-656564"></a>

## FGainMatrix::SpeakerToFivePointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 326 · prototype

```
int32 FGainMatrix::SpeakerToFivePointOne(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655650)

<a id="sym-656565"></a>

## FGainMatrix::SpeakerToSevenPointOne

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainMatrix.h, строка 327 · prototype

```
int32 FGainMatrix::SpeakerToSevenPointOne(ESpeakerChannelAssignment InChannelAssignment)
```

[Разбор связанной реализации](symbols-0656.md#sym-655651)

<a id="sym-656566"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGainTable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656567"></a>

## FGainTable::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 27 · prototype

```
void FGainTable::Init(EAudioBufferChannelLayout ChannelLayout=EAudioBufferChannelLayout::Stereo)
```

[Разбор связанной реализации](symbols-0656.md#sym-655653)

<a id="sym-656568"></a>

## FGainTable::SetupPrimaryGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 28 · prototype

```
void FGainTable::SetupPrimaryGainTable(EAudioBufferChannelLayout ChannelLayout)
```

[Разбор связанной реализации](symbols-0656.md#sym-655654)

<a id="sym-656569"></a>

## FGainTable::Get

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 30 · prototype

```
FGainTable & FGainTable::Get()
```

[Разбор связанной реализации](symbols-0657.md#sym-656578)

<a id="sym-656570"></a>

## FGainTable::FGainTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 32 · prototype

```
FGainTable::FGainTable()
```

[Разбор связанной реализации](symbols-0656.md#sym-655655)

<a id="sym-656571"></a>

## FGainTable::SetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 34 · prototype

```
void FGainTable::SetChannelLayout(EAudioBufferChannelLayout ChannelLayout)
```

[Разбор связанной реализации](symbols-0656.md#sym-655656)

<a id="sym-656572"></a>

## FGainTable::GetGains

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 36 · prototype

```
const FChannelGains & FGainTable::GetGains(float PolarAngle) const
```

[Разбор связанной реализации](symbols-0657.md#sym-656580)

<a id="sym-656573"></a>

## FGainTable::PanSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 37 · prototype

```
void FGainTable::PanSample(float InSample,float PolarAngle,FChannelGains & OutGains) const
```

[Разбор связанной реализации](symbols-0657.md#sym-656581)

<a id="sym-656574"></a>

## FGainTable::GetDirectChannelAzimuthInCurrentLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 39 · prototype

```
float FGainTable::GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment ChannelAssignment) const
```

[Разбор связанной реализации](symbols-0657.md#sym-656579)

<a id="sym-656575"></a>

## FGainTable::GetGainsForDirectAssignment

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 41 · prototype

```
void FGainTable::GetGainsForDirectAssignment(ESpeakerChannelAssignment ChannelAssignment,FChannelGains & OutGains) const
```

[Разбор связанной реализации](symbols-0657.md#sym-656582)

<a id="sym-656576"></a>

## FGainTable::BuildPanEntriesFromPannableSpeakerAzimuths

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 51 · prototype

```
void FGainTable::BuildPanEntriesFromPannableSpeakerAzimuths(int32 NumSpeakers,const float * SpeakerAzimuths,const uint8 * InRemap)
```

[Разбор связанной реализации](symbols-0656.md#sym-655657)

<a id="sym-656577"></a>

## FGainTable::CurrentLayoutHasSpeaker

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.h, строка 52 · prototype

```
bool FGainTable::CurrentLayoutHasSpeaker(ESpeakerChannelAssignment ChannelAssignment) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655658)

<a id="sym-656578"></a>

## FGainTable::Get

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.inl, строка 8 · function

```
FGainTable & FGainTable::Get()
```

Границы Ctags · строки 8–12

```
10 Вызывает checkSlow(gGainTable)
11 Возвращает *gGainTable
```

<a id="sym-656579"></a>

## FGainTable::GetDirectChannelAzimuthInCurrentLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.inl, строка 14 · function

```
float FGainTable::GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment InChannelAssignment) const
```

AST · строки 14–22

```
16 Объявляет — using namespace HarmonixDsp;
17 Если (InChannelAssignment >= ESpeakerChannelAssignment::FrontPair)
19   Возвращает 0.0f
21 Возвращает FAudioBuffer::kDefaultSpeakerAzimuths[(int)CurrentLayout][(int)InChannelAssignment]
```

<a id="sym-656580"></a>

## FGainTable::GetGains

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.inl, строка 25 · function

```
const FChannelGains & FGainTable::GetGains(float PolarAngle) const
```

Границы Ctags · строки 25–40

```
27 Цикл с условием — while (PolarAngle < 0.0f)
29   Обновляет PolarAngle операцией += с (2.0f * (float)UE_PI)
32 Цикл с условием — while (PolarAngle >= (2.0f * (float)UE_PI))
34   Обновляет PolarAngle операцией -= с (2.0f * (float)UE_PI)
37 Объявляет — int index = (int)(((PolarAngle / (2.0f * (float)UE_PI)) * (float)kGainTableSize) + 0.5f);
38 Обновляет index операцией %= с kGainTableSize
39 Возвращает Entries[index]
```

<a id="sym-656581"></a>

## FGainTable::PanSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.inl, строка 42 · function

```
void FGainTable::PanSample(float InSample,float PolarAngle,FChannelGains & OutGains) const
```

AST · строки 42–48

```
44 Объявляет — const FChannelGains& vols = GetGains(PolarAngle);
45 Объявляет — VectorRegister4Float s = VectorSetFloat1(InSample);
46 Записывает в OutGains.simd[0] значение VectorMultiply(s, vols.simd[0])
47 Записывает в OutGains.simd[1] значение VectorMultiply(s, vols.simd[1])
```

<a id="sym-656582"></a>

## FGainTable::GetGainsForDirectAssignment

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/GainTable.inl, строка 50 · function

```
void FGainTable::GetGainsForDirectAssignment(ESpeakerChannelAssignment InChannelAssignment,FChannelGains & OutGains) const
```

AST · строки 50–59

```
52 Объявляет — using namespace HarmonixDsp;
53 Если (CurrentLayoutHasSpeaker(InChannelAssignment))
55   Записывает в OutGains.f[FAudioBuffer::ChannelAssignmentSpeakerToMappedChannel[(int)InChannelAssignment]] значение 1.0f
56   Завершает вызов без значения
58 Записывает в OutGains значение GetGains(GetDirectChannelAzimuthInCurrentLayout(InChannelAssignment))
```

<a id="sym-656583"></a>

## HarmonixDsp::GenerateA220Sawtooth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Generate.h, строка 9 · prototype

```
void HarmonixDsp::GenerateA220Sawtooth(float * Output,uint32 NumFrames,uint32 SampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655659)

Комментарий исходника

```
This function is stateful. Doesn't really work for multi channels
```

<a id="sym-656584"></a>

## HarmonixDsp::GenerateWhiteNoise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Generate.h, строка 18 · prototype

```
void HarmonixDsp::GenerateWhiteNoise(float * Output,uint32 NumFrames,float Gain=1.0f)
```

[Разбор связанной реализации](symbols-0656.md#sym-655660)

Комментарий исходника

```
fill an output buffer with random sample
samples are in the range [-gain, gain]
@param output the buffer of floating point samples to write to
@param numFrames the number of samples to write
@param gain (optional) the upper range of the samples. defaults to one.
```

<a id="sym-656585"></a>

## HarmonixDsp::GenerateWhiteNoise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Generate.h, строка 19 · prototype

```
void HarmonixDsp::GenerateWhiteNoise(int16 * Output,uint32 NumFrames,float Gain=1.0f)
```

[Разбор связанной реализации](symbols-0656.md#sym-655661)

<a id="sym-656586"></a>

## HarmonixDsp::GenerateWhiteNoiseEq

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Generate.h, строка 22 · function

```
void HarmonixDsp::GenerateWhiteNoiseEq(T * Output,uint32 NumFrames,float Gain)
```

Передаёт управление GenerateWhiteNoise с аргументами Output, NumFrames, Gain. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает GenerateWhiteNoise(Output, NumFrames, Gain)
```

<a id="sym-656587"></a>

## HarmonixDsp::GenerateSine

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Generate.h, строка 35 · prototype

```
void HarmonixDsp::GenerateSine(float * Output,uint32 NumFrames,float Frequency,float SampleRate,float & Phase)
```

[Разбор связанной реализации](symbols-0656.md#sym-655662)

Комментарий исходника

```
Fill a mono output buffer with a sine wave
@param Output - The output buffer
@param NumFrames - The number of sample frames to generate
@param Frequency - The frequency of the sine wave
@param SampleRate - The sample rate at which to generate the sine wave
@param Phase - The phase to start (and to use for future calls if desired)
```

<a id="sym-656588"></a>

## FHarmonixMeterData::FHarmonixMeterData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 12 · function

```
FHarmonixMeterData::FHarmonixMeterData(double InMin=0.0)
```

AST · строки 12–18

```
14 Записывает в MinimumData значение InMin
15 Записывает в CurrentData значение MinimumData
16 Записывает в PeakData значение MinimumData
17 Записывает в bShouldClearDataBeforeNextMerge значение true
```

<a id="sym-656589"></a>

## FHarmonixMeterData::GetLatest

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 28 · function

```
void FHarmonixMeterData::GetLatest(double & OutCurrent,double & OutPeak) const
```

AST · строки 28–34

```
31 Объявляет — FScopeLock Lock(&sAudioMeterLock);
32 Вызывает PeekAtLatest(OutCurrent, OutPeak)
33 Записывает в bShouldClearDataBeforeNextMerge значение true
```

<a id="sym-656590"></a>

## FHarmonixMeterData::PeekAtLatest

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 43 · function

```
void FHarmonixMeterData::PeekAtLatest(double & OutCurrent,double & OutPeak) const
```

AST · строки 43–53

```
46 Объявляет — FScopeLock Lock(&sAudioMeterLock);
48 Если (CurrentData > PeakData)
49   Записывает в PeakData значение CurrentData
51 Записывает в OutCurrent значение CurrentData
52 Записывает в OutPeak значение PeakData
```

<a id="sym-656591"></a>

## FHarmonixMeterData::ClearPeak

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 59 · function

```
void FHarmonixMeterData::ClearPeak()
```

Выполняет присваивание PeakData из CurrentData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в PeakData значение CurrentData
```

<a id="sym-656592"></a>

## FHarmonixMeterData::Merge

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 68 · function

```
void FHarmonixMeterData::Merge(double InNewData)
```

AST · строки 68–83

```
71 Объявляет — FScopeLock Lock(&sAudioMeterLock);
73 Если (bShouldClearDataBeforeNextMerge)
75   Записывает в CurrentData значение MinimumData
76   Записывает в bShouldClearDataBeforeNextMerge значение false
79 Если (InNewData > CurrentData)
81   Записывает в CurrentData значение InNewData
```

<a id="sym-656593"></a>

## FHarmonixMeterData::MergeMinimum

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/HarmonixMeterData.h, строка 89 · function

```
void FHarmonixMeterData::MergeMinimum()
```

AST · строки 89–96

```
91 Если (bShouldClearDataBeforeNextMerge)
93   Записывает в CurrentData значение MinimumData
94   Записывает в bShouldClearDataBeforeNextMerge значение false
```

<a id="sym-656594"></a>

## FVirtualInstrument::FVirtualInstrument

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 17 · function

```
FVirtualInstrument::FVirtualInstrument(FName InName=NAME_None)
```

AST · строки 17–21

```
19 Записывает в Name значение InName
20 Вызывает FMemory::Memset(LastCcVals, -1, 16 * 128)
```

<a id="sym-656595"></a>

## FVirtualInstrument::~FVirtualInstrument

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 23 · prototype

```
FVirtualInstrument::~FVirtualInstrument()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656596"></a>

## FVirtualInstrument::CallPreProcessCallbacks

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 35 · function

```
void FVirtualInstrument::CallPreProcessCallbacks(int32 NumSamples,float SampleRateHz,int32 SliceIndex,int32 Subslice,bool LastSubslice)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-656597"></a>

## FVirtualInstrument::ProcessCallWillProduceSilence

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 38 · function

```
bool FVirtualInstrument::ProcessCallWillProduceSilence() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-656598"></a>

## FVirtualInstrument::ResetInstrumentState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 42 · prototype

```
UE_API void FVirtualInstrument::ResetInstrumentState()
```

[Разбор связанной реализации](symbols-0656.md#sym-655663)

Комментарий исходника

```
*************************************************************************
Pure virtuals that deal with instrument state and MIDI message handling...
```

<a id="sym-656599"></a>

## FVirtualInstrument::ResetMidiState

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 43 · prototype

```
UE_API void FVirtualInstrument::ResetMidiState()
```

[Разбор связанной реализации](symbols-0656.md#sym-655664)

<a id="sym-656600"></a>

## FVirtualInstrument::NoteOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 44 · prototype

```
void FVirtualInstrument::NoteOn(FMidiVoiceId InVoiceId,int8 MidiNoteNumber,int8 Velocity,int8 MidiChannel=0,int32 EventTick=0,int32 CurrentTick=0,float MsOffset=0.0f)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656601"></a>

## FVirtualInstrument::NoteOnWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 45 · prototype

```
void FVirtualInstrument::NoteOnWithFrameOffset(FMidiVoiceId InVoiceId,int8 MidiNoteNumber,int8 Velocity,int8 MidiChannel=0,int32 NumFrames=0)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656602"></a>

## FVirtualInstrument::NoteIsOn

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 46 · prototype

```
bool FVirtualInstrument::NoteIsOn(int8 MidiNoteNumber,int8 MidiChannel=0)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656603"></a>

## FVirtualInstrument::NoteOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 47 · prototype

```
void FVirtualInstrument::NoteOff(FMidiVoiceId InVoiceId,int8 MidiNoteNumber,int8 MidiChannel=0)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656604"></a>

## FVirtualInstrument::NoteOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 48 · prototype

```
void FVirtualInstrument::NoteOffWithFrameOffset(FMidiVoiceId InVoiceId,int8 MidiNoteNumber,int8 MidiChannel=0,int32 NumFrames=0)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656605"></a>

## FVirtualInstrument::PolyPressure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 49 · function

```
void FVirtualInstrument::PolyPressure(FMidiVoiceId InVoiceId,int8 InData1,int8 InData2,int8 InChannel=0)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-656606"></a>

## FVirtualInstrument::ChannelPressure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 50 · function

```
void FVirtualInstrument::ChannelPressure(int8 InData1,int8 InData2,int8 InChannel=0)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-656607"></a>

## FVirtualInstrument::SetExtraPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 53 · function

```
void FVirtualInstrument::SetExtraPitchBend(float Semitones,int8 MidiChannel=0)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-656608"></a>

## FVirtualInstrument::SetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 56 · prototype

```
void FVirtualInstrument::SetPitchBend(float InValue,int8 InMidiChannel=0)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656609"></a>

## FVirtualInstrument::GetPitchBend

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 59 · prototype

```
float FVirtualInstrument::GetPitchBend(int8 InMidiChannel=0) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656610"></a>

## FVirtualInstrument::SetRawTransposition

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 61 · prototype

```
void FVirtualInstrument::SetRawTransposition(int32 SemiTones)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656611"></a>

## FVirtualInstrument::GetRawTransposition

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 62 · prototype

```
int32 FVirtualInstrument::GetRawTransposition() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656612"></a>

## FVirtualInstrument::SetRawPitchMultiplier

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 63 · prototype

```
void FVirtualInstrument::SetRawPitchMultiplier(float RawPitch)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656613"></a>

## FVirtualInstrument::GetRawPitchMultiplier

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 64 · prototype

```
float FVirtualInstrument::GetRawPitchMultiplier() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656614"></a>

## FVirtualInstrument::Set7BitController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 66 · prototype

```
UE_API void FVirtualInstrument::Set7BitController(Harmonix::Midi::Constants::EControllerID InController,int8 InByteValue,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655665)

<a id="sym-656615"></a>

## FVirtualInstrument::Set14BitController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 67 · prototype

```
UE_API void FVirtualInstrument::Set14BitController(Harmonix::Midi::Constants::EControllerID InController,int16 InByteValue,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655666)

<a id="sym-656616"></a>

## FVirtualInstrument::GetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 69 · prototype

```
void FVirtualInstrument::GetController(Harmonix::Midi::Constants::EControllerID InController,int8 & InMsb,int8 & InLsb,int8 InMidiChannel=0) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656617"></a>

## FVirtualInstrument::SetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 70 · prototype

```
UE_API void FVirtualInstrument::SetController(Harmonix::Midi::Constants::EControllerID InController,float InValue,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655671)

<a id="sym-656618"></a>

## FVirtualInstrument::SetHighOrLowControllerByte

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 71 · prototype

```
UE_API void FVirtualInstrument::SetHighOrLowControllerByte(Harmonix::Midi::Constants::EControllerID InController,int8 InValue,int8 InMidiChannel=0)
```

[Разбор связанной реализации](symbols-0656.md#sym-655672)

<a id="sym-656619"></a>

## FVirtualInstrument::GetController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 73 · function

```
float FVirtualInstrument::GetController(Harmonix::Midi::Constants::EControllerID InController,int8 InMidiChannel=0)
```

AST · строки 73–79

```
75 Объявляет — int8 msb;
76 Объявляет — int8 lsb;
77 Вызывает GetController(InController, msb, lsb, InMidiChannel)
78 Возвращает (float)(((msb & 0x7F) << 7) | (lsb & 0x7F)) / (float)0x3FFFF
```

<a id="sym-656620"></a>

## FVirtualInstrument::KillAllVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 81 · prototype

```
void FVirtualInstrument::KillAllVoices()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656621"></a>

## FVirtualInstrument::AllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 82 · prototype

```
void FVirtualInstrument::AllNotesOff()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656622"></a>

## FVirtualInstrument::AllNotesOffWithFrameOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 83 · prototype

```
void FVirtualInstrument::AllNotesOffWithFrameOffset(int32 InNumFrames=0)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656623"></a>

## FVirtualInstrument::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 85 · prototype

```
void FVirtualInstrument::SetSpeed(float InSpeed,bool MaintainPitch=false)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656624"></a>

## FVirtualInstrument::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 86 · prototype

```
float FVirtualInstrument::GetSpeed(bool * MaintainPitch=nullptr)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656625"></a>

## FVirtualInstrument::SetQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 89 · function

```
void FVirtualInstrument::SetQuarterNote(float QuarterNote)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-656626"></a>

## FVirtualInstrument::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 90 · function

```
void FVirtualInstrument::SetTempo(float Bpm)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-656627"></a>

## FVirtualInstrument::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 92 · prototype

```
void FVirtualInstrument::SetSampleRate(float InSampleRateHz)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656628"></a>

## FVirtualInstrument::HandleMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 94 · prototype

```
UE_API void FVirtualInstrument::HandleMidiMessage(FMidiVoiceId InVoiceId,int8 InStatus,int8 InData1,int8 InData2,int32 InEventTick=0,int32 InCurrentTick=0,float InMsOffset=0.0f)
```

[Разбор связанной реализации](symbols-0656.md#sym-655667)

<a id="sym-656629"></a>

## FVirtualInstrument::GetMaxNumVoices

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 102 · function

```
int32 FVirtualInstrument::GetMaxNumVoices() const
```

AST · строки 102–102

```
102 Возвращает -1
```

<a id="sym-656630"></a>

## FVirtualInstrument::GetNumVoicesInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 103 · prototype

```
int32 FVirtualInstrument::GetNumVoicesInUse() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656631"></a>

## FVirtualInstrument::GetVoiceUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 104 · function

```
void FVirtualInstrument::GetVoiceUsage(int32 & OutCurrent,int32 & OutPeak) const
```

AST · строки 104–110

```
106 Объявляет — double Current, Peak;
107 Вызывает VoiceUsage.GetLatest(Current, Peak)
108 Записывает в OutCurrent значение (int32)Current
109 Записывает в OutPeak значение (int32)Peak
```

<a id="sym-656632"></a>

## FVirtualInstrument::ClearPeakVoiceUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 112 · function

```
void FVirtualInstrument::ClearPeakVoiceUsage()
```

Передаёт управление VoiceUsage.ClearPeak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает VoiceUsage.ClearPeak()
```

<a id="sym-656633"></a>

## FVirtualInstrument::ShouldPrintMidiActivity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 114 · function

```
bool FVirtualInstrument::ShouldPrintMidiActivity()
```

AST · строки 114–114

```
114 Возвращает bShouldPrintMidiActivity
```

<a id="sym-656634"></a>

## FVirtualInstrument::SetShouldPrintMidiActivity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 115 · function

```
void FVirtualInstrument::SetShouldPrintMidiActivity(bool bInShouldPrint)
```

Выполняет присваивание bShouldPrintMidiActivity из bInShouldPrint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в bShouldPrintMidiActivity значение bInShouldPrint
```

<a id="sym-656635"></a>

## FVirtualInstrument::SetName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 117 · function

```
void FVirtualInstrument::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в Name значение InName
```

<a id="sym-656636"></a>

## FVirtualInstrument::GetName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 118 · function

```
FName FVirtualInstrument::GetName() const
```

AST · строки 118–118

```
118 Возвращает Name
```

<a id="sym-656637"></a>

## FVirtualInstrument::GetProcessingTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 120 · function

```
void FVirtualInstrument::GetProcessingTimeMs(double & OutCurrent,double & OutPeak) const
```

Передаёт управление TimingData.GetLatest с аргументами OutCurrent, OutPeak. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает TimingData.GetLatest(OutCurrent, OutPeak)
```

<a id="sym-656638"></a>

## FVirtualInstrument::ClearPeakProcessingTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 121 · function

```
void FVirtualInstrument::ClearPeakProcessingTime()
```

Передаёт управление TimingData.ClearPeak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает TimingData.ClearPeak()
```

<a id="sym-656639"></a>

## FVirtualInstrument::PeekAtPeakProcessingTime

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 122 · function

```
double FVirtualInstrument::PeekAtPeakProcessingTime() const
```

AST · строки 122–122

```
122 Объявляет — double c, p;
122 Вызывает TimingData.PeekAtLatest(c, p)
122 Возвращает p
```

<a id="sym-656640"></a>

## FVirtualInstrument::SetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 124 · prototype

```
void FVirtualInstrument::SetMidiChannelVolume(float InVolume,float InSeconds=0.0f,int8 InMidiChannel=0)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656641"></a>

## FVirtualInstrument::GetMidiChannelVolume

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 125 · prototype

```
float FVirtualInstrument::GetMidiChannelVolume(int8 InMidiChannel=0) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656642"></a>

## FVirtualInstrument::SetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 126 · prototype

```
void FVirtualInstrument::SetMidiChannelGain(float InGain,float InSeconds=0.0f,int8 InMidiChannel=0)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656643"></a>

## FVirtualInstrument::GetMidiChannelGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 127 · prototype

```
float FVirtualInstrument::GetMidiChannelGain(int8 InMidiChannel=0) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656644"></a>

## FVirtualInstrument::SetMidiChannelMute

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 128 · prototype

```
void FVirtualInstrument::SetMidiChannelMute(bool InMute,int8 InMidiChannel=0)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656645"></a>

## FVirtualInstrument::GetMidiChannelMute

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 129 · prototype

```
bool FVirtualInstrument::GetMidiChannelMute(int8 InMidiChannel=0) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656646"></a>

## FVirtualInstrument::IsHighResController

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 131 · prototype

```
UE_API bool FVirtualInstrument::IsHighResController(Harmonix::Midi::Constants::EControllerID ControllerId,bool & bIsHighResLowByte)
```

[Разбор связанной реализации](symbols-0656.md#sym-655668)

<a id="sym-656647"></a>

## FVirtualInstrument::GetMsbLsbIndexes

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 132 · prototype

```
UE_API bool FVirtualInstrument::GetMsbLsbIndexes(Harmonix::Midi::Constants::EControllerID ControllerId,int & InMsb,int & InLsb)
```

[Разбор связанной реализации](symbols-0656.md#sym-655669)

<a id="sym-656648"></a>

## FVirtualInstrument::Set7BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 135 · prototype

```
void FVirtualInstrument::Set7BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int8 InValue,int8 InMidiChannel=0)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656649"></a>

## FVirtualInstrument::Set14BitControllerImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 136 · prototype

```
void FVirtualInstrument::Set14BitControllerImpl(Harmonix::Midi::Constants::EControllerID InController,int16 InValue,int8 InMidiChannel=0)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656650"></a>

## FVirtualInstrument::ResetInstrumentStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 137 · prototype

```
void FVirtualInstrument::ResetInstrumentStateImpl()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656651"></a>

## FVirtualInstrument::ResetMidiStateImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 138 · prototype

```
void FVirtualInstrument::ResetMidiStateImpl()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656652"></a>

## FVirtualInstrument::ConvertCCValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Instruments/VirtualInstrument.h, строка 141 · prototype

```
UE_API float FVirtualInstrument::ConvertCCValue(Harmonix::Midi::Constants::EControllerID InController,uint8 InValue)
```

[Разбор связанной реализации](symbols-0656.md#sym-655670)

Комментарий исходника

```
convert a value in [0,127] to the range expected by SetController
```

<a id="sym-656653"></a>

## Harmonix::Dsp::Modulators::FAdsr::FAdsr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 32 · function

```
Harmonix::Dsp::Modulators::FAdsr::FAdsr()
```

AST · строки 32–37

```
34 Записывает в Settings значение nullptr
35 Вызывает Kill()
36 Записывает в Mode значение EAdsrMode::MinUp
```

<a id="sym-656654"></a>

## Harmonix::Dsp::Modulators::FAdsr::UseSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 39 · function

```
void Harmonix::Dsp::Modulators::FAdsr::UseSettings(const FAdsrSettings * InSettings,bool Reset=true)
```

AST · строки 39–48

```
41 Вызывает check(InSettings != nullptr)
42 Если (Reset)
44   Записывает в Stage значение EAdsrStage::Setup
47 Записывает в Settings значение InSettings
```

<a id="sym-656655"></a>

## Harmonix::Dsp::Modulators::FAdsr::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 50 · function

```
void Harmonix::Dsp::Modulators::FAdsr::Prepare(float InSamplesPerSecond)
```

Выполняет присваивание SamplesPerSecond из InSamplesPerSecond. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в SamplesPerSecond значение InSamplesPerSecond
```

<a id="sym-656656"></a>

## Harmonix::Dsp::Modulators::FAdsr::GetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 55 · function

```
const FAdsrSettings * Harmonix::Dsp::Modulators::FAdsr::GetSettings() const
```

AST · строки 55–58

```
57 Возвращает Settings
```

<a id="sym-656657"></a>

## Harmonix::Dsp::Modulators::FAdsr::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 60 · prototype

```
UE_API float Harmonix::Dsp::Modulators::FAdsr::GetValue() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655708)

<a id="sym-656658"></a>

## Harmonix::Dsp::Modulators::FAdsr::GetStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 61 · function

```
EAdsrStage Harmonix::Dsp::Modulators::FAdsr::GetStage() const
```

AST · строки 61–61

```
61 Возвращает Stage
```

<a id="sym-656659"></a>

## Harmonix::Dsp::Modulators::FAdsr::GetAge

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 62 · function

```
uint32 Harmonix::Dsp::Modulators::FAdsr::GetAge() const
```

AST · строки 62–62

```
62 Возвращает Age
```

<a id="sym-656660"></a>

## Harmonix::Dsp::Modulators::FAdsr::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 64 · prototype

```
UE_API void Harmonix::Dsp::Modulators::FAdsr::Advance(uint32 InNumSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655709)

<a id="sym-656661"></a>

## Harmonix::Dsp::Modulators::FAdsr::Attack

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 66 · function

```
void Harmonix::Dsp::Modulators::FAdsr::Attack()
```

AST · строки 66–109

```
68 Вызывает check(Settings != nullptr)
70 Если (Stage != EAdsrStage::Idle && Stage != EAdsrStage::Setup)
72   Завершает вызов без значения
75 Записывает в CurveAge значение 0.0f
77 Вызывает check(Gain == 0.0f)
79 Если (Settings->AttackTime > 0.0f)
81   Записывает в Stage значение EAdsrStage::Attack
82   Объявляет — float NumSamples = Settings->AttackTime * SamplesPerSecond;
83   Если (NumSamples == 0.0f)
85     Записывает в NumSamples значение 1.0f
87   Записывает в AttackIncrement значение 1.0f / NumSamples
89 Иначе
91   Если (Settings->HasDecayStage())
93     Записывает в Gain значение 1.0f
94     Записывает в Stage значение EAdsrStage::Decay
95     Объявляет — float NumSamples = Settings->DecayTime * SamplesPerSecond;
96     Если (NumSamples == 0)
98       Записывает в NumSamples значение 1
101     Записывает в DecayDecrement значение (1.0f - (Settings->SustainLevel)) / NumSamples
103   Иначе
105     Записывает в Gain значение Settings->SustainLevel
106     Записывает в Stage значение EAdsrStage::Sustain
```

<a id="sym-656662"></a>

## Harmonix::Dsp::Modulators::FAdsr::Release

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 111 · function

```
void Harmonix::Dsp::Modulators::FAdsr::Release()
```

AST · строки 111–129

```
113 Если (Stage != EAdsrStage::Idle && Stage != EAdsrStage::Release)
115   Вызывает check(Settings != nullptr)
116   Если (Settings->ReleaseTime > 0.0f)
118     Записывает в Stage значение EAdsrStage::Release
119     Записывает в CurveAge значение 0.0f
120     Записывает в ReleaseStartingGain значение Gain
121     Объявляет — float NumSamples = Settings->ReleaseTime * SamplesPerSecond;
122     Записывает в ReleaseDecrement значение Gain / NumSamples
124   Иначе
126     Вызывает Kill()
```

<a id="sym-656663"></a>

## Harmonix::Dsp::Modulators::FAdsr::FastRelease

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 131 · function

```
void Harmonix::Dsp::Modulators::FAdsr::FastRelease()
```

AST · строки 131–148

```
133 Если (Stage != EAdsrStage::Idle && Stage != EAdsrStage::Setup)
135   Записывает в Stage значение EAdsrStage::Release
136   Записывает в bIsFastRelease значение true
137   Объявляет — float FastReleaseSec = FMath::Min(0.25f, Settings->ReleaseTime * Settings->SustainLevel);
138   Объявляет — float NumSamples = FastReleaseSec * SamplesPerSecond;
139   Если (NumSamples > 0.0f)
141     Записывает в ReleaseDecrement значение 1.0f / NumSamples
143   Иначе
145     Вызывает Kill()
```

<a id="sym-656664"></a>

## Harmonix::Dsp::Modulators::FAdsr::Kill

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Adsr.h, строка 150 · function

```
void Harmonix::Dsp::Modulators::FAdsr::Kill()
```

AST · строки 150–158

```
152 Записывает в Gain значение 0.0f
153 Записывает в Stage значение EAdsrStage::Idle
154 Записывает в Age значение 0
155 Записывает в CurveAge значение 0.0f
156 Записывает в bIsFastRelease значение false
157 Записывает в ReleaseStartingGain значение 1.0f
```

<a id="sym-656665"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixDsp_Lfo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-656666"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Sine

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 24 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::Sine(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655711)

<a id="sym-656667"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Square

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 25 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::Square(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655712)

<a id="sym-656668"></a>

## Harmonix::Dsp::Modulators::FWaveShape::SawtoothUp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 26 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::SawtoothUp(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655713)

<a id="sym-656669"></a>

## Harmonix::Dsp::Modulators::FWaveShape::SawtoothDown

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 27 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::SawtoothDown(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655714)

<a id="sym-656670"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Triangle

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 28 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::Triangle(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655715)

<a id="sym-656671"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Noise

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 29 · prototype

```
float Harmonix::Dsp::Modulators::FWaveShape::Noise(float x)
```

[Разбор связанной реализации](symbols-0656.md#sym-655716)

<a id="sym-656672"></a>

## Harmonix::Dsp::Modulators::FWaveShape::GetFunction

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 31 · function

```
FWaveShapeFunction Harmonix::Dsp::Modulators::FWaveShape::GetFunction(EWaveShape WaveShape)
```

AST · строки 31–36

```
33 Объявляет — uint8 Index = (uint8)WaveShape;
34 Вызывает check(Index < (uint8)EWaveShape::Num)
35 Возвращает sWaveShapeTable[Index]
```

<a id="sym-656673"></a>

## Harmonix::Dsp::Modulators::FWaveShape::Apply

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 38 · function

```
float Harmonix::Dsp::Modulators::FWaveShape::Apply(EWaveShape WaveShape,float x)
```

AST · строки 38–41

```
40 Возвращает GetFunction(WaveShape)(x)
```

<a id="sym-656674"></a>

## Harmonix::Dsp::Modulators::FLfo::FLfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 57 · prototype

```
Harmonix::Dsp::Modulators::FLfo::FLfo()
```

[Разбор связанной реализации](symbols-0656.md#sym-655717)

<a id="sym-656675"></a>

## Harmonix::Dsp::Modulators::FLfo::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 59 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::Prepare(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655725)

<a id="sym-656676"></a>

## Harmonix::Dsp::Modulators::FLfo::UseSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 64 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::UseSettings(const FLfoSettings * InSettings)
```

[Разбор связанной реализации](symbols-0656.md#sym-655718)

<a id="sym-656677"></a>

## Harmonix::Dsp::Modulators::FLfo::GetSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 66 · function

```
const FLfoSettings * Harmonix::Dsp::Modulators::FLfo::GetSettings() const
```

AST · строки 66–69

```
68 Возвращает Settings
```

<a id="sym-656678"></a>

## Harmonix::Dsp::Modulators::FLfo::SetPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 71 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::SetPhase(double InPhase)
```

[Разбор связанной реализации](symbols-0656.md#sym-655720)

<a id="sym-656679"></a>

## Harmonix::Dsp::Modulators::FLfo::GetPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 73 · prototype

```
double Harmonix::Dsp::Modulators::FLfo::GetPhase() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655721)

<a id="sym-656680"></a>

## Harmonix::Dsp::Modulators::FLfo::Retrigger

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 77 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::Retrigger()
```

[Разбор связанной реализации](symbols-0656.md#sym-655722)

Комментарий исходника

```
sets phase to the initial phase indicated
by the user setting (and possibly by the shape)
```

<a id="sym-656681"></a>

## Harmonix::Dsp::Modulators::FLfo::GetRange

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 79 · prototype

```
TInterval<float> Harmonix::Dsp::Modulators::FLfo::GetRange() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655723)

<a id="sym-656682"></a>

## Harmonix::Dsp::Modulators::FLfo::SetRangeAndMode

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 80 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::SetRangeAndMode(const TInterval<float> & InRange,ELfoMode InMode)
```

[Разбор связанной реализации](symbols-0656.md#sym-655727)

<a id="sym-656683"></a>

## Harmonix::Dsp::Modulators::FLfo::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 83 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::Advance(uint32 InNumSamples)
```

[Разбор связанной реализации](symbols-0656.md#sym-655724)

Комментарий исходника

```
advances the phase of the oscillator
```

<a id="sym-656684"></a>

## Harmonix::Dsp::Modulators::FLfo::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 85 · prototype

```
float Harmonix::Dsp::Modulators::FLfo::GetValue() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655726)

<a id="sym-656685"></a>

## Harmonix::Dsp::Modulators::FLfo::ComputeCyclesPerSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Lfo.h, строка 87 · prototype

```
void Harmonix::Dsp::Modulators::FLfo::ComputeCyclesPerSample()
```

[Разбор связанной реализации](symbols-0656.md#sym-655719)

<a id="sym-656686"></a>

## Harmonix::Dsp::Modulators::FModulator::FModulator

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 15 · prototype

```
Harmonix::Dsp::Modulators::FModulator::FModulator()
```

[Разбор связанной реализации](symbols-0656.md#sym-655728)

<a id="sym-656687"></a>

## Harmonix::Dsp::Modulators::FModulator::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 25 · prototype

```
void Harmonix::Dsp::Modulators::FModulator::SetTarget(const FModulatorTarget * InTarget)
```

[Разбор связанной реализации](symbols-0656.md#sym-655729)

Комментарий исходника

```
Set the modulator target.
This class does not take ownership of the modulator target,
and will never delete it.
@param target the target to modulate when Modulate is called.
@returns description of the retumrn type
@see Modulate()
```

<a id="sym-656688"></a>

## Harmonix::Dsp::Modulators::FModulator::GetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 31 · prototype

```
const FModulatorTarget * Harmonix::Dsp::Modulators::FModulator::GetTarget() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655730)

Комментарий исходника

```
Get the modulator target.
@returns description of the return type
```

<a id="sym-656689"></a>

## Harmonix::Dsp::Modulators::FModulator::GetDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 37 · prototype

```
float Harmonix::Dsp::Modulators::FModulator::GetDepth() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655732)

Комментарий исходника

```
gets the depth (efficacy) of the randomization effect.
@returns the depth on the range [0,1]
```

<a id="sym-656690"></a>

## Harmonix::Dsp::Modulators::FModulator::SetDepth

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 44 · prototype

```
void Harmonix::Dsp::Modulators::FModulator::SetDepth(float InDepth)
```

[Разбор связанной реализации](symbols-0656.md#sym-655731)

Комментарий исходника

```
set the depth (efficacy) of the randomization effect
@param depth a value on in the range [0,1] that describes the degree to which randomization occurs
@returns description of the return type
```

<a id="sym-656691"></a>

## Harmonix::Dsp::Modulators::FModulator::SetRangeMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 46 · prototype

```
void Harmonix::Dsp::Modulators::FModulator::SetRangeMagnitude(float Magnitude)
```

[Разбор связанной реализации](symbols-0656.md#sym-655733)

<a id="sym-656692"></a>

## Harmonix::Dsp::Modulators::FModulator::GetRangeMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 47 · prototype

```
float Harmonix::Dsp::Modulators::FModulator::GetRangeMagnitude() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655734)

<a id="sym-656693"></a>

## Harmonix::Dsp::Modulators::FModulator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 53 · prototype

```
void Harmonix::Dsp::Modulators::FModulator::Reset()
```

[Разбор связанной реализации](symbols-0656.md#sym-655735)

Комментарий исходника

```
resets to defaults.
```

<a id="sym-656694"></a>

## Harmonix::Dsp::Modulators::FModulator::Modulate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Modulator.h, строка 59 · prototype

```
void Harmonix::Dsp::Modulators::FModulator::Modulate(float InputNorm)
```

[Разбор связанной реализации](symbols-0656.md#sym-655736)

Комментарий исходника

```
modulates the target value based on the input value
@param normalized number in range [0,1] to map to range and to modulate the target
```

<a id="sym-656695"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 33 · function

```
Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-656696"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 34 · prototype

```
Harmonix::Dsp::Modulators::FModulatorTarget::FModulatorTarget(FName InName,float InDefaultRangeMag,const FString & InUnits,EDepthMode DepthMode,float * ValueToTarget)
```

[Разбор связанной реализации](symbols-0656.md#sym-655737)

<a id="sym-656697"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::ApplyDepthToNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 42 · prototype

```
float Harmonix::Dsp::Modulators::FModulatorTarget::ApplyDepthToNormalizedValue(float x,float depth) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655738)

Комментарий исходника

```
take a number on [0,1] and transform it based on a depth
@param x the number to map
@param depth the depth to use in mapping
@returns a transformed version of x mapped to the target's range
```

<a id="sym-656698"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 44 · function

```
FName Harmonix::Dsp::Modulators::FModulatorTarget::GetName() const
```

AST · строки 44–44

```
44 Возвращает Name
```

<a id="sym-656699"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetUnits

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 45 · function

```
const FString & Harmonix::Dsp::Modulators::FModulatorTarget::GetUnits() const
```

Границы Ctags · строки 45–45

```
45 Возвращает Units
```

<a id="sym-656700"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetDefaultRangeMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 46 · function

```
float Harmonix::Dsp::Modulators::FModulatorTarget::GetDefaultRangeMagnitude() const
```

AST · строки 46–46

```
46 Возвращает DefaultRangeMag
```

<a id="sym-656701"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetRangeWithMagnitude

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 47 · prototype

```
TInterval<float> Harmonix::Dsp::Modulators::FModulatorTarget::GetRangeWithMagnitude(float InMagnitude) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655739)

<a id="sym-656702"></a>

## Harmonix::Dsp::Modulators::FModulatorTarget::GetTargetFloat

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/ModulatorTarget.h, строка 49 · function

```
float * Harmonix::Dsp::Modulators::FModulatorTarget::GetTargetFloat() const
```

AST · строки 49–49

```
49 Возвращает TargetFloat
```

<a id="sym-656703"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::FMorphingLFO

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 20 · prototype

```
UE_API Harmonix::Dsp::Modulators::FMorphingLFO::FMorphingLFO(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655740)

<a id="sym-656704"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 22 · prototype

```
UE_API float Harmonix::Dsp::Modulators::FMorphingLFO::GetSampleRate() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655741)

<a id="sym-656705"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 48 · prototype

```
UE_API void Harmonix::Dsp::Modulators::FMorphingLFO::Reset(float InSampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655742)

Комментарий исходника

```
@brief Reset the LFO to its initial state
@param InSampleRate - The sample rate
```

<a id="sym-656706"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 67 · prototype

```
UE_API void Harmonix::Dsp::Modulators::FMorphingLFO::Advance(const int32 DeltaFrames,float & Output,const FMusicTimingInfo * MusicTimingInfo=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655743)

Комментарий исходника

```
@brief Advance and output the last value
@param DeltaFrames - The amount of time in audio frames to advance
@param Output - The LFO output
@param MusicTimingInfo - (optional) The music timing info to use if appropriate
```

<a id="sym-656707"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::Advance

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 75 · prototype

```
UE_API void Harmonix::Dsp::Modulators::FMorphingLFO::Advance(float * OutputBuffer,int32 NumFrames,const FMusicTimingInfo * MusicTimingInfo=nullptr)
```

[Разбор связанной реализации](symbols-0656.md#sym-655744)

Комментарий исходника

```
@brief Advance and output a buffer of LFO values
@param OutputBuffer - The buffer of LFO outputs
@param NumFrames - The number of frames to advance, which should match the size of the buffer
@param MusicTimingInfo - (optional) The music timing info to use if appropriate
```

<a id="sym-656708"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 83 · prototype

```
UE_API float Harmonix::Dsp::Modulators::FMorphingLFO::GetValue(const float Shape,const float Phase)
```

[Разбор связанной реализации](symbols-0656.md#sym-655745)

Комментарий исходника

```
@brief Get the LFO value for a given shape and phase.
@param Shape - The shape of the LFO, range [0.0, 2.0]. See Shape field for more info.
@param Phase - The current phase, range [0.0, 1.0]
@return
```

<a id="sym-656709"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetFrequencyHz

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 86 · prototype

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetFrequencyHz(const ETimeSyncOption SyncType,const float Frequency,const float Tempo,const float Speed)
```

[Разбор связанной реализации](symbols-0656.md#sym-655746)

<a id="sym-656710"></a>

## Harmonix::Dsp::Modulators::FMorphingLFO::GetClockSyncedPhase

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/MorphingLfo.h, строка 87 · prototype

```
float Harmonix::Dsp::Modulators::FMorphingLFO::GetClockSyncedPhase(const float CyclesPerQuarter,const FMusicTimingInfo & MusicTimingInfo)
```

[Разбор связанной реализации](symbols-0656.md#sym-655747)

<a id="sym-656711"></a>

## FAdsrSettings::FAdsrSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 84 · function

```
FAdsrSettings::FAdsrSettings()
```

Передаёт управление ResetToDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает ResetToDefaults()
```

<a id="sym-656712"></a>

## FAdsrSettings::ResetToDefaults

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 86 · function

```
void FAdsrSettings::ResetToDefaults()
```

AST · строки 86–102

```
88 Записывает в IsEnabled значение false
89 Записывает в AttackTime значение 0.0f
90 Записывает в DecayTime значение 0.0f
91 Записывает в SustainLevel значение 0.0f
92 Записывает в ReleaseTime значение 1.0f
93 Записывает в Depth значение 0.5f
94 Записывает в AttackCurve значение 0.0f
95 Записывает в DecayCurve значение 0.0f
96 Записывает в ReleaseCurve значение 0.0f
97 Записывает в AttackUsedForTable значение 10.0f
98 Записывает в DecayUsedForTable значение 10.0f
99 Записывает в ReleaseUsedForTable значение 10.0f
101 Вызывает Calculate()
```

<a id="sym-656713"></a>

## FAdsrSettings::Calculate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 104 · function

```
void FAdsrSettings::Calculate()
```

AST · строки 104–109

```
106 Вызывает BuildAttackTable()
107 Вызывает BuildDecayTable()
108 Вызывает BuildReleaseTable()
```

<a id="sym-656714"></a>

## FAdsrSettings::CopySettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 111 · function

```
void FAdsrSettings::CopySettings(const FAdsrSettings & Other)
```

AST · строки 111–123

```
113 Записывает в Target значение Other.Target
114 Записывает в IsEnabled значение Other.IsEnabled
115 Записывает в AttackTime значение Other.AttackTime
116 Записывает в DecayTime значение Other.DecayTime
117 Записывает в SustainLevel значение Other.SustainLevel
118 Записывает в ReleaseTime значение Other.ReleaseTime
119 Записывает в Depth значение Other.Depth
120 Записывает в AttackCurve значение Other.AttackCurve
121 Записывает в DecayCurve значение Other.DecayCurve
122 Записывает в ReleaseCurve значение Other.ReleaseCurve
```

<a id="sym-656715"></a>

## FAdsrSettings::CopyCurveTables

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 124 · prototype

```
UE_API void FAdsrSettings::CopyCurveTables(const FAdsrSettings & Other)
```

[Разбор связанной реализации](symbols-0656.md#sym-655748)

<a id="sym-656716"></a>

## FAdsrSettings::HasDecayStage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 126 · function

```
bool FAdsrSettings::HasDecayStage() const
```

AST · строки 126–126

```
126 Возвращает (SustainLevel < 1.0f) && (0.0f < DecayTime)
```

<a id="sym-656717"></a>

## FAdsrSettings::IsAttackLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 128 · function

```
bool FAdsrSettings::IsAttackLinear() const
```

Возвращает результат IsCurveLinear с аргументами AttackCurve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает IsCurveLinear(AttackCurve)
```

<a id="sym-656718"></a>

## FAdsrSettings::IsDecayLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 129 · function

```
bool FAdsrSettings::IsDecayLinear() const
```

Возвращает результат IsCurveLinear с аргументами DecayCurve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает IsCurveLinear(DecayCurve)
```

<a id="sym-656719"></a>

## FAdsrSettings::IsReleaseLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 130 · function

```
bool FAdsrSettings::IsReleaseLinear() const
```

Возвращает результат IsCurveLinear с аргументами ReleaseCurve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает IsCurveLinear(ReleaseCurve)
```

<a id="sym-656720"></a>

## FAdsrSettings::IsCurveLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 131 · function

```
bool FAdsrSettings::IsCurveLinear(float InCurve) const
```

AST · строки 131–131

```
131 Возвращает InCurve >= -0.001f && InCurve <= +0.001f
```

<a id="sym-656721"></a>

## FAdsrSettings::BuildAttackTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 133 · function

```
void FAdsrSettings::BuildAttackTable()
```

AST · строки 133–139

```
135 Если (AttackCurve != AttackUsedForTable)
137   Вызывает BuildCurveTable(AttackCurve, false, AttackCurveTable)
137   Записывает в AttackUsedForTable значение AttackCurve
```

<a id="sym-656722"></a>

## FAdsrSettings::BuildDecayTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 141 · function

```
void FAdsrSettings::BuildDecayTable()
```

AST · строки 141–148

```
143 Если (DecayCurve != DecayUsedForTable)
145   Вызывает BuildCurveTable(DecayCurve, true, DecayCurveTable)
147 Записывает в DecayUsedForTable значение DecayCurve
```

<a id="sym-656723"></a>

## FAdsrSettings::BuildReleaseTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 150 · function

```
void FAdsrSettings::BuildReleaseTable()
```

AST · строки 150–157

```
152 Если (ReleaseCurve != ReleaseUsedForTable)
154   Вызывает BuildCurveTable(ReleaseCurve, true, ReleaseCurveTable)
156 Записывает в ReleaseUsedForTable значение ReleaseCurve
```

<a id="sym-656724"></a>

## FAdsrSettings::LerpAttackCurve

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 159 · function

```
float FAdsrSettings::LerpAttackCurve(float index) const
```

Возвращает результат LerpCurve с аргументами index, false, AttackCurveTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает LerpCurve(index, false, AttackCurveTable)
```

<a id="sym-656725"></a>

## FAdsrSettings::LerpDecayCurve

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 160 · function

```
float FAdsrSettings::LerpDecayCurve(float index) const
```

Возвращает результат LerpCurve с аргументами index, true, DecayCurveTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает LerpCurve(index, true, DecayCurveTable)
```

<a id="sym-656726"></a>

## FAdsrSettings::LerpReleaseCurve

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 161 · function

```
float FAdsrSettings::LerpReleaseCurve(float index) const
```

Возвращает результат LerpCurve с аргументами index, true, ReleaseCurveTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает LerpCurve(index, true, ReleaseCurveTable)
```

<a id="sym-656727"></a>

## FAdsrSettings::LerpCurve

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 162 · prototype

```
UE_API float FAdsrSettings::LerpCurve(float index,bool down,const float * curve) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655750)

<a id="sym-656728"></a>

## FAdsrSettings::BuildCurveTable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/AdsrSettings.h, строка 166 · prototype

```
UE_API void FAdsrSettings::BuildCurveTable(float curve,bool down,float * table)
```

[Разбор связанной реализации](symbols-0656.md#sym-655749)

<a id="sym-656729"></a>

## FLfoSettings::FLfoSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/LfoSettings.h, строка 63 · function

```
FLfoSettings::FLfoSettings()
```

Передаёт управление ResetToDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает ResetToDefaults()
```

<a id="sym-656730"></a>

## FLfoSettings::FLfoSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/LfoSettings.h, строка 64 · function

```
FLfoSettings::FLfoSettings(ELfoTarget InTarget)
```

AST · строки 64–75

```
65 Инициализирует — : Target(InTarget)
67 Записывает в Shape значение EWaveShape::Sine
68 Записывает в IsEnabled значение false
69 Записывает в ShouldRetrigger значение false
70 Записывает в BeatSync значение false
71 Записывает в Freq значение 4.0f
72 Записывает в Depth значение 0.5f
73 Записывает в InitialPhase значение 0.0f
74 Записывает в TempoBPM значение 120.0f
```

<a id="sym-656731"></a>

## FLfoSettings::ResetToDefaults

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/LfoSettings.h, строка 77 · function

```
void FLfoSettings::ResetToDefaults()
```

AST · строки 77–88

```
79 Записывает в Shape значение EWaveShape::Sine
80 Записывает в Target значение ELfoTarget::None
81 Записывает в IsEnabled значение false
82 Записывает в ShouldRetrigger значение false
83 Записывает в BeatSync значение false
84 Записывает в Freq значение 4.0f
85 Записывает в Depth значение 0.5f
86 Записывает в InitialPhase значение 0.0f
87 Записывает в TempoBPM значение 120.0f
```

<a id="sym-656732"></a>

## FLfoSettings::CopySettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/LfoSettings.h, строка 90 · function

```
void FLfoSettings::CopySettings(const FLfoSettings & Other)
```

AST · строки 90–101

```
92 Записывает в Shape значение Other.Shape
93 Записывает в Target значение Other.Target
94 Записывает в IsEnabled значение Other.IsEnabled
95 Записывает в ShouldRetrigger значение Other.ShouldRetrigger
96 Записывает в BeatSync значение Other.BeatSync
97 Записывает в Freq значение Other.Freq
98 Записывает в Depth значение Other.Depth
99 Записывает в InitialPhase значение Other.InitialPhase
100 Записывает в TempoBPM значение Other.TempoBPM
```

<a id="sym-656733"></a>

## FModulatorSettings::FModulatorSettings

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Modulators/Settings/ModulatorSettings.h, строка 25 · prototype

```
UE_API FModulatorSettings::FModulatorSettings()
```

[Разбор связанной реализации](symbols-0656.md#sym-655751)

<a id="sym-656734"></a>

## IMusicalAudioBusOwner::~IMusicalAudioBusOwner

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 17 · prototype

```
IMusicalAudioBusOwner::~IMusicalAudioBusOwner()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656735"></a>

## IMusicalAudioBusOwner::BusWillDestruct

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 19 · prototype

```
void IMusicalAudioBusOwner::BusWillDestruct(const class FMusicalAudioBus *)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656736"></a>

## FMusicalAudioBus::FMusicalAudioBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 25 · prototype

```
UE_API FMusicalAudioBus::FMusicalAudioBus()
```

[Разбор связанной реализации](symbols-0656.md#sym-655752)

<a id="sym-656737"></a>

## FMusicalAudioBus::~FMusicalAudioBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 26 · prototype

```
UE_API FMusicalAudioBus::~FMusicalAudioBus()
```

[Разбор связанной реализации](symbols-0656.md#sym-655753)

<a id="sym-656738"></a>

## FMusicalAudioBus::SetOwner

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 28 · function

```
void FMusicalAudioBus::SetOwner(class IMusicalAudioBusOwner * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Owner значение InOwner
```

<a id="sym-656739"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 30 · prototype

```
UE_API void FMusicalAudioBus::Prepare(float InSampleRateHz,uint32 InNumChannels,uint32 InMaxSamples,bool bInAllocateBuffer=true)
```

[Разбор связанной реализации](symbols-0656.md#sym-655754)

<a id="sym-656740"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 31 · prototype

```
UE_API void FMusicalAudioBus::Prepare(float InSampleRateHz,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer=true)
```

[Разбор связанной реализации](symbols-0656.md#sym-655755)

<a id="sym-656741"></a>

## FMusicalAudioBus::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 32 · prototype

```
UE_API void FMusicalAudioBus::Prepare(float InSampleRateHz,uint32 InNumChannels,EAudioBufferChannelLayout InChannelLayout,uint32 InMaxSamples,bool bInAllocateBuffer=true)
```

[Разбор связанной реализации](symbols-0656.md#sym-655756)

<a id="sym-656742"></a>

## FMusicalAudioBus::SetSampleRate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 33 · prototype

```
UE_API void FMusicalAudioBus::SetSampleRate(float InSampleRateHz)
```

[Разбор связанной реализации](symbols-0656.md#sym-655757)

<a id="sym-656743"></a>

## FMusicalAudioBus::Process

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 35 · prototype

```
void FMusicalAudioBus::Process(uint32 InSliceIndex,uint32 InSubsliceIndex,TAudioBuffer<float> & OutBuffer)
```

[Разбор связанной реализации](symbols-0656.md#sym-655758)

<a id="sym-656744"></a>

## FMusicalAudioBus::LockBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 37 · function

```
void FMusicalAudioBus::LockBus()
```

Передаёт управление BusLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает BusLock.Lock()
```

<a id="sym-656745"></a>

## FMusicalAudioBus::TryLockBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 38 · function

```
bool FMusicalAudioBus::TryLockBus()
```

Возвращает результат BusLock.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает BusLock.TryLock()
```

<a id="sym-656746"></a>

## FMusicalAudioBus::UnlockBus

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 39 · function

```
void FMusicalAudioBus::UnlockBus()
```

Передаёт управление BusLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает BusLock.Unlock()
```

<a id="sym-656747"></a>

## FMusicalAudioBus::GetBusLock

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 40 · function

```
FCriticalSection & FMusicalAudioBus::GetBusLock()
```

Границы Ctags · строки 40–40

```
40 Возвращает BusLock
```

<a id="sym-656748"></a>

## FMusicalAudioBus::TearDown

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 42 · function

```
void FMusicalAudioBus::TearDown()
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-656749"></a>

## FMusicalAudioBus::CanProcessFromWorkerThread

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 44 · function

```
bool FMusicalAudioBus::CanProcessFromWorkerThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-656750"></a>

## FMusicalAudioBus::GetSamplesPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 46 · function

```
double FMusicalAudioBus::GetSamplesPerSecond() const
```

AST · строки 46–46

```
46 Возвращает SamplesPerSecond
```

<a id="sym-656751"></a>

## FMusicalAudioBus::GetSecondsPerSample

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 47 · function

```
double FMusicalAudioBus::GetSecondsPerSample() const
```

AST · строки 47–47

```
47 Возвращает SecondsPerSample
```

<a id="sym-656752"></a>

## FMusicalAudioBus::GetMaxFramesPerProcessCall

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 48 · function

```
int32 FMusicalAudioBus::GetMaxFramesPerProcessCall() const
```

AST · строки 48–48

```
48 Возвращает MaxSamples
```

<a id="sym-656753"></a>

## FMusicalAudioBus::GetNumAudioOutputChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 50 · function

```
int32 FMusicalAudioBus::GetNumAudioOutputChannels() const
```

AST · строки 50–50

```
50 Возвращает NumAudioOutputChannels
```

<a id="sym-656754"></a>

## FMusicalAudioBus::GetChannelLayout

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 51 · function

```
EAudioBufferChannelLayout FMusicalAudioBus::GetChannelLayout() const
```

AST · строки 51–51

```
51 Возвращает ChannelLayout
```

<a id="sym-656755"></a>

## FMusicalAudioBus::GetAudioLevel

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/MusicalAudioBus.h, строка 53 · function

```
float FMusicalAudioBus::GetAudioLevel() const
```

AST · строки 53–57

```
55 Объявляет — float dB = HarmonixDsp::dBFS(AudioLevel);
56 Возвращает FMath::Max(dB, HarmonixDsp::kDbSilence)
```

<a id="sym-656756"></a>

## Harmonix::TDynamicObjectPool::TryAllocate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 37 · function

```
int32 Harmonix::TDynamicObjectPool::TryAllocate(int32 Num,TFunction<FSharedObjectPtr ()> InFactoryMethod,bool bInAllowGrowth=false)
```

AST · строки 37–61

```
39 Вызывает checkf(Num > 0, TEXT("Num to allocate must be greater than 0"))
41 Объявляет — FScopeLock Lock(&PoolLock);
43 Вызывает checkf(Objects.Num() == 0, TEXT("Objects already allocated. Check \"IsInitialized() == false\" before allocating."))
45 Записывает в bAllowGrowth значение bInAllowGrowth
46 Вызывает Objects.Reset(Num)
47 Цикл — for (int32 Index = 0; Index < Num; ++Index)
49   Если (FSharedObjectPtr NewObject = InFactoryMethod())
51     Вызывает Objects.Add(NewObject)
55 Если (bAllowGrowth)
57   Записывает в FactoryMethod значение InFactoryMethod
60 Возвращает Objects.Num()
```

<a id="sym-656757"></a>

## Harmonix::TDynamicObjectPool::Allocate

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 66 · function

```
void Harmonix::TDynamicObjectPool::Allocate(int32 Num,TFunction<FSharedObjectPtr ()> InFactoryMethod,bool bInAllowGrowth=false)
```

AST · строки 66–86

```
68 Вызывает checkf(Num > 0, TEXT("Num to allocate must be greater than 0"))
70 Объявляет — FScopeLock Lock(&PoolLock);
72 Вызывает checkf(Objects.Num() == 0, TEXT("Objects already allocated. Check \"IsInitialized() == false\" before allocating."))
74 Записывает в bAllowGrowth значение bInAllowGrowth
75 Вызывает Objects.Reset(Num)
76 Цикл — for (int32 Index = 0; Index < Num; ++Index)
78   Вызывает Objects.Add(InFactoryMethod())
79   Вызывает checkSlow(Objects[Index].IsValid())
82 Если (bAllowGrowth)
84   Записывает в FactoryMethod значение InFactoryMethod
```

<a id="sym-656758"></a>

## Harmonix::TDynamicObjectPool::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 93 · function

```
void Harmonix::TDynamicObjectPool::Reset()
```

AST · строки 93–101

```
95 Объявляет — FScopeLock Lock(&PoolLock);
97 Записывает в NumInUse значение 0
98 Записывает в bAllowGrowth значение false
99 Вызывает Objects.Reset()
100 Вызывает FactoryMethod.Reset()
```

<a id="sym-656759"></a>

## Harmonix::TDynamicObjectPool::GetFreeShared

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 108 · function

```
FSharedObjectPtr Harmonix::TDynamicObjectPool::GetFreeShared()
```

AST · строки 108–133

```
110 Объявляет — FScopeLock Lock(&PoolLock);
113 Вызывает checkf(Objects.Num() > 0, TEXT("There should be objects in the pool before trying to access the pool"))
115 Если (NumInUse < Objects.Num())
117   Объявляет — int32 FreeIndex = NumInUse;
118   Операция — ++NumInUse
119   Возвращает Objects[FreeIndex]
121 Иначе
121   Если (bAllowGrowth)
123     Если (FSharedObjectPtr NewObject = FactoryMethod())
125       Вызывает Objects.Add(NewObject)
126       Операция — ++NumInUse
127       Возвращает NewObject
131 Возвращает nullptr
```

<a id="sym-656760"></a>

## Harmonix::TDynamicObjectPool::GetFreeWeak

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 140 · function

```
FWeakObjectPtr Harmonix::TDynamicObjectPool::GetFreeWeak()
```

Возвращает результат GetFreeShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает GetFreeShared()
```

<a id="sym-656761"></a>

## Harmonix::TDynamicObjectPool::ReturnToPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 145 · function

```
void Harmonix::TDynamicObjectPool::ReturnToPool(TSharedPtr<TObject> Object)
```

AST · строки 145–168

```
147 Вызывает checkf(Object, TEXT("Must return a valid object to the pool"))
148 Объявляет — FScopeLock Lock(&PoolLock);
150 Объявляет — int32 ShifterIndex = INDEX_NONE;
151 Цикл — for (int32 Index = 0; Index < NumInUse; ++Index)
153   Если (Object == Objects[Index])
155     Записывает в ShifterIndex значение Index
156     Выходит из ближайшего цикла или switch — break;
160 Если (ensureAlwaysMsgf(ShifterIndex != INDEX_NONE, TEXT("Attempting to return object to the pool that wasn't in use or not in this pool")))
164   Объявляет — int32 LastUsedIndex = NumInUse - 1;
165   Операция — --NumInUse
166   Вызывает Objects.Swap(ShifterIndex, LastUsedIndex)
```

<a id="sym-656762"></a>

## Harmonix::TDynamicObjectPool::IsInitialized

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 170 · function

```
bool Harmonix::TDynamicObjectPool::IsInitialized() const
```

AST · строки 170–175

```
172 Объявляет — FScopeLock Lock(&PoolLock);
174 Возвращает Objects.Num() > 0
```

<a id="sym-656763"></a>

## Harmonix::TDynamicObjectPool::CanGrow

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 177 · function

```
bool Harmonix::TDynamicObjectPool::CanGrow() const
```

AST · строки 177–180

```
179 Возвращает bAllowGrowth
```

<a id="sym-656764"></a>

## Harmonix::TDynamicObjectPool::GetNumAllocated

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 182 · function

```
int32 Harmonix::TDynamicObjectPool::GetNumAllocated() const
```

AST · строки 182–187

```
184 Объявляет — FScopeLock Lock(&PoolLock);
186 Возвращает Objects.Num()
```

<a id="sym-656765"></a>

## Harmonix::TDynamicObjectPool::GetNumInUse

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 189 · function

```
int32 Harmonix::TDynamicObjectPool::GetNumInUse() const
```

AST · строки 189–194

```
191 Объявляет — FScopeLock Lock(&PoolLock);
193 Возвращает NumInUse
```

<a id="sym-656766"></a>

## Harmonix::TDynamicObjectPool::GetNumFree

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 196 · function

```
int32 Harmonix::TDynamicObjectPool::GetNumFree() const
```

AST · строки 196–201

```
198 Объявляет — FScopeLock Lock(&PoolLock);
200 Возвращает Objects.Num() - NumInUse
```

<a id="sym-656767"></a>

## Harmonix::TDynamicObjectPool::ForEachObject

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/ObjectPool.h, строка 203 · function

```
void Harmonix::TDynamicObjectPool::ForEachObject(TUniqueFunction<void (FSharedObjectPtr)> DoWork) const
```

AST · строки 203–209

```
205 Перебор — for (FSharedObjectPtr Obj : Objects)
207   Вызывает DoWork(Obj)
```

<a id="sym-656768"></a>

## FPanner::FPanner

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 14 · function

```
FPanner::FPanner()
```

AST · строки 14–20

```
15 Инициализирует — : AggregatedPanRamper((float)(-UE_PI), (float)UE_PI)
17 Вызывает AggregatedPanRamper.SnapTo(0.0f, false)
18 Вызывает EdgeProximityRamper.SnapTo(1.0f)
19 Вызывает UpdateRampers(true)
```

<a id="sym-656769"></a>

## FPanner::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 22 · function

```
void FPanner::Reset()
```

AST · строки 22–28

```
24 Вызывает AggregatedPanRamper.SetMinMax((float)(-UE_PI), (float)UE_PI, false)
25 Вызывает AggregatedPanRamper.SnapTo(0.0f, false)
26 Вызывает EdgeProximityRamper.SnapTo(1.0f)
27 Вызывает UpdateRampers(true)
```

<a id="sym-656770"></a>

## FPanner::Setup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 30 · function

```
void FPanner::Setup(const FPannerDetails & InPannerDetails,int32 InNumInChannels,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout,uint32 InChannelMask,float InitialGain,const FGainTable * InGainTable=nullptr)
```

AST · строки 30–43

```
32 Объявляет — using namespace HarmonixDsp;
33 Записывает в GainTable значение InGainTable
34 Если (InPannerDetails.Mode == EPannerMode::DirectAssignment)
36   Вызывает CurrentGainMatrix.Set((uint8)InNumInChannels, (uint8)InNumOutChannels, InChannelLayout, FAudioBuffer::ChannelAssignmentSpeakerToMappedMasks[(uint8)InPannerDetails.Detail.ChannelAssignment], InitialGain)
38 Иначе
40   Вызывает CurrentGainMatrix.Set((uint8)InNumInChannels, (uint8)InNumOutChannels, InChannelLayout, InChannelMask, InitialGain)
42 Вызывает SetStartingPan(InPannerDetails, InitialGain, true)
```

<a id="sym-656771"></a>

## FPanner::SetupSimpleMonoPanner

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 45 · function

```
void FPanner::SetupSimpleMonoPanner(const FPannerDetails & InPannerDetails,int32 InNumOutChannels,EAudioBufferChannelLayout InChannelLayout,const FGainTable * InGainTable=nullptr)
```

AST · строки 45–50

```
47 Записывает в GainTable значение InGainTable
48 Вызывает CurrentGainMatrix.Set(1, (uint8)InNumOutChannels, InChannelLayout, ESpeakerMask::UnspecifiedMono, 1.0f)
49 Вызывает SetStartingPan(InPannerDetails, 1.0f, true)
```

<a id="sym-656772"></a>

## FPanner::SetStartingPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 52 · function

```
void FPanner::SetStartingPan(const FPannerDetails & InPannerDetails,float InGain,bool bInSnap)
```

AST · строки 52–64

```
54 Записывает в OriginalPannerDetails значение InPannerDetails
55 Записывает в OverallGain значение InGain
56 Записывает в OffsetPan значение 0.0f
57 Записывает в OffsetEdgeProximity значение 0.0f
58 Объявляет — float minPan = 0.0f;
59 Объявляет — float maxPan = 0.0f;
60 Вызывает InPannerDetails.ToPolarRadiansAndEdgeProximity(StartingPolarPan, minPan, maxPan, StartingEdgeProximity)
61 Вызывает AggregatedPanRamper.SetMinMax(minPan, maxPan, InPannerDetails.Mode != EPannerMode::Stereo && InPannerDetails.Mode != EPannerMode::LegacyStereo)
62 Вызывает UpdateRampers(bInSnap)
63 Вызывает UpdateGainMatrix()
```

<a id="sym-656773"></a>

## FPanner::GetOriginalPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 66 · function

```
const FPannerDetails & FPanner::GetOriginalPannerDetails() const
```

Границы Ctags · строки 66–66

```
66 Возвращает OriginalPannerDetails
```

<a id="sym-656774"></a>

## FPanner::SetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 68 · function

```
void FPanner::SetRampTimeMs(float InNumCallsPerSec,float InRampTimeMs)
```

AST · строки 68–72

```
70 Вызывает AggregatedPanRamper.SetRampTimeMs(InNumCallsPerSec, InRampTimeMs)
71 Вызывает EdgeProximityRamper.SetRampTimeMs(InNumCallsPerSec, InRampTimeMs)
```

<a id="sym-656775"></a>

## FPanner::SetPanOffset_Radians

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 74 · function

```
void FPanner::SetPanOffset_Radians(float rad)
```

AST · строки 74–78

```
76 Записывает в OffsetPan значение rad
76 Вызывает UpdatePanRamper(true)
77 Вызывает UpdateGainMatrix()
```

<a id="sym-656776"></a>

## FPanner::SetPanOffsetTarget_Radians

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 79 · function

```
void FPanner::SetPanOffsetTarget_Radians(float rad)
```

AST · строки 79–83

```
81 Записывает в OffsetPan значение rad
82 Вызывает UpdatePanRamper(false)
```

<a id="sym-656777"></a>

## FPanner::GetAggregatedPan_Radians

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 84 · function

```
float FPanner::GetAggregatedPan_Radians() const
```

Возвращает результат AggregatedPanRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает AggregatedPanRamper.GetCurrent()
```

<a id="sym-656778"></a>

## FPanner::SetPanOffset_Degrees

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 88 · function

```
void FPanner::SetPanOffset_Degrees(float deg)
```

AST · строки 88–93

```
90 Записывает в OffsetPan значение (deg / 180.0f) * (float)UE_PI
91 Вызывает UpdatePanRamper(true)
92 Вызывает UpdateGainMatrix()
```

<a id="sym-656779"></a>

## FPanner::SetPanOffsetTarget_Degrees

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 94 · function

```
void FPanner::SetPanOffsetTarget_Degrees(float deg)
```

AST · строки 94–98

```
96 Записывает в OffsetPan значение (deg / 180.0f) * (float)UE_PI
97 Вызывает UpdatePanRamper(false)
```

<a id="sym-656780"></a>

## FPanner::GetAggregatedPan_Degrees

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 99 · function

```
float FPanner::GetAggregatedPan_Degrees() const
```

AST · строки 99–102

```
101 Возвращает (AggregatedPanRamper.GetCurrent() / (float)UE_PI) * 180
```

<a id="sym-656781"></a>

## FPanner::SetPanOffset_Stereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 103 · prototype

```
void FPanner::SetPanOffset_Stereo(float minusOneToOne)
```

[Разбор связанной реализации](symbols-0656.md#sym-655759)

<a id="sym-656782"></a>

## FPanner::SetPanOffsetTarget_Stereo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 104 · prototype

```
void FPanner::SetPanOffsetTarget_Stereo(float minusOneToOne)
```

[Разбор связанной реализации](symbols-0656.md#sym-655760)

<a id="sym-656783"></a>

## FPanner::SetEdgeProximityOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 105 · function

```
void FPanner::SetEdgeProximityOffset(float ep)
```

AST · строки 105–109

```
107 Записывает в OffsetEdgeProximity значение ep
107 Вызывает UpdateEdgeProximityRamper(true)
108 Вызывает UpdateGainMatrix()
```

<a id="sym-656784"></a>

## FPanner::SetEdgeProximityOffsetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 110 · function

```
void FPanner::SetEdgeProximityOffsetTarget(float ep)
```

AST · строки 110–114

```
112 Записывает в OffsetEdgeProximity значение ep
113 Вызывает UpdateEdgeProximityRamper(false)
```

<a id="sym-656785"></a>

## FPanner::GetCurrentEdgeProximityOffset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 115 · function

```
float FPanner::GetCurrentEdgeProximityOffset() const
```

Возвращает результат EdgeProximityRamper.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает EdgeProximityRamper.GetCurrent()
```

<a id="sym-656786"></a>

## FPanner::SetOverallGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 121 · function

```
void FPanner::SetOverallGain(float gain)
```

AST · строки 121–128

```
123 Если (gain != OverallGain)
125   Записывает в OverallGain значение gain
126   Вызывает UpdateGainMatrix()
```

<a id="sym-656787"></a>

## FPanner::GetOverallGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 129 · function

```
float FPanner::GetOverallGain() const
```

AST · строки 129–129

```
129 Возвращает OverallGain
```

<a id="sym-656788"></a>

## FPanner::Ramp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 131 · function

```
void FPanner::Ramp()
```

AST · строки 131–139

```
133 Объявляет — bool somethingChanged = AggregatedPanRamper.Ramp();
134 Записывает в somethingChanged значение EdgeProximityRamper.Ramp() || somethingChanged
135 Если (somethingChanged)
137   Вызывает UpdateGainMatrix()
```

<a id="sym-656789"></a>

## FPanner::ConfigureForOutputBuffer

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 141 · function

```
void FPanner::ConfigureForOutputBuffer(const TAudioBuffer<float> & buff)
```

Передаёт управление CurrentGainMatrix.ConfigureForOutputBuffer с аргументами buff. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает CurrentGainMatrix.ConfigureForOutputBuffer(buff)
```

<a id="sym-656790"></a>

## FPanner::Configure

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 145 · function

```
void FPanner::Configure(int32 inChCount,const TAudioBuffer<float> & buff)
```

Передаёт управление CurrentGainMatrix.Configure с аргументами inChCount, buff. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает CurrentGainMatrix.Configure(inChCount, buff)
```

<a id="sym-656791"></a>

## FPanner::GetCurrentGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 149 · function

```
const FGainMatrix & FPanner::GetCurrentGainMatrix()
```

Границы Ctags · строки 149–149

```
149 Возвращает CurrentGainMatrix
```

<a id="sym-656792"></a>

## FPanner::UpdateRampers

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 164 · function

```
void FPanner::UpdateRampers(bool bInSnap)
```

AST · строки 164–168

```
166 Вызывает UpdatePanRamper(bInSnap)
167 Вызывает UpdateEdgeProximityRamper(bInSnap)
```

<a id="sym-656793"></a>

## FPanner::UpdatePanRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 169 · prototype

```
void FPanner::UpdatePanRamper(bool bInSnap)
```

[Разбор связанной реализации](symbols-0656.md#sym-655761)

<a id="sym-656794"></a>

## FPanner::UpdateEdgeProximityRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 170 · prototype

```
void FPanner::UpdateEdgeProximityRamper(bool bInSnap)
```

[Разбор связанной реализации](symbols-0656.md#sym-655762)

<a id="sym-656795"></a>

## FPanner::UpdateGainMatrix

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Panner.h, строка 171 · prototype

```
void FPanner::UpdateGainMatrix()
```

[Разбор связанной реализации](symbols-0656.md#sym-655763)

<a id="sym-656796"></a>

## FPannerDetails::FDetail::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 40 · function

```
void FPannerDetails::FDetail::Reset()
```

AST · строки 40–44

```
42 Записывает в Pan значение 0.0f
43 Записывает в EdgeProximity значение 0.0f
```

<a id="sym-656797"></a>

## FPannerDetails::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 50 · prototype

```
UE_API bool FPannerDetails::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0656.md#sym-655764)

<a id="sym-656798"></a>

## FPannerDetails::FPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 56 · function

```
FPannerDetails::FPannerDetails()
```

AST · строки 56–61

```
57 Инициализирует — : Mode(EPannerMode::LegacyStereo)
59 Записывает в Detail.Pan значение 0.0f
60 Записывает в Detail.EdgeProximity значение 1.0f
```

<a id="sym-656799"></a>

## FPannerDetails::FPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 62 · function

```
FPannerDetails::FPannerDetails(float InPan)
```

AST · строки 62–67

```
63 Инициализирует — : Mode(EPannerMode::LegacyStereo)
65 Записывает в Detail.Pan значение InPan
66 Записывает в Detail.EdgeProximity значение 0.0f
```

<a id="sym-656800"></a>

## FPannerDetails::FPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 69 · function

```
FPannerDetails::FPannerDetails(ESpeakerChannelAssignment InChannelAssignment)
```

AST · строки 69–73

```
70 Инициализирует — : Mode(EPannerMode::DirectAssignment)
72 Записывает в Detail.ChannelAssignment значение InChannelAssignment
```

<a id="sym-656801"></a>

## FPannerDetails::FPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 74 · function

```
FPannerDetails::FPannerDetails(float InPan,float InEdgeProximity)
```

AST · строки 74–79

```
75 Инициализирует — : Mode(EPannerMode::Surround)
77 Записывает в Detail.Pan значение InPan
78 Записывает в Detail.EdgeProximity значение InEdgeProximity
```

<a id="sym-656802"></a>

## FPannerDetails::FPannerDetails

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 80 · function

```
FPannerDetails::FPannerDetails(EPannerMode InMode,float InPan,float InEdgeProximity)
```

AST · строки 80–85

```
81 Инициализирует — : Mode(InMode)
83 Записывает в Detail.Pan значение InPan
84 Записывает в Detail.EdgeProximity значение InEdgeProximity
```

<a id="sym-656803"></a>

## FPannerDetails::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 87 · function

```
void FPannerDetails::Reset()
```

AST · строки 87–91

```
89 Записывает в Mode значение EPannerMode::Stereo
90 Вызывает Detail.Reset()
```

<a id="sym-656804"></a>

## FPannerDetails::GetBasicPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 93 · function

```
float FPannerDetails::GetBasicPan()
```

AST · строки 93–100

```
95 Если (Mode == EPannerMode::DirectAssignment)
97   Возвращает 0.0f
99 Возвращает Detail.Pan
```

<a id="sym-656805"></a>

## FPannerDetails::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 102 · function

```
bool FPannerDetails::operator ==(const FPannerDetails & Other) const
```

AST · строки 102–113

```
104 Если (Mode != Other.Mode)
106   Возвращает false
108 Иначе
108   Если (Mode == EPannerMode::DirectAssignment)
110     Возвращает Detail.ChannelAssignment == Other.Detail.ChannelAssignment
112 Возвращает Detail.Pan == Other.Detail.Pan && Detail.EdgeProximity == Other.Detail.EdgeProximity
```

<a id="sym-656806"></a>

## FPannerDetails::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 115 · function

```
bool FPannerDetails::operator !=(const FPannerDetails & Other) const
```

AST · строки 115–118

```
117 Возвращает !(operator==(Other))
```

<a id="sym-656807"></a>

## FPannerDetails::IsCircular

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 120 · function

```
bool FPannerDetails::IsCircular() const
```

AST · строки 120–125

```
122 Возвращает Mode == EPannerMode::PolarSurround || Mode == EPannerMode::Surround || Mode == EPannerMode::DirectAssignment
```

<a id="sym-656808"></a>

## FPannerDetails::IsPannable

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 127 · function

```
bool FPannerDetails::IsPannable() const
```

AST · строки 127–134

```
129 Возвращает Mode != EPannerMode::DirectAssignment || ( Detail.ChannelAssignment != ESpeakerChannelAssignment::LFE && Detail.ChannelAssignment != ESpeakerChannelAssignment::Center && Detail.ChannelAssignment != ESpeakerChannelAssignment::CenterAndLFE && Detail.ChannelAssignment != ESpeakerChannelAssignment::AmbisonicW)
```

<a id="sym-656809"></a>

## FPannerDetails::ToPolarRadiansAndEdgeProximity

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PannerDetails.h, строка 136 · function

```
void FPannerDetails::ToPolarRadiansAndEdgeProximity(float & OutRadians,float & OutMinRadians,float & OutMaxRadians,float & OutEdgeProximity) const
```

AST · строки 136–180

```
138 Выбор ветви — switch (Mode)
140   Ветка EPannerMode::LegacyStereo
141   Ветка EPannerMode::Stereo
143     Записывает в OutEdgeProximity значение 1.0f
144     Записывает в OutMinRadians значение -FGainTable::Get().GetDirectChannelAzimuthInCurrentLayout(ESpeakerChannelAssignment::LeftFront)
145     Записывает в OutMaxRadians значение -OutMinRadians
146     Записывает в OutRadians значение -((((Detail.Pan + 1.0f) / 2.0f) * (OutMaxRadians - OutMinRadians)) + OutMinRadians)
148     Выходит из ближайшего цикла или switch — break;
149   Ветка EPannerMode::Surround
151     Записывает в OutEdgeProximity значение Detail.EdgeProximity
152     Записывает в OutRadians значение Detail.Pan * (float)-UE_PI
153     Записывает в OutMinRadians значение (float)-UE_PI
154     Записывает в OutMaxRadians значение (float)UE_PI
156     Выходит из ближайшего цикла или switch — break;
157   Ветка EPannerMode::PolarSurround
159     Записывает в OutEdgeProximity значение Detail.EdgeProximity
160     Записывает в OutRadians значение (Detail.Pan / 180.0f) * (float)-UE_PI
161     Записывает в OutMinRadians значение (float)-UE_PI
162     Записывает в OutMaxRadians значение (float)UE_PI
164     Выходит из ближайшего цикла или switch — break;
165   Ветка EPannerMode::DirectAssignment
166     Записывает в OutEdgeProximity значение 1.0f
167     Записывает в OutRadians значение FGainTable::Get().GetDirectChannelAzimuthInCurrentLayout(Detail.ChannelAssignment)
168     Если (OutRadians > UE_PI)
168       Обновляет OutRadians операцией -= с (2 * UE_PI)
169     Если (OutRadians < -UE_PI)
169       Обновляет OutRadians операцией += с (2 * UE_PI)
170     Записывает в OutMinRadians значение (float)-UE_PI
171     Записывает в OutMaxRadians значение (float)UE_PI
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EPannerMode::Num
174   Ветка EPannerMode::Invalid
175   Ветка default
177     Вызывает checkNoEntry()
178     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-656810"></a>

## Harmonix::Dsp::Parameters::TParameter::TParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 25 · function

```
Harmonix::Dsp::Parameters::TParameter::TParameter(T Min,T Max,T Default,T Step=static_cast<T> (0))
```

AST · строки 25–31

```
25 Инициализирует — : Min(FMath::Min(Min, Max)), Max(FMath::Max(Min, Max)), Default(FMath::Clamp(Default, this->Min, this->Max)), Step(Step), Value(this->Default)
31 Пустое тело функции.
```

<a id="sym-656811"></a>

## Harmonix::Dsp::Parameters::TParameter::TParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 35 · function

```
Harmonix::Dsp::Parameters::TParameter::TParameter(T Min,T Max)
```

AST · строки 35–37

```
35 Инициализирует — : TParameter(Min, Max, Min)
37 Пустое тело функции.
```

<a id="sym-656812"></a>

## Harmonix::Dsp::Parameters::TParameter::Set

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 44 · function

```
void Harmonix::Dsp::Parameters::TParameter::Set(T InValue)
```

AST · строки 44–67

```
46 Если (TIsBoolean<T>::Value)
48   Вызывает Value.store(InValue)
50 Иначе
53   Записывает в InValue значение FMath::Clamp(InValue, Min, Max)
56   Если (!TIsEnum<T>::Value)
58     Если (Step > static_cast<T>(0))
59       Объявляет — const T Delta = InValue - Min;
60       Записывает в InValue значение Min + Step * FMath::Floor(Delta / Step + static_cast<T>(0.5))
65   Вызывает Value.store(InValue)
```

<a id="sym-656813"></a>

## Harmonix::Dsp::Parameters::TParameter::Get

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 69 · function

```
T Harmonix::Dsp::Parameters::TParameter::Get() const
```

Возвращает результат Value.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Value.load()
```

<a id="sym-656814"></a>

## Harmonix::Dsp::Parameters::TParameter::TParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 75 · function

```
Harmonix::Dsp::Parameters::TParameter::TParameter(const TParameter & Other)
```

AST · строки 75–79

```
76 Инициализирует — : Min(Other.Min), Max(Other.Max), Default(Other.Default), Step(Other.Step)
78 Вызывает Set(Other.Get())
```

<a id="sym-656815"></a>

## Harmonix::Dsp::Parameters::TParameter::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 82 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator =(const TParameter & Other)
```

Границы Ctags · строки 82–86

```
84 Вызывает Set(Other.Get())
85 Возвращает *this
```

<a id="sym-656816"></a>

## Harmonix::Dsp::Parameters::TParameter::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 88 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator ==(const TParameter & Other) const
```

AST · строки 88–91

```
90 Возвращает Get() == Other.Get()
```

<a id="sym-656817"></a>

## Harmonix::Dsp::Parameters::TParameter::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 93 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator !=(const TParameter & Other) const
```

AST · строки 93–96

```
95 Возвращает !(*this == Other)
```

<a id="sym-656818"></a>

## Harmonix::Dsp::Parameters::TParameter::operator <

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 98 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator <(const TParameter & Other) const
```

AST · строки 98–101

```
100 Возвращает Get() < Other.Get()
```

<a id="sym-656819"></a>

## Harmonix::Dsp::Parameters::TParameter::operator >

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 103 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator >(const TParameter & Other) const
```

AST · строки 103–106

```
105 Возвращает Get() > Other.Get()
```

<a id="sym-656820"></a>

## Harmonix::Dsp::Parameters::TParameter::operator <=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 108 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator <=(const TParameter & Other) const
```

AST · строки 108–111

```
110 Возвращает !(*this > Other)
```

<a id="sym-656821"></a>

## Harmonix::Dsp::Parameters::TParameter::operator >=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 113 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator >=(const TParameter & Other) const
```

AST · строки 113–116

```
115 Возвращает !(*this < Other)
```

<a id="sym-656822"></a>

## Harmonix::Dsp::Parameters::TParameter::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 118 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator =(const T & InValue)
```

Границы Ctags · строки 118–122

```
120 Вызывает Set(InValue)
121 Возвращает *this
```

<a id="sym-656823"></a>

## Harmonix::Dsp::Parameters::TParameter::operator +=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 124 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator +=(const T & InValue)
```

Границы Ctags · строки 124–128

```
126 Вызывает Set(Get() + InValue)
127 Возвращает *this
```

<a id="sym-656824"></a>

## Harmonix::Dsp::Parameters::TParameter::operator -=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 130 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator -=(const T & InValue)
```

Границы Ctags · строки 130–134

```
132 Вызывает Set(Get() - InValue)
133 Возвращает *this
```

<a id="sym-656825"></a>

## Harmonix::Dsp::Parameters::TParameter::operator *=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 136 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator *=(const T & InValue)
```

Границы Ctags · строки 136–140

```
138 Вызывает Set(Get() * InValue)
139 Возвращает *this
```

<a id="sym-656826"></a>

## Harmonix::Dsp::Parameters::TParameter::operator /=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 142 · function

```
TParameter & Harmonix::Dsp::Parameters::TParameter::operator /=(const T & InValue)
```

Границы Ctags · строки 142–146

```
144 Вызывает Set(Get() / InValue)
145 Возвращает *this
```

<a id="sym-656827"></a>

## Harmonix::Dsp::Parameters::TParameter::operator T

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 148 · function

```
Harmonix::Dsp::Parameters::TParameter::operator T() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает Get()
```

<a id="sym-656828"></a>

## Harmonix::Dsp::Parameters::TParameter::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 153 · function

```
bool Harmonix::Dsp::Parameters::TParameter::operator ==(const T & InValue) const
```

AST · строки 153–156

```
155 Возвращает Get() == InValue
```

<a id="sym-656829"></a>

## Harmonix::Dsp::Parameters::FBoolParameter::FBoolParameter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Parameters/Parameter.h, строка 166 · function

```
Harmonix::Dsp::Parameters::FBoolParameter::FBoolParameter(const bool Default)
```

AST · строки 166–167

```
166 Инициализирует — : TParameter(false, true, Default, true)
167 Пустое тело функции.
```

<a id="sym-656830"></a>

## FPitchShifterName::FPitchShifterName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 16 · function

```
FPitchShifterName::FPitchShifterName(const FName & InName)
```

AST · строки 16–16

```
16 Инициализирует — : Name(InName)
16 Пустое тело функции.
```

<a id="sym-656831"></a>

## FPitchShifterName::FPitchShifterName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 17 · function

```
FPitchShifterName::FPitchShifterName()
```

AST · строки 17–17

```
17 Инициализирует — : Name(NAME_None)
17 Пустое тело функции.
```

<a id="sym-656832"></a>

## FPitchShifterName::operator FName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 22 · function

```
FPitchShifterName::operator FName() const
```

Границы Ctags · строки 22–22

```
22 Возвращает Name
```

<a id="sym-656833"></a>

## FPitchShifterName::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 23 · function

```
FPitchShifterName & FPitchShifterName::operator =(const FName & InName)
```

Границы Ctags · строки 23–27

```
25 Записывает в Name значение InName
26 Возвращает *this
```

<a id="sym-656834"></a>

## FPitchShifterName::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 29 · function

```
bool FPitchShifterName::operator ==(const FName & InName) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InName.

AST · строки 29–29

```
29 Возвращает Name == InName
```

<a id="sym-656835"></a>

## FPitchShifterName::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/PitchShifterName.h, строка 30 · function

```
bool FPitchShifterName::operator !=(const FName & InName) const
```

Результат определяет оператор != для левого операнда Name и правого операнда InName.

AST · строки 30–30

```
30 Возвращает Name != InName
```

<a id="sym-656836"></a>

## FRamper::FRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 23 · function

```
FRamper::FRamper(float InNumRampCallsPerSecond=1.0f)
```

AST · строки 23–32

```
24 Инициализирует — : Current(0.0f) , NumRampCallsPerSecond(InNumRampCallsPerSecond) , Callback(nullptr)
28 Записывает в IsSettingTarget значение false
29 Вызывает SetRampTimeMs(NumRampCallsPerSecond, 1000.0f, ERamperMode::Linear)
30 Вызывает SetTarget(0.0f)
31 Вызывает SnapToTarget()
```

<a id="sym-656837"></a>

## FRamper::SetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 34 · function

```
void FRamper::SetRampTimeMs(float InNumRampCallsPerSecond,float InRampTimeMs,ERamperMode InMode)
```

AST · строки 34–40

```
36 Записывает в NumRampCallsPerSecond значение InNumRampCallsPerSecond
37 Записывает в Mode значение InMode
39 Записывает в NormalIncrement значение 1000.0f / (NumRampCallsPerSecond * InRampTimeMs)
```

<a id="sym-656838"></a>

## FRamper::GetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 42 · function

```
float FRamper::GetRampTimeMs() const
```

AST · строки 42–45

```
44 Возвращает 1000.0f / (NormalIncrement * NumRampCallsPerSecond)
```

<a id="sym-656839"></a>

## FRamper::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 47 · function

```
void FRamper::SetTarget(Type InTarget,FCallback InCallback=nullptr,void * InData=nullptr)
```

AST · строки 47–64

```
49 Выбор ветви — switch (Mode)
51   Ветка ERamperMode::Linear
52     Вызывает SetTargetLinear(InTarget, InCallback, InData)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ERamperMode::Log
55     Вызывает SetTargetLog(InTarget, InCallback, InData)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка ERamperMode::Exp
58     Вызывает SetTargetExponential(InTarget, InCallback, InData)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка default
61     Вызывает checkNoEntry()
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-656840"></a>

## FRamper::SnapTo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 66 · function

```
void FRamper::SnapTo(Type InValue)
```

AST · строки 66–70

```
68 Вызывает SetTarget(InValue)
69 Вызывает SnapToTarget()
```

<a id="sym-656841"></a>

## FRamper::GetCurrent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 72 · function

```
Type FRamper::GetCurrent() const
```

AST · строки 72–72

```
72 Возвращает Current
```

<a id="sym-656842"></a>

## FRamper::GetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 73 · function

```
Type FRamper::GetTarget() const
```

AST · строки 73–73

```
73 Возвращает Target
```

<a id="sym-656843"></a>

## FRamper::Ramp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 75 · function

```
void FRamper::Ramp()
```

AST · строки 75–91

```
77 Выбор ветви — switch (Mode)
79   Ветка ERamperMode::Linear
80     Вызывает LinearRamp()
81     Выходит из ближайшего цикла или switch — break;
82   Ветка ERamperMode::Log
83     Вызывает LogRamp()
84     Выходит из ближайшего цикла или switch — break;
85   Ветка ERamperMode::Exp
86     Вызывает ExponentialRamp()
87     Выходит из ближайшего цикла или switch — break;
88   Ветка default
89     Вызывает checkNoEntry()
```

<a id="sym-656844"></a>

## FRamper::SnapToTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 93 · function

```
void FRamper::SnapToTarget()
```

AST · строки 93–116

```
95 Если (IsSettingTarget)
97   Завершает вызов без значения
101 Записывает в Current значение Target
104 Записывает в Increment значение 0.0f
107 Записывает в Multiplier значение 1.0f
109 Если (Callback != nullptr)
111   Вызывает (*Callback)(Data)
114 Записывает в Callback значение nullptr
115 Записывает в Data значение nullptr
```

<a id="sym-656845"></a>

## FRamper::SetTargetLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 120 · function

```
void FRamper::SetTargetLinear(Type InTarget,FCallback InCallback,void * InData)
```

AST · строки 120–137

```
122 Объявляет — Type DeltaTarget = Target - Current;
125 Записывает в IsSettingTarget значение true
126 Записывает в Increment значение DeltaTarget * NormalIncrement
127 Записывает в Target значение InTarget
128 Записывает в IsSettingTarget значение false
131 Записывает в Callback значение InCallback
132 Записывает в Data значение InData
134 Вызывает check( (DeltaTarget == 0.0f && Increment == 0.0f) || (DeltaTarget < 0.0f && Increment < 0.0f) || (DeltaTarget > 0.0f && Increment > 0.0f))
```

<a id="sym-656846"></a>

## FRamper::LinearRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 139 · function

```
void FRamper::LinearRamp()
```

AST · строки 139–180

```
141 Если (Current == Target)
143   Завершает вызов без значения
146 Объявляет — Type DeltaTarget = Target - Current;
148 Если (DeltaTarget < 0.0f)
151   Если (Increment <= DeltaTarget)
153     Вызывает SnapToTarget()
154     Завершает вызов без значения
157 Иначе
160   Если (DeltaTarget <= Increment)
162     Вызывает SnapToTarget()
163     Завершает вызов без значения
170 Если (!IsSettingTarget && Increment == 0.0f)
172   Вызывает SnapToTarget()
175 Обновляет Current операцией += с Increment
176 Если (Current == Target)
178   Вызывает SnapToTarget()
```

<a id="sym-656847"></a>

## FRamper::SetTargetLog

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 182 · function

```
void FRamper::SetTargetLog(Type InTarget,FCallback InCallback,void * InData)
```

AST · строки 182–203

```
184 Вызывает check(Current != 0.0f)
185 Вызывает check(InTarget != 0.0f)
186 Вызывает check((0.0f < Current && 0.0f < InTarget) || (Current < 0.0f && InTarget < 0.0f))
189 Записывает в IsSettingTarget значение true
190 Объявляет — Type Ratio = FMath::Log2(Target / Current);
191 Объявляет — float RampTimeMs = GetRampTimeMs();
192 Объявляет — float RampCallsPerMs = NumRampCallsPerSecond / 1000.0f;
193 Объявляет — float NumCalls = RampTimeMs * RampCallsPerMs;
194 Записывает в Multiplier значение FMath::Pow(2.0f, Ratio / NumCalls)
195 Записывает в Target значение InTarget
196 Записывает в IsSettingTarget значение false
199 Записывает в Callback значение InCallback
200 Записывает в Data значение InData
202 Вызывает check(Multiplier > 0.0f)
```

<a id="sym-656848"></a>

## FRamper::LogRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 205 · function

```
void FRamper::LogRamp()
```

AST · строки 205–246

```
207 Если (Current == Target)
209   Завершает вызов без значения
212 Объявляет — bool bRampingUp = 1.0f < Multiplier && 0.0f < Current;
214 Объявляет — float NextValue = Current * Multiplier;
216 Если (bRampingUp)
218   Если (Target < NextValue)
220     Вызывает SnapToTarget()
221     Завершает вызов без значения
224 Иначе
226   Если (Target > NextValue)
228     Вызывает SnapToTarget()
229     Завершает вызов без значения
236 Если (!IsSettingTarget && Multiplier == 1.0f)
238   Вызывает SnapToTarget()
241 Записывает в Current значение NextValue
242 Если (Current == Target)
244   Вызывает SnapToTarget()
```

<a id="sym-656849"></a>

## FRamper::SetTargetExponential

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 248 · function

```
void FRamper::SetTargetExponential(float InTarget,FCallback InCallback=nullptr,void * InData=nullptr)
```

AST · строки 248–273

```
251 Если (Current == 0.0f)
254   Записывает в Current значение 0.001f
257 Если (InTarget == 0.0f)
259   Записывает в InTarget значение 0.001f
262 Объявляет — float LogMultiplier = 1.0f + (FMath::Loge(InTarget) - FMath::Loge(Current)) * (NormalIncrement);
265 Записывает в IsSettingTarget значение true
266 Записывает в Multiplier значение LogMultiplier
267 Записывает в Target значение InTarget
268 Записывает в IsSettingTarget значение false
271 Записывает в Callback значение InCallback
272 Записывает в Data значение InData
```

<a id="sym-656850"></a>

## FRamper::ExponentialRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 275 · function

```
void FRamper::ExponentialRamp()
```

AST · строки 275–318

```
277 Если (Current == Target)
279   Завершает вызов без значения
282 Если (Current <= 0.0f)
284   Записывает в Current значение 0.001f
287 Объявляет — bool bRampingUp = 1.0f < Multiplier;
289 Объявляет — float NextValue = Current * Multiplier;
291 Если (bRampingUp)
293   Если (Target < NextValue)
295     Вызывает SnapToTarget()
296     Завершает вызов без значения
299 Иначе
301   Если (NextValue < Target)
303     Вызывает SnapToTarget()
304     Завершает вызов без значения
308 Если (!IsSettingTarget && Multiplier == 1.0f)
310   Вызывает SnapToTarget()
313 Записывает в Current значение NextValue
314 Если (Current == Target)
316   Вызывает SnapToTarget()
```

<a id="sym-656851"></a>

## TRamper::TRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 349 · function

```
TRamper::TRamper(float InNumRampCallsPerSecond=1.0f)
```

AST · строки 349–357

```
350 Инициализирует — : ProgressPct(1.0f) , NumRampCallsPerSecond(InNumRampCallsPerSecond) , IsSettingTarget(false) , Callback(nullptr)
355 Вызывает InitData()
356 Вызывает SetRampTimeMs(NumRampCallsPerSecond, 1000.0f)
```

<a id="sym-656852"></a>

## TRamper::SetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 359 · function

```
void TRamper::SetRampTimeMs(float InRampTimeMs)
```

AST · строки 359–369

```
361 Если (InRampTimeMs == 0.0f)
363   Записывает в NormalIncrement значение 1.0f
364   Завершает вызов без значения
368 Записывает в NormalIncrement значение 1000.0f / (NumRampCallsPerSecond * InRampTimeMs)
```

<a id="sym-656853"></a>

## TRamper::SetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 371 · function

```
void TRamper::SetRampTimeMs(float InNumRampCallsPerSecond,float InRampTimeMs)
```

AST · строки 371–375

```
373 Записывает в NumRampCallsPerSecond значение InNumRampCallsPerSecond
374 Вызывает SetRampTimeMs(InRampTimeMs)
```

<a id="sym-656854"></a>

## TRamper::GetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 377 · function

```
float TRamper::GetRampTimeMs() const
```

AST · строки 377–385

```
379 Если (NormalIncrement >= 1.0f)
381   Возвращает 0.0f
384 Возвращает 1000.0f / (NormalIncrement * NumRampCallsPerSecond)
```

<a id="sym-656855"></a>

## TRamper::GetCurrent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 387 · function

```
const T & TRamper::GetCurrent() const
```

Границы Ctags · строки 387–387

```
387 Возвращает CurrentValue
```

<a id="sym-656856"></a>

## TRamper::GetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 388 · function

```
const T & TRamper::GetTarget() const
```

Границы Ctags · строки 388–388

```
388 Возвращает TargetValue
```

<a id="sym-656857"></a>

## TRamper::operator T

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 390 · function

```
TRamper::operator T() const
```

Границы Ctags · строки 390–390

```
390 Возвращает CurrentValue
```

<a id="sym-656858"></a>

## TRamper::IsAtTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 392 · function

```
bool TRamper::IsAtTarget() const
```

Результат определяет оператор == для левого операнда ProgressPct и правого операнда 1.0f.

AST · строки 392–395

```
394 Возвращает ProgressPct == 1.0f
```

<a id="sym-656859"></a>

## TRamper::GetProgressPct

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 397 · function

```
float TRamper::GetProgressPct() const
```

AST · строки 397–400

```
399 Возвращает ProgressPct
```

<a id="sym-656860"></a>

## TRamper::SnapToTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 402 · function

```
void TRamper::SnapToTarget()
```

AST · строки 402–424

```
404 Если (IsSettingTarget)
406   Завершает вызов без значения
409 Записывает в CurrentValue значение TargetValue
412 Объявляет — FRamper::FCallback CacheCallback = Callback;
413 Объявляет — void* CacheData = Data;
415 Записывает в ProgressPct значение 1.0f
417 Если (CacheCallback)
419   Вызывает (*CacheCallback)(Data)
422 Записывает в Callback значение nullptr
423 Записывает в Data значение nullptr
```

<a id="sym-656861"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 428 · function

```
void TRamper::InitData()
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-656862"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 447 · function

```
void TRamper::InitData()
```

AST · строки 447–447

```
447 Записывает в CurrentValue значение 0.0f
447 Записывает в TargetValue значение 0.0f
447 Записывает в Increment значение 0.0f
```

<a id="sym-656863"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 449 · function

```
void TRamper::InitData()
```

AST · строки 449–449

```
449 Записывает в CurrentValue значение 0
449 Записывает в TargetValue значение 0
449 Записывает в Increment значение 0
```

<a id="sym-656864"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 451 · function

```
void TRamper::InitData()
```

AST · строки 451–451

```
451 Записывает в CurrentValue значение 0
451 Записывает в TargetValue значение 0
451 Записывает в Increment значение 0
```

<a id="sym-656865"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 453 · function

```
void TRamper::InitData()
```

AST · строки 453–453

```
453 Записывает в CurrentValue значение 0
453 Записывает в TargetValue значение 0
453 Записывает в Increment значение 0
```

<a id="sym-656866"></a>

## TRamper::InitData

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 455 · function

```
void TRamper::InitData()
```

AST · строки 455–455

```
455 Записывает в CurrentValue значение 0
455 Записывает в TargetValue значение 0
455 Записывает в Increment значение 0
```

<a id="sym-656867"></a>

## TLinearRamper::TLinearRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 462 · function

```
TLinearRamper::TLinearRamper(float InNumRampCallsPerSecond=1.0f)
```

AST · строки 462–464

```
463 Инициализирует — : TRamper<T>(InNumRampCallsPerSecond)
464 Пустое тело функции.
```

<a id="sym-656868"></a>

## TLinearRamper::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 466 · function

```
void TLinearRamper::SetTarget(T InTarget,FRamper::FCallback InCallback=nullptr,void * InData=nullptr)
```

AST · строки 466–486

```
473 Объявляет — T DeltaTarget = InTarget + (this->CurrentValue * (-1));
474 Объявляет — T NewIncrement = DeltaTarget * (this->NormalIncrement);
477 Записывает в this->IsSettingTarget значение true
478 Записывает в this->Increment значение NewIncrement
479 Записывает в this->TargetValue значение InTarget
480 Записывает в this->ProgressPct значение 0.0f
481 Записывает в this->IsSettingTarget значение false
484 Записывает в this->Callback значение InCallback
485 Записывает в this->Data значение InData
```

<a id="sym-656869"></a>

## TLinearRamper::Ramp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 488 · function

```
bool TLinearRamper::Ramp()
```

AST · строки 488–504

```
490 Если (this->ProgressPct == 1.0f)
492   Возвращает false
495 Записывает в this->ProgressPct значение this->ProgressPct + this->NormalIncrement
496 Записывает в this->CurrentValue значение this->CurrentValue + this->Increment
498 Если (this->ProgressPct >= 1.0f)
500   Вызывает this->SnapToTarget()
503 Возвращает true
```

<a id="sym-656870"></a>

## TLinearRamper::SnapTo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 506 · function

```
void TLinearRamper::SnapTo(const T & InValue)
```

AST · строки 506–510

```
508 Вызывает this->SetTarget(InValue)
509 Вызывает this->SnapToTarget()
```

<a id="sym-656871"></a>

## TLinearRamper::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 512 · function

```
TLinearRamper<T> & TLinearRamper::operator =(const T InValue)
```

Границы Ctags · строки 512–516

```
514 Вызывает SetTarget(InValue)
515 Возвращает *this
```

<a id="sym-656872"></a>

## TLinearCircularRamper::TLinearCircularRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 523 · function

```
TLinearCircularRamper::TLinearCircularRamper(T InMin,T InMax,float InNumRampCallsPerSecond=1.0f)
```

AST · строки 523–528

```
524 Инициализирует — : TRamper<T>(InNumRampCallsPerSecond)
526 Записывает в Min значение InMin
527 Записывает в Max значение InMax
```

<a id="sym-656873"></a>

## TLinearCircularRamper::SetMinMax

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 530 · function

```
void TLinearCircularRamper::SetMinMax(T InMin,T InMax,bool bCircular)
```

AST · строки 530–535

```
532 Записывает в Min значение InMin
533 Записывает в Max значение InMax
534 Вызывает this->SnapTo(this->CurrentValue, bCircular)
```

<a id="sym-656874"></a>

## TLinearCircularRamper::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 537 · function

```
void TLinearCircularRamper::SetTarget(T InTarget,bool bCircular,FRamper::FCallback InCallback=nullptr,void * InData=nullptr)
```

AST · строки 537–596

```
539 Если (InTarget == this->TargetValue)
541   Завершает вызов без значения
544 Объявляет — T DeltaTarget;
545 Если (bCircular)
547   Цикл с условием — while (InTarget > Max)
549     Обновляет InTarget операцией -= с (Max - Min)
551   Цикл с условием — while (InTarget < Min)
553     Обновляет InTarget операцией += с (Max - Min)
555   Если (InTarget == this->TargetValue)
557     Завершает вызов без значения
559   Объявляет — T Forward;
560   Объявляет — T Backward;
561   Если (InTarget > this->CurrentValue)
563     Записывает в Forward значение InTarget - this->CurrentValue
564     Записывает в Backward значение (this->CurrentValue - Min) + (Max - this->TargetValue)
566   Иначе
568     Записывает в Forward значение (InTarget - Min) + (Max - this->CurrentValue)
569     Записывает в Backward значение this->CurrentValue - InTarget
572   Записывает в DeltaTarget значение (Backward < Forward) ? -Backward : Forward
574 Иначе
576   Записывает в InTarget значение FMath::Clamp(InTarget, Min, Max)
577   Если (InTarget == this->TargetValue)
579     Завершает вызов без значения
581   Записывает в DeltaTarget значение InTarget + (this->CurrentValue * (-1))
584 Объявляет — T NewIncrement = DeltaTarget * this->NormalIncrement;
587 Записывает в this->IsSettingTarget значение true
588 Записывает в this->Increment значение NewIncrement
589 Записывает в this->TargetValue значение InTarget
590 Записывает в this->ProgressPct значение 0.0f
591 Записывает в this->IsSettingTarget значение false
594 Записывает в this->Callback значение InCallback
595 Записывает в this->Data значение InData
```

<a id="sym-656875"></a>

## TLinearCircularRamper::Ramp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 598 · function

```
bool TLinearCircularRamper::Ramp()
```

AST · строки 598–624

```
600 Если (this->ProgressPct == 1.0f)
602   Возвращает false
605 Записывает в this->ProgressPct значение this->ProgressPct + this->NormalIncrement
606 Записывает в this->CurrentValue значение this->CurrentValue + this->Increment
608 Если (this->CurrentValue < Min)
610   Обновляет this->CurrentValue операцией += с (Max - Min)
613 Если (this->CurrentValue >= Max)
615   Записывает в this->CurrentValue значение Min + (this->CurrentValue - Max)
618 Если (this->ProgressPct >= 1.0f)
620   Вызывает this->SnapToTarget()
623 Возвращает true
```

<a id="sym-656876"></a>

## TLinearCircularRamper::SnapTo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 626 · function

```
void TLinearCircularRamper::SnapTo(T InValue,bool Circular)
```

AST · строки 626–646

```
628 Если (Circular)
630   Цикл с условием — while (InValue > Max)
632     Обновляет InValue операцией -= с (Max - Min)
634   Цикл с условием — while (InValue < Min)
636     Обновляет InValue операцией += с (Max - Min)
639 Иначе
641   Записывает в InValue значение FMath::Clamp(InValue, Min, Max)
644 Записывает в this->TargetValue значение InValue
645 Вызывает this->SnapToTarget()
```

<a id="sym-656877"></a>

## TLinearCircularRamper::GetMin

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 648 · function

```
T TLinearCircularRamper::GetMin() const
```

AST · строки 648–648

```
648 Возвращает Min
```

<a id="sym-656878"></a>

## TLinearCircularRamper::GetMax

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 649 · function

```
T TLinearCircularRamper::GetMax() const
```

AST · строки 649–649

```
649 Возвращает Max
```

<a id="sym-656879"></a>

## TTimeBasedRamper::TTimeBasedRamper

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 661 · function

```
TTimeBasedRamper::TTimeBasedRamper()
```

AST · строки 661–667

```
662 Инициализирует — : Callback(nullptr)
664 Записывает в ProgressPct значение 1.0f
665 Записывает в IsSettingTarget значение false
666 Вызывает SetRampTimeMs(1000.0f)
```

<a id="sym-656880"></a>

## TTimeBasedRamper::SetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 669 · function

```
void TTimeBasedRamper::SetRampTimeMs(float InRampTimeMs)
```

AST · строки 669–677

```
671 Если (InRampTimeMs == 0.0f)
673   Вызывает SnapToTarget()
674   Завершает вызов без значения
676 Записывает в DurationMs значение InRampTimeMs
```

<a id="sym-656881"></a>

## TTimeBasedRamper::GetRampTimeMs

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 679 · function

```
float TTimeBasedRamper::GetRampTimeMs() const
```

AST · строки 679–682

```
681 Возвращает DurationMs
```

<a id="sym-656882"></a>

## TTimeBasedRamper::SetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 684 · function

```
void TTimeBasedRamper::SetTarget(T InTarget,FRamper::FCallback InCallback=nullptr,void * InData=nullptr)
```

Передаёт управление SetTragetLinear с аргументами InTarget, InCallback, InData. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает SetTragetLinear(InTarget, InCallback, InData)
```

<a id="sym-656883"></a>

## TTimeBasedRamper::SnapTo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 689 · function

```
void TTimeBasedRamper::SnapTo(T InValue)
```

AST · строки 689–693

```
691 Вызывает SetTarget(InValue)
692 Вызывает SnapToTarget()
```

<a id="sym-656884"></a>

## TTimeBasedRamper::GetCurrent

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 695 · function

```
const T & TTimeBasedRamper::GetCurrent() const
```

Границы Ctags · строки 695–695

```
695 Возвращает CurrentValue
```

<a id="sym-656885"></a>

## TTimeBasedRamper::GetTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 696 · function

```
const T & TTimeBasedRamper::GetTarget() const
```

Границы Ctags · строки 696–696

```
696 Возвращает TargetValue
```

<a id="sym-656886"></a>

## TTimeBasedRamper::Ramp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 698 · function

```
bool TTimeBasedRamper::Ramp(float InMs)
```

Возвращает результат LinearRamp с аргументами InMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает LinearRamp(InMs)
```

<a id="sym-656887"></a>

## TTimeBasedRamper::IsAtTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 703 · function

```
bool TTimeBasedRamper::IsAtTarget() const
```

Результат определяет оператор == для левого операнда ProgressPct и правого операнда 1.0f.

AST · строки 703–706

```
705 Возвращает ProgressPct == 1.0f
```

<a id="sym-656888"></a>

## TTimeBasedRamper::GetProgressPct

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 708 · function

```
float TTimeBasedRamper::GetProgressPct() const
```

AST · строки 708–711

```
710 Возвращает ProgressPct
```

<a id="sym-656889"></a>

## TTimeBasedRamper::SnapToTarget

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 713 · function

```
void TTimeBasedRamper::SnapToTarget()
```

AST · строки 713–734

```
715 Если (IsSettingTarget)
717   Завершает вызов без значения
720 Записывает в CurrentValue значение TargetValue
722 Объявляет — FRamper::FCallback CacheCallback = Callback;
723 Объявляет — void* CacheData = Data;
725 Записывает в ProgressPct значение 1.0f
727 Если (CacheCallback != nullptr)
729   Вызывает (*CacheCallback)(CacheData)
732 Записывает в Callback значение nullptr
733 Записывает в Data значение nullptr
```

<a id="sym-656890"></a>

## TTimeBasedRamper::SetTargetLinear

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 737 · function

```
void TTimeBasedRamper::SetTargetLinear(T InTarget,FRamper::FCallback InCallback,void * InData)
```

AST · строки 737–751

```
741 Записывает в IsSettingTarget значение true
742 Записывает в StartValue значение CurrentValue
743 Записывает в TargetValue значение InTarget
744 Записывает в ProgressPct значение 0.0f
745 Записывает в PassedMs значение 0.0f
746 Записывает в IsSettingTarget значение false
749 Записывает в Callback значение InCallback
750 Записывает в Data значение InData
```

<a id="sym-656891"></a>

## TTimeBasedRamper::LinearRamp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Ramper.h, строка 753 · function

```
bool TTimeBasedRamper::LinearRamp(float InMs)
```

AST · строки 753–773

```
755 Если (ProgressPct == 1.0f)
757   Возвращает false
760 Обновляет PassedMs операцией += с InMs
761 Записывает в ProgressPct значение PassedMs / DurationMs
763 Если (ProgressPct >= 1.0f)
765   Вызывает SnapToTarget()
766   Записывает в ProgressPct значение 1.0f
768 Иначе
770   Записывает в CurrentValue значение StartValue + ((TargetValue - StartValue) * ProgressPct)
772 Возвращает true
```

<a id="sym-656892"></a>

## FStreamingChannelParams::FStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 27 · function

```
FStreamingChannelParams::FStreamingChannelParams()
```

AST · строки 27–30

```
28 Инициализирует — : StreamIndex(-1) , Gain(1.0f)
30 Пустое тело функции.
```

<a id="sym-656893"></a>

## FStreamingChannelParams::FStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 31 · function

```
FStreamingChannelParams::FStreamingChannelParams(int32 InIndex,float InGain,float InPan)
```

AST · строки 31–35

```
32 Инициализирует — : StreamIndex(InIndex) , Gain(InGain) , Pan(InPan)
35 Пустое тело функции.
```

<a id="sym-656894"></a>

## FStreamingChannelParams::FStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 36 · function

```
FStreamingChannelParams::FStreamingChannelParams(int32 InIndex,float InGain,ESpeakerChannelAssignment ChannelAssignment)
```

AST · строки 36–40

```
37 Инициализирует — : StreamIndex(InIndex) , Gain(InGain) , Pan(ChannelAssignment)
40 Пустое тело функции.
```

<a id="sym-656895"></a>

## FStreamingChannelParams::FStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 41 · function

```
FStreamingChannelParams::FStreamingChannelParams(int32 InIndex,float InGain,float InPan,float InEdgeProximity)
```

AST · строки 41–45

```
42 Инициализирует — : StreamIndex(InIndex) , Gain(InGain) , Pan(InPan, InEdgeProximity)
45 Пустое тело функции.
```

<a id="sym-656896"></a>

## FStreamingTrackParams::FStreamingTrackParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 64 · function

```
FStreamingTrackParams::FStreamingTrackParams()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Reset()
```

<a id="sym-656897"></a>

## FStreamingTrackParams::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/StandardStream.h, строка 69 · function

```
void FStreamingTrackParams::Reset()
```

AST · строки 69–82

```
71 Записывает в Pan значение 0.0f
72 Записывает в SlipSpeed значение 1.0f
73 Записывает в Slipped значение false
74 Записывает в CurrentSlipOffsetMs значение 0.0f
75 Записывает в PushSlipOffset значение 0.0f
76 Записывает в ChannelReadOffset значение 0
77 Записывает в Gain значение 1.0f
78 Записывает в GainRampMs значение 10.0f
79 Записывает в Muted значение false
80 Вызывает ChannelParams.Reset()
```

<a id="sym-656898"></a>

## FStreamingChannelParamsArray::FStreamingChannelParamsArray

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 21 · function

```
FStreamingChannelParamsArray::FStreamingChannelParamsArray()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-656899"></a>

## FStreamingChannelParamsArray::FStreamingChannelParamsArray

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 22 · function

```
FStreamingChannelParamsArray::FStreamingChannelParamsArray(const TArray<FStreamingChannelParams> & InChannelParams)
```

AST · строки 22–25

```
23 Инициализирует — : ChannelParams(InChannelParams)
24 Пустое тело функции.
```

<a id="sym-656900"></a>

## FStreamingChannelParamsArray::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 27 · function

```
FStreamingChannelParams & FStreamingChannelParamsArray::operator [](int32 Index)
```

Возвращает результат индексирования ChannelParams значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelParams.

Границы Ctags · строки 27–27

```
27 Возвращает ChannelParams[Index]
```

<a id="sym-656901"></a>

## FStreamingChannelParamsArray::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 28 · function

```
const FStreamingChannelParams & FStreamingChannelParamsArray::operator [](int32 Index) const
```

Возвращает результат индексирования ChannelParams значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelParams.

Границы Ctags · строки 28–28

```
28 Возвращает ChannelParams[Index]
```

<a id="sym-656902"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 53 · prototype

```
UE_API FTrackChannelInfo::FTrackChannelInfo()
```

[Разбор связанной реализации](symbols-0656.md#sym-655765)

<a id="sym-656903"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 54 · prototype

```
UE_API FTrackChannelInfo::FTrackChannelInfo(int32 InRealIndex)
```

[Разбор связанной реализации](symbols-0656.md#sym-655766)

<a id="sym-656904"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 55 · prototype

```
UE_API FTrackChannelInfo::FTrackChannelInfo(FTrackChannelInfo && Other)
```

[Разбор связанной реализации](symbols-0656.md#sym-655767)

<a id="sym-656905"></a>

## FTrackChannelInfo::FTrackChannelInfo

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 56 · prototype

```
UE_API FTrackChannelInfo::FTrackChannelInfo(const FTrackChannelInfo & Other)
```

[Разбор связанной реализации](symbols-0656.md#sym-655768)

<a id="sym-656906"></a>

## FTrackChannelInfo::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 58 · function

```
FTrackChannelInfo & FTrackChannelInfo::operator =(const FTrackChannelInfo & Other)
```

Границы Ctags · строки 58–66

```
60 Записывает в RealTrackIndex значение Other.RealTrackIndex
61 Записывает в Name значение Other.Name
62 Записывает в Routing значение Other.Routing
63 Записывает в Channels значение Other.Channels
64 Записывает в PresetChannels значение Other.PresetChannels
65 Возвращает *this
```

<a id="sym-656907"></a>

## FTrackChannelInfo::GetNumChannels

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 68 · prototype

```
UE_API int32 FTrackChannelInfo::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0656.md#sym-655769)

<a id="sym-656908"></a>

## FTrackChannelInfo::GetStreamChannelIndex

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 69 · prototype

```
UE_API int32 FTrackChannelInfo::GetStreamChannelIndex(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655770)

<a id="sym-656909"></a>

## FTrackChannelInfo::GetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 70 · prototype

```
UE_API bool FTrackChannelInfo::GetStreamIndexesPan(int32 StreamIndex,FPannerDetails & OutPan) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655771)

<a id="sym-656910"></a>

## FTrackChannelInfo::GetStreamIndexesGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 71 · prototype

```
UE_API bool FTrackChannelInfo::GetStreamIndexesGain(int32 StreamIndex,float & OutGain) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655772)

<a id="sym-656911"></a>

## FTrackChannelInfo::GetStreamIndexesPresetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 72 · prototype

```
UE_API bool FTrackChannelInfo::GetStreamIndexesPresetGain(FName PresetName,int32 StreamIndex,float & OutGain,bool DefaultIfNotFound=true) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655773)

<a id="sym-656912"></a>

## FTrackChannelInfo::SetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 73 · prototype

```
UE_API bool FTrackChannelInfo::SetStreamIndexesPan(int32 StreamIndex,float Pan)
```

[Разбор связанной реализации](symbols-0656.md#sym-655774)

<a id="sym-656913"></a>

## FTrackChannelInfo::SetStreamIndexesPan

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 74 · prototype

```
UE_API bool FTrackChannelInfo::SetStreamIndexesPan(int32 StreamIndex,const FPannerDetails & InPan)
```

[Разбор связанной реализации](symbols-0656.md#sym-655775)

<a id="sym-656914"></a>

## FTrackChannelInfo::SetStreamIndexesGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 75 · prototype

```
UE_API bool FTrackChannelInfo::SetStreamIndexesGain(int32 StreamIndex,float InGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655776)

<a id="sym-656915"></a>

## FTrackChannelInfo::SetStreamIndexesPresetGain

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 76 · prototype

```
UE_API bool FTrackChannelInfo::SetStreamIndexesPresetGain(FName presetName,int32 StreamIndex,float InGain)
```

[Разбор связанной реализации](symbols-0656.md#sym-655777)

<a id="sym-656916"></a>

## FTrackChannelInfo::FindStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 80 · prototype

```
UE_API const FStreamingChannelParams * FTrackChannelInfo::FindStreamingChannelParams(int32 StreamIndex) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655778)

<a id="sym-656917"></a>

## FTrackChannelInfo::FindStreamingChannelParams

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/Streaming/TrackChannelInfo.h, строка 81 · prototype

```
UE_API FStreamingChannelParams * FTrackChannelInfo::FindStreamingChannelParams(int32 StreamIndex)
```

[Разбор связанной реализации](symbols-0656.md#sym-655779)

<a id="sym-656918"></a>

## IStretcherAndPitchShifter::IStretcherAndPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 43 · function

```
IStretcherAndPitchShifter::IStretcherAndPitchShifter(FName InFactoryName)
```

AST · строки 43–43

```
43 Инициализирует — : MyFactoryName(InFactoryName)
43 Пустое тело функции.
```

<a id="sym-656919"></a>

## IStretcherAndPitchShifter::~IStretcherAndPitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IStretcherAndPitchShifter::~IStretcherAndPitchShifter()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-656920"></a>

## IStretcherAndPitchShifter::GetFactoryName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 49 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName IStretcherAndPitchShifter::GetFactoryName() const
```

AST · строки 49–49

```
49 Возвращает MyFactoryName
```

<a id="sym-656921"></a>

## IStretcherAndPitchShifter::UpdateOptions

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 51 · function

```
void IStretcherAndPitchShifter::UpdateOptions(const TMap<FName,FTypedParameter> & Options)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-656922"></a>

## IStretcherAndPitchShifter::GetInputFramesNeeded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 53 · prototype

```
int32 IStretcherAndPitchShifter::GetInputFramesNeeded(int32 NumOutFramesNeeded,float PitchShift,float SpeedShift)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656923"></a>

## IStretcherAndPitchShifter::HandlesSpeedCorrection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 54 · function

```
bool IStretcherAndPitchShifter::HandlesSpeedCorrection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-656924"></a>

## IStretcherAndPitchShifter::SetSampleRateAndReset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 55 · function

```
void IStretcherAndPitchShifter::SetSampleRateAndReset(float InSampleRate)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-656925"></a>

## IStretcherAndPitchShifter::GetLatencySamples

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 56 · function

```
int32 IStretcherAndPitchShifter::GetLatencySamples() const
```

AST · строки 56–56

```
56 Возвращает 0
```

<a id="sym-656926"></a>

## IStretcherAndPitchShifter::HasCurrentSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 57 · function

```
bool IStretcherAndPitchShifter::HasCurrentSampleFrame() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-656927"></a>

## IStretcherAndPitchShifter::GetCurrentSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 58 · function

```
int32 IStretcherAndPitchShifter::GetCurrentSampleFrame() const
```

AST · строки 58–58

```
58 Возвращает 0
```

<a id="sym-656928"></a>

## IStretcherAndPitchShifter::SetSampleSourceReset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 61 · function

```
void IStretcherAndPitchShifter::SetSampleSourceReset(const TSharedRef<const FSoundWaveData> InSoundWaveData,TSharedPtr<IAudioDataRenderer,ESPMode::ThreadSafe> InAudioRenderer,const FTimeStretchConfig * ShifterSettings)
```

AST · строки 61–68

```
63 Записывает в MySoundWaveData значение InSoundWaveData
65 Записывает в MyAudioRenderer значение InAudioRenderer
67 Вызывает SetupAndResetImpl(ShifterSettings)
```

<a id="sym-656929"></a>

## IStretcherAndPitchShifter::SetSampleSourceReset

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 71 · function

```
void IStretcherAndPitchShifter::SetSampleSourceReset(TSharedPtr<FSoundWaveProxy> InSoundWave,TSharedPtr<IAudioDataRenderer,ESPMode::ThreadSafe> InAudioRenderer,const FTimeStretchConfig * ShifterSettings)
```

AST · строки 71–84

```
73 Если (InSoundWave.IsValid())
75   Вызывает SetSampleSourceReset(InSoundWave->GetSoundWaveDataRef(), InAudioRenderer, ShifterSettings)
77   Завершает вызов без значения
80 Вызывает MySoundWaveData.Reset()
81 Записывает в MyAudioRenderer значение InAudioRenderer
83 Вызывает SetupAndResetImpl(ShifterSettings)
```

<a id="sym-656930"></a>

## IStretcherAndPitchShifter::Render

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 86 · prototype

```
double IStretcherAndPitchShifter::Render(TAudioBuffer<float> & OutputData,double Pos,int32 MaxFrame,double ResampleInc,double PitchShift,double Speed,bool MaintainPitchWhenSpeedChanges,const FGainMatrix & Gain)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656931"></a>

## IStretcherAndPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 88 · prototype

```
void IStretcherAndPitchShifter::StereoPitchShift(float InPitchShift,int32 NumSampsToProcess,float * InLeftData,float * InRightData,float * OutLeftData,float * OutRightData)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656932"></a>

## IStretcherAndPitchShifter::TakeInput

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 90 · prototype

```
bool IStretcherAndPitchShifter::TakeInput(TAudioBuffer<float> & InBuffer)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656933"></a>

## IStretcherAndPitchShifter::InputSilence

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 91 · prototype

```
bool IStretcherAndPitchShifter::InputSilence(int32 NumFrames)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656934"></a>

## IStretcherAndPitchShifter::StereoPitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 92 · prototype

```
void IStretcherAndPitchShifter::StereoPitchShift(float InPitchShift,int32 NumOutputFrame,float * OutLeftData,float * OutRightData)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656935"></a>

## IStretcherAndPitchShifter::PitchShift

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 93 · prototype

```
void IStretcherAndPitchShifter::PitchShift(float Pitch,float Speed,TAudioBuffer<float> & OutBuffer)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656936"></a>

## IStretcherAndPitchShifter::GetMemoryUsage

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 95 · prototype

```
size_t IStretcherAndPitchShifter::GetMemoryUsage() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656937"></a>

## IStretcherAndPitchShifter::Cleanup

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 97 · prototype

```
void IStretcherAndPitchShifter::Cleanup()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656938"></a>

## IStretcherAndPitchShifter::SetupAndResetImpl

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifter.h, строка 106 · function

```
void IStretcherAndPitchShifter::SetupAndResetImpl(const FTimeStretchConfig * ShifterSettings)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-656939"></a>

## IStretcherAndPitchShifterFactory::IStretcherAndPitchShifterFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 20 · prototype

```
UE_API IStretcherAndPitchShifterFactory::IStretcherAndPitchShifterFactory()
```

[Разбор связанной реализации](symbols-0656.md#sym-655782)

<a id="sym-656940"></a>

## IStretcherAndPitchShifterFactory::~IStretcherAndPitchShifterFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 24 · prototype

```
UE_API IStretcherAndPitchShifterFactory::~IStretcherAndPitchShifterFactory()
```

[Разбор связанной реализации](symbols-0656.md#sym-655783)

<a id="sym-656941"></a>

## IStretcherAndPitchShifterFactory::GetFactoryNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 30 · prototype

```
const TArray<FName> & IStretcherAndPitchShifterFactory::GetFactoryNames() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656942"></a>

## IStretcherAndPitchShifterFactory::SetFormantVolumeCorrection

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 36 · function

```
void IStretcherAndPitchShifterFactory::SetFormantVolumeCorrection(float DBPerHalfStepUp,float DBPerHalfStepDown,float DBMaxUp,float DBMaxDown)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-656943"></a>

## IStretcherAndPitchShifterFactory::GetFreePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 42 · prototype

```
TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe> IStretcherAndPitchShifterFactory::GetFreePitchShifter(const FTimeStretchConfig & InConfig)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656944"></a>

## IStretcherAndPitchShifterFactory::ReleasePitchShifter

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 48 · prototype

```
void IStretcherAndPitchShifterFactory::ReleasePitchShifter(TSharedPtr<IStretcherAndPitchShifter,ESPMode::ThreadSafe>)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656945"></a>

## IStretcherAndPitchShifterFactory::HasFreePitchShifters

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 54 · prototype

```
bool IStretcherAndPitchShifterFactory::HasFreePitchShifters(const FTimeStretchConfig & InConfig) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656946"></a>

## IStretcherAndPitchShifterFactory::GetMemoryUsedByPool

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 59 · prototype

```
size_t IStretcherAndPitchShifterFactory::GetMemoryUsedByPool() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656947"></a>

## IStretcherAndPitchShifterFactory::OnClientAdded

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 67 · prototype

```
void IStretcherAndPitchShifterFactory::OnClientAdded(IFeatureClient * Client,float SampleRate)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656948"></a>

## IStretcherAndPitchShifterFactory::OnClientRemoved

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 73 · prototype

```
void IStretcherAndPitchShifterFactory::OnClientRemoved(IFeatureClient * Client)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-656949"></a>

## IStretcherAndPitchShifterFactory::GetModularFeatureName

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 81 · prototype

```
UE_API FName IStretcherAndPitchShifterFactory::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-0656.md#sym-655784)

Комментарий исходника

```
Get the name of all StretcherAndPitchShifter factories in the Modular Features registry.
@return "StretcherAndPitchShifter Factory"
```

<a id="sym-656950"></a>

## IStretcherAndPitchShifterFactory::AddClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 89 · prototype

```
UE_API void IStretcherAndPitchShifterFactory::AddClient(IFeatureClient * Client,float SampleRate)
```

[Разбор связанной реализации](symbols-0656.md#sym-655785)

Комментарий исходника

```
Statically adds a client to the factory module
(if it hasn't already beed added)
lets each instance of the factory module know about the client
allowing them to do any necessary setup
```

<a id="sym-656951"></a>

## IStretcherAndPitchShifterFactory::RemoveClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 97 · prototype

```
UE_API void IStretcherAndPitchShifterFactory::RemoveClient(IFeatureClient * Client)
```

[Разбор связанной реализации](symbols-0656.md#sym-655786)

Комментарий исходника

```
Statically removes a client from the factory module
(if it hasn't already been removed)
lets each instance know about the removed client
allowing them to do any shut down if necessary
```

<a id="sym-656952"></a>

## IStretcherAndPitchShifterFactory::HasClient

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 102 · prototype

```
UE_API bool IStretcherAndPitchShifterFactory::HasClient(IFeatureClient * Client)
```

[Разбор связанной реализации](symbols-0656.md#sym-655787)

Комментарий исходника

```
@return whether the in "Client" has been added as a client to this factory module
```

<a id="sym-656953"></a>

## IStretcherAndPitchShifterFactory::GetNumClients

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 107 · prototype

```
UE_API int32 IStretcherAndPitchShifterFactory::GetNumClients()
```

[Разбор связанной реализации](symbols-0656.md#sym-655788)

Комментарий исходника

```
@return the number of unique clients added to the factory module
```

<a id="sym-656954"></a>

## IStretcherAndPitchShifterFactory::GetAllRegisteredFactories

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 113 · prototype

```
UE_API TArray<IStretcherAndPitchShifterFactory * > IStretcherAndPitchShifterFactory::GetAllRegisteredFactories()
```

[Разбор связанной реализации](symbols-0656.md#sym-655789)

Комментарий исходника

```
Gets all registered factory instances.
@return Array of all factories.
```

<a id="sym-656955"></a>

## IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 120 · prototype

```
UE_API TArray<FName> IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames()
```

[Разбор связанной реализации](symbols-0656.md#sym-655790)

Комментарий исходника

```
Gets all registered factory names
@return Array of all factory names
```

<a id="sym-656956"></a>

## IStretcherAndPitchShifterFactory::FindBestFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 126 · prototype

```
UE_API IStretcherAndPitchShifterFactory * IStretcherAndPitchShifterFactory::FindBestFactory(const FTimeStretchConfig & InConfig)
```

[Разбор связанной реализации](symbols-0656.md#sym-655791)

Комментарий исходника

```
Finds a factory with available pitch shifters
@return IStretcherAndPitchShifterFactory* instance
```

<a id="sym-656957"></a>

## IStretcherAndPitchShifterFactory::FindFactory

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 133 · prototype

```
UE_API IStretcherAndPitchShifterFactory * IStretcherAndPitchShifterFactory::FindFactory(const FName InFactoryName)
```

[Разбор связанной реализации](symbols-0656.md#sym-655792)

Комментарий исходника

```
Returns the instance of the factory with the registered name
null if a factory has not been registerred with the given name
@return IStretcherAndPitchShifterFactory* instance
```

<a id="sym-656958"></a>

## IStretcherAndPitchShifterFactory::ResetMemoryUsageBytes

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactory.h, строка 137 · prototype

```
UE_API void IStretcherAndPitchShifterFactory::ResetMemoryUsageBytes(uint64 MemoryUsageBytes)
```

[Разбор связанной реализации](symbols-0656.md#sym-655794)

<a id="sym-656959"></a>

## FPitchShifterNameRedirect::FPitchShifterNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 17 · function

```
FPitchShifterNameRedirect::FPitchShifterNameRedirect()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-656960"></a>

## FPitchShifterNameRedirect::FPitchShifterNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 20 · function

```
FPitchShifterNameRedirect::FPitchShifterNameRedirect(FName OldName,FName NewName)
```

AST · строки 20–22

```
21 Инициализирует — : OldName(OldName), NewName(NewName)
22 Пустое тело функции.
```

<a id="sym-656961"></a>

## UStretcherAndPitchShifterFactoryConfig::UStretcherAndPitchShifterFactoryConfig

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 37 · prototype

```
UE_API UStretcherAndPitchShifterFactoryConfig::UStretcherAndPitchShifterFactoryConfig()
```

[Разбор связанной реализации](symbols-0656.md#sym-655795)

<a id="sym-656962"></a>

## UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 45 · prototype

```
UE_API void UStretcherAndPitchShifterFactoryConfig::AddFactoryNameRedirect(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0656.md#sym-655797)

<a id="sym-656963"></a>

## UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 47 · prototype

```
UE_API const FPitchShifterNameRedirect * UStretcherAndPitchShifterFactoryConfig::FindFactoryNameRedirect(FName OldName) const
```

[Разбор связанной реализации](symbols-0656.md#sym-655799)

<a id="sym-656964"></a>

## UStretcherAndPitchShifterFactoryConfig::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 53 · prototype

```
UE_API void UStretcherAndPitchShifterFactoryConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0656.md#sym-655802)

<a id="sym-656965"></a>

## UStretcherAndPitchShifterFactoryConfig::PostInitProperties

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 57 · prototype

```
UE_API void UStretcherAndPitchShifterFactoryConfig::PostInitProperties()
```

[Разбор связанной реализации](symbols-0656.md#sym-655796)

<a id="sym-656966"></a>

## UStretcherAndPitchShifterFactoryConfig::PruneDuplicatesAndAddMissingNames

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StretcherAndPitchShifterFactoryConfig.h, строка 61 · prototype

```
void UStretcherAndPitchShifterFactoryConfig::PruneDuplicatesAndAddMissingNames(TArray<FName> & InOutNames)
```

[Разбор связанной реализации](symbols-0656.md#sym-655801)

<a id="sym-656967"></a>

## TFixedStridePtr::TFixedStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 11 · function

```
TFixedStridePtr::TFixedStridePtr()
```

AST · строки 11–11

```
11 Инициализирует — : MyPointer(nullptr)
11 Пустое тело функции.
```

<a id="sym-656968"></a>

## TFixedStridePtr::TFixedStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 12 · function

```
TFixedStridePtr::TFixedStridePtr(const TFixedStridePtr & Other)
```

AST · строки 12–14

```
13 Инициализирует — : MyPointer(Other.MyPointer)
14 Пустое тело функции.
```

<a id="sym-656969"></a>

## TFixedStridePtr::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 16 · function

```
TFixedStridePtr & TFixedStridePtr::operator =(DataType * InPtr)
```

Границы Ctags · строки 16–20

```
18 Записывает в MyPointer значение InPtr
19 Возвращает *this
```

<a id="sym-656970"></a>

## TFixedStridePtr::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 22 · function

```
TFixedStridePtr & TFixedStridePtr::operator =(const TFixedStridePtr & Other)
```

Границы Ctags · строки 22–26

```
24 Записывает в MyPointer значение Other.MyPointer
25 Возвращает *this
```

<a id="sym-656971"></a>

## TFixedStridePtr::operator DataType*

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 28 · function

```
TFixedStridePtr::operator DataType*()
```

Границы Ctags · строки 28–31

```
30 Возвращает MyPointer
```

<a id="sym-656972"></a>

## TFixedStridePtr::operator +

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 33 · function

```
DataType * TFixedStridePtr::operator +(int32 Offset)
```

AST · строки 33–36

```
35 Возвращает MyPointer + (Offset * Stride)
```

<a id="sym-656973"></a>

## TFixedStridePtr::operator -

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 38 · function

```
DataType * TFixedStridePtr::operator -(int32 Offset)
```

AST · строки 38–41

```
40 Возвращает MyPointer - (Offset * Stride)
```

<a id="sym-656974"></a>

## TFixedStridePtr::operator +=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 43 · function

```
TFixedStridePtr & TFixedStridePtr::operator +=(int32 Offset)
```

Границы Ctags · строки 43–47

```
45 Обновляет MyPointer операцией += с (Offset * Stride)
46 Возвращает *this
```

<a id="sym-656975"></a>

## TFixedStridePtr::operator -=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 49 · function

```
TFixedStridePtr & TFixedStridePtr::operator -=(int32 Offset)
```

Границы Ctags · строки 49–53

```
51 Обновляет MyPointer операцией -= с (Offset * Stride)
52 Возвращает *this
```

<a id="sym-656976"></a>

## TFixedStridePtr::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 56 · function

```
TFixedStridePtr & TFixedStridePtr::operator ++()
```

Границы Ctags · строки 56–60

```
58 Обновляет MyPointer операцией += с Stride
59 Возвращает *this
```

<a id="sym-656977"></a>

## TFixedStridePtr::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 63 · function

```
DataType * TFixedStridePtr::operator ++(int32)
```

AST · строки 63–68

```
65 Объявляет — DataType* OrigPtr = MyPointer;
66 Обновляет MyPointer операцией += с Stride
67 Возвращает OrigPtr
```

<a id="sym-656978"></a>

## TFixedStridePtr::operator --

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 71 · function

```
TFixedStridePtr & TFixedStridePtr::operator --()
```

Границы Ctags · строки 71–75

```
73 Обновляет MyPointer операцией -= с Stride
74 Возвращает *this
```

<a id="sym-656979"></a>

## TFixedStridePtr::operator --

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 78 · function

```
DataType * TFixedStridePtr::operator --(int32)
```

AST · строки 78–83

```
80 Объявляет — DataType* OrigPtr = MyPointer;
81 Обновляет MyPointer операцией -= с Stride
82 Возвращает OrigPtr
```

<a id="sym-656980"></a>

## TFixedStridePtr::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 85 · function

```
bool TFixedStridePtr::operator ==(const TFixedStridePtr & Other)
```

Результат определяет оператор == для левого операнда Other.MyPointer и правого операнда MyPointer.

AST · строки 85–88

```
87 Возвращает Other.MyPointer == MyPointer
```

<a id="sym-656981"></a>

## TFixedStridePtr::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 90 · function

```
bool TFixedStridePtr::operator ==(const DataType * Other)
```

Результат определяет оператор == для левого операнда Other и правого операнда MyPointer.

AST · строки 90–93

```
92 Возвращает Other == MyPointer
```

<a id="sym-656982"></a>

## TFixedStridePtr::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 95 · function

```
bool TFixedStridePtr::operator !=(const TFixedStridePtr & Other)
```

Результат определяет оператор != для левого операнда Other.MyPointer и правого операнда MyPointer.

AST · строки 95–98

```
97 Возвращает Other.MyPointer != MyPointer
```

<a id="sym-656983"></a>

## TFixedStridePtr::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 100 · function

```
bool TFixedStridePtr::operator !=(const DataType * Other)
```

Результат определяет оператор != для левого операнда Other и правого операнда MyPointer.

AST · строки 100–103

```
102 Возвращает Other != MyPointer
```

<a id="sym-656984"></a>

## TFixedStridePtr::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 105 · function

```
DataType & TFixedStridePtr::operator [](int32 Other)
```

Границы Ctags · строки 105–108

```
107 Возвращает *(MyPointer + (Other * Stride))
```

<a id="sym-656985"></a>

## TFixedStridePtr::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 110 · function

```
DataType & TFixedStridePtr::operator *()
```

Границы Ctags · строки 110–113

```
112 Возвращает *MyPointer
```

<a id="sym-656986"></a>

## TDynamicStridePtr::TDynamicStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 127 · function

```
TDynamicStridePtr::TDynamicStridePtr()
```

AST · строки 127–130

```
128 Инициализирует — : Stride(0) , MyPointer(nullptr)
130 Пустое тело функции.
```

<a id="sym-656987"></a>

## TDynamicStridePtr::TDynamicStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 132 · function

```
TDynamicStridePtr::TDynamicStridePtr(DataType * InPointer,int32 InStride)
```

AST · строки 132–135

```
133 Инициализирует — : Stride(InStride) , MyPointer(InPointer)
135 Пустое тело функции.
```

<a id="sym-656988"></a>

## TDynamicStridePtr::TDynamicStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 137 · function

```
TDynamicStridePtr::TDynamicStridePtr(int32 InStride)
```

AST · строки 137–140

```
138 Инициализирует — : Stride(InStride) , MyPointer(nullptr)
140 Пустое тело функции.
```

<a id="sym-656989"></a>

## TDynamicStridePtr::TDynamicStridePtr

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 142 · function

```
TDynamicStridePtr::TDynamicStridePtr(const TDynamicStridePtr & Other)
```

AST · строки 142–145

```
143 Инициализирует — : Stride(Other.Stride) , MyPointer(Other.MyPointer)
145 Пустое тело функции.
```

<a id="sym-656990"></a>

## TDynamicStridePtr::Init

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 147 · function

```
void TDynamicStridePtr::Init(const TDynamicStridePtr & Other)
```

AST · строки 147–151

```
149 Записывает в Stride значение Other.Stride
150 Записывает в MyPointer значение Other.MyPointer
```

<a id="sym-656991"></a>

## TDynamicStridePtr::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 153 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator =(DataType * InPtr)
```

Границы Ctags · строки 153–157

```
155 Записывает в MyPointer значение InPtr
156 Возвращает *this
```

<a id="sym-656992"></a>

## TDynamicStridePtr::operator =

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 159 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator =(const TDynamicStridePtr & Other)
```

Границы Ctags · строки 159–164

```
161 Записывает в MyPointer значение Other.MyPointer
162 Записывает в Stride значение Other.Stride
163 Возвращает *this
```

<a id="sym-656993"></a>

## TDynamicStridePtr::operator DataType*

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 166 · function

```
TDynamicStridePtr::operator DataType*()
```

Границы Ctags · строки 166–169

```
168 Возвращает MyPointer
```

<a id="sym-656994"></a>

## TDynamicStridePtr::operator +

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 171 · function

```
DataType * TDynamicStridePtr::operator +(int32 Offset)
```

AST · строки 171–174

```
173 Возвращает MyPointer + (Offset * Stride)
```

<a id="sym-656995"></a>

## TDynamicStridePtr::operator -

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 176 · function

```
DataType * TDynamicStridePtr::operator -(int32 Offset)
```

AST · строки 176–179

```
178 Возвращает MyPointer - (Offset * Stride)
```

<a id="sym-656996"></a>

## TDynamicStridePtr::operator +=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 181 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator +=(int32 Offset)
```

Границы Ctags · строки 181–185

```
183 Обновляет MyPointer операцией += с (Offset * Stride)
184 Возвращает *this
```

<a id="sym-656997"></a>

## TDynamicStridePtr::operator -=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 187 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator -=(int32 Offset)
```

Границы Ctags · строки 187–191

```
189 Обновляет MyPointer операцией -= с (Offset * Stride)
190 Возвращает *this
```

<a id="sym-656998"></a>

## TDynamicStridePtr::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 194 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator ++()
```

Границы Ctags · строки 194–198

```
196 Обновляет MyPointer операцией += с Stride
197 Возвращает *this
```

<a id="sym-656999"></a>

## TDynamicStridePtr::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 201 · function

```
DataType * TDynamicStridePtr::operator ++(int32)
```

AST · строки 201–206

```
203 Объявляет — DataType* orig = MyPointer;
204 Обновляет MyPointer операцией += с Stride
205 Возвращает orig
```

<a id="sym-657000"></a>

## TDynamicStridePtr::operator --

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 209 · function

```
TDynamicStridePtr & TDynamicStridePtr::operator --()
```

Границы Ctags · строки 209–213

```
211 Обновляет MyPointer операцией -= с Stride
212 Возвращает *this
```

