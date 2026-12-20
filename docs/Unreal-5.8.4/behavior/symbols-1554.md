# Записи 1553001–1554000

[По модулям](README.md) · [Предыдущий том](symbols-1553.md) · [Следующий том](symbols-1555.md)

<a id="sym-1553001"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 379 · prototype

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(const float * InArray,float * OutArray) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551167)

Комментарий исходника

```
Transforms the input array given the kernel.

 InArray is the array to be transformed. It must have `NumInElements` number of elements.
 OutArray is the transformed array. It must be allocated to hold at least NumOutElements.
```

<a id="sym-1553002"></a>

## Audio::FFoldbackDistortion::FFoldbackDistortion

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 16 · prototype

```
Audio::FFoldbackDistortion::FFoldbackDistortion()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551168)

Комментарий исходника

```
Constructor
```

<a id="sym-1553003"></a>

## Audio::FFoldbackDistortion::~FFoldbackDistortion

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 19 · prototype

```
Audio::FFoldbackDistortion::~FFoldbackDistortion()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551169)

Комментарий исходника

```
Destructor
```

<a id="sym-1553004"></a>

## Audio::FFoldbackDistortion::Init

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 22 · prototype

```
void Audio::FFoldbackDistortion::Init(const float InSampleRate,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551170)

Комментарий исходника

```
Initialize the equalizer
```

<a id="sym-1553005"></a>

## Audio::FFoldbackDistortion::SetThresholdDb

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 25 · prototype

```
void Audio::FFoldbackDistortion::SetThresholdDb(const float InThresholdDb)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551171)

Комментарий исходника

```
Sets the foldback distortion threshold
```

<a id="sym-1553006"></a>

## Audio::FFoldbackDistortion::SetInputGainDb

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 28 · prototype

```
void Audio::FFoldbackDistortion::SetInputGainDb(const float InInputGainDb)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551172)

Комментарий исходника

```
Sets the input gain
```

<a id="sym-1553007"></a>

## Audio::FFoldbackDistortion::SetOutputGainDb

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 31 · prototype

```
void Audio::FFoldbackDistortion::SetOutputGainDb(const float InOutputGainDb)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551173)

Комментарий исходника

```
Sets the output gain
```

<a id="sym-1553008"></a>

## Audio::FFoldbackDistortion::ProcessAudioSample

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 34 · prototype

```
float Audio::FFoldbackDistortion::ProcessAudioSample(const float InSample)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551174)

Комментарий исходника

```
Processes a single audio sample
```

<a id="sym-1553009"></a>

## Audio::FFoldbackDistortion::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 37 · prototype

```
void Audio::FFoldbackDistortion::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551175)

Комментарий исходника

```
Processes a mono stream
```

<a id="sym-1553010"></a>

## Audio::FFoldbackDistortion::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/FoldbackDistortion.h, строка 40 · prototype

```
void Audio::FFoldbackDistortion::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551176)

Комментарий исходника

```
Processes a stereo stream
```

<a id="sym-1553011"></a>

## Audio::GrainDelay::FGrainDelay::FGrainDelay

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 16 · prototype

```
Audio::GrainDelay::FGrainDelay::FGrainDelay(const float InSampleRate,const float InMaxDelaySeconds=2.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551177)

<a id="sym-1553012"></a>

## Audio::GrainDelay::FGrainDelay::~FGrainDelay

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 17 · prototype

```
Audio::GrainDelay::FGrainDelay::~FGrainDelay()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551178)

<a id="sym-1553013"></a>

## Audio::GrainDelay::FGrainDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 19 · prototype

```
void Audio::GrainDelay::FGrainDelay::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551179)

<a id="sym-1553014"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDelayClamped

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 22 · prototype

```
float Audio::GrainDelay::FGrainDelay::GetGrainDelayClamped(const float InDelay) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551180)

Комментарий исходника

```
Helpers to clamp audio
```

<a id="sym-1553015"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDurationClamped

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 23 · prototype

```
float Audio::GrainDelay::FGrainDelay::GetGrainDurationClamped(const float InDuration) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551181)

<a id="sym-1553016"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDelayRatioClamped

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 24 · prototype

```
float Audio::GrainDelay::FGrainDelay::GetGrainDelayRatioClamped(const float InGrainDelayRatio) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551182)

<a id="sym-1553017"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftClamped

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 25 · prototype

```
float Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftClamped(const float InPitchShift) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551183)

<a id="sym-1553018"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftFrameRatio

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 26 · prototype

```
float Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftFrameRatio(const float InPitchShift) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551184)

<a id="sym-1553019"></a>

## Audio::GrainDelay::FGrainDelay::SetMaxGrains

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 29 · prototype

```
void Audio::GrainDelay::FGrainDelay::SetMaxGrains(const int32 InMaxGrains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551185)

Комментарий исходника

```
Dynamically sets the max grains
```

<a id="sym-1553020"></a>

## Audio::GrainDelay::FGrainDelay::SetGrainEnvelope

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 32 · prototype

```
void Audio::GrainDelay::FGrainDelay::SetGrainEnvelope(const Audio::Grain::EEnvelope InGrainEnvelope)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551186)

Комментарий исходника

```
Sets the grain envelope
```

<a id="sym-1553021"></a>

## Audio::GrainDelay::FGrainDelay::SetFeedbackAmount

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 35 · prototype

```
void Audio::GrainDelay::FGrainDelay::SetFeedbackAmount(float InFeedbackAmount)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551187)

Комментарий исходника

```
Sets the feedback amount (how much output grain audio feeds into the delay line)
```

<a id="sym-1553022"></a>

## Audio::GrainDelay::FGrainDelay::SetGrainBasePitchShiftRatio

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 38 · prototype

```
void Audio::GrainDelay::FGrainDelay::SetGrainBasePitchShiftRatio(const float InPitchRatioBase)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551188)

Комментарий исходника

```
Sets the base pitch shift ratio of all grains
```

<a id="sym-1553023"></a>

## Audio::GrainDelay::FGrainDelay::SpawnGrain

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 41 · prototype

```
void Audio::GrainDelay::FGrainDelay::SpawnGrain(const float InDelay,const float InDuration,const float InPitchShiftRatioOffset)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551189)

Комментарий исходника

```
Spawns a new grain with the given parameters
```

<a id="sym-1553024"></a>

## Audio::GrainDelay::FGrainDelay::SynthesizeAudio

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 44 · prototype

```
void Audio::GrainDelay::FGrainDelay::SynthesizeAudio(const int32 StartFrame,const int32 EndFrame,const float * InAudioBuffer,float * OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551191)

Комментарий исходника

```
Synthesize audio in the given frame range from input audio. Writes to OutAudioBuffer
```

<a id="sym-1553025"></a>

## Audio::GrainDelay::FGrainDelay::SynthesizeFrame

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 48 · prototype

```
float Audio::GrainDelay::FGrainDelay::SynthesizeFrame(const Audio::FDelay & InDelayLine)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551190)

Комментарий исходника

```
Synthesize a single frame of audio
```

<a id="sym-1553026"></a>

## Audio::GrainDelay::FGrainDelay::InitDynamicsProcessor

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 50 · prototype

```
void Audio::GrainDelay::FGrainDelay::InitDynamicsProcessor()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551192)

<a id="sym-1553027"></a>

## Audio::GrainDelay::FGrainDelay::FGrain::SetGrainPitchShiftRatio

Source/Runtime/SignalProcessing/Public/DSP/GrainDelay.h, строка 71 · function

```
void Audio::GrainDelay::FGrainDelay::FGrain::SetGrainPitchShiftRatio(const float InPitchShiftRatioBase,const float InSampleRate)
```

AST · строки 71–76

```
73 Объявляет — const float DurationMilliseconds = 1000.0f * DurationFrames / InSampleRate;
74 Вызывает PitchShifter.SetDelayLength(DurationMilliseconds)
75 Вызывает PitchShifter.SetPitchShiftRatio(InPitchShiftRatioBase * PitchShiftRatioOffset)
```

<a id="sym-1553028"></a>

## Audio::Grain::GenerateEnvelopeData

Source/Runtime/SignalProcessing/Public/DSP/GrainEnvelope.h, строка 27 · function

```
void Audio::Grain::GenerateEnvelopeData(FEnvelope & InData,const int32 InNumFrames,const EEnvelope InEnvelopeType)
```

AST · строки 27–103

```
29 Вызывает InData.Reset()
30 Вызывает InData.AddUninitialized(InNumFrames)
32 Объявляет — const float N = static_cast<float>(InNumFrames);
33 Объявляет — const float N_1 = N - 1.0f;
34 Объявляет — float n = 0.0f;
36 Выбор ветви — switch (InEnvelopeType)
38   Ветка EEnvelope::Gaussian
40     Объявляет — const float Denominator = 0.3f * N_1 / 2.0f;
41     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
43       Записывает в InData[i] значение FMath::Exp(-0.5f * FMath::Pow((n - 0.5f * N_1) / Denominator, 2.0f))
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EEnvelope::Triangle
50     Объявляет — const float A = 0.5f * N_1;
51     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
53       Записывает в InData[i] значение 1.0f - FMath::Abs((n - A) / A)
56     Выходит из ближайшего цикла или switch — break;
58   Ветка EEnvelope::DownwardTriangle
60     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
62       Записывает в InData[i] значение 1.0f - n / N_1
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EEnvelope::UpwardTriangle
69     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
71       Записывает в InData[i] значение n / N_1
74     Выходит из ближайшего цикла или switch — break;
76   Ветка EEnvelope::ExponentialDecay
78     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
80       Записывает в InData[i] значение FMath::Pow((n - N + 1.0f) / N_1, 4.0f)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка EEnvelope::ExponentialAttack
87     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
89       Записывает в InData[i] значение FMath::Pow(n / N_1, 4.0f)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка EEnvelope::Hann
96     Цикл — for (int32 i = 0; i < InNumFrames; ++i, n += 1.0f)
98       Записывает в InData[i] значение 0.5f - 0.5f * FMath::Cos(2.0f * PI * n / N_1)
101     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1553029"></a>

## Audio::Grain::GetValue

Source/Runtime/SignalProcessing/Public/DSP/GrainEnvelope.h, строка 106 · function

```
float Audio::Grain::GetValue(const FEnvelope & InGrainData,const float InFraction)
```

AST · строки 106–115

```
108 Объявляет — const int32 NumFrames = InGrainData.Num();
109 Объявляет — const float Frame = static_cast<float>(InFraction) * (NumFrames - 1);
110 Объявляет — const int32 PrevIndex = static_cast<int32>(Frame);
111 Объявляет — const int32 NextIndex = FMath::Min(NumFrames, PrevIndex + 1);
112 Объявляет — const float AlphaIndex = Frame - static_cast<float>(PrevIndex);
113 Объявляет — const float* GrainEnvelopePtr = InGrainData.GetData();
114 Возвращает FMath::Lerp(GrainEnvelopePtr[PrevIndex], GrainEnvelopePtr[NextIndex], AlphaIndex)
```

<a id="sym-1553030"></a>

## Audio::FGrainEnvelope::FGrainEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 48 · prototype

```
Audio::FGrainEnvelope::FGrainEnvelope()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551193)

<a id="sym-1553031"></a>

## Audio::FGrainEnvelope::~FGrainEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 49 · prototype

```
Audio::FGrainEnvelope::~FGrainEnvelope()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551194)

<a id="sym-1553032"></a>

## Audio::FGrainEnvelope::GenerateEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 51 · prototype

```
void Audio::FGrainEnvelope::GenerateEnvelope(const EGrainEnvelopeType EnvelopeType,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551195)

<a id="sym-1553033"></a>

## Audio::FGrainEnvelope::GetValue

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 52 · prototype

```
float Audio::FGrainEnvelope::GetValue(const float Fraction) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551196)

<a id="sym-1553034"></a>

## Audio::FGrain::FGrain

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 89 · prototype

```
Audio::FGrain::FGrain(const int32 InGrainId,FGranularSynth * InParent)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551197)

<a id="sym-1553035"></a>

## Audio::FGrain::~FGrain

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 90 · prototype

```
Audio::FGrain::~FGrain()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551198)

<a id="sym-1553036"></a>

## Audio::FGrain::Play

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 93 · prototype

```
void Audio::FGrain::Play(const FGrainData & InGrainData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551199)

Комментарий исходника

```
Plays the grain with the supplied grain data
```

<a id="sym-1553037"></a>

## Audio::FGrain::SetOscType

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 96 · prototype

```
void Audio::FGrain::SetOscType(const EOsc::Type InType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551200)

Комментарий исходника

```
Changes the oscillator type for the grain (if the grain is in synth mode)
```

<a id="sym-1553038"></a>

## Audio::FGrain::SetOscFrequency

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 99 · prototype

```
void Audio::FGrain::SetOscFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551201)

Комментарий исходника

```
Sets the oscillator frequency
```

<a id="sym-1553039"></a>

## Audio::FGrain::SetOscFrequencyModuation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 102 · prototype

```
void Audio::FGrain::SetOscFrequencyModuation(const float InFrequencyModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551202)

Комментарий исходника

```
Sets the oscillator frequency modulation
```

<a id="sym-1553040"></a>

## Audio::FGrain::SetPitchModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 105 · prototype

```
void Audio::FGrain::SetPitchModulation(const float InPitchModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551203)

Комментарий исходника

```
Sets the grain pitch modulation
```

<a id="sym-1553041"></a>

## Audio::FGrain::SetVolumeModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 108 · prototype

```
void Audio::FGrain::SetVolumeModulation(const float InVolumeModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551204)

Комментарий исходника

```
Sets the grain modulation
```

<a id="sym-1553042"></a>

## Audio::FGrain::SetPanModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 111 · prototype

```
void Audio::FGrain::SetPanModulation(const float InPanModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551205)

Комментарий исходника

```
Sets the pan modulation angle
```

<a id="sym-1553043"></a>

## Audio::FGrain::SetDurationScale

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 114 · prototype

```
void Audio::FGrain::SetDurationScale(const float InDurationScale)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551206)

Комментарий исходника

```
Changes how quickly the grain reads through envelope
```

<a id="sym-1553044"></a>

## Audio::FGrain::IsDone

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 117 · prototype

```
bool Audio::FGrain::IsDone() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551207)

Комментарий исходника

```
Queries if this grain is finished playing and needs to be reaped
```

<a id="sym-1553045"></a>

## Audio::FGrain::GenerateFrame

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 120 · prototype

```
bool Audio::FGrain::GenerateFrame(float * OutStereoFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551209)

Комментарий исходника

```
Generates the next frame from the grain
```

<a id="sym-1553046"></a>

## Audio::FGrain::GetEnvelopeValue

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 123 · prototype

```
float Audio::FGrain::GetEnvelopeValue()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551208)

<a id="sym-1553047"></a>

## Audio::FGranularSynth::FGranularSynth

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 172 · prototype

```
Audio::FGranularSynth::FGranularSynth()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551210)

<a id="sym-1553048"></a>

## Audio::FGranularSynth::~FGranularSynth

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 173 · prototype

```
Audio::FGranularSynth::~FGranularSynth()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551211)

<a id="sym-1553049"></a>

## Audio::FGranularSynth::Init

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 175 · prototype

```
void Audio::FGranularSynth::Init(const int32 InSampleRate,const int32 InNumInitialGrains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551212)

<a id="sym-1553050"></a>

## Audio::FGranularSynth::LoadSampleBuffer

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 178 · prototype

```
void Audio::FGranularSynth::LoadSampleBuffer(const TSampleBuffer<int16> & InSampleBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551213)

Комментарий исходника

```
Loads a sound wave to use for granular synth mode
```

<a id="sym-1553051"></a>

## Audio::FGranularSynth::NoteOn

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 181 · prototype

```
void Audio::FGranularSynth::NoteOn(const uint32 InMidiNote,const float InVelocity,const float InDurationSec=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551214)

Комментарий исходника

```
Plays a granular synthesis "Note"
```

<a id="sym-1553052"></a>

## Audio::FGranularSynth::NoteOff

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 184 · prototype

```
void Audio::FGranularSynth::NoteOff(const uint32 InMidiNote,const bool bKill)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551215)

Комментарий исходника

```
Note off, triggers release envelope
```

<a id="sym-1553053"></a>

## Audio::FGranularSynth::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 187 · prototype

```
void Audio::FGranularSynth::SetAttackTime(const float InAttackTimeMSec)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551216)

Комментарий исходника

```
Sets the granular synth attack time
```

<a id="sym-1553054"></a>

## Audio::FGranularSynth::SetDecayTime

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 190 · prototype

```
void Audio::FGranularSynth::SetDecayTime(const float InDecayTimeMSec)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551217)

Комментарий исходника

```
Sets the granular synth decay time
```

<a id="sym-1553055"></a>

## Audio::FGranularSynth::SetSustainGain

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 193 · prototype

```
void Audio::FGranularSynth::SetSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551219)

Комментарий исходника

```
Sets the granular synth sustain gain
```

<a id="sym-1553056"></a>

## Audio::FGranularSynth::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 196 · prototype

```
void Audio::FGranularSynth::SetReleaseTime(const float InReleaseTimeMSec)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551218)

Комментарий исходника

```
Sets the granular synth releas etime
```

<a id="sym-1553057"></a>

## Audio::FGranularSynth::SeekTime

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 199 · prototype

```
void Audio::FGranularSynth::SeekTime(const float InTimeSec,const float LerpTimeSec=0.0f,const ESeekType::Type InSeekType=ESeekType::FromBeginning)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551220)

Комментарий исходника

```
Seeks the loaded buffer used for granulation. Grains will spawn from this location
```

<a id="sym-1553058"></a>

## Audio::FGranularSynth::SetScrubMode

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 202 · prototype

```
void Audio::FGranularSynth::SetScrubMode(const bool bIsScrubMode)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551221)

Комментарий исходника

```
Sets whether or not the buffer playback advances on its own or if it just sits in one place
```

<a id="sym-1553059"></a>

## Audio::FGranularSynth::SetPlaybackSpeed

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 205 · prototype

```
void Audio::FGranularSynth::SetPlaybackSpeed(const float InPlaybackSpeed)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551223)

Комментарий исходника

```
Sets how fast the granular play head for granulation is is played (and in what direction)
```

<a id="sym-1553060"></a>

## Audio::FGranularSynth::SetGrainsPerSecond

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 208 · prototype

```
void Audio::FGranularSynth::SetGrainsPerSecond(const float InNumberOfGrainsPerSecond)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551225)

Комментарий исходника

```
The rate at which new grains are attempted to be spawned
```

<a id="sym-1553061"></a>

## Audio::FGranularSynth::SetGrainProbability

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 211 · prototype

```
void Audio::FGranularSynth::SetGrainProbability(const float InGrainProbability)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551226)

Комментарий исходника

```
The probability at which a grain will occur when a grain tries to spawn. Allows for sporatic grain generation.
```

<a id="sym-1553062"></a>

## Audio::FGranularSynth::SetGrainEnvelopeType

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 214 · prototype

```
void Audio::FGranularSynth::SetGrainEnvelopeType(const EGrainEnvelopeType InGrainEnvelopeType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551227)

Комментарий исходника

```
Sets the envelope type to use for new grains. Will instantly switch all grains to this envelope type so may cause discontinuities if switched while playing.
```

<a id="sym-1553063"></a>

## Audio::FGranularSynth::SetGrainOscType

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 217 · prototype

```
void Audio::FGranularSynth::SetGrainOscType(const EOsc::Type InGrainOscType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551228)

Комментарий исходника

```
Sets the grain oscillator type (for use with granular synthesis mode)
```

<a id="sym-1553064"></a>

## Audio::FGranularSynth::SetGrainVolume

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 220 · prototype

```
void Audio::FGranularSynth::SetGrainVolume(const float InBaseVolume,const FVector2D InVolumeRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551229)

Комментарий исходника

```
Sets the base grain volume and randomization range
```

<a id="sym-1553065"></a>

## Audio::FGranularSynth::SetGrainVolumeModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 223 · prototype

```
void Audio::FGranularSynth::SetGrainVolumeModulation(const float InVolumeModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551230)

Комментарий исходника

```
Sets the grain modulation -- allows modulating actively playing grain volumes
```

<a id="sym-1553066"></a>

## Audio::FGranularSynth::SetGrainPitch

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 226 · prototype

```
void Audio::FGranularSynth::SetGrainPitch(const float InBasePitch,const FVector2D InPitchRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551231)

Комментарий исходника

```
Sets the base grain pitch and randomization range
```

<a id="sym-1553067"></a>

## Audio::FGranularSynth::SetGrainFrequency

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 229 · prototype

```
void Audio::FGranularSynth::SetGrainFrequency(const float InFrequency,const FVector2D InPitchRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551232)

Комментарий исходника

```
Sets the grain frequency
```

<a id="sym-1553068"></a>

## Audio::FGranularSynth::SetGrainFrequencyModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 232 · prototype

```
void Audio::FGranularSynth::SetGrainFrequencyModulation(const float InFrequencyModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551233)

Комментарий исходника

```
Sets the grain frequency modulation
```

<a id="sym-1553069"></a>

## Audio::FGranularSynth::SetGrainPitchModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 235 · prototype

```
void Audio::FGranularSynth::SetGrainPitchModulation(const float InPitchModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551234)

Комментарий исходника

```
Sets the grain pitch modulation -- allows modulating actively playing grain pitches
```

<a id="sym-1553070"></a>

## Audio::FGranularSynth::SetGrainPan

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 238 · prototype

```
void Audio::FGranularSynth::SetGrainPan(const float InBasePan,const FVector2D InPanRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551235)

Комментарий исходника

```
Sets the grain azimuth (pan) and randomization range
```

<a id="sym-1553071"></a>

## Audio::FGranularSynth::SetGrainPanModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 241 · prototype

```
void Audio::FGranularSynth::SetGrainPanModulation(const float InPanModulation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551236)

Комментарий исходника

```
Sets the grain azimuth modulation - allows modulating actively playing grain azimuths
```

<a id="sym-1553072"></a>

## Audio::FGranularSynth::SetGrainDuration

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 244 · prototype

```
void Audio::FGranularSynth::SetGrainDuration(const float InBaseDuration,const FVector2D InDurationRange=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551237)

Комментарий исходника

```
Sets the grain duration.
```

<a id="sym-1553073"></a>

## Audio::FGranularSynth::SetGrainDurationScale

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 247 · prototype

```
void Audio::FGranularSynth::SetGrainDurationScale(const float InDurationScale)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551238)

Комментарий исходника

```
Sets the grain duration modulation.
```

<a id="sym-1553074"></a>

## Audio::FGranularSynth::GetNumActiveGrains

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 250 · prototype

```
int32 Audio::FGranularSynth::GetNumActiveGrains() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551239)

Комментарий исходника

```
Return the number of currently active grains
```

<a id="sym-1553075"></a>

## Audio::FGranularSynth::GetCurrentPlayheadTime

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 253 · prototype

```
float Audio::FGranularSynth::GetCurrentPlayheadTime() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551240)

Комментарий исходника

```
Get current playback time (in granular mode)
```

<a id="sym-1553076"></a>

## Audio::FGranularSynth::GetSampleDuration

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 256 · prototype

```
float Audio::FGranularSynth::GetSampleDuration() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551241)

Комментарий исходника

```
Returns the duration of the internal loaded sample buffer
```

<a id="sym-1553077"></a>

## Audio::FGranularSynth::Generate

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 259 · prototype

```
void Audio::FGranularSynth::Generate(float * OutAudiobuffer,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551242)

Комментарий исходника

```
Generate the next audio buffer
```

<a id="sym-1553078"></a>

## Audio::FGranularSynth::SpawnGrain

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 263 · prototype

```
void Audio::FGranularSynth::SpawnGrain()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551224)

Комментарий исходника

```
Spawns grains
```

<a id="sym-1553079"></a>

## Audio::FGranularSynth::GetWrappedPlayheadPosition

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 266 · prototype

```
float Audio::FGranularSynth::GetWrappedPlayheadPosition(float PlayheadFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551222)

Комментарий исходника

```
Return wrapped playhead position
```

<a id="sym-1553080"></a>

## Audio::FGranularSynth::FGrainParam::GetValue

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 276 · function

```
float Audio::FGranularSynth::FGrainParam::GetValue() const
```

AST · строки 276–279

```
278 Возвращает Base + FMath::FRandRange(Range.X, Range.Y)
```

<a id="sym-1553081"></a>

## Audio::FGranularSynth::FGrainParam::GetModulation

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 281 · function

```
float Audio::FGranularSynth::FGrainParam::GetModulation() const
```

AST · строки 281–284

```
283 Возвращает Modulation
```

<a id="sym-1553082"></a>

## Audio::FGranularSynth::FGrainParam::FGrainParam

Source/Runtime/SignalProcessing/Public/DSP/Granulator.h, строка 286 · function

```
Audio::FGranularSynth::FGrainParam::FGrainParam()
```

AST · строки 286–289

```
287 Инициализирует — : Modulation(0.0f) , Base(0.0f)
289 Пустое тело функции.
```

<a id="sym-1553083"></a>

## Audio::FIntegerDelay::FIntegerDelay

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 20 · prototype

```
Audio::FIntegerDelay::FIntegerDelay(int32 InMaxNumDelaySamples,int32 InNumDelaySamples,int32 InNumInternalBufferSamples=256)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551250)

Комментарий исходника

```
InMaxDelaySamples is the maximum supported delay.
InDelaySamples is the initial delay in samples.
```

<a id="sym-1553084"></a>

## Audio::FIntegerDelay::~FIntegerDelay

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 23 · prototype

```
Audio::FIntegerDelay::~FIntegerDelay()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551251)

Комментарий исходника

```
Destructor
```

<a id="sym-1553085"></a>

## Audio::FIntegerDelay::SetDelayLengthSamples

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 26 · prototype

```
void Audio::FIntegerDelay::SetDelayLengthSamples(int32 InNumDelaySamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551252)

Комментарий исходника

```
Sets the current delay in samples. InDelay must be less than or equal to the InMaxDelaySamples set in the constructor.
```

<a id="sym-1553086"></a>

## Audio::FIntegerDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 29 · prototype

```
void Audio::FIntegerDelay::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551253)

Комментарий исходника

```
Resets the delay line state, flushes buffer and resets read/write pointers.
```

<a id="sym-1553087"></a>

## Audio::FIntegerDelay::GetNumDelaySamples

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 32 · prototype

```
int32 Audio::FIntegerDelay::GetNumDelaySamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551254)

Комментарий исходника

```
Returns the current delay length in samples.
```

<a id="sym-1553088"></a>

## Audio::FIntegerDelay::ProcessAudioSample

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 35 · function

```
float Audio::FIntegerDelay::ProcessAudioSample(float InSample)
```

AST · строки 35–47

```
38 Вызывает DelayLine->AddSamples(&InSample, 1)
41 Объявляет — const float DelayedSample = *(DelayLine->InspectSamples(1 + NumBufferOffsetSamples, NumDelayLineOffsetSamples));
44 Вызывает DelayLine->RemoveSamples(1)
46 Возвращает DelayedSample
```

<a id="sym-1553089"></a>

## Audio::FIntegerDelay::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 49 · prototype

```
void Audio::FIntegerDelay::ProcessAudio(const Audio::FAlignedFloatBuffer & InSamples,Audio::FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551255)

<a id="sym-1553090"></a>

## Audio::FIntegerDelay::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 51 · prototype

```
void Audio::FIntegerDelay::ProcessAudio(TArrayView<const float> InSamples,TArrayView<float> OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551256)

Комментарий исходника

```
Process InSamples, placing delayed versions in OutSamples.
```

<a id="sym-1553091"></a>

## Audio::FIntegerDelay::PeekDelayLine

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 55 · prototype

```
void Audio::FIntegerDelay::PeekDelayLine(int32 InNum,Audio::FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551258)

Комментарий исходника

```
Retrieve a copy of the internal delay line.
InNum must be less than or equal to InMaxNumDelaySamples.
```

<a id="sym-1553092"></a>

## Audio::FIntegerDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/IntegerDelay.h, строка 59 · prototype

```
void Audio::FIntegerDelay::ProcessAudioBlock(const float * InSamples,const int32 InNum,float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551257)

Комментарий исходника

```
Process a block of audio. InNum is always less than or equal to NumInternalBufferSamples.
```

<a id="sym-1553093"></a>

## Audio::FLinearPitchShifter::FLinearPitchShifter

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedLinearPitchShifter.h, строка 15 · prototype

```
Audio::FLinearPitchShifter::FLinearPitchShifter(int32 InNumChannels=0)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551259)

Комментарий исходника

```
ctor
```

<a id="sym-1553094"></a>

## Audio::FLinearPitchShifter::Reset

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedLinearPitchShifter.h, строка 17 · prototype

```
void Audio::FLinearPitchShifter::Reset(int32 InNumChannels,float InInitialPitchShiftSemitones=0.0f,int32 InInterpLengthFrames=100)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551260)

<a id="sym-1553095"></a>

## Audio::FLinearPitchShifter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedLinearPitchShifter.h, строка 21 · prototype

```
int32 Audio::FLinearPitchShifter::ProcessAudio(const TArrayView<float> InputBuffer,Audio::TCircularAudioBuffer<float> & OutputBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551261)

Комментарий исходника

```
Sample rate converts the input audio buffer and pushes converted audio to the output circular buffer.
(Returns the number of output frames generated.)
```

<a id="sym-1553096"></a>

## Audio::FLinearPitchShifter::UpdatePitchShift

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedLinearPitchShifter.h, строка 23 · prototype

```
void Audio::FLinearPitchShifter::UpdatePitchShift(float InNewPitchSemitones)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551262)

<a id="sym-1553097"></a>

## Audio::FLinearPitchShifter::GetNextIndexDelta

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedLinearPitchShifter.h, строка 27 · prototype

```
float Audio::FLinearPitchShifter::GetNextIndexDelta()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551263)

Комментарий исходника

```
returns next fractional index increment
```

<a id="sym-1553098"></a>

## Audio::FInterpolatedMultiTapDelay::FInterpolatedMultiTapDelay

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 18 · prototype

```
Audio::FInterpolatedMultiTapDelay::FInterpolatedMultiTapDelay()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553099"></a>

## Audio::FInterpolatedMultiTapDelay::Init

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 20 · prototype

```
void Audio::FInterpolatedMultiTapDelay::Init(const int32 InDelayBufferSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551264)

<a id="sym-1553100"></a>

## Audio::FInterpolatedMultiTapDelay::Advance

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 22 · prototype

```
void Audio::FInterpolatedMultiTapDelay::Advance(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551265)

<a id="sym-1553101"></a>

## Audio::FInterpolatedMultiTapDelay::Read

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 26 · prototype

```
uint32 Audio::FInterpolatedMultiTapDelay::Read(const uint32 StartNumDelaySamples,const uint32 StartSampleFraction,const uint32 EndNumDelaySamples,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551266)

Комментарий исходника

```
Read and interpolate a variable number of samples back in the delay line
return a fixed-point representation of fraction of the last sample, which should be passed as StartSampleFraction on successive reads for that tap.
```

<a id="sym-1553102"></a>

## Audio::FInterpolatedMultiTapDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 27 · prototype

```
void Audio::FInterpolatedMultiTapDelay::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551267)

<a id="sym-1553103"></a>

## Audio::FInterpolatedMultiTapDelay::IsInitialized

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedMultiTapDelay.h, строка 28 · prototype

```
bool Audio::FInterpolatedMultiTapDelay::IsInitialized() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551268)

<a id="sym-1553104"></a>

## Audio::FInterpolatedLPF::FInterpolatedLPF

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 14 · prototype

```
Audio::FInterpolatedLPF::FInterpolatedLPF()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551269)

Комментарий исходника

```
ctor
```

<a id="sym-1553105"></a>

## Audio::FInterpolatedLPF::GetCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 16 · function

```
float Audio::FInterpolatedLPF::GetCutoffFrequency() const
```

AST · строки 16–19

```
18 Возвращает CutoffFrequency
```

<a id="sym-1553106"></a>

## Audio::FInterpolatedLPF::Init

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 21 · prototype

```
void Audio::FInterpolatedLPF::Init(float InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551270)

<a id="sym-1553107"></a>

## Audio::FInterpolatedLPF::StartFrequencyInterpolation

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 32 · prototype

```
void Audio::FInterpolatedLPF::StartFrequencyInterpolation(const float InTargetFrequency,const int32 InterpLength=1)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551271)

Комментарий исходника

```
StartFrequencyInterpolation():
Intended use: call once at the beginning of callback, pass the callback length
then call ProcessAudioFrame() exactly "InterpLength" number of times
At the end of the callback, call StopFrequencyInterpolation()

Failing to call StopFrequencyInterpolation() after more than InterpLength calls to ProcessAudioFrame
will cause the filter to become unstable and blow up to +/- inf!
```

<a id="sym-1553108"></a>

## Audio::FInterpolatedLPF::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 35 · prototype

```
void Audio::FInterpolatedLPF::ProcessAudioFrame(const float * RESTRICT InputFrame,float * RESTRICT OutputFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551272)

Комментарий исходника

```
interpolates coefficient and processes a sample
```

<a id="sym-1553109"></a>

## Audio::FInterpolatedLPF::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 38 · prototype

```
void Audio::FInterpolatedLPF::ProcessAudioBuffer(const float * RESTRICT InputBuffer,float * RESTRICT OutputBuffer,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551273)

Комментарий исходника

```
interpolates coefficient and processes a buffer
```

<a id="sym-1553110"></a>

## Audio::FInterpolatedLPF::ProcessBufferInPlace

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 41 · prototype

```
void Audio::FInterpolatedLPF::ProcessBufferInPlace(float * InOutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551274)

Комментарий исходника

```
interpolates coefficient and processes a buffer
```

<a id="sym-1553111"></a>

## Audio::FInterpolatedLPF::StopFrequencyInterpolation

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 48 · function

```
void Audio::FInterpolatedLPF::StopFrequencyInterpolation()
```

AST · строки 48–52

```
50 Записывает в B1Delta значение 0.0f
51 Записывает в B1Curr значение B1Target
```

<a id="sym-1553112"></a>

## Audio::FInterpolatedLPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 55 · prototype

```
void Audio::FInterpolatedLPF::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551275)

Комментарий исходника

```
Resets the sample delay to 0
```

<a id="sym-1553113"></a>

## Audio::FInterpolatedLPF::ClearMemory

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 59 · prototype

```
void Audio::FInterpolatedLPF::ClearMemory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551276)

Комментарий исходника

```
Clears memory without reevaluating coefficients.
This function is useful when there is a break between ProcessAudio calls.
```

<a id="sym-1553114"></a>

## Audio::FInterpolatedLPF::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 62 · prototype

```
void Audio::FInterpolatedLPF::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551277)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
```

<a id="sym-1553115"></a>

## Audio::FInterpolatedHPF::FInterpolatedHPF

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 84 · prototype

```
Audio::FInterpolatedHPF::FInterpolatedHPF()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551278)

Комментарий исходника

```
ctor
```

<a id="sym-1553116"></a>

## Audio::FInterpolatedHPF::GetCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 86 · function

```
float Audio::FInterpolatedHPF::GetCutoffFrequency() const
```

AST · строки 86–89

```
88 Возвращает CutoffFrequency
```

<a id="sym-1553117"></a>

## Audio::FInterpolatedHPF::Init

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 91 · prototype

```
void Audio::FInterpolatedHPF::Init(float InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551279)

<a id="sym-1553118"></a>

## Audio::FInterpolatedHPF::StartFrequencyInterpolation

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 102 · prototype

```
void Audio::FInterpolatedHPF::StartFrequencyInterpolation(const float InTargetFrequency,const int32 InterpLength=1)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551280)

Комментарий исходника

```
StartFrequencyInterpolation():
Intended use: call once at the beginning of callback, pass the callback length
then call ProcessAudioFrame() exactly "InterpLength" number of times
At the end of the callback, call StopFrequencyInterpolation()

Failing to call StopFrequencyInterpolation() after more than InterpLength calls to ProcessAudioFrame
will cause the filter to become unstable and blow up to +/- inf!
```

<a id="sym-1553119"></a>

## Audio::FInterpolatedHPF::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 105 · prototype

```
void Audio::FInterpolatedHPF::ProcessAudioFrame(const float * RESTRICT InputFrame,float * RESTRICT OutputFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551281)

Комментарий исходника

```
interpolates coefficient and processes a sample
```

<a id="sym-1553120"></a>

## Audio::FInterpolatedHPF::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 108 · prototype

```
void Audio::FInterpolatedHPF::ProcessAudioBuffer(const float * RESTRICT InputBuffer,float * RESTRICT OutputBuffer,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551282)

Комментарий исходника

```
interpolates coefficient and processes a buffer
```

<a id="sym-1553121"></a>

## Audio::FInterpolatedHPF::ProcessBufferInPlace

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 111 · prototype

```
void Audio::FInterpolatedHPF::ProcessBufferInPlace(float * InOutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551283)

Комментарий исходника

```
interpolates coefficients and processes a buffer in place
```

<a id="sym-1553122"></a>

## Audio::FInterpolatedHPF::StopFrequencyInterpolation

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 118 · function

```
void Audio::FInterpolatedHPF::StopFrequencyInterpolation()
```

AST · строки 118–122

```
120 Записывает в A0Delta значение 0.0f
121 Записывает в A0Curr значение A0Target
```

<a id="sym-1553123"></a>

## Audio::FInterpolatedHPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 125 · prototype

```
void Audio::FInterpolatedHPF::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551284)

Комментарий исходника

```
Resets the sample delay to 0
```

<a id="sym-1553124"></a>

## Audio::FInterpolatedHPF::ClearMemory

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 129 · prototype

```
void Audio::FInterpolatedHPF::ClearMemory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551285)

Комментарий исходника

```
Clears memory without reevaluating coefficients.
This function is useful when there is a break between ProcessAudio calls.
```

<a id="sym-1553125"></a>

## Audio::FInterpolatedHPF::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/InterpolatedOnePole.h, строка 132 · prototype

```
void Audio::FInterpolatedHPF::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551286)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
```

<a id="sym-1553126"></a>

## Audio::FLFO::FLFO

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 47 · prototype

```
Audio::FLFO::FLFO()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551287)

<a id="sym-1553127"></a>

## Audio::FLFO::~FLFO

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 48 · prototype

```
Audio::FLFO::~FLFO()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551288)

<a id="sym-1553128"></a>

## Audio::FLFO::Init

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 51 · prototype

```
void Audio::FLFO::Init(const float InSampleRate,const int32 InVoiceId=0,FModulationMatrix * InMatrix=nullptr,const int32 ModMatrixStage=1)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551289)

Комментарий исходника

```
~ Begin FOscBase
```

<a id="sym-1553129"></a>

## Audio::FLFO::Start

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 52 · prototype

```
void Audio::FLFO::Start()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551290)

<a id="sym-1553130"></a>

## Audio::FLFO::Stop

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 53 · prototype

```
void Audio::FLFO::Stop()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551291)

<a id="sym-1553131"></a>

## Audio::FLFO::Reset

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 54 · prototype

```
void Audio::FLFO::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551292)

<a id="sym-1553132"></a>

## Audio::FLFO::Generate

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 55 · prototype

```
float Audio::FLFO::Generate(float * QuadPhaseOutput=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551303)

<a id="sym-1553133"></a>

## Audio::FLFO::SetBipolar

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 59 · prototype

```
void Audio::FLFO::SetBipolar(const bool bInBipolar)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551294)

Комментарий исходника

```
Set whether or not LFO outputs in bipolar domain or unipolar (false) domain. Defaults to bipolar.
```

<a id="sym-1553134"></a>

## Audio::FLFO::SetType

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 62 · prototype

```
void Audio::FLFO::SetType(const ELFO::Type InLFOType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551296)

Комментарий исходника

```
Set the waveform type of LFO generator
```

<a id="sym-1553135"></a>

## Audio::FLFO::GetType

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 65 · prototype

```
ELFO::Type Audio::FLFO::GetType() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551297)

Комментарий исходника

```
Returns current waveform type of LFO generator
```

<a id="sym-1553136"></a>

## Audio::FLFO::SetMode

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 68 · prototype

```
void Audio::FLFO::SetMode(const ELFOMode::Type InLFOMode)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551298)

Комментарий исходника

```
Sets mode of LFO (Looping or one-shot.  Free not supported)
```

<a id="sym-1553137"></a>

## Audio::FLFO::GetMode

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 71 · prototype

```
ELFOMode::Type Audio::FLFO::GetMode() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551299)

Комментарий исходника

```
Returns current mode of LFO
```

<a id="sym-1553138"></a>

## Audio::FLFO::SetPhaseOffset

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 74 · prototype

```
void Audio::FLFO::SetPhaseOffset(const float InOffset)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551295)

Комментарий исходника

```
Sets a phase offset for the LFO.  Clamped to positive values only
```

<a id="sym-1553139"></a>

## Audio::FLFO::SetExponentialFactor

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 77 · prototype

```
void Audio::FLFO::SetExponentialFactor(const float InExpFactor)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551300)

Комментарий исходника

```
Sets the exponential factor of LFO if type is "exponential". Clamped to positive, non-zero values.
```

<a id="sym-1553140"></a>

## Audio::FLFO::GetModSourceNormalPhase

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 80 · prototype

```
FPatchSource Audio::FLFO::GetModSourceNormalPhase() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551301)

Комментарий исходника

```
Returns mod source's normal phase patch source
```

<a id="sym-1553141"></a>

## Audio::FLFO::GetModSourceQuadPhase

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 83 · prototype

```
FPatchSource Audio::FLFO::GetModSourceQuadPhase() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551302)

Комментарий исходника

```
Returns mod source's quad phase patch source
```

<a id="sym-1553142"></a>

## Audio::FLFO::ComputeLFO

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 86 · prototype

```
float Audio::FLFO::ComputeLFO(float InputPhase,float * OutQuad=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551304)

<a id="sym-1553143"></a>

## Audio::FLFO::GetInitPhase

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 91 · prototype

```
float Audio::FLFO::GetInitPhase() const
```

Комментарий исходника

```
Returns initial phase, which differs between generators
ensuring certain LFO shapes start on rising edge from zero-
crossing by default (assuming user's provided phase offset is 0).
```

<a id="sym-1553144"></a>

## Audio::FLFO::ResetPhase

Source/Runtime/SignalProcessing/Public/DSP/LFO.h, строка 94 · prototype

```
void Audio::FLFO::ResetPhase()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551293)

Комментарий исходника

```
Resets generator to initial phase
```

<a id="sym-1553145"></a>

## Audio::FLKFSAnalyzerResults::FLKFSAnalyzerResults

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 90 · prototype

```
Audio::FLKFSAnalyzerResults::FLKFSAnalyzerResults()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553146"></a>

## Audio::FLKFSAnalyzerResults::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 93 · prototype

```
UE_API int32 Audio::FLKFSAnalyzerResults::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551320)

Комментарий исходника

```
The number of individual channels available in the result.
```

<a id="sym-1553147"></a>

## Audio::FLKFSAnalyzerResults::Add

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 96 · prototype

```
UE_API void Audio::FLKFSAnalyzerResults::Add(FLKFSResult InResults)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551321)

Комментарий исходника

```
Add to the result.
```

<a id="sym-1553148"></a>

## Audio::FLKFSAnalyzerResults::GetChannelLoudnessResults

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 99 · prototype

```
UE_API const TArray<FLKFSResult> & Audio::FLKFSAnalyzerResults::GetChannelLoudnessResults(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551322)

Комментарий исходника

```
Returns const reference to a FLKFSResult array for individual channel.
```

<a id="sym-1553149"></a>

## Audio::FLKFSAnalyzerResults::GetLoudnessResults

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 102 · prototype

```
UE_API const TArray<FLKFSResult> & Audio::FLKFSAnalyzerResults::GetLoudnessResults() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551323)

Комментарий исходника

```
Returns const reference to a FLKFSResult array associated with overall loudness.
```

<a id="sym-1553150"></a>

## Audio::FLKFSAnalyzer::FLKFSAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 123 · prototype

```
UE_API Audio::FLKFSAnalyzer::FLKFSAnalyzer(int32 InNumChannels,float InSampleRate,const FLKFSAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551311)

Комментарий исходника

```
Construct analyzer
```

<a id="sym-1553151"></a>

## Audio::FLKFSAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 126 · prototype

```
UE_API const FLKFSAnalyzerSettings & Audio::FLKFSAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551312)

Комментарий исходника

```
Return const reference to settings used inside this analyzer.
```

<a id="sym-1553152"></a>

## Audio::FLKFSAnalyzer::Analyze

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 129 · prototype

```
UE_API void Audio::FLKFSAnalyzer::Analyze(TArrayView<const float> InAudio,FLKFSAnalyzerResults & OutLKFSResults)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551313)

Комментарий исходника

```
Analyze audio to obtain LKFS values (see FLKFSAnalyzerResults and FLKFSResult for more details)
```

<a id="sym-1553153"></a>

## Audio::FLKFSAnalyzer::FLoudnessRange::FLoudnessRange

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 152 · function

```
Audio::FLKFSAnalyzer::FLoudnessRange::FLoudnessRange(uint32 InMaxShortTermHistorySize)
```

AST · строки 152–156

```
153 Инициализирует — : ShortTermEnergyHistory(InMaxShortTermHistorySize) , MaxShortTermHistorySize(InMaxShortTermHistorySize)
155 Пустое тело функции.
```

<a id="sym-1553154"></a>

## Audio::FLKFSAnalyzer::FLoudnessRange::AddShortTermEnergyMeasurement

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 158 · prototype

```
void Audio::FLKFSAnalyzer::FLoudnessRange::AddShortTermEnergyMeasurement(float InShortTermEnergy)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551324)

<a id="sym-1553155"></a>

## Audio::FLKFSAnalyzer::FLoudnessRange::CalculateLoudnessRange

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 160 · prototype

```
TOptional<FFloatInterval> Audio::FLKFSAnalyzer::FLoudnessRange::CalculateLoudnessRange() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551325)

<a id="sym-1553156"></a>

## Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToResult

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 170 · prototype

```
void Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToResult(FLKFSAnalyzerResults & OutResult)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551316)

<a id="sym-1553157"></a>

## Audio::FLKFSAnalyzer::AnalyzeSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 171 · prototype

```
void Audio::FLKFSAnalyzer::AnalyzeSlidingWindow(TAutoSlidingWindow<float> & InSlidingWindow,FLKFSAnalyzerResults & OutResult)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551314)

<a id="sym-1553158"></a>

## Audio::FLKFSAnalyzer::AnalyzeWindow

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 172 · prototype

```
void Audio::FLKFSAnalyzer::AnalyzeWindow(TArrayView<const float> InWindow)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551315)

<a id="sym-1553159"></a>

## Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToHistory

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 174 · prototype

```
void Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToHistory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551317)

<a id="sym-1553160"></a>

## Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 176 · prototype

```
void Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551318)

<a id="sym-1553161"></a>

## Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats

Source/Runtime/SignalProcessing/Public/DSP/LKFSAnalyzer.h, строка 177 · prototype

```
void Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats(const TCircularBuffer<float> & InHistory,int32 InOffset,int32 InStride,bool bInUpdateIntegratedLoudness,FAggregateLoudnessStats & OutStats,FLoudnessRange * LoudnessRange=nullptr) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551319)

<a id="sym-1553162"></a>

## Audio::LKFSUtils::TuneSlidingWindowHopSize

Source/Runtime/SignalProcessing/Public/DSP/LKFSUtils.h, строка 14 · prototype

```
UE_INTERNAL UE_API void Audio::LKFSUtils::TuneSlidingWindowHopSize(int32 InNumAnalysisHopFrames,int32 InNumSlidingWindowFrames,int32 & InNumSlidingWindowHopFrames,int32 & InNumAnalysisHopWindows)
```

Комментарий исходника

```
There may be multiple calls to the LoudnessAnalyzer to produce a single result.
The sliding window hop is tuned here so that it best matches the desired AnalysisPeriod
while maintaining between a 25% to 75% window overlap.
```

<a id="sym-1553163"></a>

## Audio::FLateReflectionsPlateOutputs::ResizeAndZero

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 27 · prototype

```
void Audio::FLateReflectionsPlateOutputs::ResizeAndZero(int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551331)

Комментарий исходника

```
Resizes and zero all buffers in structure.
```

<a id="sym-1553164"></a>

## Audio::FLateReflectionsPlateDelays::DefaultLeftDelays

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 113 · prototype

```
FLateReflectionsPlateDelays Audio::FLateReflectionsPlateDelays::DefaultLeftDelays(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551332)

Комментарий исходника

```
Default delay settings for left channel.
```

<a id="sym-1553165"></a>

## Audio::FLateReflectionsPlateDelays::DefaultRightDelays

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 116 · prototype

```
FLateReflectionsPlateDelays Audio::FLateReflectionsPlateDelays::DefaultRightDelays(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551333)

Комментарий исходника

```
Default delay settings for right channel.
```

<a id="sym-1553166"></a>

## Audio::FLateReflectionsPlate::FLateReflectionsPlate

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 124 · prototype

```
Audio::FLateReflectionsPlate::FLateReflectionsPlate(float InSampleRate,int32 InMaxNumInternalBufferSamples,const FLateReflectionsPlateDelays & InDelays)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551334)

Комментарий исходника

```
InMaxNumInternalBufferSamples sets the mmaximum number of samples in an internal buffer.
```

<a id="sym-1553167"></a>

## Audio::FLateReflectionsPlate::~FLateReflectionsPlate

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 129 · prototype

```
Audio::FLateReflectionsPlate::~FLateReflectionsPlate()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551335)

<a id="sym-1553168"></a>

## Audio::FLateReflectionsPlate::ProcessAudioFrames

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 136 · prototype

```
void Audio::FLateReflectionsPlate::ProcessAudioFrames(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InFeedbackSamples,const FAlignedFloatBuffer & InDelayModulations,FLateReflectionsPlateOutputs & OutPlateSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551336)

Комментарий исходника

```
Processing input samples. All input buffers must be of equal length.
InSamples contains previously unseen audio samples.
InFeedbackSamples contains the delay line output from the other plate.
InDelayModulations contains the fractional delay values per a sample to modulate the first all pass filters delay line.
OutPlateSamples is filled with audio from the various tap points and delay line output.
```

<a id="sym-1553169"></a>

## Audio::FLateReflectionsPlate::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 143 · prototype

```
void Audio::FLateReflectionsPlate::FlushAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551337)

Комментарий исходника

```
Flush internal audio to silence.
```

<a id="sym-1553170"></a>

## Audio::FLateReflectionsPlate::SetDensity

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 145 · prototype

```
void Audio::FLateReflectionsPlate::SetDensity(float InDensity)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551340)

<a id="sym-1553171"></a>

## Audio::FLateReflectionsPlate::SetDampening

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 146 · prototype

```
void Audio::FLateReflectionsPlate::SetDampening(float InDampening)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551338)

<a id="sym-1553172"></a>

## Audio::FLateReflectionsPlate::SetDecay

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 147 · prototype

```
void Audio::FLateReflectionsPlate::SetDecay(float InDecay)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551339)

<a id="sym-1553173"></a>

## Audio::FLateReflectionsPlate::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 151 · prototype

```
int32 Audio::FLateReflectionsPlate::GetNumInternalBufferSamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551341)

Комментарий исходника

```
The number of samples in an internal buffer. This describes the limit of how many values
are accessible via PeekDelayLineOutput(...)
```

<a id="sym-1553174"></a>

## Audio::FLateReflectionsPlate::PeekDelayLine

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 156 · prototype

```
void Audio::FLateReflectionsPlate::PeekDelayLine(int32 InNum,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551342)

Комментарий исходника

```
Retrieve the internal delay line data. The number of samples retrieved is limited to the
number of samples in the internal buffer. That amount can be determined by calling
"GetNumInternalBufferSamples()".
```

<a id="sym-1553175"></a>

## Audio::FLateReflectionsFastSettings::FLateReflectionsFastSettings

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 214 · prototype

```
Audio::FLateReflectionsFastSettings::FLateReflectionsFastSettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551328)

<a id="sym-1553176"></a>

## Audio::FLateReflectionsFastSettings::operator ==

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 216 · prototype

```
bool Audio::FLateReflectionsFastSettings::operator ==(const FLateReflectionsFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551329)

<a id="sym-1553177"></a>

## Audio::FLateReflectionsFastSettings::operator !=

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 218 · prototype

```
bool Audio::FLateReflectionsFastSettings::operator !=(const FLateReflectionsFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551330)

<a id="sym-1553178"></a>

## Audio::FLateReflectionsFast::FLateReflectionsFast

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 248 · prototype

```
Audio::FLateReflectionsFast::FLateReflectionsFast(float InSampleRate,int InMaxNumInternalBufferSamples,const FLateReflectionsFastSettings & InSettings=DefaultSettings)
```

Комментарий исходника

```
InMaxNumInternalBufferSamples sets the maximum possible number of samples in an internal
buffer. This only affectsinternal chunking and does not affect the number of samples that
can be sent to ProcessAudio(...),
```

<a id="sym-1553179"></a>

## Audio::FLateReflectionsFast::~FLateReflectionsFast

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 250 · prototype

```
Audio::FLateReflectionsFast::~FLateReflectionsFast()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551344)

<a id="sym-1553180"></a>

## Audio::FLateReflectionsFast::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 253 · prototype

```
void Audio::FLateReflectionsFast::SetSettings(const FLateReflectionsFastSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551346)

Комментарий исходника

```
Copies the reverb settings internally, clamps the internal copy and applies the clamped settings.
```

<a id="sym-1553181"></a>

## Audio::FLateReflectionsFast::ClampSettings

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 256 · prototype

```
void Audio::FLateReflectionsFast::ClampSettings(FLateReflectionsFastSettings & InOutSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551345)

Комментарий исходника

```
Alters settings to ensure they are within acceptable ranges.
```

<a id="sym-1553182"></a>

## Audio::FLateReflectionsFast::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 261 · prototype

```
void Audio::FLateReflectionsFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutLeftSamples,FAlignedFloatBuffer & OutRightSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551347)

Комментарий исходника

```
Create reverberation in OutSamples based upon InSamples.
OutSamples is a 2 channel audio buffer no matter the value of InNumChannels.
OutSamples is mixed with InSamples based upon gain.
```

<a id="sym-1553183"></a>

## Audio::FLateReflectionsFast::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 264 · prototype

```
void Audio::FLateReflectionsFast::FlushAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551348)

Комментарий исходника

```
Flush internal audio to silence.
```

<a id="sym-1553184"></a>

## Audio::FLateReflectionsFast::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 267 · prototype

```
void Audio::FLateReflectionsFast::ProcessAudioBuffer(const float * InSampleData,const int32 InNumFrames,const int32 InNumChannels,float * OutLeftSampleData,float * OutRightSampleData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551349)

<a id="sym-1553185"></a>

## Audio::FLateReflectionsFast::ApplySettings

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 269 · prototype

```
void Audio::FLateReflectionsFast::ApplySettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551350)

<a id="sym-1553186"></a>

## Audio::FLateReflectionsFast::GeneraterPlateModulations

Source/Runtime/SignalProcessing/Public/DSP/LateReflectionsFast.h, строка 271 · prototype

```
void Audio::FLateReflectionsFast::GeneraterPlateModulations(const int32 InNum,FAlignedFloatBuffer & OutLeftDelays,FAlignedFloatBuffer & OutRightDelays)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551351)

<a id="sym-1553187"></a>

## Audio::FLinearInterpFractionalDelay::FLinearInterpFractionalDelay

Source/Runtime/SignalProcessing/Public/DSP/LinearInterpFractionalDelay.h, строка 17 · prototype

```
Audio::FLinearInterpFractionalDelay::FLinearInterpFractionalDelay(int32 InMaxDelay,int32 InMaxNumInternalBufferSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551352)

Комментарий исходника

```
InMaxDelay sets the maximum allowable delay that this object can support. The minimum delay is 0.0
InNumInternalBufferSamples sets the maximum block processing size.
```

<a id="sym-1553188"></a>

## Audio::FLinearInterpFractionalDelay::~FLinearInterpFractionalDelay

Source/Runtime/SignalProcessing/Public/DSP/LinearInterpFractionalDelay.h, строка 18 · prototype

```
Audio::FLinearInterpFractionalDelay::~FLinearInterpFractionalDelay()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551353)

<a id="sym-1553189"></a>

## Audio::FLinearInterpFractionalDelay::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/LinearInterpFractionalDelay.h, строка 22 · prototype

```
void Audio::FLinearInterpFractionalDelay::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InDelays,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551355)

Комментарий исходника

```
Apply delay to InSamples. Fill OutSamples with data from the delay line at a delay of InDelay.
InDelay must be equal length to InSamples.
```

<a id="sym-1553190"></a>

## Audio::FLinearInterpFractionalDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/LinearInterpFractionalDelay.h, строка 25 · prototype

```
void Audio::FLinearInterpFractionalDelay::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551354)

Комментарий исходника

```
Set all values in internal delay line to zero.
```

<a id="sym-1553191"></a>

## Audio::FLinearInterpFractionalDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/LinearInterpFractionalDelay.h, строка 28 · prototype

```
void Audio::FLinearInterpFractionalDelay::ProcessAudioBlock(const float * InSamples,const float * InDelays,const int32 InNum,float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551356)

<a id="sym-1553192"></a>

## Audio::FLinkwitzRileyBandFilter::operator []

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 18 · function

```
FVariablePoleFilter & Audio::FLinkwitzRileyBandFilter::operator [](int32 InIndex)
```

Возвращает результат индексирования Filters значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Filters.

Границы Ctags · строки 18–18

```
18 Возвращает Filters[InIndex]
```

<a id="sym-1553193"></a>

## Audio::FMultibandBuffer::FMultibandBuffer

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 28 · prototype

```
Audio::FMultibandBuffer::FMultibandBuffer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553194"></a>

## Audio::FMultibandBuffer::FMultibandBuffer

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 30 · function

```
Audio::FMultibandBuffer::FMultibandBuffer(int32 InBands,int32 InSamples)
```

AST · строки 30–35

```
31 Инициализирует — : NumBands(InBands) , NumSamples(InSamples)
34 Вызывает Buffer.SetNumZeroed(InBands * InSamples)
```

<a id="sym-1553195"></a>

## Audio::FMultibandBuffer::Init

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 37 · function

```
void Audio::FMultibandBuffer::Init(int32 InBands,int32 InSamples)
```

AST · строки 37–43

```
39 Записывает в NumBands значение InBands
40 Записывает в NumSamples значение InSamples
42 Вызывает Buffer.SetNumZeroed(InBands * InSamples)
```

<a id="sym-1553196"></a>

## Audio::FMultibandBuffer::SetBands

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 45 · function

```
void Audio::FMultibandBuffer::SetBands(int32 InBands)
```

AST · строки 45–49

```
47 Записывает в NumBands значение InBands
48 Вызывает Reset()
```

<a id="sym-1553197"></a>

## Audio::FMultibandBuffer::SetSamples

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 51 · function

```
void Audio::FMultibandBuffer::SetSamples(int32 InSamples)
```

AST · строки 51–55

```
53 Записывает в NumSamples значение InSamples
54 Вызывает Reset()
```

<a id="sym-1553198"></a>

## Audio::FMultibandBuffer::Reset

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 58 · function

```
void Audio::FMultibandBuffer::Reset()
```

AST · строки 58–62

```
60 Вызывает Buffer.Reset(NumSamples * NumBands)
61 Вызывает Buffer.AddZeroed(NumSamples * NumBands)
```

<a id="sym-1553199"></a>

## Audio::FMultibandBuffer::operator []

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 64 · function

```
float * Audio::FMultibandBuffer::operator [](int32 BandIndex)
```

AST · строки 64–64

```
64 Возвращает &Buffer[BandIndex * NumSamples]
```

<a id="sym-1553200"></a>

## Audio::FLinkwitzRileyBandSplitter::FLinkwitzRileyBandSplitter

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 80 · function

```
Audio::FLinkwitzRileyBandSplitter::FLinkwitzRileyBandSplitter()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1553201"></a>

## Audio::FLinkwitzRileyBandSplitter::Init

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 83 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::Init(const int32 InChannels,const float InSampleRate,const EFilterOrder FilterOrder,const bool bInPhaseCompensate,const TArray<float> & InCrossovers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551357)

Комментарий исходника

```
initalize filters
```

<a id="sym-1553202"></a>

## Audio::FLinkwitzRileyBandSplitter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 89 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::ProcessAudioFrame(const float * InBuffer,FMultibandBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551358)

<a id="sym-1553203"></a>

## Audio::FLinkwitzRileyBandSplitter::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 90 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::ProcessAudioBuffer(const float * InBuffer,FMultibandBuffer & OutBuffer,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551359)

<a id="sym-1553204"></a>

## Audio::FLinkwitzRileyBandSplitter::SetCrossovers

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 92 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::SetCrossovers(const TArray<float> & InCrossoverFrequencies)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551360)

<a id="sym-1553205"></a>

## Audio::FLinkwitzRileyBandSplitter::CopyToBuffer

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 109 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::CopyToBuffer(float * Destination,const float * Origin,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551361)

<a id="sym-1553206"></a>

## Audio::FLinkwitzRileyBandSplitter::InvertBuffer

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 110 · prototype

```
void Audio::FLinkwitzRileyBandSplitter::InvertBuffer(float * Buffer,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551362)

<a id="sym-1553207"></a>

## Audio::FLinkwitzRileyBandSplitter::GetQ

Source/Runtime/SignalProcessing/Public/DSP/LinkwitzRileyBandSplitter.h, строка 111 · prototype

```
float Audio::FLinkwitzRileyBandSplitter::GetQ(EFilterOrder InFilterOrder)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551363)

<a id="sym-1553208"></a>

## Audio::FLongDelayAPF::FLongDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 19 · prototype

```
Audio::FLongDelayAPF::FLongDelayAPF(float InG,int32 InNumDelaySamples,int32 InMaxNumInternalBufferSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551364)

Комментарий исходника

```
InG is the filter coefficient used in the long delay all pass filter.
InNumDelaySamples is the delay line length in samples.
InMaxNumInternalBufferSamples is the maximum internal block size used internally.
```

<a id="sym-1553209"></a>

## Audio::FLongDelayAPF::~FLongDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 22 · prototype

```
Audio::FLongDelayAPF::~FLongDelayAPF()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551365)

Комментарий исходника

```
Destructor
```

<a id="sym-1553210"></a>

## Audio::FLongDelayAPF::SetG

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 25 · function

```
void Audio::FLongDelayAPF::SetG(float InG)
```

Выполняет присваивание G из InG. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в G значение InG
```

<a id="sym-1553211"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 28 · prototype

```
void Audio::FLongDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551367)

Комментарий исходника

```
Process InSamples and place filtered data in OutSamples
```

<a id="sym-1553212"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 31 · prototype

```
void Audio::FLongDelayAPF::ProcessAudio(FAlignedFloatBuffer & Samples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551366)

Комментарий исходника

```
Process Samples in place
```

<a id="sym-1553213"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 35 · prototype

```
void Audio::FLongDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples,FAlignedFloatBuffer & OutDelaySamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551368)

Комментарий исходника

```
Process InSamples and place filtered data in OutSamples and delay line samples in OutDelaySamples.
The OutDelaySamples correspond to "w[n] = InSamples[n] + InG * w[n - InDelay]"
```

<a id="sym-1553214"></a>

## Audio::FLongDelayAPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 38 · prototype

```
void Audio::FLongDelayAPF::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551370)

Комментарий исходника

```
Sets delay line values to zero.
```

<a id="sym-1553215"></a>

## Audio::FLongDelayAPF::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 43 · prototype

```
void Audio::FLongDelayAPF::ProcessAudioBlock(const float * InSamples,const float * InDelaySamples,const int32 InNum,float * OutSamples,float * OutDelaySamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551369)

Комментарий исходника

```
Performs all pass filtering on an audio block of BlockSize samples are less.
InNum must be less than or equal to BlockSize.
```

<a id="sym-1553216"></a>

## Audio::FLongDelayAPF::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Public/DSP/LongDelayAPF.h, строка 45 · prototype

```
int32 Audio::FLongDelayAPF::GetNumInternalBufferSamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551371)

<a id="sym-1553217"></a>

## Audio::GetEqualLoudnessAWeigthForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 25 · prototype

```
UE_API float Audio::GetEqualLoudnessAWeigthForFrequency(const float Freq)
```

Комментарий исходника

```
Generate equal loudness weight for magnitude spectrum using curve A
```

<a id="sym-1553218"></a>

## Audio::GetEqualLoudnessBWeigthForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 28 · prototype

```
UE_API float Audio::GetEqualLoudnessBWeigthForFrequency(const float Freq)
```

Комментарий исходника

```
Generate equal loudness weight for magnitude spectrum using curve B
```

<a id="sym-1553219"></a>

## Audio::GetEqualLoudnessCWeigthForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 31 · prototype

```
UE_API float Audio::GetEqualLoudnessCWeigthForFrequency(const float Freq)
```

Комментарий исходника

```
Generate equal loudness weight for magnitude spectrum using curve C
```

<a id="sym-1553220"></a>

## Audio::GetEqualLoudnessDWeigthForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 34 · prototype

```
UE_API float Audio::GetEqualLoudnessDWeigthForFrequency(const float Freq)
```

Комментарий исходника

```
Generate equal loudness weight for magnitude spectrum using curve D
```

<a id="sym-1553221"></a>

## Audio::GetEqualLoudnessNoneWeigthForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 37 · prototype

```
UE_API float Audio::GetEqualLoudnessNoneWeigthForFrequency(const float Freq)
```

Комментарий исходника

```
Generate equal loudness weight for magnitude spectrum using curve None
```

<a id="sym-1553222"></a>

## Audio::FLoudnessAnalyzer::FLoudnessAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 94 · prototype

```
UE_API Audio::FLoudnessAnalyzer::FLoudnessAnalyzer(float InSampleRate,const FLoudnessAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551379)

Комментарий исходника

```
Construct analyzer
```

<a id="sym-1553223"></a>

## Audio::FLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 100 · prototype

```
UE_API float Audio::FLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InSampleView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551381)

Комментарий исходника

```
Calculate the perceptual energy for the input samples.  The number of 
input samples must be equal to the FFTSize supplied in FLoudnessAnalyzerSettings.
```

<a id="sym-1553224"></a>

## Audio::FLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 106 · prototype

```
UE_API float Audio::FLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InSampleView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551382)

Комментарий исходника

```
Calculate the loudness for the input samples.  The number of  input samples must 
be equal to the FFTSize supplied in FLoudnessAnalyzerSettings.
```

<a id="sym-1553225"></a>

## Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 111 · prototype

```
UE_API float Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(float InPerceptualEnergy)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551383)

Комментарий исходника

```
Convert from perceptual energy to loudness [Loudness = 10 * log_10(Energy)]
```

<a id="sym-1553226"></a>

## Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 116 · prototype

```
UE_API float Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(float InPerceptualEnergy)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551384)

Комментарий исходника

```
Convert from perceptual energy to loudness [LKFS = -0.691 + 10 * log_10(Energy)]
```

<a id="sym-1553227"></a>

## Audio::FLoudnessAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 121 · prototype

```
UE_API const FLoudnessAnalyzerSettings & Audio::FLoudnessAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551380)

Комментарий исходника

```
Return const reference to settings used inside this analyzer.
```

<a id="sym-1553228"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScaling

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 124 · prototype

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScaling() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551386)

<a id="sym-1553229"></a>

## Audio::FLoudnessAnalyzer::GetEqualLoudnessWeightForFrequency

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 125 · prototype

```
float Audio::FLoudnessAnalyzer::GetEqualLoudnessWeightForFrequency(float InHz) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551385)

<a id="sym-1553230"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScalingBackCompatible

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 126 · prototype

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScalingBackCompatible() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551387)

<a id="sym-1553231"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScalingCorrected

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 127 · prototype

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScalingCorrected() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551388)

<a id="sym-1553232"></a>

## Audio::FLoudnessAnalyzer::CalculateWindowEnergyScaling

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 128 · prototype

```
float Audio::FLoudnessAnalyzer::CalculateWindowEnergyScaling() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551389)

<a id="sym-1553233"></a>

## Audio::FMultichannelLoudnessAnalyzer::FMultichannelLoudnessAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 163 · prototype

```
UE_API Audio::FMultichannelLoudnessAnalyzer::FMultichannelLoudnessAnalyzer(float InSampleRate,const FLoudnessAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551390)

Комментарий исходника

```
Construct analyzer.
```

<a id="sym-1553234"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 178 · prototype

```
UE_API float Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InSampleView,const int32 InNumChannels,TArray<float> & OutChannelEnergies)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551391)

Комментарий исходника

```
Calculate perceptual energy. 

InSampleView		  InSampleView is expected to contain interleaved audio with 
                   (InSettings.FFTSize * InNumChannels) number of samples.

InNumChannels      Number of input channels.

OutChannelEnergies Will be populated with energies on a per channel basis.

The overall perceptual energy is returned.
```

<a id="sym-1553235"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 192 · prototype

```
UE_API float Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InSampleView,const int32 InNumChannels,TArrayView<float> OutChannelEnergies)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551392)

Комментарий исходника

```
Calculate perceptual energy. 

InSampleView		  InSampleView is expected to contain interleaved audio with 
                   (InSettings.FFTSize * InNumChannels) number of samples.

InNumChannels      Number of input channels.

OutChannelEnergies Will be populated with energies on a per channel basis.

The overall perceptual energy is returned.
```

<a id="sym-1553236"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 207 · prototype

```
UE_API float Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InSampleView,const int32 InNumChannels,TArray<float> & OutChannelLoudness)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551393)

Комментарий исходника

```
Calculate loudness

InSampleView		  InSampleView is expected to contain interleaved audio with 
                   (InSettings.FFTSize * InNumChannels) number of samples.

InNumChannels      Number of input channels.

OutChannelLoudness Will be populated with energies on a per channel basis.

The overall loudness is returned.
```

<a id="sym-1553237"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 221 · prototype

```
UE_API float Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InSampleView,const int32 InNumChannels,TArrayView<float> OutChannelLoudness)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551394)

Комментарий исходника

```
Calculate loudness

InSampleView		  InSampleView is expected to contain interleaved audio with 
                   (InSettings.FFTSize * InNumChannels) number of samples.

InNumChannels      Number of input channels.

OutChannelLoudness Will be populated with energies on a per channel basis.

The overall loudness is returned.
```

<a id="sym-1553238"></a>

## Audio::FMultichannelLoudnessAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 226 · prototype

```
UE_API const FLoudnessAnalyzerSettings & Audio::FMultichannelLoudnessAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551396)

Комментарий исходника

```
Return const reference to settings used inside this analyzer.
```

<a id="sym-1553239"></a>

## Audio::FMultichannelLoudnessAnalyzer::InitializeChannelWeights

Source/Runtime/SignalProcessing/Public/DSP/LoudnessAnalyzer.h, строка 229 · prototype

```
void Audio::FMultichannelLoudnessAnalyzer::InitializeChannelWeights(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551395)

<a id="sym-1553240"></a>

## Audio::MelToHz

Source/Runtime/SignalProcessing/Public/DSP/MelScale.h, строка 12 · prototype

```
float Audio::MelToHz(float InMel)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551398)

Комментарий исходника

```
Convert a mel frequency to a frequency in hz.
```

<a id="sym-1553241"></a>

## Audio::HzToMel

Source/Runtime/SignalProcessing/Public/DSP/MelScale.h, строка 15 · prototype

```
float Audio::HzToMel(float InHz)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551399)

Комментарий исходника

```
Convert  a frequency in hz to a mel frequency.
```

<a id="sym-1553242"></a>

## Audio::FMelSpectrumKernelSettings::FMelSpectrumKernelSettings

Source/Runtime/SignalProcessing/Public/DSP/MelScale.h, строка 35 · function

```
Audio::FMelSpectrumKernelSettings::FMelSpectrumKernelSettings()
```

AST · строки 35–41

```
36 Инициализирует — : NumBands(26) , KernelMinCenterFreq(100.f) , KernelMaxCenterFreq(10000.f) , Normalization(EMelNormalization::EqualEnergy) , BandWidthStretch(1.f)
41 Пустое тело функции.
```

<a id="sym-1553243"></a>

## Audio::NewMelSpectrumKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/MelScale.h, строка 44 · prototype

```
TUniquePtr<FContiguousSparse2DKernelTransform> Audio::NewMelSpectrumKernelTransform(const FMelSpectrumKernelSettings & InSettings,const int32 InFFTSize,const float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551400)

<a id="sym-1553244"></a>

## Audio::ScaleDegreeSet::ScaleDegreeSet

Source/Runtime/SignalProcessing/Public/DSP/MidiNoteQuantizer.h, строка 69 · prototype

```
Audio::ScaleDegreeSet::ScaleDegreeSet(const TArray<float> & InScaleDegrees,const TArray<float> & InChordTones={})
```

[Разбор связанной реализации](symbols-1552.md#sym-1551401)

Комментарий исходника

```
ctor
```

<a id="sym-1553245"></a>

## Audio::ScaleDegreeSet::GetScaleDegreeSet

Source/Runtime/SignalProcessing/Public/DSP/MidiNoteQuantizer.h, строка 71 · prototype

```
TArrayView<float> Audio::ScaleDegreeSet::GetScaleDegreeSet(bool bChordTonesOnlyIfApplicable=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551402)

<a id="sym-1553246"></a>

## Audio::FMidiNoteQuantizer::QuantizeMidiNote

Source/Runtime/SignalProcessing/Public/DSP/MidiNoteQuantizer.h, строка 81 · prototype

```
float Audio::FMidiNoteQuantizer::QuantizeMidiNote(const float InNote,const float InRoot,EMusicalScale::Scale InScale,bool bChordTonesOnlyIfApplicable=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551403)

<a id="sym-1553247"></a>

## Audio::FMidiNoteQuantizer::QuantizeMidiNote

Source/Runtime/SignalProcessing/Public/DSP/MidiNoteQuantizer.h, строка 82 · prototype

```
float Audio::FMidiNoteQuantizer::QuantizeMidiNote(const float InNote,const float InRoot,const TArrayView<float> InScaleDegrees,const float InSemitoneScaleRange=12.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551404)

<a id="sym-1553248"></a>

## Audio::FMidiNoteQuantizer::QuantizeValueToScaleDegree

Source/Runtime/SignalProcessing/Public/DSP/MidiNoteQuantizer.h, строка 85 · prototype

```
float Audio::FMidiNoteQuantizer::QuantizeValueToScaleDegree(const float InValue,const TArrayView<float> InScaleDegrees,const float InSemitoneScaleRange=12.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551405)

<a id="sym-1553249"></a>

## Audio::FPatchSource::FPatchSource

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 13 · function

```
Audio::FPatchSource::FPatchSource()
```

AST · строки 13–15

```
14 Инициализирует — : Id(INDEX_NONE)
15 Пустое тело функции.
```

<a id="sym-1553250"></a>

## Audio::FPatchSource::FPatchSource

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 17 · function

```
Audio::FPatchSource::FPatchSource(const uint32 InId)
```

AST · строки 17–19

```
18 Инициализирует — : Id(InId)
19 Пустое тело функции.
```

<a id="sym-1553251"></a>

## Audio::FPatchSource::SetName

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 21 · function

```
void Audio::FPatchSource::SetName(const FString & InName)
```

AST · строки 21–26

```
23 Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
24   Записывает в Name значение InName
```

<a id="sym-1553252"></a>

## Audio::FPatchDestination::FPatchDestination

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 38 · function

```
Audio::FPatchDestination::FPatchDestination()
```

AST · строки 38–42

```
39 Инициализирует — : Id(INDEX_NONE) , Stage(INDEX_NONE) , Depth(0.0f)
42 Пустое тело функции.
```

<a id="sym-1553253"></a>

## Audio::FPatchDestination::FPatchDestination

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 44 · function

```
Audio::FPatchDestination::FPatchDestination(const uint32 InId)
```

AST · строки 44–48

```
45 Инициализирует — : Id(InId) , Stage(INDEX_NONE) , Depth(0.0f)
48 Пустое тело функции.
```

<a id="sym-1553254"></a>

## Audio::FPatchDestination::SetName

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 55 · function

```
void Audio::FPatchDestination::SetName(const FString & InName)
```

AST · строки 55–60

```
57 Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
58   Записывает в Name значение InName
```

<a id="sym-1553255"></a>

## Audio::FPatch::FPatch

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 69 · function

```
Audio::FPatch::FPatch()
```

AST · строки 69–73

```
70 Инициализирует — : Source(INDEX_NONE) , bEnabled(true)
72 Пустое тело функции.
```

<a id="sym-1553256"></a>

## Audio::FPatch::FPatch

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 75 · function

```
Audio::FPatch::FPatch(const FPatchSource & InSourceId,const FPatchDestination & InDestinationId)
```

AST · строки 75–80

```
76 Инициализирует — : Source(InSourceId) , bEnabled(true)
79 Вызывает Destinations.Add(InDestinationId)
```

<a id="sym-1553257"></a>

## Audio::FPatch::SetName

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 82 · function

```
void Audio::FPatch::SetName(const FString & InName)
```

AST · строки 82–87

```
84 Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
85   Записывает в Name значение InName
```

<a id="sym-1553258"></a>

## Audio::FModulationMatrix::FModulationMatrix

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 104 · prototype

```
Audio::FModulationMatrix::FModulationMatrix()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551406)

<a id="sym-1553259"></a>

## Audio::FModulationMatrix::~FModulationMatrix

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 105 · prototype

```
Audio::FModulationMatrix::~FModulationMatrix()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551407)

<a id="sym-1553260"></a>

## Audio::FModulationMatrix::Init

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 108 · prototype

```
void Audio::FModulationMatrix::Init(const int32 NumVoices)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551408)

Комментарий исходника

```
Initialize the modulation matrix with the desired number of voices
```

<a id="sym-1553261"></a>

## Audio::FModulationMatrix::GetNumPatches

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 111 · prototype

```
int32 Audio::FModulationMatrix::GetNumPatches(const int32 VoiceId) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551409)

Комментарий исходника

```
Returns the number of patch connections
```

<a id="sym-1553262"></a>

## Audio::FModulationMatrix::CreatePatchSource

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 114 · prototype

```
FPatchSource Audio::FModulationMatrix::CreatePatchSource(const int32 VoiceId)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551410)

Комментарий исходника

```
Creates a new patch source object and returns the patch source id
```

<a id="sym-1553263"></a>

## Audio::FModulationMatrix::CreatePatchDestination

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 117 · prototype

```
FPatchDestination Audio::FModulationMatrix::CreatePatchDestination(const int32 VoiceId,const int32 Stage,const float DefaultDepth)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551411)

Комментарий исходника

```
Crates a new patch destination object and returns the patch destination id
```

<a id="sym-1553264"></a>

## Audio::FModulationMatrix::AddPatch

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 120 · prototype

```
bool Audio::FModulationMatrix::AddPatch(const int32 VoiceId,FPatch * Patch)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551413)

Комментарий исходника

```
Adds a new patch connection between one source and one or more destinations
```

<a id="sym-1553265"></a>

## Audio::FModulationMatrix::RemovePatch

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 123 · prototype

```
bool Audio::FModulationMatrix::RemovePatch(const int32 VoiceId,FPatch * Patch)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551414)

Комментарий исходника

```
Removes the given patch connection between a source and one or more destinations
```

<a id="sym-1553266"></a>

## Audio::FModulationMatrix::ResetPatchSourceState

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 126 · prototype

```
void Audio::FModulationMatrix::ResetPatchSourceState()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551415)

Комментарий исходника

```
Reset all patch state
```

<a id="sym-1553267"></a>

## Audio::FModulationMatrix::ClearPatches

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 129 · prototype

```
void Audio::FModulationMatrix::ClearPatches(const int32 VoiceId)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551416)

Комментарий исходника

```
Clear all patch connections
```

<a id="sym-1553268"></a>

## Audio::FModulationMatrix::SetSourceValue

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 132 · prototype

```
bool Audio::FModulationMatrix::SetSourceValue(const int32 VoiceId,const FPatchSource & Source,const float Value)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551417)

Комментарий исходника

```
Set the modulation source value of the given id
```

<a id="sym-1553269"></a>

## Audio::FModulationMatrix::GetDestinationValue

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 135 · prototype

```
bool Audio::FModulationMatrix::GetDestinationValue(const int32 VoiceId,const FPatchDestination & Destination,float & OutValue) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551418)

Комментарий исходника

```
Get the modulation destination value of the given destination id
```

<a id="sym-1553270"></a>

## Audio::FModulationMatrix::Update

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 138 · prototype

```
void Audio::FModulationMatrix::Update(const int32 VoiceId,const int32 Stage=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551420)

Комментарий исходника

```
Perform the matrix update. Optionally do only a given stage.
```

<a id="sym-1553271"></a>

## Audio::FModulationMatrix::ResetDestinations

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 142 · prototype

```
void Audio::FModulationMatrix::ResetDestinations(const int32 VoiceId)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551419)

<a id="sym-1553272"></a>

## Audio::FModulationMatrix::ValidatePatch

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 143 · prototype

```
bool Audio::FModulationMatrix::ValidatePatch(const int32 VoiceId,FPatch * Patch)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551412)

<a id="sym-1553273"></a>

## Audio::FModulationMatrix::FDestData::FDestData

Source/Runtime/SignalProcessing/Public/DSP/ModulationMatrix.h, строка 157 · function

```
Audio::FModulationMatrix::FDestData::FDestData()
```

AST · строки 157–160

```
158 Инициализирует — : Value(0.0f) , bDirty(false)
160 Пустое тело функции.
```

<a id="sym-1553274"></a>

## Audio::MakeMultiMonoPointersFromView

Source/Runtime/SignalProcessing/Public/DSP/MultiMono.h, строка 24 · function

```
TStackArrayOfPointers<T> Audio::MakeMultiMonoPointersFromView(TArrayView<T> InMultiMono,const int32 InNumFrames,const int32 InNumChannels)
```

AST · строки 24–37

```
26 Вызывает checkSlow(InNumChannels <= MaxStackMultiMonoChannels)
27 Вызывает checkSlow(InNumChannels > 0)
28 Вызывает checkSlow(InMultiMono.GetData())
29 Вызывает checkSlow(InMultiMono.Num() % InNumFrames == 0 && InMultiMono.Num() >= InNumFrames)
30 Объявляет — TStackArrayOfPointers<T> ArrayOfPointers;
31 Вызывает ArrayOfPointers.SetNum(InNumChannels)
32 Цикл — for (int32 i = 0; i < InNumChannels; ++i)
34   Записывает в ArrayOfPointers[i] значение InMultiMono.GetData() + (InNumFrames * i)
36 Возвращает ArrayOfPointers
```

<a id="sym-1553275"></a>

## Audio::MultiMonoMixUpOrDown

Source/Runtime/SignalProcessing/Public/DSP/MultiMono.h, строка 48 · prototype

```
void Audio::MultiMonoMixUpOrDown(TArrayView<const float> InSrc,const TArrayView<float> InDst,const int32 NumFrames,TArrayView<const float> MixGains,const int32 NumSrcChannels,const int32 NumDstChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551421)

Комментарий исходника

```
Given a Matrix of Gains (produced by calling ChannelMap.cpp (Audio::Create2DChannelMap), Mix Up/Down Source into Destination.
@param InSrc ArrayView to Source (Multi-mono)
@param InDst ArrayView to Destination (Mult-mono).
@param NumFrames Number of Frames in Each Channel.
@param MixGains Matrix of Gains (in Row Major Format, see Create2DChannelMap). [NumDstChannels*NumSrcChannels]
@param NumDstChannels Num Of Destination Channels.
@param NumSrcChannels Num Of Source Channels.
```

<a id="sym-1553276"></a>

## Audio::MultiMonoMixUpOrDown

Source/Runtime/SignalProcessing/Public/DSP/MultiMono.h, строка 52 · prototype

```
void Audio::MultiMonoMixUpOrDown(TArrayView<const float * > InSrc,TArrayView<float * > InDst,const int32 NumFrames,TArrayView<const float> MixGains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551422)

<a id="sym-1553277"></a>

## Audio::SetMultichannelBufferSize

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 29 · prototype

```
void Audio::SetMultichannelBufferSize(int32 InNumChannels,int32 InNumFrames,FMultichannelBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551425)

Комментарий исходника

```
Set the number of channels and frames for a multichannel buffer.

@param InNumChannels - Number of channels to hold in the buffer.
@param InNumFrames - Number of frames to hold in the buffer.
@param OutBuffer - Buffer to resize.
```

<a id="sym-1553278"></a>

## Audio::SetMultichannelCircularBufferCapacity

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 37 · prototype

```
void Audio::SetMultichannelCircularBufferCapacity(int32 InNumChannels,int32 InNumFrames,FMultichannelCircularBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551426)

Комментарий исходника

```
Set the number of channels and capacity for a multichannel circular buffer.

@param InNumChannels - Number of channels to hold in the buffer.
@param InNumFrames - Maximum number of frames the buffer can hold.
@param OutBuffer - Buffer to resize.
```

<a id="sym-1553279"></a>

## Audio::SetMultichannelBufferSize

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 44 · prototype

```
void Audio::SetMultichannelBufferSize(int32 InNumFrames,FMultichannelBuffer & OutBuffer)
```

Комментарий исходника

```
Set the number of frames for a multichannel buffer.

@param InNumFrames - Number of frames to hold in the buffer.
@param OutBuffer - Buffer to resize.
```

<a id="sym-1553280"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 48 · prototype

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551427)

Комментарий исходника

```
Return the number of frames in the buffer. It is expected that each channel
contains the same number of frames.
```

<a id="sym-1553281"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 52 · prototype

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelCircularBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551428)

Комментарий исходника

```
Return the number of frames in the buffer. It is expected that each channel
contains the same number of frames.
```

<a id="sym-1553282"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 56 · prototype

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelBufferView & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551429)

Комментарий исходника

```
Return the number of frames in the buffer. It is expected that each channel
contains the same number of frames.
```

<a id="sym-1553283"></a>

## Audio::MakeMultichannelBufferView

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 59 · prototype

```
FMultichannelBufferView Audio::MakeMultichannelBufferView(FMultichannelBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551430)

Комментарий исходника

```
Creates a FMultichannelBufferView from a FMultichannelBuffer.
```

<a id="sym-1553284"></a>

## Audio::MakeMultichannelBufferView

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 62 · prototype

```
FMultichannelBufferView Audio::MakeMultichannelBufferView(FMultichannelBuffer & InBuffer,int32 InStartFrameIndex,int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551431)

Комментарий исходника

```
Creates a FMultichannelBufferView from a FMultichannelBuffer.
```

<a id="sym-1553285"></a>

## Audio::SliceMultichannelBufferView

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 65 · prototype

```
FMultichannelBufferView Audio::SliceMultichannelBufferView(const FMultichannelBufferView & View,int32 InStartFrameIndex,int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551432)

Комментарий исходника

```
Slice a multichannel buffer view to a given frame range.
```

<a id="sym-1553286"></a>

## Audio::ShiftMultichannelBufferView

Source/Runtime/SignalProcessing/Public/DSP/MultichannelBuffer.h, строка 68 · prototype

```
void Audio::ShiftMultichannelBufferView(int32 InNumFrames,FMultichannelBufferView & View)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551433)

Комментарий исходника

```
Shift the start frame of a multichannel buffer view to a given number of frames.
```

<a id="sym-1553287"></a>

## Audio::FMultichannelLinearResampler::FMultichannelLinearResampler

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 24 · prototype

```
Audio::FMultichannelLinearResampler::FMultichannelLinearResampler(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551434)

Комментарий исходника

```
Construct a linear resampler.

@param InNumChannel - Number of audio channels in input and output buffers.
```

<a id="sym-1553288"></a>

## Audio::FMultichannelLinearResampler::SetFrameRatio

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 33 · prototype

```
void Audio::FMultichannelLinearResampler::SetFrameRatio(float InRatio,int32 InNumFramesToInterpolate=0)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551435)

Комментарий исходника

```
Sets the number of input frames to read per an output frame. 0.5 is 
half speed, 1.f is normal speed, 2.0 is double speed.

@param InRatio - Ratio of input frames consumed per an output frame produced. 
@param InNumFramesToInterpolate - Number of output frames over which 
                                  to interpolate the frame ratio.
```

<a id="sym-1553289"></a>

## Audio::FMultichannelLinearResampler::MapInputFrameToOutputFrame

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 44 · prototype

```
float Audio::FMultichannelLinearResampler::MapInputFrameToOutputFrame(float InInputFrameIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551437)

Комментарий исходника

```
Translates an input frame index to an output frame index given the
state of the resampler. 

Note: Indices are relative to the buffers passed to `ProcessAudio(...)`.
The resampler does not maintain a sample counter between calls to `ProcessAudio(...)`.

@param InInputFrameIndex - Index of input frame.
@return Index of output frame.
```

<a id="sym-1553290"></a>

## Audio::FMultichannelLinearResampler::MapOutputFrameToInputFrame

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 55 · prototype

```
float Audio::FMultichannelLinearResampler::MapOutputFrameToInputFrame(float InOutputFrameIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551436)

Комментарий исходника

```
Translates an output frame index to an input frame index given the
state of the resampler. 

Note: Indices are relative to the buffers passed to `ProcessAudio(...)`.
The resampler does not maintain a sample counter between calls to `ProcessAudio(...)`.

@param InOutputFrameIndex - Index of output frame.
@return Index of input frame.
```

<a id="sym-1553291"></a>

## Audio::FMultichannelLinearResampler::GetNumInputFramesNeededToProduceOutputFrames

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 63 · prototype

```
int32 Audio::FMultichannelLinearResampler::GetNumInputFramesNeededToProduceOutputFrames(int32 InNumOutputFrames) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551438)

Комментарий исходника

```
Returns the minimum number of input frames needed to produce the desired
number of output frames given the current state of the resampler. 

@param InNumOutputFrames - The desired number of output frames.
@return The minimum number of input frames.
```

<a id="sym-1553292"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 76 · prototype

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio(FMultichannelCircularBuffer & InAudio,FMultichannelBuffer & OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551441)

Комментарий исходника

```
Consumes audio from the input buffer and produces audio in the output buffer.
The desired number of frames to produce is determined by the output audio buffer
size. For the desired number of samples to be produced, the input audio must have the minimum 
number of frames needed to produce the output frames (see `GetNumInputFramesNeededToProduceOutputFrames(...)`).
Input samples which are no longer needed are removed from the input buffer.

@param InAudio - Multichannel circular buffer of input audio.
@param OutAudio - Multichannel buffer of output audio.

@return Actual number of frames produced.
```

<a id="sym-1553293"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 77 · prototype

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio(FMultichannelCircularBuffer & InAudio,FMultichannelBufferView & OutAudio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1553294"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudioInternal

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 82 · prototype

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudioInternal(FMultichannelCircularBuffer & InAudio,OutputMultichannelBufferType & OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551440)

<a id="sym-1553295"></a>

## Audio::FMultichannelLinearResampler::ProcessChannelAudioInternal

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 85 · prototype

```
float Audio::FMultichannelLinearResampler::ProcessChannelAudioInternal(TArrayView<const float> InAudio,TArrayView<float> OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551443)

<a id="sym-1553296"></a>

## Audio::FMultichannelLinearResampler::GetNumBufferFramesToProduceOutputFrames

Source/Runtime/SignalProcessing/Public/DSP/MultichannelLinearResampler.h, строка 86 · prototype

```
int32 Audio::FMultichannelLinearResampler::GetNumBufferFramesToProduceOutputFrames(int32 InNumOutputFrames) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551439)

<a id="sym-1553297"></a>

## Audio::FPatchOutput::FPatchOutput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 35 · prototype

```
Audio::FPatchOutput::FPatchOutput(int32 InMaxCapacity,float InGain=1.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551444)

<a id="sym-1553298"></a>

## Audio::FPatchOutput::FPatchOutput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 38 · prototype

```
Audio::FPatchOutput::FPatchOutput()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551445)

Комментарий исходника

```
The default constructor will result in an uninitialized, disconnected patch point.
```

<a id="sym-1553299"></a>

## Audio::FPatchOutput::~FPatchOutput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 40 · prototype

```
Audio::FPatchOutput::~FPatchOutput()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551446)

<a id="sym-1553300"></a>

## Audio::FPatchOutput::PopAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 43 · prototype

```
int32 Audio::FPatchOutput::PopAudio(float * OutBuffer,int32 NumSamples,bool bUseLatestAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551447)

Комментарий исходника

```
Copies the minimum of NumSamples or however many samples are available into OutBuffer. Returns the number of samples copied, or -1 if this output's corresponding input has been destroyed.
```

<a id="sym-1553301"></a>

## Audio::FPatchOutput::MixInAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 46 · prototype

```
int32 Audio::FPatchOutput::MixInAudio(float * OutBuffer,int32 NumSamples,bool bUseLatestAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551451)

Комментарий исходника

```
Sums the minimum of NumSamples or however many samples are available into OutBuffer. Returns the number of samples summed into OutBuffer.
```

<a id="sym-1553302"></a>

## Audio::FPatchOutput::GetNumSamplesAvailable

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 49 · prototype

```
int32 Audio::FPatchOutput::GetNumSamplesAvailable() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551452)

Комментарий исходника

```
Returns the current number of samples buffered on this output.
```

<a id="sym-1553303"></a>

## Audio::FPatchOutput::GetNumSamplesOverhead

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 52 · prototype

```
int32 Audio::FPatchOutput::GetNumSamplesOverhead() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551453)

Комментарий исходника

```
Returns the amount of space available in this output.
```

<a id="sym-1553304"></a>

## Audio::FPatchOutput::WaitUntilNumSamplesAvailable

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 55 · prototype

```
bool Audio::FPatchOutput::WaitUntilNumSamplesAvailable(int32 NumSamples,uint32 TimeOutMilliseconds=MAX_uint32)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551454)

Комментарий исходника

```
Pauses the current thread until there are the given number of samples available to pop. Will return true if it succeeded, false if it timed out.
```

<a id="sym-1553305"></a>

## Audio::FPatchOutput::IsInputStale

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 58 · prototype

```
bool Audio::FPatchOutput::IsInputStale() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551448)

Комментарий исходника

```
Returns true if the input for this patch has been destroyed.
```

<a id="sym-1553306"></a>

## Audio::FPatchOutput::PushAudioToInternalBuffer

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 65 · prototype

```
int32 Audio::FPatchOutput::PushAudioToInternalBuffer(const float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551449)

<a id="sym-1553307"></a>

## Audio::FPatchOutput::EmptyInternalBuffer

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 67 · prototype

```
void Audio::FPatchOutput::EmptyInternalBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551450)

<a id="sym-1553308"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 102 · prototype

```
Audio::FPatchInput::FPatchInput(const FPatchOutputStrongPtr & InOutput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551455)

Комментарий исходника

```
PatchInputs can only be created from explicit outputs.
```

<a id="sym-1553309"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 103 · prototype

```
Audio::FPatchInput::FPatchInput(const FPatchInput & Other)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551456)

<a id="sym-1553310"></a>

## Audio::FPatchInput::operator =

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 104 · prototype

```
FPatchInput & Audio::FPatchInput::operator =(const FPatchInput & Other)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551458)

<a id="sym-1553311"></a>

## Audio::FPatchInput::operator =

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 105 · prototype

```
FPatchInput & Audio::FPatchInput::operator =(FPatchInput && Other)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551459)

<a id="sym-1553312"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 106 · prototype

```
Audio::FPatchInput::FPatchInput(FPatchInput && Other)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551457)

<a id="sym-1553313"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 109 · prototype

```
Audio::FPatchInput::FPatchInput()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553314"></a>

## Audio::FPatchInput::~FPatchInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 111 · prototype

```
Audio::FPatchInput::~FPatchInput()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551460)

<a id="sym-1553315"></a>

## Audio::FPatchInput::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 117 · prototype

```
int32 Audio::FPatchInput::PushAudio(const float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551461)

Комментарий исходника

```
Pushes audio from InBuffer to the corresponding FPatchOutput.
 Pushes zeros if InBuffer is nullptr.
 Returns how many samples were able to be pushed, or -1 if the output was disconnected.
```

<a id="sym-1553316"></a>

## Audio::FPatchInput::ClearAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 120 · prototype

```
void Audio::FPatchInput::ClearAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551462)

Комментарий исходника

```
Clears any audio queued up in the patch.
```

<a id="sym-1553317"></a>

## Audio::FPatchInput::GetNumSamplesAvailable

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 123 · prototype

```
int32 Audio::FPatchInput::GetNumSamplesAvailable() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551463)

Комментарий исходника

```
Returns the current number of samples buffered in this input.
```

<a id="sym-1553318"></a>

## Audio::FPatchInput::GetNumSamplesOverhead

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 126 · prototype

```
int32 Audio::FPatchInput::GetNumSamplesOverhead() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551464)

Комментарий исходника

```
Returns the amount of space available in this input.
```

<a id="sym-1553319"></a>

## Audio::FPatchInput::SetGain

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 128 · prototype

```
void Audio::FPatchInput::SetGain(float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551465)

<a id="sym-1553320"></a>

## Audio::FPatchInput::IsOutputStillActive

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 131 · prototype

```
bool Audio::FPatchInput::IsOutputStillActive() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551466)

Комментарий исходника

```
Returns false if this output was removed, either because someone called FPatchMixer::RemoveTap with this FPatchInput, or the FPatchMixer was destroyed.
```

<a id="sym-1553321"></a>

## Audio::FPatchInput::IsValid

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 134 · prototype

```
bool Audio::FPatchInput::IsValid() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551467)

Комментарий исходника

```
Returns false if this output was not initialized properly.
```

<a id="sym-1553322"></a>

## Audio::FPatchInput::Reset

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 136 · prototype

```
void Audio::FPatchInput::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551468)

<a id="sym-1553323"></a>

## Audio::FPatchMixer::AddNewInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 158 · prototype

```
FPatchInput Audio::FPatchMixer::AddNewInput(int32 MaxLatencyInSamples,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551469)

Комментарий исходника

```
Adds a new input to the tap collector. Calling this is thread safe, but individual instances of FPatchInput are only safe to be used from one thread.
```

<a id="sym-1553324"></a>

## Audio::FPatchMixer::AddNewInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 161 · prototype

```
void Audio::FPatchMixer::AddNewInput(const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551470)

Комментарий исходника

```
Adds an existing patch input to the patch mixer.
```

<a id="sym-1553325"></a>

## Audio::FPatchMixer::RemovePatch

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 164 · prototype

```
void Audio::FPatchMixer::RemovePatch(const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551471)

Комментарий исходника

```
Removes a tap from the tap collector. Calling this is thread safe, though FPatchOutput will likely not be deleted until the next call of PopAudio.
```

<a id="sym-1553326"></a>

## Audio::FPatchMixer::PopAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 167 · prototype

```
int32 Audio::FPatchMixer::PopAudio(float * OutBuffer,int32 OutNumSamples,bool bUseLatestAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551472)

Комментарий исходника

```
Mixes all inputs into a single buffer. This should only be called from a single thread. Returns the number of non-silent samples popped to OutBuffer.
```

<a id="sym-1553327"></a>

## Audio::FPatchMixer::Num

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 170 · prototype

```
int32 Audio::FPatchMixer::Num()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551473)

Комментарий исходника

```
This returns the number of inputs currently connected to this patch mixer. Thread safe, but blocks for PopAudio.
```

<a id="sym-1553328"></a>

## Audio::FPatchMixer::MaxNumberOfSamplesThatCanBePopped

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 173 · prototype

```
int32 Audio::FPatchMixer::MaxNumberOfSamplesThatCanBePopped()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551474)

Комментарий исходника

```
This function call gets the maximum number of samples that's safe to pop, based on the thread with the least amount of samples buffered. Thread safe, but blocks for PopAudio.
```

<a id="sym-1553329"></a>

## Audio::FPatchMixer::WaitUntilNumSamplesAvailable

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 176 · prototype

```
bool Audio::FPatchMixer::WaitUntilNumSamplesAvailable(int32 NumSamples,uint32 TimeOutMilliseconds=MAX_uint32)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551475)

Комментарий исходника

```
Pauses the current thread until there are the given number of samples available to pop. Will return true if it succeeded, false if it timed out.
```

<a id="sym-1553330"></a>

## Audio::FPatchMixer::DisconnectAllInputs

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 179 · prototype

```
void Audio::FPatchMixer::DisconnectAllInputs()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551476)

Комментарий исходника

```
Disconnect everything currently connected to this mixer.
```

<a id="sym-1553331"></a>

## Audio::FPatchMixer::ConnectNewPatches

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 183 · prototype

```
void Audio::FPatchMixer::ConnectNewPatches()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551477)

Комментарий исходника

```
Called within PopAudio. Flushes the PendingNewPatches array into CurrentPatches. During this function, AddNewPatch is blocked.
```

<a id="sym-1553332"></a>

## Audio::FPatchMixer::CleanUpDisconnectedPatches

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 187 · prototype

```
void Audio::FPatchMixer::CleanUpDisconnectedPatches()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551478)

Комментарий исходника

```
Called within PopAudio and MaxNumberOfSamplesThatCanBePopped. Removes PendingTapsToDelete from CurrentPatches and ConnectNewPatches. 
During this function, RemoveTap and AddNewPatch are blocked. Callers of this function must have CurrentPatchesCriticalSection locked.
```

<a id="sym-1553333"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 216 · prototype

```
FPatchOutputStrongPtr Audio::FPatchSplitter::AddNewPatch(int32 MaxLatencyInSamples,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551479)

Комментарий исходника

```
Adds a new output. Calling this is thread safe, but individual instances of FPatchOutput are only safe to be used from one thread.
the returned FPatchOutputPtr can be safely destroyed at any point.
```

<a id="sym-1553334"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 219 · prototype

```
void Audio::FPatchSplitter::AddNewPatch(FPatchOutputStrongPtr && InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551480)

Комментарий исходника

```
Adds a new a patch from an existing patch output.
```

<a id="sym-1553335"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 220 · prototype

```
void Audio::FPatchSplitter::AddNewPatch(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551481)

<a id="sym-1553336"></a>

## Audio::FPatchSplitter::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 223 · prototype

```
int32 Audio::FPatchSplitter::PushAudio(const float * InBuffer,int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551485)

Комментарий исходника

```
This call pushes audio to all outputs connected to this splitter. Only should be called from one thread.
```

<a id="sym-1553337"></a>

## Audio::FPatchSplitter::Num

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 226 · prototype

```
int32 Audio::FPatchSplitter::Num()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551482)

Комментарий исходника

```
This returns the number of outputs currently connected to this patch splitter. Thread safe, but blocks for PushAudio.
```

<a id="sym-1553338"></a>

## Audio::FPatchSplitter::MaxNumberOfSamplesThatCanBePushed

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 229 · prototype

```
int32 Audio::FPatchSplitter::MaxNumberOfSamplesThatCanBePushed()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551483)

Комментарий исходника

```
This function call gets the maximum number of samples that's safe to push. Thread safe, but blocks for PushAudio.
```

<a id="sym-1553339"></a>

## Audio::FPatchSplitter::AddPendingPatches

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 232 · prototype

```
void Audio::FPatchSplitter::AddPendingPatches()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551484)

<a id="sym-1553340"></a>

## Audio::FPatchMixerSplitter::AddNewOutput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 252 · prototype

```
FPatchOutputStrongPtr Audio::FPatchMixerSplitter::AddNewOutput(int32 MaxLatencyInSamples,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551486)

Комментарий исходника

```
Adds a new output. Calling this is thread safe, but individual instances of FPatchOutput are only safe to be used from one thread.
the returned FPatchOutputPtr can be safely destroyed at any point.
```

<a id="sym-1553341"></a>

## Audio::FPatchMixerSplitter::AddNewOutput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 255 · prototype

```
void Audio::FPatchMixerSplitter::AddNewOutput(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551487)

Комментарий исходника

```
Adds a new a patch from an existing patch output.
```

<a id="sym-1553342"></a>

## Audio::FPatchMixerSplitter::AddNewInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 258 · prototype

```
FPatchInput Audio::FPatchMixerSplitter::AddNewInput(int32 MaxLatencyInSamples,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551488)

Комментарий исходника

```
Adds a new input to the tap collector. Calling this is thread safe, but individual instances of FPatchInput are only safe to be used from one thread.
```

<a id="sym-1553343"></a>

## Audio::FPatchMixerSplitter::AddNewInput

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 261 · prototype

```
void Audio::FPatchMixerSplitter::AddNewInput(FPatchInput & InInput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551489)

Комментарий исходника

```
Adds a new a patch input from an existing patch input object.
```

<a id="sym-1553344"></a>

## Audio::FPatchMixerSplitter::RemovePatch

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 264 · prototype

```
void Audio::FPatchMixerSplitter::RemovePatch(const FPatchInput & InInput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551490)

Комментарий исходника

```
Removes a tap from the tap collector. Calling this is thread safe, though FPatchOutput will likely not be deleted until the next call of PopAudio.
```

<a id="sym-1553345"></a>

## Audio::FPatchMixerSplitter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/MultithreadedPatching.h, строка 267 · prototype

```
void Audio::FPatchMixerSplitter::ProcessAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551491)

Комментарий исходника

```
Mixes audio from all inputs and pushes it to all outputs. Should be called regularly.
```

<a id="sym-1553346"></a>

## Audio::FWhiteNoise::FWhiteNoise

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 17 · prototype

```
Audio::FWhiteNoise::FWhiteNoise()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551493)

<a id="sym-1553347"></a>

## Audio::FWhiteNoise::FWhiteNoise

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 18 · prototype

```
Audio::FWhiteNoise::FWhiteNoise(int32 InRandomSeed)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551492)

<a id="sym-1553348"></a>

## Audio::FWhiteNoise::Generate

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 21 · function

```
float Audio::FWhiteNoise::Generate()
```

AST · строки 21–24

```
23 Возвращает (RandomStream.FRand() * 2.f) - 1.0f
```

<a id="sym-1553349"></a>

## Audio::FWhiteNoise::Generate

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 27 · function

```
float Audio::FWhiteNoise::Generate(float InScale,float InAdd)
```

AST · строки 27–30

```
29 Возвращает Generate() * InScale + InAdd
```

<a id="sym-1553350"></a>

## Audio::FPinkNoise::FPinkNoise

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 43 · prototype

```
Audio::FPinkNoise::FPinkNoise()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551495)

Комментарий исходника

```
Constructor. Without seed argument, uses Cpu cycles to chose one at "random"
```

<a id="sym-1553351"></a>

## Audio::FPinkNoise::FPinkNoise

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 46 · prototype

```
Audio::FPinkNoise::FPinkNoise(int32 InRandomSeed)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551494)

Комментарий исходника

```
Constructor with seed input
```

<a id="sym-1553352"></a>

## Audio::FPinkNoise::Generate

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 49 · prototype

```
float Audio::FPinkNoise::Generate()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551496)

Комментарий исходника

```
Generate next sample of pink noise.
```

<a id="sym-1553353"></a>

## Audio::FPinkNoise::SetFilterGain

Source/Runtime/SignalProcessing/Public/DSP/Noise.h, строка 52 · function

```
void Audio::FPinkNoise::SetFilterGain(float InFilterGain)
```

Выполняет присваивание A0 из InFilterGain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в A0 значение InFilterGain
```

<a id="sym-1553354"></a>

## Audio::FOnePoleLPF::FOnePoleLPF

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 16 · function

```
Audio::FOnePoleLPF::FOnePoleLPF()
```

AST · строки 16–21

```
17 Инициализирует — : CutoffFrequency(0.0f) , B1(0.0f) , A0(1.0f) , Z1(0.0f)
21 Пустое тело функции.
```

<a id="sym-1553355"></a>

## Audio::FOnePoleLPF::SetG

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 24 · function

```
void Audio::FOnePoleLPF::SetG(float InG)
```

AST · строки 24–28

```
26 Записывает в B1 значение InG
27 Записывает в A0 значение 1.0f - B1
```

<a id="sym-1553356"></a>

## Audio::FOnePoleLPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 31 · function

```
void Audio::FOnePoleLPF::Reset()
```

AST · строки 31–36

```
33 Записывает в B1 значение 0.0f
34 Записывает в A0 значение 1.0f
35 Записывает в Z1 значение 0.0f
```

<a id="sym-1553357"></a>

## Audio::FOnePoleLPF::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 39 · function

```
void Audio::FOnePoleLPF::SetFrequency(const float InFrequency)
```

AST · строки 39–47

```
41 Если (!FMath::IsNearlyEqual(InFrequency, CutoffFrequency))
43   Записывает в CutoffFrequency значение InFrequency
44   Записывает в B1 значение FMath::Exp(-PI * CutoffFrequency)
45   Записывает в A0 значение 1.0f - B1
```

<a id="sym-1553358"></a>

## Audio::FOnePoleLPF::ProcessAudioSample

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 49 · function

```
float Audio::FOnePoleLPF::ProcessAudioSample(const float InputSample)
```

AST · строки 49–54

```
51 Объявляет — const float Yn = InputSample*A0 + B1*Z1;
52 Записывает в Z1 значение Yn
53 Возвращает Yn
```

<a id="sym-1553359"></a>

## Audio::FOnePoleLPFBank::FOnePoleLPFBank

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 71 · function

```
Audio::FOnePoleLPFBank::FOnePoleLPFBank()
```

AST · строки 71–80

```
72 Инициализирует — : DelayPtr(nullptr) , NumChannels(1) , CutoffFrequency(-1.0f) , B1(0.0f) , A0(1.0f)
78 Вызывает Z1.Init(0.0f, NumChannels)
79 Записывает в DelayPtr значение Z1.GetData()
```

<a id="sym-1553360"></a>

## Audio::FOnePoleLPFBank::Init

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 82 · function

```
void Audio::FOnePoleLPFBank::Init(int32 InSampleRate,int32 InNumChannels)
```

AST · строки 82–90

```
84 Записывает в SampleRate значение InSampleRate
85 Записывает в NumChannels значение InNumChannels
86 Записывает в CutoffFrequency значение -1.0f
87 Вызывает Z1.Init(0.0f, NumChannels)
88 Записывает в DelayPtr значение Z1.GetData()
89 Вызывает Reset()
```

<a id="sym-1553361"></a>

## Audio::FOnePoleLPFBank::SetG

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 93 · function

```
void Audio::FOnePoleLPFBank::SetG(float InG)
```

AST · строки 93–97

```
95 Записывает в B1 значение InG
96 Записывает в A0 значение 1.0f - B1
```

<a id="sym-1553362"></a>

## Audio::FOnePoleLPFBank::ClearMemory

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 100 · function

```
void Audio::FOnePoleLPFBank::ClearMemory()
```

Передаёт управление Z1.SetNumZeroed с аргументами NumChannels. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Z1.SetNumZeroed(NumChannels)
```

<a id="sym-1553363"></a>

## Audio::FOnePoleLPFBank::Reset

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 106 · function

```
void Audio::FOnePoleLPFBank::Reset()
```

AST · строки 106–111

```
108 Записывает в B1 значение 0.0f
109 Записывает в A0 значение 1.0f
110 Вызывает ClearMemory()
```

<a id="sym-1553364"></a>

## Audio::FOnePoleLPFBank::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 114 · function

```
void Audio::FOnePoleLPFBank::SetFrequency(const float InFrequency)
```

AST · строки 114–123

```
116 Если (!FMath::IsNearlyEqual(InFrequency, CutoffFrequency))
118   Записывает в CutoffFrequency значение InFrequency
119   Объявляет — float NormalizedFreq = FMath::Clamp(2.0f * InFrequency / SampleRate, 0.0f, 1.0f);
120   Записывает в B1 значение FMath::Exp(-PI * NormalizedFreq)
121   Записывает в A0 значение 1.0f - B1
```

<a id="sym-1553365"></a>

## Audio::FOnePoleLPFBank::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/OnePole.h, строка 125 · function

```
void Audio::FOnePoleLPFBank::ProcessAudio(float * InputFrame,float * OutputFrame)
```

AST · строки 125–133

```
127 Цикл — for (int32 i = 0; i < NumChannels; ++i)
129   Объявляет — const float Yn = InputFrame[i] * A0 + B1*DelayPtr[i];
130   Записывает в DelayPtr[i] значение Yn
131   Записывает в OutputFrame[i] значение Yn
```

<a id="sym-1553366"></a>

## Audio::FOscFrequencyMod::FOscFrequencyMod

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 39 · function

```
Audio::FOscFrequencyMod::FOscFrequencyMod()
```

AST · строки 39–48

```
40 Инициализирует — : Scale(1.0f) , ExternalMod(0.0f) , Mod(0.0f) , Detune(0.0f) , PitchBend(0.0f) , Octave(0.0f) , Semitones(0.0f) , Cents(0.0f)
48 Пустое тело функции.
```

<a id="sym-1553367"></a>

## Audio::IOscBase::IOscBase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 55 · prototype

```
Audio::IOscBase::IOscBase()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551528)

<a id="sym-1553368"></a>

## Audio::IOscBase::IOscBase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 56 · prototype

```
Audio::IOscBase::IOscBase(const IOscBase &)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551529)

<a id="sym-1553369"></a>

## Audio::IOscBase::~IOscBase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 57 · prototype

```
Audio::IOscBase::~IOscBase()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551530)

<a id="sym-1553370"></a>

## Audio::IOscBase::Init

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 60 · prototype

```
void Audio::IOscBase::Init(const float InSampleRate,const int32 InVoiceId=0,FModulationMatrix * InMatrix=nullptr,const int32 ModMatrixStage=1)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551531)

Комментарий исходника

```
Initializes the oscillator
```

<a id="sym-1553371"></a>

## Audio::IOscBase::Start

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 63 · prototype

```
void Audio::IOscBase::Start()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553372"></a>

## Audio::IOscBase::Stop

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 66 · prototype

```
void Audio::IOscBase::Stop()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553373"></a>

## Audio::IOscBase::Generate

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 69 · prototype

```
float Audio::IOscBase::Generate(float * AuxOutput=nullptr)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553374"></a>

## Audio::IOscBase::Update

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 72 · prototype

```
void Audio::IOscBase::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551542)

Комментарий исходника

```
Updates oscillator state
```

<a id="sym-1553375"></a>

## Audio::IOscBase::Reset

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 75 · prototype

```
void Audio::IOscBase::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551547)

Комментарий исходника

```
Resets the oscillator
```

<a id="sym-1553376"></a>

## Audio::IOscBase::ResetPhase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 78 · prototype

```
void Audio::IOscBase::ResetPhase()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551544)

Комментарий исходника

```
Resets the phase of this oscillator to 0.0f
```

<a id="sym-1553377"></a>

## Audio::IOscBase::SetGain

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 81 · function

```
void Audio::IOscBase::SetGain(const float InGain)
```

Выполняет присваивание Gain из InGain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в Gain значение InGain
```

<a id="sym-1553378"></a>

## Audio::IOscBase::SetGainMod

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 84 · function

```
void Audio::IOscBase::SetGainMod(const float InGainMod)
```

Выполняет присваивание ExternalGainMod из InGainMod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в ExternalGainMod значение InGainMod
```

<a id="sym-1553379"></a>

## Audio::IOscBase::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 87 · prototype

```
void Audio::IOscBase::SetFrequency(const float InFreqBase)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551532)

Комментарий исходника

```
Sets the base frequency of the oscillator
```

<a id="sym-1553380"></a>

## Audio::IOscBase::SetFrequencyMod

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 90 · prototype

```
void Audio::IOscBase::SetFrequencyMod(const float InFreqMod)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551533)

Комментарий исходника

```
Sets a frequency modulation value
```

<a id="sym-1553381"></a>

## Audio::IOscBase::SetNote

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 93 · prototype

```
void Audio::IOscBase::SetNote(const float InNote)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551534)

Комментарий исходника

```
Sets the base frequency of the oscillator from the midi note number
```

<a id="sym-1553382"></a>

## Audio::IOscBase::GetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 96 · function

```
float Audio::IOscBase::GetFrequency() const
```

AST · строки 96–96

```
96 Возвращает BaseFreq
```

<a id="sym-1553383"></a>

## Audio::IOscBase::GetGain

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 99 · function

```
float Audio::IOscBase::GetGain() const
```

AST · строки 99–99

```
99 Возвращает Gain
```

<a id="sym-1553384"></a>

## Audio::IOscBase::SetCents

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 101 · prototype

```
void Audio::IOscBase::SetCents(const float InCents)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551535)

<a id="sym-1553385"></a>

## Audio::IOscBase::SetOctave

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 102 · prototype

```
void Audio::IOscBase::SetOctave(const float InOctave)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551536)

<a id="sym-1553386"></a>

## Audio::IOscBase::SetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 103 · prototype

```
void Audio::IOscBase::SetSampleRate(const float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551537)

<a id="sym-1553387"></a>

## Audio::IOscBase::SetSemitones

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 104 · prototype

```
void Audio::IOscBase::SetSemitones(const float InSemiTone)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551538)

<a id="sym-1553388"></a>

## Audio::IOscBase::SetDetune

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 105 · prototype

```
void Audio::IOscBase::SetDetune(const float InDetune)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551539)

<a id="sym-1553389"></a>

## Audio::IOscBase::SetPitchBend

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 106 · prototype

```
void Audio::IOscBase::SetPitchBend(const float InPitchBend)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551540)

<a id="sym-1553390"></a>

## Audio::IOscBase::SetFreqScale

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 107 · prototype

```
void Audio::IOscBase::SetFreqScale(const float InFreqScale)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551541)

<a id="sym-1553391"></a>

## Audio::IOscBase::SetPulseWidth

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 110 · prototype

```
void Audio::IOscBase::SetPulseWidth(const float InPulseWidth)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551543)

Комментарий исходника

```
Sets the LFO pulse width for square-wave type oscillators
```

<a id="sym-1553392"></a>

## Audio::IOscBase::IsPlaying

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 113 · function

```
bool Audio::IOscBase::IsPlaying() const
```

AST · строки 113–113

```
113 Возвращает bIsPlaying
```

<a id="sym-1553393"></a>

## Audio::IOscBase::IsSync

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 116 · function

```
bool Audio::IOscBase::IsSync() const
```

AST · строки 116–116

```
116 Возвращает bIsSync
```

<a id="sym-1553394"></a>

## Audio::IOscBase::SetSync

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 119 · function

```
void Audio::IOscBase::SetSync(const bool bInSync)
```

Выполняет присваивание bIsSync из bInSync. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в bIsSync значение bInSync
```

<a id="sym-1553395"></a>

## Audio::IOscBase::SetSlaveOsc

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 123 · prototype

```
void Audio::IOscBase::SetSlaveOsc(IOscBase * InSlaveOsc)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551545)

Комментарий исходника

```
Deprecated: use SetFollowerOsc
```

<a id="sym-1553396"></a>

## Audio::IOscBase::SetFollowerOsc

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 126 · prototype

```
void Audio::IOscBase::SetFollowerOsc(IOscBase * InFollowerOsc)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551546)

Комментарий исходника

```
Sets the input oscillator as the follower of this oscillator
```

<a id="sym-1553397"></a>

## Audio::IOscBase::GetModDestFrequency

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 129 · function

```
FPatchDestination Audio::IOscBase::GetModDestFrequency() const
```

AST · строки 129–129

```
129 Возвращает ModFrequencyDest
```

<a id="sym-1553398"></a>

## Audio::IOscBase::GetModDestPulseWidth

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 130 · function

```
FPatchDestination Audio::IOscBase::GetModDestPulseWidth() const
```

AST · строки 130–130

```
130 Возвращает ModPulseWidthDest
```

<a id="sym-1553399"></a>

## Audio::IOscBase::GetModDestGain

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 131 · function

```
FPatchDestination Audio::IOscBase::GetModDestGain() const
```

AST · строки 131–131

```
131 Возвращает ModGainDest
```

<a id="sym-1553400"></a>

## Audio::IOscBase::GetModDestAdd

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 132 · function

```
FPatchDestination Audio::IOscBase::GetModDestAdd() const
```

AST · строки 132–132

```
132 Возвращает ModAddDest
```

<a id="sym-1553401"></a>

## Audio::IOscBase::GetModDestScale

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 133 · function

```
FPatchDestination Audio::IOscBase::GetModDestScale() const
```

AST · строки 133–133

```
133 Возвращает ModScaleDest
```

<a id="sym-1553402"></a>

## Audio::IOscBase::UpdatePhase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 138 · function

```
void Audio::IOscBase::UpdatePhase()
```

AST · строки 138–141

```
140 Обновляет Phase операцией += с PhaseInc
```

<a id="sym-1553403"></a>

## Audio::IOscBase::WrapPhase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 144 · function

```
bool Audio::IOscBase::WrapPhase()
```

AST · строки 144–164

```
146 Объявляет — bool Result = false;
147 Если (PhaseInc > 0.0f && Phase >= 1.0f)
149   Записывает в Phase значение FMath::Fmod(Phase, 1.0f)
150   Записывает в Result значение true
152 Иначе
152   Если (PhaseInc < 0.0f && Phase <= 0.0f)
154     Записывает в Phase значение FMath::Fmod(Phase, 1.0f) + 1.0f
155     Записывает в Result значение true
158 Если (Result && FollowerOsc && FollowerOsc->IsSync())
160   Вызывает FollowerOsc->ResetPhase()
163 Возвращает Result
```

<a id="sym-1553404"></a>

## Audio::IOscBase::GetPhase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 167 · function

```
float Audio::IOscBase::GetPhase() const
```

AST · строки 167–170

```
169 Возвращает Phase
```

<a id="sym-1553405"></a>

## Audio::IOscBase::GetQuadPhase

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 173 · function

```
float Audio::IOscBase::GetQuadPhase() const
```

Возвращает результат FMath::Fmod с аргументами Phase + 0.25f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FMath::Fmod(Phase + 0.25f, 1.0f)
```

<a id="sym-1553406"></a>

## Audio::FOsc::FOsc

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 254 · prototype

```
Audio::FOsc::FOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551548)

<a id="sym-1553407"></a>

## Audio::FOsc::~FOsc

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 255 · prototype

```
Audio::FOsc::~FOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551549)

<a id="sym-1553408"></a>

## Audio::FOsc::Start

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 258 · prototype

```
void Audio::FOsc::Start()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551550)

Комментарий исходника

```
~ Begin FOscBase
```

<a id="sym-1553409"></a>

## Audio::FOsc::Stop

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 259 · prototype

```
void Audio::FOsc::Stop()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551551)

<a id="sym-1553410"></a>

## Audio::FOsc::Reset

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 260 · prototype

```
void Audio::FOsc::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551552)

<a id="sym-1553411"></a>

## Audio::FOsc::Update

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 261 · prototype

```
void Audio::FOsc::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551553)

<a id="sym-1553412"></a>

## Audio::FOsc::Generate

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 262 · prototype

```
float Audio::FOsc::Generate(float * AuxOutput=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551554)

<a id="sym-1553413"></a>

## Audio::FOsc::SetType

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 266 · function

```
void Audio::FOsc::SetType(const EOsc::Type InType)
```

Выполняет присваивание OscType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–266

```
266 Записывает в OscType значение InType
```

<a id="sym-1553414"></a>

## Audio::FOsc::GetType

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 269 · function

```
EOsc::Type Audio::FOsc::GetType() const
```

AST · строки 269–269

```
269 Возвращает OscType
```

<a id="sym-1553415"></a>

## Audio::FOsc::PolySmooth

Source/Runtime/SignalProcessing/Public/DSP/Osc.h, строка 274 · prototype

```
float Audio::FOsc::PolySmooth(const float InPhase,const float InPhaseInc)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551555)

Комментарий исходника

```
Smooth out the saw-tooth discontinuities to improve aliasing
```

<a id="sym-1553416"></a>

## Audio::FParam::FParam

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 12 · function

```
Audio::FParam::FParam()
```

AST · строки 12–18

```
13 Инициализирует — : CurrentValue(0.0f) , StartingValue(0.0f) , TargetValue(0.0f) , DeltaValue(0.0f) , bIsInit(true)
18 Пустое тело функции.
```

<a id="sym-1553417"></a>

## Audio::FParam::SetValue

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 21 · function

```
void Audio::FParam::SetValue(const float InValue,const int32 InNumInterpFrames=0)
```

AST · строки 21–36

```
23 Записывает в TargetValue значение InValue
24 Если (bIsInit || InNumInterpFrames == 0)
26   Записывает в bIsInit значение false
27   Записывает в StartingValue значение TargetValue
28   Записывает в CurrentValue значение TargetValue
29   Записывает в DeltaValue значение 0.0f
31 Иначе
33   Записывает в DeltaValue значение (InValue - CurrentValue) / (float)InNumInterpFrames
34   Записывает в StartingValue значение CurrentValue
```

<a id="sym-1553418"></a>

## Audio::FParam::Init

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 38 · function

```
void Audio::FParam::Init()
```

Выполняет присваивание bIsInit из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в bIsInit значение true
```

<a id="sym-1553419"></a>

## Audio::FParam::Reset

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 44 · function

```
void Audio::FParam::Reset()
```

AST · строки 44–48

```
46 Записывает в DeltaValue значение 0.0f
47 Записывает в CurrentValue значение TargetValue
```

<a id="sym-1553420"></a>

## Audio::FParam::Update

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 51 · function

```
float Audio::FParam::Update()
```

AST · строки 51–55

```
53 Обновляет CurrentValue операцией += с DeltaValue
54 Возвращает CurrentValue
```

<a id="sym-1553421"></a>

## Audio::FParam::GetValue

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 58 · function

```
float Audio::FParam::GetValue() const
```

AST · строки 58–61

```
60 Возвращает CurrentValue
```

<a id="sym-1553422"></a>

## Audio::FParam::GetTarget

Source/Runtime/SignalProcessing/Public/DSP/ParamInterpolator.h, строка 64 · function

```
float Audio::FParam::GetTarget() const
```

AST · строки 64–67

```
66 Возвращает TargetValue
```

<a id="sym-1553423"></a>

## Audio::FPassiveFilterParams::FPassiveFilterParams

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 40 · function

```
Audio::FPassiveFilterParams::FPassiveFilterParams()
```

AST · строки 40–49

```
41 Инициализирует — : Class(EClass::Butterworth) , Type(EType::Lowpass) , Order(4) , NormalizedCutoffFrequency(0.8f) , UnitGain(1.0f) , bRemoveDC(false) , bScaleByOffset(true)
48 Пустое тело функции.
```

<a id="sym-1553424"></a>

## Audio::EvaluateChebyshevPolynomial

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 52 · function

```
float Audio::EvaluateChebyshevPolynomial(float FrequencyRatio,int32 Order)
```

AST · строки 52–95

```
54 Если (FMath::IsNearlyEqual(FrequencyRatio, 1.0f))
56   Возвращает 1.0f
59 Выбор ветви — switch (Order)
61   Ветка 0
63     Возвращает 1.0f
65   Ветка 1
67     Возвращает FrequencyRatio
69   Ветка 2
71     Возвращает 2.0f * FrequencyRatio * FrequencyRatio - 1.0f
73   Ветка default
78     Объявляет — float Temp0 = 2.0f * FrequencyRatio * FrequencyRatio - 1.0f;
79     Объявляет — float Temp1 = FrequencyRatio;
82     Объявляет — float Result = Temp0;
84     Цикл — for (int32 CurrentOrder = 3; CurrentOrder <= Order; CurrentOrder++)
86       Записывает в Result значение (2.0f * FrequencyRatio * Temp0) - Temp1
87       Записывает в Temp1 значение Temp0
88       Записывает в Temp0 значение Result
91     Возвращает Result
93     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1553425"></a>

## Audio::GetGainForFrequency

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 97 · function

```
float Audio::GetGainForFrequency(float NormalizedFreq,const FPassiveFilterParams & InParams)
```

AST · строки 97–117

```
99 Объявляет — const float FrequencyRatio = (InParams.Type == FPassiveFilterParams::EType::Lowpass) ? (NormalizedFreq / InParams.NormalizedCutoffFrequency) : (InParams.NormalizedCutoffFrequency / NormalizedFreq);
101 Выбор ветви — switch (InParams.Class)
103   Ветка FPassiveFilterParams::EClass::Chebyshev
105     Объявляет — const float ChebyshevPolynomial = EvaluateChebyshevPolynomial(FrequencyRatio, InParams.Order);
106     Возвращает InParams.UnitGain / (FMath::Sqrt(1.0f + ChebyshevPolynomial * ChebyshevPolynomial))
107     Выходит из ближайшего цикла или switch — break;
109   Ветка default
110   Ветка FPassiveFilterParams::EClass::Butterworth
112     Объявляет — const float Denominator = FMath::Sqrt((1 + FMath::Pow(FrequencyRatio, InParams.Order * 2.0f)));
113     Возвращает InParams.UnitGain / Denominator
114     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1553426"></a>

## Audio::Filter

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 122 · function

```
void Audio::Filter(TArrayView<float> & Signal,const FPassiveFilterParams & InParams)
```

AST · строки 122–217

```
124 Если (!FMath::IsPowerOfTwo(Signal.Num()))
126   Вызывает UE_LOGF(LogAudio, Error, "Error in Filter: if using TArrayView<float>, Signal's length should be power of 2.")
127   Завершает вызов без значения
130 Объявляет — FFFTSettings FFTSettings;
131 Записывает в FFTSettings.Log2Size значение CeilLog2(Signal.Num())
132 Записывает в FFTSettings.bArrays128BitAligned значение true
134 Объявляет — TUniquePtr<IFFTAlgorithm> FFT = FFFTFactory::NewFFTAlgorithm(FFTSettings);
135 Если (!FFT.IsValid())
137   Вызывает UE_LOGF(LogAudio, Error, "Failed to create an FFT Algorithm with log2size %d", FFTSettings.Log2Size)
138   Завершает вызов без значения
141 Объявляет — float MaxVal = Signal[0];
142 Объявляет — float MinVal = Signal[0];
144 Если (InParams.bScaleByOffset)
147   Цикл — for (int32 Index = 0; Index < Signal.Num(); ++Index)
149     Объявляет — const float Value = Signal[Index];
150     Если (MaxVal < Value)
152       Записывает в MaxVal значение Value
154     Иначе
154       Если (Value < MinVal)
156         Записывает в MinVal значение Value
161   Объявляет — float Scale = 1.0f / ((MaxVal - MinVal) * 2.0f);
162   Объявляет — float Offset = MinVal - 1.0f;
164   Цикл — for (int32 Index = 0; Index < Signal.Num(); ++Index)
167     Записывает в Signal[Index] значение (Signal[Index] - Offset) * Scale
172 Объявляет — FAlignedFloatBuffer TimeData;
173 Вызывает TimeData.AddZeroed(FFT->NumInputFloats())
174 Вызывает FMemory::Memcpy(TimeData.GetData(), Signal.GetData(), Signal.Num() * sizeof(float))
176 Объявляет — FAlignedFloatBuffer ComplexSpectrum;
177 Вызывает ComplexSpectrum.AddUninitialized(FFT->NumOutputFloats())
179 Вызывает FFT->ForwardRealToComplex(TimeData.GetData(), ComplexSpectrum.GetData())
181 Объявляет — const float NumBins = FFT->NumOutputFloats() / 2;
183 Если (InParams.bRemoveDC)
185   Записывает в ComplexSpectrum[0] значение 0.f
186   Записывает в ComplexSpectrum[1] значение 0.f
190 Вызывает ParallelFor(NumBins, [&](int32 Index) { float NormalizedFreq = ((float)Index) / (NumBins - 1); float Gain = GetGainForFrequency(NormalizedFreq, InParams); ComplexSpectrum[2 * Index] *= Gain; ComplexSpectrum[2 * Index + 1] *= Gain; })
200 Вызывает FFT->InverseComplexToReal(ComplexSpectrum.GetData(), TimeData.GetData())
202 Вызывает FMemory::Memcpy(Signal.GetData(), TimeData.GetData(), Signal.Num() * sizeof(float))
205 Если (InParams.bScaleByOffset)
208   Объявляет — float Scale = ((MaxVal - MinVal) * 2.0f);
209   Объявляет — float Offset = -1.0f * (MinVal - 1.0f);
211   Цикл — for (int32 Index = 0; Index < Signal.Num(); ++Index)
214     Записывает в Signal[Index] значение (Signal[Index] - Offset) * Scale
```

<a id="sym-1553427"></a>

## Audio::Filter::__anon755d8efd0102

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 191 · function

```
Audio::Filter::__anon755d8efd0102(int32 Index)
```

Лямбда AST · строки 191–197

```
190 Захват лямбды — [&]
192 Объявляет — float NormalizedFreq = ((float)Index) / (NumBins - 1);
193 Объявляет — float Gain = GetGainForFrequency(NormalizedFreq, InParams);
195 Обновляет ComplexSpectrum[2 * Index] операцией *= с Gain
196 Обновляет ComplexSpectrum[2 * Index + 1] операцией *= с Gain
```

<a id="sym-1553428"></a>

## Audio::Filter

Source/Runtime/SignalProcessing/Public/DSP/PassiveFilter.h, строка 222 · function

```
void Audio::Filter(TArray<float> & Signal,const FPassiveFilterParams & InParams)
```

AST · строки 222–238

```
224 Если (FMath::IsPowerOfTwo(Signal.Num()))
226   Объявляет — TArrayView<float> SignalView(Signal);
227   Вызывает Filter(SignalView, InParams)
229 Иначе
231   Объявляет — const int32 OriginalLength = Signal.Num();
232   Объявляет — const int32 NumZerosRequired = FMath::RoundUpToPowerOfTwo(OriginalLength) - OriginalLength;
233   Вызывает Signal.AddZeroed(NumZerosRequired)
234   Объявляет — TArrayView<float> SignalView(Signal);
235   Вызывает Filter(SignalView, InParams)
236   Вызывает Signal.SetNum(OriginalLength)
```

<a id="sym-1553429"></a>

## Audio::PerlinValueNoise1D

Source/Runtime/SignalProcessing/Public/DSP/PerlinNoise.h, строка 17 · prototype

```
float Audio::PerlinValueNoise1D(const float InX,const int32 InNumOctaves)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551556)

Комментарий исходника

```
PerlinValueNoise1D. Computes 1 sample of "value" noise using the Perlin 1D function with N octaves.
Each "Octave" is a new layer and comes from the doubling of frequencies (through the noise), hence octave.
The higher frequencies have less amplitude, creating higher "detail".

@param InX: The input "X" Value to hash into Perlin noise space. Time or an "X" coordinate (in the case of 1d) is often used.
@param InNumOctaves: The number of octaves (layers) to compute. Each octave has higher frequency and less amplitude. Value needs to be > 0.
```

<a id="sym-1553430"></a>

## Audio::PerlinValueNoise1DBuffer

Source/Runtime/SignalProcessing/Public/DSP/PerlinNoise.h, строка 27 · prototype

```
void Audio::PerlinValueNoise1DBuffer(TArrayView<const float> InXBuffer,const float InOffset,const int32 InNumOctaves,TArrayView<float> OutNoiseBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551557)

Комментарий исходника

```
PerlinValueNoise1DBuffer. Whole buffer version of Value noise.

@param InXBuffer: Buffer to compute value noise on.
@param InOffset: Offset each value is offset by. This is normally used to give different results when using multiple calls with the same input.
@param InNumOctaves: The number of octaves (layers) to compute. Each octave has higher frequency and less amplitude.
@param OutNoiseBuffer: Buffer to write the noise too. Should be as big as the input buffer.
```

<a id="sym-1553431"></a>

## Audio::FPhaser::FPhaser

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 16 · prototype

```
Audio::FPhaser::FPhaser()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551558)

<a id="sym-1553432"></a>

## Audio::FPhaser::~FPhaser

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 17 · prototype

```
Audio::FPhaser::~FPhaser()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551559)

<a id="sym-1553433"></a>

## Audio::FPhaser::Init

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 19 · prototype

```
void Audio::FPhaser::Init(const float SampleRate,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551560)

<a id="sym-1553434"></a>

## Audio::FPhaser::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 22 · prototype

```
void Audio::FPhaser::SetFrequency(const float InFreqHz)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551561)

Комментарий исходника

```
Sets the phaser LFO rate
```

<a id="sym-1553435"></a>

## Audio::FPhaser::SetWetLevel

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 25 · prototype

```
void Audio::FPhaser::SetWetLevel(const float InWetLevel)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551562)

Комментарий исходника

```
Sets the wet level of the phaser
```

<a id="sym-1553436"></a>

## Audio::FPhaser::SetFeedback

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 28 · prototype

```
void Audio::FPhaser::SetFeedback(const float InFeedback)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551563)

Комментарий исходника

```
Sets the feedback of the phaser
```

<a id="sym-1553437"></a>

## Audio::FPhaser::SetLFOType

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 31 · prototype

```
void Audio::FPhaser::SetLFOType(const ELFO::Type LFOType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551564)

Комментарий исходника

```
Sets the phaser LFO type
```

<a id="sym-1553438"></a>

## Audio::FPhaser::SetQuadPhase

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 34 · prototype

```
void Audio::FPhaser::SetQuadPhase(const bool bQuadPhase)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551565)

Комментарий исходника

```
Sets whether or not to put the phaser in quadrature mode
```

<a id="sym-1553439"></a>

## Audio::FPhaser::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 37 · prototype

```
void Audio::FPhaser::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551567)

Комментарий исходника

```
Process an audio frame
```

<a id="sym-1553440"></a>

## Audio::FPhaser::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 40 · prototype

```
void Audio::FPhaser::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551568)

Комментарий исходника

```
Process an audio buffer.
```

<a id="sym-1553441"></a>

## Audio::FPhaser::ComputeNewCoefficients

Source/Runtime/SignalProcessing/Public/DSP/Phaser.h, строка 43 · prototype

```
void Audio::FPhaser::ComputeNewCoefficients(const int32 ChannelIndex,const float LFOValue)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551566)

<a id="sym-1553442"></a>

## Audio::FEarlyReflectionsSettings::FEarlyReflectionsSettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 32 · function

```
Audio::FEarlyReflectionsSettings::FEarlyReflectionsSettings()
```

AST · строки 32–38

```
33 Инициализирует — : Gain(1.0f) , PreDelayMsec(0.0f) , Bandwidth(0.8f) , Decay(0.5f) , Absorption(0.7f)
38 Пустое тело функции.
```

<a id="sym-1553443"></a>

## Audio::FEarlyReflections::FEarlyReflections

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 45 · prototype

```
Audio::FEarlyReflections::FEarlyReflections()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551571)

<a id="sym-1553444"></a>

## Audio::FEarlyReflections::~FEarlyReflections

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 46 · prototype

```
Audio::FEarlyReflections::~FEarlyReflections()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551572)

<a id="sym-1553445"></a>

## Audio::FEarlyReflections::Init

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 48 · prototype

```
void Audio::FEarlyReflections::Init(const int32 InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551573)

<a id="sym-1553446"></a>

## Audio::FEarlyReflections::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 51 · prototype

```
void Audio::FEarlyReflections::SetSettings(const FEarlyReflectionsSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551574)

Комментарий исходника

```
Sets the reverb settings, applies, and updates
```

<a id="sym-1553447"></a>

## Audio::FEarlyReflections::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 54 · prototype

```
void Audio::FEarlyReflections::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551577)

Комментарий исходника

```
Process the single audio frame
```

<a id="sym-1553448"></a>

## Audio::FEarlyReflections::ApplySettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 57 · prototype

```
void Audio::FEarlyReflections::ApplySettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551575)

<a id="sym-1553449"></a>

## Audio::FEarlyReflections::ProcessDelayLine

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 58 · prototype

```
float Audio::FEarlyReflections::ProcessDelayLine(const float InSample,FDelayAPF & InAPF,FOnePoleLPF & InLPF)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551576)

<a id="sym-1553450"></a>

## Audio::FPlateReverbSettings::FPlateReverbSettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 113 · function

```
Audio::FPlateReverbSettings::FPlateReverbSettings()
```

AST · строки 113–122

```
114 Инициализирует — : LateDelayMsec(0.0f) , LateGain(0.0f) , Bandwidth(0.5f) , Diffusion(0.5f) , Dampening(0.5f) , Decay(0.5f) , Density(0.5f) , Wetness(0.5f)
122 Пустое тело функции.
```

<a id="sym-1553451"></a>

## Audio::FPlateReverb::FPlateReverb

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 128 · prototype

```
Audio::FPlateReverb::FPlateReverb()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551578)

<a id="sym-1553452"></a>

## Audio::FPlateReverb::~FPlateReverb

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 129 · prototype

```
Audio::FPlateReverb::~FPlateReverb()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551579)

<a id="sym-1553453"></a>

## Audio::FPlateReverb::Init

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 132 · prototype

```
void Audio::FPlateReverb::Init(const int32 InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551580)

Комментарий исходника

```
Initialize the reverb with the given sample rate
```

<a id="sym-1553454"></a>

## Audio::FPlateReverb::EnableLateReflections

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 135 · prototype

```
void Audio::FPlateReverb::EnableLateReflections(const bool bInEnableLateReflections)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551581)

Комментарий исходника

```
Whether or not to enable late reflections
```

<a id="sym-1553455"></a>

## Audio::FPlateReverb::EnableEarlyReflections

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 138 · prototype

```
void Audio::FPlateReverb::EnableEarlyReflections(const bool bInEnableEarlyReflections)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551582)

Комментарий исходника

```
Whether or not to enable late reflections
```

<a id="sym-1553456"></a>

## Audio::FPlateReverb::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 141 · prototype

```
void Audio::FPlateReverb::SetSettings(const FPlateReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551583)

Комментарий исходника

```
Sets the reverb settings, applies, and updates
```

<a id="sym-1553457"></a>

## Audio::FPlateReverb::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 144 · prototype

```
void Audio::FPlateReverb::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551585)

Комментарий исходника

```
Process the single audio frame
```

<a id="sym-1553458"></a>

## Audio::FPlateReverb::ApplySettings

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 148 · prototype

```
void Audio::FPlateReverb::ApplySettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551584)

<a id="sym-1553459"></a>

## Audio::FPlateReverb::FPlate::FPlate

Source/Runtime/SignalProcessing/Public/DSP/Reverb.h, строка 186 · function

```
Audio::FPlateReverb::FPlate::FPlate()
```

AST · строки 186–190

```
187 Инициализирует — : PreviousSample(0.0f) , ModulatedBaseDelayMsec(0.0f) , ModulatedDeltaDelayMsec(0.0f)
190 Пустое тело функции.
```

<a id="sym-1553460"></a>

## Audio::FPlateReverbFastSettings::FPlateReverbFastSettings

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 30 · prototype

```
Audio::FPlateReverbFastSettings::FPlateReverbFastSettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551586)

<a id="sym-1553461"></a>

## Audio::FPlateReverbFastSettings::operator ==

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 32 · prototype

```
bool Audio::FPlateReverbFastSettings::operator ==(const FPlateReverbFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551587)

<a id="sym-1553462"></a>

## Audio::FPlateReverbFastSettings::operator !=

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 34 · prototype

```
bool Audio::FPlateReverbFastSettings::operator !=(const FPlateReverbFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551588)

<a id="sym-1553463"></a>

## Audio::FPlateReverbFast::FPlateReverbFast

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 62 · prototype

```
Audio::FPlateReverbFast::FPlateReverbFast(float InSampleRate,int32 InMaxInternalBufferSamples=512,const FPlateReverbFastSettings & InSettings=DefaultSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551589)

Комментарий исходника

```
InMaxInternalBufferSamples sets the maximum number of samples used in internal buffers.
```

<a id="sym-1553464"></a>

## Audio::FPlateReverbFast::~FPlateReverbFast

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 64 · prototype

```
Audio::FPlateReverbFast::~FPlateReverbFast()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551590)

<a id="sym-1553465"></a>

## Audio::FPlateReverbFast::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 67 · prototype

```
void Audio::FPlateReverbFast::SetSettings(const FPlateReverbFastSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551591)

Комментарий исходника

```
Copies, clamps and applies settings.
```

<a id="sym-1553466"></a>

## Audio::FPlateReverbFast::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 69 · prototype

```
const FPlateReverbFastSettings & Audio::FPlateReverbFast::GetSettings() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551592)

<a id="sym-1553467"></a>

## Audio::FPlateReverbFast::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 74 · prototype

```
void Audio::FPlateReverbFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutSamples,const int32 OutNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551593)

Комментарий исходника

```
Creates reverberated audio in OutSamples based upon InSamples
InNumChannels can be 1 or 2 channels.
OutSamples must be greater or equal to 2.
```

<a id="sym-1553468"></a>

## Audio::FPlateReverbFast::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 76 · prototype

```
void Audio::FPlateReverbFast::FlushAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-1553469"></a>

## Audio::FPlateReverbFast::ClampSettings

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 79 · prototype

```
void Audio::FPlateReverbFast::ClampSettings(FPlateReverbFastSettings & InOutSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551594)

Комментарий исходника

```
Clamp individual settings to values supported by this class.
```

<a id="sym-1553470"></a>

## Audio::FPlateReverbFast::InterleaveAndMixOutput

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 83 · prototype

```
void Audio::FPlateReverbFast::InterleaveAndMixOutput(const FAlignedFloatBuffer & InFrontLeftSamples,const FAlignedFloatBuffer & InFrontRightSamples,FAlignedFloatBuffer & OutSamples,const int32 OutNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551595)

Комментарий исходника

```
Copy reverberated samples to interleaved output samples. Map channels according to internal settings.
```

<a id="sym-1553471"></a>

## Audio::FPlateReverbFast::ApplySettings

Source/Runtime/SignalProcessing/Public/DSP/ReverbFast.h, строка 85 · prototype

```
void Audio::FPlateReverbFast::ApplySettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551596)

<a id="sym-1553472"></a>

## Audio::FRingModulation::FRingModulation

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 17 · prototype

```
Audio::FRingModulation::FRingModulation()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551597)

Комментарий исходника

```
Constructor
```

<a id="sym-1553473"></a>

## Audio::FRingModulation::~FRingModulation

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 20 · prototype

```
Audio::FRingModulation::~FRingModulation()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551598)

Комментарий исходника

```
Destructor
```

<a id="sym-1553474"></a>

## Audio::FRingModulation::Init

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 23 · prototype

```
void Audio::FRingModulation::Init(const float InSampleRate,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551599)

Комментарий исходника

```
Initialize the equalizer
```

<a id="sym-1553475"></a>

## Audio::FRingModulation::SetModulatorWaveType

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 26 · prototype

```
void Audio::FRingModulation::SetModulatorWaveType(const EOsc::Type InType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551603)

Комментарий исходника

```
The type of modulation
```

<a id="sym-1553476"></a>

## Audio::FRingModulation::SetModulationFrequency

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 29 · prototype

```
void Audio::FRingModulation::SetModulationFrequency(const float InModulationFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551604)

Комментарий исходника

```
Set the ring modulation frequency
```

<a id="sym-1553477"></a>

## Audio::FRingModulation::SetModulationDepth

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 32 · prototype

```
void Audio::FRingModulation::SetModulationDepth(const float InModulationDepth)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551605)

Комментарий исходника

```
Set the ring modulation depth
```

<a id="sym-1553478"></a>

## Audio::FRingModulation::SetExternalPatchSource

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 35 · prototype

```
void Audio::FRingModulation::SetExternalPatchSource(Audio::FPatchOutputStrongPtr InPatch)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551601)

Комментарий исходника

```
Sets that the modulation buffer is external
```

<a id="sym-1553479"></a>

## Audio::FRingModulation::SetDryLevel

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 38 · function

```
void Audio::FRingModulation::SetDryLevel(const float InDryLevel)
```

Выполняет присваивание DryLevel из InDryLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в DryLevel значение InDryLevel
```

<a id="sym-1553480"></a>

## Audio::FRingModulation::SetWetLevel

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 41 · prototype

```
void Audio::FRingModulation::SetWetLevel(const float InWetLevel)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551602)

Комментарий исходника

```
Set the wet level of the ring modulation
```

<a id="sym-1553481"></a>

## Audio::FRingModulation::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 44 · prototype

```
void Audio::FRingModulation::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551606)

Комментарий исходника

```
Process audio buffer
```

<a id="sym-1553482"></a>

## Audio::FRingModulation::UpdateScale

Source/Runtime/SignalProcessing/Public/DSP/RingModulation.h, строка 47 · prototype

```
void Audio::FRingModulation::UpdateScale()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551600)

<a id="sym-1553483"></a>

## Audio::FRuntimeResampler::FRuntimeResampler

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 27 · prototype

```
UE_API Audio::FRuntimeResampler::FRuntimeResampler(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551607)

Комментарий исходника

```
Construct a linear resampler.

@param InNumChannel - Number of audio channels in input and output buffers.
```

<a id="sym-1553484"></a>

## Audio::FRuntimeResampler::SetFrameRatio

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 36 · prototype

```
UE_API void Audio::FRuntimeResampler::SetFrameRatio(float InRatio,int32 InNumFramesToInterpolate=0)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551609)

Комментарий исходника

```
Sets the number of input frames to read per an output frame. 0.5 is
half speed, 1.f is normal speed, 2.0 is double speed.

@param InRatio - Ratio of input frames consumed per an output frame produced.
@param InNumFramesToInterpolate - Number of output frames over which
                                  to interpolate the frame ratio.
```

<a id="sym-1553485"></a>

## Audio::FRuntimeResampler::GetNumInputFramesNeededToProduceOutputFrames

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 44 · prototype

```
UE_API int32 Audio::FRuntimeResampler::GetNumInputFramesNeededToProduceOutputFrames(int32 InNumOutputFrames) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551611)

Комментарий исходника

```
Returns the minimum number of input frames needed to produce the desired
number of output frames given the current state of the resampler.

@param InNumOutputFrames - The desired number of output frames.
@return The minimum number of input frames.
```

<a id="sym-1553486"></a>

## Audio::FRuntimeResampler::GetNumOutputFramesProducedByInputFrames

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 52 · prototype

```
UE_API int32 Audio::FRuntimeResampler::GetNumOutputFramesProducedByInputFrames(int32 InNumInputFrames) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551612)

Комментарий исходника

```
Returns the maximum number of output frames that can be produced
from the provided number of input frames given the current state of the resampler.

@param InNumInputFrames - The number of provided input frames.
@return The maximum number of output frames.
```

<a id="sym-1553487"></a>

## Audio::FRuntimeResampler::ProcessCircularBuffer

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 66 · prototype

```
UE_API int32 Audio::FRuntimeResampler::ProcessCircularBuffer(FMultichannelCircularBuffer & InAudio,FMultichannelBuffer & OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551614)

Комментарий исходника

```
Consumes audio from the input buffer and produces audio in the output buffer.
The desired number of frames to produce is determined by the output audio buffer
size. For the desired number of samples to be produced, the input audio must have the minimum
number of frames needed to produce the output frames (see `GetNumInputFramesNeededToProduceOutputFrames(...)`).
Input samples which are no longer needed are removed from the input buffer.

@param InAudio - Multichannel circular buffer of input audio.
@param OutAudio - Multichannel buffer of output audio.
FMultichannelBuffer

@return Actual number of frames produced.
```

<a id="sym-1553488"></a>

## Audio::FRuntimeResampler::ProcessCircularBuffer

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 80 · prototype

```
UE_API int32 Audio::FRuntimeResampler::ProcessCircularBuffer(FMultichannelCircularBuffer & InAudio,FMultichannelBufferView & OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551615)

Комментарий исходника

```
Consumes audio from the input buffer and produces audio in the output buffer.
The desired number of frames to produce is determined by the output audio buffer
size. For the desired number of samples to be produced, the input audio must have the minimum
number of frames needed to produce the output frames (see `GetNumInputFramesNeededToProduceOutputFrames(...)`).
Input samples which are no longer needed are removed from the input buffer.

@param InAudio - Multichannel circular buffer of input audio.
@param OutAudio - Multichannel buffer of output audio.
FMultichannelBuffer

@return Actual number of frames produced.
```

<a id="sym-1553489"></a>

## Audio::FRuntimeResampler::ProcessInterleaved

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 92 · prototype

```
UE_API void Audio::FRuntimeResampler::ProcessInterleaved(TArrayView<const float> Input,TArrayView<float> Output,int32 & OutNumInputFramesConsumed,int32 & OutNumOutputFramesProduced)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551616)

Комментарий исходника

```
Consumes audio in an interleaved channel format from the input buffer and produces audio in the output buffer.
The desired number of frames to produce is determined by the output audio buffer
size. For the desired number of samples to be produced, the input audio must have the minimum
number of frames needed to produce the output frames (see `GetNumInputFramesNeededToProduceOutputFrames(...)`).

@param InAudio - Multichannel interleaved audio to use as input.
@param OutAudio - Buffer to receive multichannel interleaved output audio.
@param OutNumInputFramesConsumed - Receives the actual number of frames of input consumed.
@param OutNumOutputFramesProduced - Receives the actual number of frames of output produced.
```

<a id="sym-1553490"></a>

## Audio::FRuntimeResampler::Reset

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 97 · prototype

```
UE_API void Audio::FRuntimeResampler::Reset(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551608)

Комментарий исходника

```
Reset the internal state of the resampler. Call this if the next audio data to be submitted
is unrelated to the audio that has been submitted previously.
```

<a id="sym-1553491"></a>

## Audio::FRuntimeResampler::MapOutputFrameToInputFrameFP

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 100 · prototype

```
int64 Audio::FRuntimeResampler::MapOutputFrameToInputFrameFP(int32 InOutputFrameIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551610)

<a id="sym-1553492"></a>

## Audio::FRuntimeResampler::ProcessAudioInternal

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 115 · prototype

```
void Audio::FRuntimeResampler::ProcessAudioInternal(ResamplingParameters & Parameters)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551617)

<a id="sym-1553493"></a>

## Audio::FRuntimeResampler::ProcessAudioInBatches

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 117 · prototype

```
void Audio::FRuntimeResampler::ProcessAudioInBatches(ResamplingParameters & Parameters,int32 MaxSamplesPerBatch)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551618)

<a id="sym-1553494"></a>

## Audio::FRuntimeResampler::DoDirectCopy

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 120 · prototype

```
bool Audio::FRuntimeResampler::DoDirectCopy(ResamplingParameters & Parameters)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551619)

Комментарий исходника

```
Perform a quick memcpy if appropriate rather than resampling. Returns true if the memcpy was performed, false otherwise.
```

<a id="sym-1553495"></a>

## Audio::FRuntimeResampler::GenericResamplingCore

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 122 · prototype

```
void Audio::FRuntimeResampler::GenericResamplingCore(const ResamplingParameters & Parameters,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,int32 OutputEndIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551620)

<a id="sym-1553496"></a>

## Audio::FRuntimeResampler::MonoResamplingCore

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 123 · prototype

```
void Audio::FRuntimeResampler::MonoResamplingCore(const float * Input,float * Output,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,int32 OutputEndIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551621)

<a id="sym-1553497"></a>

## Audio::FRuntimeResampler::StereoInterleavedResamplingCore

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 124 · prototype

```
void Audio::FRuntimeResampler::StereoInterleavedResamplingCore(const float * Input,float * Output,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,int32 OutputEndIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551622)

<a id="sym-1553498"></a>

## Audio::FRuntimeResampler::StereoDeinterleavedResamplingCore

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 125 · prototype

```
void Audio::FRuntimeResampler::StereoDeinterleavedResamplingCore(const float * InputLeft,const float * InputRight,float * OutputLeft,float * OutputRight,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,int32 OutputEndIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551623)

<a id="sym-1553499"></a>

## Audio::FRuntimeResampler::ProcessCircularBufferGeneric

Source/Runtime/SignalProcessing/Public/DSP/RuntimeResampler.h, строка 128 · prototype

```
int32 Audio::FRuntimeResampler::ProcessCircularBufferGeneric(FMultichannelCircularBuffer & InAudio,OutputBufferType & OutAudio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551613)

<a id="sym-1553500"></a>

## Audio::FSampleBufferReader::FSampleBufferReader

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 24 · prototype

```
Audio::FSampleBufferReader::FSampleBufferReader()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551624)

<a id="sym-1553501"></a>

## Audio::FSampleBufferReader::~FSampleBufferReader

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 25 · prototype

```
Audio::FSampleBufferReader::~FSampleBufferReader()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551625)

<a id="sym-1553502"></a>

## Audio::FSampleBufferReader::Init

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 27 · prototype

```
void Audio::FSampleBufferReader::Init(const int32 InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551626)

<a id="sym-1553503"></a>

## Audio::FSampleBufferReader::SetBuffer

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 30 · prototype

```
void Audio::FSampleBufferReader::SetBuffer(const int16 * InBufferPtr,const int32 InNumBufferSamples,const int32 InNumChannels,const int32 InBufferSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551627)

Комментарий исходника

```
This must be a completely loaded buffer. This buffer reader doesn't OWN the buffer memory.
```

<a id="sym-1553504"></a>

## Audio::FSampleBufferReader::SeekTime

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 33 · prototype

```
void Audio::FSampleBufferReader::SeekTime(const float InTimeSec,const ESeekType::Type InSeekType=ESeekType::FromBeginning,const bool bWrap=true)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551630)

Комментарий исходника

```
Seeks the buffer the given time in seconds. Returns true if succeeded.
```

<a id="sym-1553505"></a>

## Audio::FSampleBufferReader::SetPitch

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 36 · prototype

```
void Audio::FSampleBufferReader::SetPitch(const float InPitch,const float InterpolationTimeSec=0.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551632)

Комментарий исходника

```
Sets the pitch of the buffer reader. Can be negative. Will linearly interpolate over the given time value.
```

<a id="sym-1553506"></a>

## Audio::FSampleBufferReader::SetScrubMode

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 39 · prototype

```
void Audio::FSampleBufferReader::SetScrubMode(const bool bInIsScrubMode)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551633)

Комментарий исходника

```
Puts the wave reader into scrub mode
```

<a id="sym-1553507"></a>

## Audio::FSampleBufferReader::SetScrubTimeWidth

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 42 · prototype

```
void Audio::FSampleBufferReader::SetScrubTimeWidth(const float InScrubTimeWidthSec)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551631)

Комментарий исходника

```
Sets the scrub width. The sound will loop between the scrub width region and the current frame
```

<a id="sym-1553508"></a>

## Audio::FSampleBufferReader::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 45 · function

```
int32 Audio::FSampleBufferReader::GetNumChannels() const
```

AST · строки 45–45

```
45 Возвращает BufferNumChannels
```

<a id="sym-1553509"></a>

## Audio::FSampleBufferReader::GetNumFrames

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 48 · function

```
int32 Audio::FSampleBufferReader::GetNumFrames() const
```

AST · строки 48–48

```
48 Возвращает BufferNumFrames
```

<a id="sym-1553510"></a>

## Audio::FSampleBufferReader::GetPlaybackProgress

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 51 · function

```
float Audio::FSampleBufferReader::GetPlaybackProgress() const
```

AST · строки 51–51

```
51 Возвращает PlaybackProgress
```

<a id="sym-1553511"></a>

## Audio::FSampleBufferReader::Generate

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 54 · prototype

```
bool Audio::FSampleBufferReader::Generate(float * OutAudioBuffer,const int32 NumFrames,const int32 OutChannels,const bool bWrap=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551636)

Комментарий исходника

```
Generates the next block of audio. Returns true if it's no longer playing (reached end of the buffer and not set to wrap)
```

<a id="sym-1553512"></a>

## Audio::FSampleBufferReader::HasBuffer

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 57 · function

```
bool Audio::FSampleBufferReader::HasBuffer() const
```

Результат определяет оператор != для левого операнда BufferPtr и правого операнда nullptr.

AST · строки 57–57

```
57 Возвращает BufferPtr != nullptr
```

<a id="sym-1553513"></a>

## Audio::FSampleBufferReader::ClearBuffer

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 60 · prototype

```
void Audio::FSampleBufferReader::ClearBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551628)

Комментарий исходника

```
Clears current buffer and resets state
```

<a id="sym-1553514"></a>

## Audio::FSampleBufferReader::GetSampleValueForChannel

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 64 · prototype

```
float Audio::FSampleBufferReader::GetSampleValueForChannel(const int32 Channel)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551638)

<a id="sym-1553515"></a>

## Audio::FSampleBufferReader::UpdateScrubMinAndMax

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 65 · prototype

```
void Audio::FSampleBufferReader::UpdateScrubMinAndMax()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551634)

<a id="sym-1553516"></a>

## Audio::FSampleBufferReader::UpdateSeekFrame

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 66 · prototype

```
void Audio::FSampleBufferReader::UpdateSeekFrame()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551629)

<a id="sym-1553517"></a>

## Audio::FSampleBufferReader::GetSampleValue

Source/Runtime/SignalProcessing/Public/DSP/SampleBufferReader.h, строка 67 · prototype

```
float Audio::FSampleBufferReader::GetSampleValue(const int16 * InBuffer,const int32 SampleIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551635)

<a id="sym-1553518"></a>

## Audio::ISampleRateConverter::~ISampleRateConverter

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 12 · prototype

```
Audio::ISampleRateConverter::~ISampleRateConverter()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553519"></a>

## Audio::ISampleRateConverter::Init

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 14 · prototype

```
void Audio::ISampleRateConverter::Init(const float InSampleRateRatio,const int32 InNumChannels)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553520"></a>

## Audio::ISampleRateConverter::SetSampleRateRatio

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 17 · prototype

```
void Audio::ISampleRateConverter::SetSampleRateRatio(const float InSampleRateRatio,const int32 NumInterpolationFrames=0)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553521"></a>

## Audio::ISampleRateConverter::ProcessFullbuffer

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 26 · prototype

```
int32 Audio::ISampleRateConverter::ProcessFullbuffer(const int16 * InBuffer,const int32 InNumSamples,TArray<float> & OutBuffer)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553522"></a>

## Audio::ISampleRateConverter::ProcessFullbuffer

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 27 · prototype

```
int32 Audio::ISampleRateConverter::ProcessFullbuffer(const float * InBuffer,const int32 InNumSamples,TArray<float> & OutBuffer)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553523"></a>

## Audio::ISampleRateConverter::ProcessChunk

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 38 · prototype

```
int32 Audio::ISampleRateConverter::ProcessChunk(const int16 * BufferChunk,const int32 NumInputSamples,const int32 RequestedFrames,TArray<float> & OutBuffer)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553524"></a>

## Audio::ISampleRateConverter::ProcessChunk

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 39 · prototype

```
int32 Audio::ISampleRateConverter::ProcessChunk(const float * BufferChunk,const int32 NumInputSamples,const int32 RequestedFrames,TArray<float> & OutBuffer)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553525"></a>

## Audio::ISampleRateConverter::CreateSampleRateConverter

Source/Runtime/SignalProcessing/Public/DSP/SampleRateConverter.h, строка 42 · prototype

```
ISampleRateConverter * Audio::ISampleRateConverter::CreateSampleRateConverter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551651)

Комментарий исходника

```
Creates a new instance
```

<a id="sym-1553526"></a>

## Audio::FSineOsc::FSineOsc

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 20 · prototype

```
Audio::FSineOsc::FSineOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551656)

Комментарий исходника

```
Constructor
```

<a id="sym-1553527"></a>

## Audio::FSineOsc::FSineOsc

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 23 · prototype

```
Audio::FSineOsc::FSineOsc(const int32 InSampleRate,const float InFrequencyHz,const float Scale=1.0f,const float Add=0.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551657)

Комментарий исходника

```
Non-default constructor
```

<a id="sym-1553528"></a>

## Audio::FSineOsc::~FSineOsc

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 26 · prototype

```
Audio::FSineOsc::~FSineOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551658)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1553529"></a>

## Audio::FSineOsc::Init

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 29 · prototype

```
void Audio::FSineOsc::Init(const int32 InSampleRate,const float InFrequencyHz,const float Scale=1.0f,const float Add=0.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551659)

Комментарий исходника

```
Initialize the oscillator with a sample rate and new frequency. Must be called before playing oscillator.
```

<a id="sym-1553530"></a>

## Audio::FSineOsc::SetScale

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 32 · prototype

```
void Audio::FSineOsc::SetScale(const float InScale)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551660)

Комментарий исходника

```
Sets the scale of the oscillator.
```

<a id="sym-1553531"></a>

## Audio::FSineOsc::SetAdd

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 35 · prototype

```
void Audio::FSineOsc::SetAdd(const float InAdd)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551661)

Комментарий исходника

```
Sets the scale of the oscillator.
```

<a id="sym-1553532"></a>

## Audio::FSineOsc::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 38 · prototype

```
void Audio::FSineOsc::SetFrequency(const float InFrequencyHz)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551662)

Комментарий исходника

```
Sets the frequency of the oscillator in Hz (based on sample rate). Performs initial condition calculation to avoid pops.
```

<a id="sym-1553533"></a>

## Audio::FSineOsc::GetFrequency

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 41 · prototype

```
float Audio::FSineOsc::GetFrequency() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551663)

Комментарий исходника

```
Returns the current frequency.
```

<a id="sym-1553534"></a>

## Audio::FSineOsc::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/SinOsc.h, строка 44 · prototype

```
float Audio::FSineOsc::ProcessAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551664)

Комментарий исходника

```
Generates the next sample of the oscillator.
```

<a id="sym-1553535"></a>

## Audio::FSineWaveTableOsc::FSineWaveTableOsc

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 17 · prototype

```
Audio::FSineWaveTableOsc::FSineWaveTableOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551665)

Комментарий исходника

```
Constructor
```

<a id="sym-1553536"></a>

## Audio::FSineWaveTableOsc::~FSineWaveTableOsc

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 20 · prototype

```
Audio::FSineWaveTableOsc::~FSineWaveTableOsc()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551666)

Комментарий исходника

```
Virtual Destructor
```

<a id="sym-1553537"></a>

## Audio::FSineWaveTableOsc::Init

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 23 · prototype

```
void Audio::FSineWaveTableOsc::Init(const float InSampleRate,const float InFrequencyHz,const float InPhase)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551667)

Комментарий исходника

```
Initialize the wave table oscillator
```

<a id="sym-1553538"></a>

## Audio::FSineWaveTableOsc::SetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 26 · prototype

```
void Audio::FSineWaveTableOsc::SetSampleRate(const float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551668)

Комментарий исходника

```
Sets the sample rate of the oscillator.
```

<a id="sym-1553539"></a>

## Audio::FSineWaveTableOsc::Reset

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 29 · prototype

```
void Audio::FSineWaveTableOsc::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551669)

Комментарий исходника

```
Resets the wave table read indices.
```

<a id="sym-1553540"></a>

## Audio::FSineWaveTableOsc::SetFrequencyHz

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 32 · prototype

```
void Audio::FSineWaveTableOsc::SetFrequencyHz(const float InFrequencyHz)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551670)

Комментарий исходника

```
Sets the frequency of the wave table oscillator.
```

<a id="sym-1553541"></a>

## Audio::FSineWaveTableOsc::GetFrequencyHz

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 35 · function

```
float Audio::FSineWaveTableOsc::GetFrequencyHz() const
```

AST · строки 35–35

```
35 Возвращает FrequencyHz
```

<a id="sym-1553542"></a>

## Audio::FSineWaveTableOsc::SetPhase

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 38 · prototype

```
void Audio::FSineWaveTableOsc::SetPhase(const float InPhase)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551671)

Комментарий исходника

```
Sets the phase of the wave table oscillator.
```

<a id="sym-1553543"></a>

## Audio::FSineWaveTableOsc::Generate

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 41 · prototype

```
void Audio::FSineWaveTableOsc::Generate(float * OutBuffer,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551673)

Комментарий исходника

```
Processes the wave table and fills a buffer
```

<a id="sym-1553544"></a>

## Audio::FSineWaveTableOsc::GetWaveTable

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 44 · prototype

```
const TArray<float> & Audio::FSineWaveTableOsc::GetWaveTable()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551674)

Комментарий исходника

```
The static sinusoidal wave table
```

<a id="sym-1553545"></a>

## Audio::FSineWaveTableOsc::UpdatePhaseIncrement

Source/Runtime/SignalProcessing/Public/DSP/SineWaveTableOsc.h, строка 47 · prototype

```
void Audio::FSineWaveTableOsc::UpdatePhaseIncrement()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551672)

<a id="sym-1553546"></a>

## Audio::TSlidingBuffer::TSlidingBuffer

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 34 · function

```
Audio::TSlidingBuffer::TSlidingBuffer(const int32 InNumWindowSamples,const int32 InNumHopSamples)
```

AST · строки 34–41

```
35 Инициализирует — : NumWindowSamples(InNumWindowSamples) , NumHopSamples(InNumHopSamples) , NumUnderflowSamples(0)
39 Вызывает check(NumWindowSamples >= 1)
40 Вызывает check(NumHopSamples >= 1)
```

<a id="sym-1553547"></a>

## Audio::TSlidingBuffer::TSlidingBuffer

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 43 · function

```
Audio::TSlidingBuffer::TSlidingBuffer()
```

AST · строки 43–46

```
44 Инициализирует — : TSlidingBuffer(1, 1)
45 Пустое тело функции.
```

<a id="sym-1553548"></a>

## Audio::TSlidingBuffer::TSlidingBuffer

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 48 · prototype

```
Audio::TSlidingBuffer::TSlidingBuffer(const TSlidingBuffer &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553549"></a>

## Audio::TSlidingBuffer::TSlidingBuffer

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 49 · prototype

```
Audio::TSlidingBuffer::TSlidingBuffer(TSlidingBuffer &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553550"></a>

## Audio::TSlidingBuffer::operator =

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 51 · prototype

```
TSlidingBuffer & Audio::TSlidingBuffer::operator =(const TSlidingBuffer & InOther)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1553551"></a>

## Audio::TSlidingBuffer::operator =

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 52 · prototype

```
TSlidingBuffer & Audio::TSlidingBuffer::operator =(TSlidingBuffer && InOther)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1553552"></a>

## Audio::TSlidingBuffer::GetNumWindowSamples

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 55 · function

```
int32 Audio::TSlidingBuffer::GetNumWindowSamples() const
```

AST · строки 55–58

```
57 Возвращает NumWindowSamples
```

<a id="sym-1553553"></a>

## Audio::TSlidingBuffer::GetNumHopSamples

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 61 · function

```
int32 Audio::TSlidingBuffer::GetNumHopSamples() const
```

AST · строки 61–64

```
63 Возвращает NumHopSamples
```

<a id="sym-1553554"></a>

## Audio::TSlidingBuffer::GetNumUnderflowSamples

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 67 · function

```
int32 Audio::TSlidingBuffer::GetNumUnderflowSamples() const
```

AST · строки 67–70

```
69 Возвращает NumUnderflowSamples
```

<a id="sym-1553555"></a>

## Audio::TSlidingBuffer::GetStorage

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 72 · function

```
TArrayView<const InSampleType> Audio::TSlidingBuffer::GetStorage() const
```

AST · строки 72–75

```
74 Возвращает StorageBuffer
```

<a id="sym-1553556"></a>

## Audio::TSlidingBuffer::StoreForFutureWindows

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 82 · function

```
void Audio::TSlidingBuffer::StoreForFutureWindows(TArrayView<const InSampleType> InBuffer)
```

AST · строки 82–157

```
84 Если (NumUnderflowSamples > 0)
87   Если (StorageBuffer.Num() > NumUnderflowSamples)
89     Вызывает StorageBuffer.RemoveAt(0, NumUnderflowSamples)
90     Записывает в NumUnderflowSamples значение 0
92   Иначе
94     Обновляет NumUnderflowSamples операцией -= с StorageBuffer.Num()
95     Вызывает StorageBuffer.Reset()
100 Объявляет — int32 NumSamples = InBuffer.Num() + StorageBuffer.Num() - NumUnderflowSamples;
102 Если (NumSamples < 0)
105   Обновляет NumUnderflowSamples операцией -= с InBuffer.Num()
107 Иначе
107   Если (NumSamples < NumWindowSamples)
110     Объявляет — int32 NumToCopy = NumSamples - StorageBuffer.Num();
111     Объявляет — int32 InBufferIndex = InBuffer.Num() - NumToCopy;
112     Вызывает StorageBuffer.Append(&InBuffer.GetData()[InBufferIndex], NumToCopy)
115     Записывает в NumUnderflowSamples значение 0
117   Иначе
120     Объявляет — int32 NumWindowsGenerated = (NumSamples - NumWindowSamples) / NumHopSamples + 1;
123     Объявляет — int32 NumRemainingSamples = NumSamples - (NumWindowsGenerated * NumHopSamples);
125     Если (NumRemainingSamples > InBuffer.Num())
128       Объявляет — int32 NumToKeep = NumRemainingSamples - InBuffer.Num();
129       Объявляет — int32 NumToRemove = StorageBuffer.Num() - NumToKeep;
131       Если (NumToRemove > 0)
134         Вызывает StorageBuffer.RemoveAt(0, NumToRemove)
137       Вызывает StorageBuffer.Append(InBuffer.GetData(), InBuffer.Num())
139     Иначе
139       Если (NumRemainingSamples > 0)
142         Вызывает StorageBuffer.Reset(NumRemainingSamples)
143         Вызывает StorageBuffer.AddUninitialized(NumRemainingSamples)
145         Объявляет — int32 NewBufferCopyIndex = InBuffer.Num() - NumRemainingSamples;
146         Вызывает FMemory::Memcpy(StorageBuffer.GetData(), &InBuffer.GetData()[NewBufferCopyIndex], NumRemainingSamples * sizeof(InSampleType))
148       Иначе
153         Записывает в NumUnderflowSamples значение -NumRemainingSamples
154         Вызывает StorageBuffer.Reset(0)
```

<a id="sym-1553557"></a>

## Audio::TSlidingBuffer::Reset

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 162 · function

```
void Audio::TSlidingBuffer::Reset()
```

AST · строки 162–166

```
164 Вызывает StorageBuffer.Reset()
165 Записывает в NumUnderflowSamples значение 0
```

<a id="sym-1553558"></a>

## Audio::TSlidingWindow::TSlidingWindowIterator::TSlidingWindowIterator

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 236 · function

```
Audio::TSlidingWindow::TSlidingWindowIterator::TSlidingWindowIterator(const TSlidingWindow & InSlidingWindow,TArray<InSampleType,InAllocator> & OutWindowBuffer,int32 InReadIndex)
```

AST · строки 236–245

```
237 Инициализирует — : SlidingWindow(InSlidingWindow) , WindowBuffer(OutWindowBuffer) , ReadIndex(InReadIndex)
241 Если (ReadIndex > SlidingWindow.MaxReadIndex)
243   Записывает в ReadIndex значение ReadIndexEnd
```

<a id="sym-1553559"></a>

## Audio::TSlidingWindow::TSlidingWindowIterator::operator ++

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 250 · function

```
TSlidingWindowIterator Audio::TSlidingWindow::TSlidingWindowIterator::operator ++()
```

AST · строки 250–262

```
252 Если (ReadIndex != ReadIndexEnd)
254   Обновляет ReadIndex операцией += с SlidingWindow.NumHopSamples
255   Если (ReadIndex > SlidingWindow.MaxReadIndex)
257     Записывает в ReadIndex значение ReadIndexEnd
261 Возвращает *this
```

<a id="sym-1553560"></a>

## Audio::TSlidingWindow::TSlidingWindowIterator::operator !=

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 268 · function

```
bool Audio::TSlidingWindow::TSlidingWindowIterator::operator !=(const TSlidingWindowIterator & Other) const
```

Результат определяет оператор != для левого операнда ReadIndex и правого операнда Other.ReadIndex.

AST · строки 268–271

```
270 Возвращает ReadIndex != Other.ReadIndex
```

<a id="sym-1553561"></a>

## Audio::TSlidingWindow::TSlidingWindowIterator::operator *

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 276 · function

```
TArray<InSampleType,InAllocator> & Audio::TSlidingWindow::TSlidingWindowIterator::operator *()
```

Границы Ctags · строки 276–323

```
278 Если (ReadIndex != ReadIndexEnd)
281   Вызывает WindowBuffer.Reset(SlidingWindow.NumWindowSamples)
282   Вызывает WindowBuffer.AddUninitialized(SlidingWindow.NumWindowSamples)
284   Объявляет — int32 SamplesFilled = 0;
286   Если (ReadIndex < SlidingWindow.StorageBuffer.Num())
289     Объявляет — int32 SamplesToCopy = SlidingWindow.StorageBuffer.Num() - ReadIndex;
290     Вызывает FMemory::Memcpy(WindowBuffer.GetData(), &SlidingWindow.StorageBuffer.GetData()[ReadIndex], SamplesToCopy * sizeof(InSampleType))
291     Обновляет SamplesFilled операцией += с SamplesToCopy
294   Если (SamplesFilled < SlidingWindow.NumWindowSamples)
297     Объявляет — int32 NewBufferIndex = ReadIndex - SlidingWindow.StorageBuffer.Num() + SamplesFilled;
298     Объявляет — int32 NewBufferRemaining = SlidingWindow.NewBuffer.Num() - NewBufferIndex;
299     Объявляет — int32 SamplesToCopy = FMath::Min(SlidingWindow.NumWindowSamples - SamplesFilled, NewBufferRemaining);
301     Если (SamplesToCopy > 0)
303       Вызывает FMemory::Memcpy(&WindowBuffer.GetData()[SamplesFilled], &SlidingWindow.NewBuffer.GetData()[NewBufferIndex], SamplesToCopy * sizeof(InSampleType))
305       Обновляет SamplesFilled операцией += с SamplesToCopy
309   Если (SamplesFilled < SlidingWindow.NumWindowSamples)
312     Объявляет — int32 SamplesToZeropad = SlidingWindow.NumWindowSamples - SamplesFilled;
313     Вызывает FMemory::Memset(&WindowBuffer.GetData()[SamplesFilled], 0, sizeof(InSampleType) * SamplesToZeropad)
316 Иначе
319   Вызывает WindowBuffer.Reset()
322 Возвращает WindowBuffer
```

<a id="sym-1553562"></a>

## Audio::TSlidingWindow::TSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 333 · function

```
Audio::TSlidingWindow::TSlidingWindow(const TSlidingBuffer<InSampleType> & InSlidingBuffer,TArrayView<const InSampleType> InNewBuffer,bool bDoFlush)
```

AST · строки 333–373

```
334 Инициализирует — : StorageBuffer(InSlidingBuffer.GetStorage()) , NewBuffer(InNewBuffer) , NumWindowSamples(InSlidingBuffer.GetNumWindowSamples()) , NumHopSamples(InSlidingBuffer.GetNumHopSamples()) , MaxReadIndex(0) , NumUnderflowSamples(InSlidingBuffer.GetNumUnderflowSamples())
342 Объявляет — int32 NumSamples = NewBuffer.Num() + StorageBuffer.Num();
344 Если (bDoFlush && (NumSamples > 0))
347   Объявляет — int32 NumZeroPad = 0;
349   Если (NumSamples < NumWindowSamples)
351     Записывает в NumZeroPad значение NumWindowSamples - NumSamples
353   Иначе
356     Объявляет — int32 NumWindowsGenerated = (NumSamples - NumWindowSamples - NumUnderflowSamples) / NumHopSamples + 1;
357     Объявляет — int32 NumRemaining = NumSamples - (NumWindowsGenerated * NumHopSamples);
358     Если (NumRemaining > 0)
360       Записывает в NumZeroPad значение NumWindowSamples - NumRemaining
364   Обновляет NumSamples операцией += с NumZeroPad
367 Записывает в MaxReadIndex значение NumSamples - NumWindowSamples
369 Если (MaxReadIndex < 0)
371   Записывает в MaxReadIndex значение TSlidingWindowIterator<>::ReadIndexEnd
```

<a id="sym-1553563"></a>

## Audio::TSlidingWindow::~TSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 375 · prototype

```
Audio::TSlidingWindow::~TSlidingWindow()
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553564"></a>

## Audio::TSlidingWindow::begin

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 383 · function

```
TSlidingWindowIterator<InAllocator> Audio::TSlidingWindow::begin(TArray<InSampleType,InAllocator> & OutWindowBuffer) const
```

AST · строки 383–391

```
385 Если (MaxReadIndex == TSlidingWindowIterator<>::ReadIndexEnd)
387   Возвращает end<InAllocator>(OutWindowBuffer)
390 Возвращает TSlidingWindowIterator<InAllocator>(*this, OutWindowBuffer, NumUnderflowSamples)
```

<a id="sym-1553565"></a>

## Audio::TSlidingWindow::end

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 399 · function

```
TSlidingWindowIterator<InAllocator> Audio::TSlidingWindow::end(TArray<InSampleType,InAllocator> & OutWindowBuffer) const
```

AST · строки 399–402

```
401 Возвращает TSlidingWindowIterator<InAllocator>(*this, OutWindowBuffer, TSlidingWindowIterator<InAllocator>::ReadIndexEnd)
```

<a id="sym-1553566"></a>

## Audio::TScopedSlidingWindow::TScopedSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 415 · prototype

```
Audio::TScopedSlidingWindow::TScopedSlidingWindow(TScopedSlidingWindow const &)
```

Явное объявление · строки 415–415

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1553567"></a>

## Audio::TScopedSlidingWindow::operator =

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 416 · prototype

```
void Audio::TScopedSlidingWindow::operator =(TScopedSlidingWindow const &)
```

Явное объявление · строки 416–416

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1553568"></a>

## Audio::TScopedSlidingWindow::TScopedSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 417 · prototype

```
Audio::TScopedSlidingWindow::TScopedSlidingWindow(TScopedSlidingWindow &&)
```

Явное объявление · строки 417–417

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1553569"></a>

## Audio::TScopedSlidingWindow::operator =

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 418 · prototype

```
TScopedSlidingWindow & Audio::TScopedSlidingWindow::operator =(TScopedSlidingWindow &&)
```

Явное объявление · строки 418–418

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1553570"></a>

## Audio::TScopedSlidingWindow::TScopedSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 430 · function

```
Audio::TScopedSlidingWindow::TScopedSlidingWindow(TSlidingBuffer<InSampleType> & InSlidingBuffer,TArrayView<const InSampleType> InNewBuffer,bool bDoFlush=false)
```

AST · строки 430–433

```
431 Инициализирует — : TSlidingWindow<InSampleType>(InSlidingBuffer, InNewBuffer, bDoFlush) , SlidingBuffer(InSlidingBuffer)
433 Пустое тело функции.
```

<a id="sym-1553571"></a>

## Audio::TScopedSlidingWindow::~TScopedSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 438 · function

```
Audio::TScopedSlidingWindow::~TScopedSlidingWindow()
```

Передаёт управление SlidingBuffer.StoreForFutureWindows с аргументами TSlidingWindow<InSampleType>::NewBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает SlidingBuffer.StoreForFutureWindows(TSlidingWindow<InSampleType>::NewBuffer)
```

<a id="sym-1553572"></a>

## Audio::TAutoSlidingWindow::TAutoSlidingWindow

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 492 · function

```
Audio::TAutoSlidingWindow::TAutoSlidingWindow(TSlidingBuffer<InSampleType> & InBuffer,TArrayView<const InSampleType> InNewBuffer,TArray<InSampleType,InAllocator> & OutWindow,bool bDoFlush=false)
```

AST · строки 492–495

```
493 Инициализирует — : TScopedSlidingWindow<InSampleType>(InBuffer, InNewBuffer, bDoFlush) , WindowBuffer(OutWindow)
495 Пустое тело функции.
```

<a id="sym-1553573"></a>

## Audio::TAutoSlidingWindow::begin

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 502 · function

```
TAutoSlidingWindowIterator Audio::TAutoSlidingWindow::begin()
```

AST · строки 502–505

```
504 Возвращает TSlidingWindow<InSampleType>::template begin<InAllocator>(WindowBuffer)
```

<a id="sym-1553574"></a>

## Audio::TAutoSlidingWindow::end

Source/Runtime/SignalProcessing/Public/DSP/SlidingWindow.h, строка 512 · function

```
TAutoSlidingWindowIterator Audio::TAutoSlidingWindow::end()
```

AST · строки 512–515

```
514 Возвращает TSlidingWindow<InSampleType>::template end<InAllocator>(WindowBuffer)
```

<a id="sym-1553575"></a>

## Audio::FSpectrumAnalyzerSettings::FSpectrumAnalyzerSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 43 · function

```
Audio::FSpectrumAnalyzerSettings::FSpectrumAnalyzerSettings()
```

AST · строки 43–47

```
44 Инициализирует — : WindowType(EWindowType::Hann) , FFTSize(EFFTSize::Default) , HopSize(0.0f)
47 Пустое тело функции.
```

<a id="sym-1553576"></a>

## Audio::FSpectrumBandExtractorSpectrumSettings::FSpectrumBandExtractorSpectrumSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 111 · function

```
Audio::FSpectrumBandExtractorSpectrumSettings::FSpectrumBandExtractorSpectrumSettings()
```

AST · строки 111–116

```
112 Инициализирует — : SampleRate(48000.f) , FFTSize(1024) , FFTScaling(EFFTScaling::None) , WindowType(EWindowType::None)
116 Пустое тело функции.
```

<a id="sym-1553577"></a>

## Audio::FSpectrumBandExtractorSpectrumSettings::operator ==

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 119 · function

```
bool Audio::FSpectrumBandExtractorSpectrumSettings::operator ==(const FSpectrumBandExtractorSpectrumSettings & Other) const
```

AST · строки 119–126

```
121 Объявляет — bool bIsEqual = ((SampleRate == Other.SampleRate) && (FFTSize == Other.FFTSize) && (FFTScaling == Other.FFTScaling) && (WindowType == Other.WindowType));
125 Возвращает bIsEqual
```

<a id="sym-1553578"></a>

## Audio::FSpectrumBandExtractorSpectrumSettings::operator !=

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 129 · function

```
bool Audio::FSpectrumBandExtractorSpectrumSettings::operator !=(const FSpectrumBandExtractorSpectrumSettings & Other) const
```

AST · строки 129–132

```
131 Возвращает !(*this == Other)
```

<a id="sym-1553579"></a>

## Audio::ISpectrumBandExtractor::~ISpectrumBandExtractor

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 177 · prototype

```
Audio::ISpectrumBandExtractor::~ISpectrumBandExtractor()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553580"></a>

## Audio::ISpectrumBandExtractor::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 180 · prototype

```
void Audio::ISpectrumBandExtractor::SetSettings(const FSpectrumBandExtractorSettings & InSettings)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553581"></a>

## Audio::ISpectrumBandExtractor::SetSpectrumSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 183 · prototype

```
void Audio::ISpectrumBandExtractor::SetSpectrumSettings(const FSpectrumBandExtractorSpectrumSettings & InSettings)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553582"></a>

## Audio::ISpectrumBandExtractor::RemoveAllBands

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 186 · prototype

```
void Audio::ISpectrumBandExtractor::RemoveAllBands()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553583"></a>

## Audio::ISpectrumBandExtractor::GetNumBands

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 189 · prototype

```
int32 Audio::ISpectrumBandExtractor::GetNumBands() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553584"></a>

## Audio::ISpectrumBandExtractor::AddBand

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 192 · prototype

```
void Audio::ISpectrumBandExtractor::AddBand(const FBandSettings & InSettings)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553585"></a>

## Audio::ISpectrumBandExtractor::ExtractBands

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 200 · prototype

```
void Audio::ISpectrumBandExtractor::ExtractBands(const FAlignedFloatBuffer & InComplexBuffer,double InTimestamp,TArray<float> & OutValues)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553586"></a>

## Audio::ISpectrumBandExtractor::CreateSpectrumBandExtractor

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 203 · prototype

```
TUniquePtr<ISpectrumBandExtractor> Audio::ISpectrumBandExtractor::CreateSpectrumBandExtractor(const FSpectrumBandExtractorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551708)

Комментарий исходника

```
Creates a ISpectrumBandExtractor.
```

<a id="sym-1553587"></a>

## Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 213 · prototype

```
Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551728)

<a id="sym-1553588"></a>

## Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 214 · prototype

```
Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer(int32 InNum)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551729)

<a id="sym-1553589"></a>

## Audio::FSpectrumAnalyzerBuffer::Reset

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 216 · prototype

```
void Audio::FSpectrumAnalyzerBuffer::Reset(int32 InNum)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551730)

<a id="sym-1553590"></a>

## Audio::FSpectrumAnalyzerBuffer::StartWorkOnBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 219 · prototype

```
FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::StartWorkOnBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551733)

Комментарий исходника

```
Input. Used on analysis thread to lock a buffer to write to.
```

<a id="sym-1553591"></a>

## Audio::FSpectrumAnalyzerBuffer::StopWorkOnBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 222 · prototype

```
void Audio::FSpectrumAnalyzerBuffer::StopWorkOnBuffer(double InTimestamp)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551734)

Комментарий исходника

```
When calling stop work on buffer, also set timestmap associated with buffer.
```

<a id="sym-1553592"></a>

## Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 225 · prototype

```
const FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551736)

Комментарий исходника

```
Output. Used to lock the most recent buffer we analyzed.
```

<a id="sym-1553593"></a>

## Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 229 · prototype

```
const FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer(double & OutTimestamp) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551735)

Комментарий исходника

```
Output. Used to lock the most recent buffer we analyzed.
OutTimestamp is populated with the timestamp associated with the buffer wehn StopWorkOnBuffer is called.
```

<a id="sym-1553594"></a>

## Audio::FSpectrumAnalyzerBuffer::UnlockBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 230 · prototype

```
void Audio::FSpectrumAnalyzerBuffer::UnlockBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551737)

<a id="sym-1553595"></a>

## Audio::FSpectrumAnalyzerBuffer::IncrementInputIndex

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 238 · prototype

```
void Audio::FSpectrumAnalyzerBuffer::IncrementInputIndex()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551731)

Комментарий исходника

```
Private functions. Either increments or decrements the respective counter,
based on which index is currently in use. Mutually locked.
```

<a id="sym-1553596"></a>

## Audio::FSpectrumAnalyzerBuffer::IncrementOutputIndex

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 239 · prototype

```
void Audio::FSpectrumAnalyzerBuffer::IncrementOutputIndex()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551732)

<a id="sym-1553597"></a>

## Audio::FSpectrumAnalysisAsyncWorker::FSpectrumAnalysisAsyncWorker

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 252 · function

```
Audio::FSpectrumAnalysisAsyncWorker::FSpectrumAnalysisAsyncWorker(TWeakPtr<FSpectrumAnalyzer,ESPMode::ThreadSafe> InAnalyzer,bool bInUseLatestAudio)
```

AST · строки 252–256

```
253 Инициализирует — : AnalyzerWeakPtr(InAnalyzer) , bUseLatestAudio(bInUseLatestAudio) , bIsAbandoned(false)
256 Пустое тело функции.
```

<a id="sym-1553598"></a>

## Audio::FSpectrumAnalysisAsyncWorker::GetStatId

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 258 · function

```
TStatId Audio::FSpectrumAnalysisAsyncWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSpectrumAnalysisAsyncWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSpectrumAnalysisAsyncWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1553599"></a>

## Audio::FSpectrumAnalysisAsyncWorker::DoWork

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 263 · prototype

```
void Audio::FSpectrumAnalysisAsyncWorker::DoWork()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551738)

<a id="sym-1553600"></a>

## Audio::FSpectrumAnalysisAsyncWorker::CanAbandon

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 265 · function

```
bool Audio::FSpectrumAnalysisAsyncWorker::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–268

```
267 Возвращает true
```

<a id="sym-1553601"></a>

## Audio::FSpectrumAnalysisAsyncWorker::Abandon

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 270 · prototype

```
void Audio::FSpectrumAnalysisAsyncWorker::Abandon()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551739)

<a id="sym-1553602"></a>

## Audio::FSpectrumAnalysisAsyncWorker::FSpectrumAnalysisAsyncWorker

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 273 · prototype

```
Audio::FSpectrumAnalysisAsyncWorker::FSpectrumAnalysisAsyncWorker()
```

Явное объявление · строки 273–273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1553603"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 304 · prototype

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551709)

Комментарий исходника

```
If an instance is created using the default constructor, Init() must be called before it is used.
```

<a id="sym-1553604"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 307 · prototype

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551711)

Комментарий исходника

```
If an instance is created using either of these constructors, Init() is not neccessary.
```

<a id="sym-1553605"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 308 · prototype

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551710)

<a id="sym-1553606"></a>

## Audio::FSpectrumAnalyzer::~FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 310 · prototype

```
Audio::FSpectrumAnalyzer::~FSpectrumAnalyzer()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553607"></a>

## Audio::FSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 313 · prototype

```
void Audio::FSpectrumAnalyzer::Init(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551712)

Комментарий исходника

```
Initialize sample rate of analyzer if not known at time of construction
```

<a id="sym-1553608"></a>

## Audio::FSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 314 · prototype

```
void Audio::FSpectrumAnalyzer::Init(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551713)

<a id="sym-1553609"></a>

## Audio::FSpectrumAnalyzer::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 317 · prototype

```
void Audio::FSpectrumAnalyzer::SetSettings(const FSpectrumAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551716)

Комментарий исходника

```
Update the settings used by this Spectrum Analyzer. Safe to call on any thread, but should not be called every tick.
```

<a id="sym-1553610"></a>

## Audio::FSpectrumAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 320 · prototype

```
void Audio::FSpectrumAnalyzer::GetSettings(FSpectrumAnalyzerSettings & OutSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551717)

Комментарий исходника

```
Get the current settings used by this Spectrum Analyzer.
```

<a id="sym-1553611"></a>

## Audio::FSpectrumAnalyzer::GetMagnitudeForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 323 · prototype

```
float Audio::FSpectrumAnalyzer::GetMagnitudeForFrequency(float InFrequency,EPeakInterpolationMethod InMethod=EPeakInterpolationMethod::Linear)
```

Комментарий исходника

```
Samples magnitude (linearly) for a given frequency, in Hz.
```

<a id="sym-1553612"></a>

## Audio::FSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 324 · prototype

```
float Audio::FSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency(float InFrequency,EPeakInterpolationMethod InMethod=EPeakInterpolationMethod::Linear)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551719)

<a id="sym-1553613"></a>

## Audio::FSpectrumAnalyzer::GetPhaseForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 327 · prototype

```
float Audio::FSpectrumAnalyzer::GetPhaseForFrequency(float InFrequency,EPeakInterpolationMethod InMethod=EPeakInterpolationMethod::Linear)
```

Комментарий исходника

```
Samples phase for a given frequency, in Hz.
```

<a id="sym-1553614"></a>

## Audio::FSpectrumAnalyzer::GetBands

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 330 · prototype

```
void Audio::FSpectrumAnalyzer::GetBands(ISpectrumBandExtractor & InExtractor,TArray<float> & OutValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551721)

Комментарий исходника

```
Return array of bands using spectrum band extractor.
```

<a id="sym-1553615"></a>

## Audio::FSpectrumAnalyzer::LockOutputBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 336 · prototype

```
void Audio::FSpectrumAnalyzer::LockOutputBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551722)

Комментарий исходника

```
You can call this function to ensure that you're sampling the same window of frequency data,
Then call UnlockOutputBuffer when you're done.
Otherwise, GetMagnitudeForFrequency and GetPhaseForFrequency will always use the latest window
of frequency data.
```

<a id="sym-1553616"></a>

## Audio::FSpectrumAnalyzer::UnlockOutputBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 337 · prototype

```
void Audio::FSpectrumAnalyzer::UnlockOutputBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551723)

<a id="sym-1553617"></a>

## Audio::FSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 340 · prototype

```
bool Audio::FSpectrumAnalyzer::PushAudio(const TSampleBuffer<float> & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551724)

Комментарий исходника

```
Push audio to queue. Returns false if the queue is already full.
```

<a id="sym-1553618"></a>

## Audio::FSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 341 · prototype

```
bool Audio::FSpectrumAnalyzer::PushAudio(const float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551725)

<a id="sym-1553619"></a>

## Audio::FSpectrumAnalyzer::PerformAnalysisIfPossible

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 346 · prototype

```
bool Audio::FSpectrumAnalyzer::PerformAnalysisIfPossible(bool bUseLatestAudio=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551726)

Комментарий исходника

```
Thread safe call to perform actual FFT. Returns true if it performed the FFT, false otherwise.
If bUseLatestAudio is set to true, this function will flush the entire input buffer, potentially losing data.
Otherwise it will only consume enough samples necessary to perform a single FFT.
```

<a id="sym-1553620"></a>

## Audio::FSpectrumAnalyzer::IsInitialized

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 350 · prototype

```
bool Audio::FSpectrumAnalyzer::IsInitialized()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551727)

Комментарий исходника

```
Returns false if this instance of FSpectrumAnalyzer was constructed with the default constructor
and Init() has not been called yet.
```

<a id="sym-1553621"></a>

## Audio::FSpectrumAnalyzer::ResetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 356 · prototype

```
void Audio::FSpectrumAnalyzer::ResetSettings()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551714)

Комментарий исходника

```
Called on analysis thread.
```

<a id="sym-1553622"></a>

## Audio::FSpectrumAnalyzer::PerformInterpolation

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 359 · prototype

```
void Audio::FSpectrumAnalyzer::PerformInterpolation(const FAlignedFloatBuffer & InComplexBuffer,EPeakInterpolationMethod InMethod,const float InFreq,float & OutReal,float & OutImag)
```

Комментарий исходника

```
Called in GetMagnitudeForFrequency and GetPhaseForFrequency.
```

<a id="sym-1553623"></a>

## Audio::FSpectrumAnalyzerScopeLock::FSpectrumAnalyzerScopeLock

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 391 · function

```
Audio::FSpectrumAnalyzerScopeLock::FSpectrumAnalyzerScopeLock(FSpectrumAnalyzer * InAnalyzer)
```

AST · строки 391–395

```
392 Инициализирует — : Analyzer(InAnalyzer)
394 Вызывает Analyzer->LockOutputBuffer()
```

<a id="sym-1553624"></a>

## Audio::FSpectrumAnalyzerScopeLock::~FSpectrumAnalyzerScopeLock

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 397 · function

```
Audio::FSpectrumAnalyzerScopeLock::~FSpectrumAnalyzerScopeLock()
```

Передаёт управление Analyzer->UnlockOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает Analyzer->UnlockOutputBuffer()
```

<a id="sym-1553625"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 410 · prototype

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(const FSpectrumAnalyzer &)
```

Явное объявление · строки 410–410

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1553626"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 411 · prototype

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(FSpectrumAnalyzer &&)
```

Явное объявление · строки 411–411

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1553627"></a>

## Audio::FAsyncSpectrumAnalyzer::operator =

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 413 · prototype

```
FAsyncSpectrumAnalyzer & Audio::FAsyncSpectrumAnalyzer::operator =(const FSpectrumAnalyzer &)
```

Явное объявление · строки 413–413

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1553628"></a>

## Audio::FAsyncSpectrumAnalyzer::operator =

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 414 · prototype

```
FAsyncSpectrumAnalyzer & Audio::FAsyncSpectrumAnalyzer::operator =(FSpectrumAnalyzer &&)
```

Явное объявление · строки 414–414

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1553629"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 418 · prototype

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551740)

<a id="sym-1553630"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 420 · prototype

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551741)

Комментарий исходника

```
If an instance is created using either of these constructors, Init() is not neccessary.
```

<a id="sym-1553631"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 421 · prototype

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551742)

<a id="sym-1553632"></a>

## Audio::FAsyncSpectrumAnalyzer::~FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 423 · prototype

```
Audio::FAsyncSpectrumAnalyzer::~FAsyncSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551743)

<a id="sym-1553633"></a>

## Audio::FAsyncSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 426 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::Init(float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551744)

Комментарий исходника

```
Initialize sample rate of analyzer if not known at time of construction
```

<a id="sym-1553634"></a>

## Audio::FAsyncSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 427 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::Init(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551745)

<a id="sym-1553635"></a>

## Audio::FAsyncSpectrumAnalyzer::IsInitialized

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 431 · prototype

```
bool Audio::FAsyncSpectrumAnalyzer::IsInitialized()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551746)

Комментарий исходника

```
Returns false if this instance of FSpectrumAnalyzer was constructed with the default constructor
and Init() has not been called yet.
```

<a id="sym-1553636"></a>

## Audio::FAsyncSpectrumAnalyzer::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 434 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::SetSettings(const FSpectrumAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551747)

Комментарий исходника

```
Update the settings used by this Spectrum Analyzer. Safe to call on any thread, but should not be called every tick.
```

<a id="sym-1553637"></a>

## Audio::FAsyncSpectrumAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 437 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::GetSettings(FSpectrumAnalyzerSettings & OutSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551748)

Комментарий исходника

```
Get the current settings used by this Spectrum Analyzer.
```

<a id="sym-1553638"></a>

## Audio::FAsyncSpectrumAnalyzer::GetMagnitudeForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 440 · prototype

```
float Audio::FAsyncSpectrumAnalyzer::GetMagnitudeForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod=FSpectrumAnalyzer::EPeakInterpolationMethod::Linear)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551749)

Комментарий исходника

```
Samples magnitude (linearly) for a given frequency, in Hz.
```

<a id="sym-1553639"></a>

## Audio::FAsyncSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 441 · prototype

```
float Audio::FAsyncSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod=FSpectrumAnalyzer::EPeakInterpolationMethod::Linear)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551750)

<a id="sym-1553640"></a>

## Audio::FAsyncSpectrumAnalyzer::GetPhaseForFrequency

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 444 · prototype

```
float Audio::FAsyncSpectrumAnalyzer::GetPhaseForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod=FSpectrumAnalyzer::EPeakInterpolationMethod::Linear)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551751)

Комментарий исходника

```
Samples phase for a given frequency, in Hz.
```

<a id="sym-1553641"></a>

## Audio::FAsyncSpectrumAnalyzer::GetBands

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 447 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::GetBands(ISpectrumBandExtractor & InExtractor,TArray<float> & OutValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551752)

Комментарий исходника

```
Return array of bands using spectrum band extractor.
```

<a id="sym-1553642"></a>

## Audio::FAsyncSpectrumAnalyzer::LockOutputBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 453 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::LockOutputBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551753)

Комментарий исходника

```
You can call this function to ensure that you're sampling the same window of frequency data,
Then call UnlockOutputBuffer when you're done.
Otherwise, GetMagnitudeForFrequency and GetPhaseForFrequency will always use the latest window
of frequency data.
```

<a id="sym-1553643"></a>

## Audio::FAsyncSpectrumAnalyzer::UnlockOutputBuffer

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 454 · prototype

```
void Audio::FAsyncSpectrumAnalyzer::UnlockOutputBuffer()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551754)

<a id="sym-1553644"></a>

## Audio::FAsyncSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 457 · prototype

```
bool Audio::FAsyncSpectrumAnalyzer::PushAudio(const TSampleBuffer<float> & InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551755)

Комментарий исходника

```
Push audio to queue. Returns false if the queue is already full.
```

<a id="sym-1553645"></a>

## Audio::FAsyncSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 458 · prototype

```
bool Audio::FAsyncSpectrumAnalyzer::PushAudio(const float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551756)

<a id="sym-1553646"></a>

## Audio::FAsyncSpectrumAnalyzer::PerformAnalysisIfPossible

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 463 · prototype

```
bool Audio::FAsyncSpectrumAnalyzer::PerformAnalysisIfPossible(bool bUseLatestAudio=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551757)

Комментарий исходника

```
Thread safe call to perform actual FFT. Returns true if it performed the FFT, false otherwise.
If bUseLatestAudio is set to true, this function will flush the entire input buffer, potentially losing data.
Otherwise it will only consume enough samples necessary to perform a single FFT.
```

<a id="sym-1553647"></a>

## Audio::FAsyncSpectrumAnalyzer::PerformAsyncAnalysisIfPossible

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 469 · prototype

```
bool Audio::FAsyncSpectrumAnalyzer::PerformAsyncAnalysisIfPossible(bool bUseLatestAudio=false)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551758)

Комментарий исходника

```
Thread safe call to perform actual FFT. Returns true if it performed the FFT, false otherwise.
If bUseLatestAudio is set to true, this function will flush the entire input buffer, potentially losing data.
Otherwise it will only consume enough samples necessary to perform a single FFT.
```

<a id="sym-1553648"></a>

## Audio::FAsyncSpectrumAnalyzerScopeLock::FAsyncSpectrumAnalyzerScopeLock

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 483 · function

```
Audio::FAsyncSpectrumAnalyzerScopeLock::FAsyncSpectrumAnalyzerScopeLock(FAsyncSpectrumAnalyzer * InAnalyzer)
```

AST · строки 483–487

```
484 Инициализирует — : Analyzer(InAnalyzer)
486 Вызывает Analyzer->LockOutputBuffer()
```

<a id="sym-1553649"></a>

## Audio::FAsyncSpectrumAnalyzerScopeLock::~FAsyncSpectrumAnalyzerScopeLock

Source/Runtime/SignalProcessing/Public/DSP/SpectrumAnalyzer.h, строка 489 · function

```
Audio::FAsyncSpectrumAnalyzerScopeLock::~FAsyncSpectrumAnalyzerScopeLock()
```

Передаёт управление Analyzer->UnlockOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает Analyzer->UnlockOutputBuffer()
```

<a id="sym-1553650"></a>

## FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 29 · prototype

```
void FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(const int32 Order,const float Azimuth,const float Elevation,float * OutGains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551824)

<a id="sym-1553651"></a>

## FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 30 · prototype

```
void FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(const int32 Order,const float Azimuth,const float Elevation,TArrayView<float> OutGains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551825)

<a id="sym-1553652"></a>

## FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenRadians

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 32 · prototype

```
void FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenRadians(const float RotXRadians,const float RotYRadians,const float RotZRadians,FMatrix & OutMatrix)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551826)

<a id="sym-1553653"></a>

## FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenDegrees

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 33 · prototype

```
void FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenDegrees(const float RotXDegrees,const float RotYDegrees,const float RotZDegrees,FMatrix & OutMatrix)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551827)

<a id="sym-1553654"></a>

## FSphericalHarmonicCalculator::AdjustUESphericalCoordinatesForAmbisonics

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 36 · function

```
void FSphericalHarmonicCalculator::AdjustUESphericalCoordinatesForAmbisonics(UE::Math::TVector2<T> & InOutVector)
```

AST · строки 36–40

```
38 Записывает в InOutVector.X значение -(InOutVector.X - HALF_PI)
39 Вызывает Swap(InOutVector.X,InOutVector.Y)
```

<a id="sym-1553655"></a>

## FSphericalHarmonicCalculator::OrderToNumChannels

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 42 · function

```
int64 FSphericalHarmonicCalculator::OrderToNumChannels(const int32 InOrder)
```

AST · строки 42–46

```
44 Вызывает check(InOrder >= 0)
45 Возвращает (InOrder+1) * (InOrder+1)
```

<a id="sym-1553656"></a>

## FSphericalHarmonicCalculator::IndexToOrderAndDegree

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 48 · prototype

```
bool FSphericalHarmonicCalculator::IndexToOrderAndDegree(const int32 InChannel,int32 & OutOrder,int32 & OutDegree)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551828)

<a id="sym-1553657"></a>

## FSphericalHarmonicCalculator::NormalizeGains

Source/Runtime/SignalProcessing/Public/DSP/SphericalHarmonicCalculator.h, строка 51 · prototype

```
void FSphericalHarmonicCalculator::NormalizeGains(TArrayView<float> Gains)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551829)

<a id="sym-1553658"></a>

## Audio::FTapDelayPitchShifter::FTapDelayPitchShifter

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 20 · prototype

```
Audio::FTapDelayPitchShifter::FTapDelayPitchShifter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551832)

Комментарий исходника

```
Constructor
```

<a id="sym-1553659"></a>

## Audio::FTapDelayPitchShifter::~FTapDelayPitchShifter

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 23 · prototype

```
Audio::FTapDelayPitchShifter::~FTapDelayPitchShifter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551833)

Комментарий исходника

```
Virtual Destructor
```

<a id="sym-1553660"></a>

## Audio::FTapDelayPitchShifter::Init

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 26 · prototype

```
void Audio::FTapDelayPitchShifter::Init(const float InSampleRate,const float InPitchShift,const float InDelayLength)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551834)

Комментарий исходника

```
Initialization of the internal delay with given sample rate, pitch shift in semitones, and delay length in milliseconds
```

<a id="sym-1553661"></a>

## Audio::FTapDelayPitchShifter::SetDelayLength

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 29 · prototype

```
void Audio::FTapDelayPitchShifter::SetDelayLength(const float InDelayLength)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551836)

Комментарий исходника

```
Sets the internal delay line length.
```

<a id="sym-1553662"></a>

## Audio::FTapDelayPitchShifter::SetPitchShift

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 32 · prototype

```
void Audio::FTapDelayPitchShifter::SetPitchShift(const float InPitchScaleSemitones)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551837)

Комментарий исходника

```
Sets the pitch shift in semitones
```

<a id="sym-1553663"></a>

## Audio::FTapDelayPitchShifter::SetPitchShiftRatio

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 35 · prototype

```
void Audio::FTapDelayPitchShifter::SetPitchShiftRatio(const float InPitchShiftRatio)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551838)

Комментарий исходника

```
Sets the pitch shift in terms of a sample rate ratio
```

<a id="sym-1553664"></a>

## Audio::FTapDelayPitchShifter::ReadDopplerShiftedTapFromDelay

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 38 · prototype

```
float Audio::FTapDelayPitchShifter::ReadDopplerShiftedTapFromDelay(const Audio::FDelay & InDelayBuffer,const float ReadOffsetMilliseconds=0.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551839)

Комментарий исходника

```
Reads the next sample tap from the input delay buffer
```

<a id="sym-1553665"></a>

## Audio::FTapDelayPitchShifter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 41 · prototype

```
void Audio::FTapDelayPitchShifter::ProcessAudio(Audio::FDelay & InDelayBuffer,const float * InAudioBuffer,const int32 InNumFrames,float * OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551840)

Комментарий исходника

```
Process whole block of audio reading to and writing from delay line from input buffer
```

<a id="sym-1553666"></a>

## Audio::FTapDelayPitchShifter::UpdatePhasorPhaseIncrement

Source/Runtime/SignalProcessing/Public/DSP/TapDelayPitchShifter.h, строка 44 · prototype

```
void Audio::FTapDelayPitchShifter::UpdatePhasorPhaseIncrement()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551835)

<a id="sym-1553667"></a>

## Audio::FVariablePoleFilter::FVariablePoleFilter

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 26 · function

```
Audio::FVariablePoleFilter::FVariablePoleFilter()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1553668"></a>

## Audio::FVariablePoleFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 28 · prototype

```
void Audio::FVariablePoleFilter::Init(EFilterOrder InOrder,const float InSampleRate,const int32 InNumChannels,const float InFrequency,const EBiquadFilter::Type InType,const float InBandwidth=2.f,const float InGain=0.f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551919)

<a id="sym-1553669"></a>

## Audio::FVariablePoleFilter::SetParams

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 36 · prototype

```
void Audio::FVariablePoleFilter::SetParams(const EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InBandwidth=2.f,const float InGain=0.f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551920)

<a id="sym-1553670"></a>

## Audio::FVariablePoleFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 38 · prototype

```
void Audio::FVariablePoleFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551921)

<a id="sym-1553671"></a>

## Audio::FVariablePoleFilter::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 39 · prototype

```
void Audio::FVariablePoleFilter::ProcessAudioBuffer(const float * InFrame,float * OutFrame,const int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551922)

<a id="sym-1553672"></a>

## Audio::FVariablePoleFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 41 · prototype

```
void Audio::FVariablePoleFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551923)

<a id="sym-1553673"></a>

## Audio::FVariablePoleFilter::GetFilters

Source/Runtime/SignalProcessing/Public/DSP/VariablePoleFilter.h, строка 43 · function

```
const TArray<FBiquadFilter> & Audio::FVariablePoleFilter::GetFilters() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Filters
```

<a id="sym-1553674"></a>

## Audio::IDiscretePanner::~IDiscretePanner

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 13 · prototype

```
Audio::IDiscretePanner::~IDiscretePanner()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553675"></a>

## Audio::IDiscretePanner::FOutputParams::Reset

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 40 · function

```
void Audio::IDiscretePanner::FOutputParams::Reset()
```

Передаёт управление Results.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает Results.Empty()
```

<a id="sym-1553676"></a>

## Audio::IDiscretePanner::ComputeGains

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 42 · prototype

```
bool Audio::IDiscretePanner::ComputeGains(const FInputParams & InParams,FOutputParams & OutResults) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553677"></a>

## Audio::IDiscretePanner::SphericalToUnitCartesian

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 44 · prototype

```
FVector3f Audio::IDiscretePanner::SphericalToUnitCartesian(const float InAzimuth,const float InElevation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551924)

<a id="sym-1553678"></a>

## Audio::FVBap2D::FVBap2D

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 50 · prototype

```
Audio::FVBap2D::FVBap2D(const TArray<FSpeaker> & InSpeaker)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551925)

<a id="sym-1553679"></a>

## Audio::FVBap2D::~FVBap2D

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 51 · prototype

```
Audio::FVBap2D::~FVBap2D()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553680"></a>

## Audio::FVBap2D::ComputeGains

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 52 · prototype

```
bool Audio::FVBap2D::ComputeGains(const FInputParams & InParams,FOutputParams & OutResults) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551928)

<a id="sym-1553681"></a>

## Audio::FVBap2D::BuildSpans

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 66 · prototype

```
void Audio::FVBap2D::BuildSpans(const TArray<FSpeaker> & InSpeakers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551930)

<a id="sym-1553682"></a>

## Audio::FVBap2D::FindBestSpan

Source/Runtime/SignalProcessing/Public/DSP/Vbap.h, строка 67 · prototype

```
int32 Audio::FVBap2D::FindBestSpan(const float InAzimuthDegrees) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551926)

<a id="sym-1553683"></a>

## Audio::FVectorLinearResampler::SourceFramesNeeded

Source/Runtime/SignalProcessing/Public/DSP/VectorLinearResampler.h, строка 98 · function

```
uint32 Audio::FVectorLinearResampler::SourceFramesNeeded(uint32 OutputFramesNeeded,uint32 FixedPointSampleRate)
```

AST · строки 98–104

```
102 Объявляет — uint32 FarthestPosition = CurrentFrameFraction + (OutputFramesNeeded - 1) * FixedPointSampleRate;
103 Возвращает (FarthestPosition >> 16) + 2
```

<a id="sym-1553684"></a>

## Audio::FVectorLinearResampler::ResampleMono

Source/Runtime/SignalProcessing/Public/DSP/VectorLinearResampler.h, строка 112 · prototype

```
uint32 Audio::FVectorLinearResampler::ResampleMono(uint32 OutputFramesNeeded,uint32 FixedPointSampleRate,float const * SourceFrames,float * OutputFrames)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551988)

Комментарий исходника

```
Generate OutputFramesNeeded resampled output at the given fixed point sample rate (1.0 = 65536).
Returns the number of source frames to consume. The next run of the resample expects to get
SourceFrames + previous runs return value.

stereo is deinterleaved, with the right channels being specified by Frames+StrideFloats.
```

<a id="sym-1553685"></a>

## Audio::FVectorLinearResampler::ResampleStereo

Source/Runtime/SignalProcessing/Public/DSP/VectorLinearResampler.h, строка 113 · prototype

```
uint32 Audio::FVectorLinearResampler::ResampleStereo(uint32 OutputFramesNeeded,uint32 FixedPointSampleRate,float const * SourceFrames,uint32 SourceFramesStrideFloats,float * OutputFrames,uint32 OutputFramesStrideFloats)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551989)

<a id="sym-1553686"></a>

## Audio::IViterbiObservations::~IViterbiObservations

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 21 · prototype

```
Audio::IViterbiObservations::~IViterbiObservations()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553687"></a>

## Audio::IViterbiObservations::GetNumStates

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 24 · prototype

```
int32 Audio::IViterbiObservations::GetNumStates() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553688"></a>

## Audio::IViterbiObservations::GetNumTimeSteps

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 27 · prototype

```
int32 Audio::IViterbiObservations::GetNumTimeSteps() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553689"></a>

## Audio::IViterbiObservations::GetEmissionLogProbability

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 36 · prototype

```
float Audio::IViterbiObservations::GetEmissionLogProbability(int32 InTimeStep,int32 InState) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553690"></a>

## Audio::IViterbiInitialProbability::~IViterbiInitialProbability

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 43 · prototype

```
Audio::IViterbiInitialProbability::~IViterbiInitialProbability()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553691"></a>

## Audio::IViterbiInitialProbability::GetInitialLogProbability

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 51 · prototype

```
float Audio::IViterbiInitialProbability::GetInitialLogProbability(int32 InState) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553692"></a>

## Audio::IViterbiTransitionProbability::~IViterbiTransitionProbability

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 58 · prototype

```
Audio::IViterbiTransitionProbability::~IViterbiTransitionProbability()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553693"></a>

## Audio::IViterbiTransitionProbability::GetTransitionLogProbability

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 68 · prototype

```
float Audio::IViterbiTransitionProbability::GetTransitionLogProbability(int32 InTimeStep,int32 InPreviousState,int32 InCurrentState) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1553694"></a>

## Audio::FViterbi::Decode

Source/Runtime/SignalProcessing/Public/DSP/Viterbi.h, строка 81 · prototype

```
TArray<int32> Audio::FViterbi::Decode(const IViterbiObservations & InObservations,const IViterbiInitialProbability & InInitialProbability,const IViterbiTransitionProbability & InTransitionProbability)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551990)

Комментарий исходника

```
Decode a sequence using the viterbi algorithm.

@param InObservations - The emission log probabilities for all observations.
@param InInitialProbability - The initial log probabilities for all states. 
@param InTransitionProbability - The transition log probability for all transitions.

@return An array of the most likely state sequence determined by decoding using the viterbi algorithm.
```

<a id="sym-1553695"></a>

## Audio::FMovingAverager::FMovingAverager

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 21 · prototype

```
Audio::FMovingAverager::FMovingAverager(uint32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551991)

Комментарий исходника

```
Delay length in samples.
```

<a id="sym-1553696"></a>

## Audio::FMovingAverager::ProcessInput

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 24 · prototype

```
float Audio::FMovingAverager::ProcessInput(const float & Input,float & Output)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551992)

Комментарий исходника

```
Returns average amplitude across the internal buffer, and fills Output with the delay line output.
```

<a id="sym-1553697"></a>

## Audio::FMovingAverager::SetNumSamples

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 26 · prototype

```
void Audio::FMovingAverager::SetNumSamples(uint32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551993)

<a id="sym-1553698"></a>

## Audio::FMovingAverager::FMovingAverager

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 29 · prototype

```
Audio::FMovingAverager::FMovingAverager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1553699"></a>

## Audio::FMovingVectorAverager::FMovingVectorAverager

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 47 · prototype

```
Audio::FMovingVectorAverager::FMovingVectorAverager(uint32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551994)

Комментарий исходника

```
Delay length in samples. NumSamples must be divisible by four.
```

<a id="sym-1553700"></a>

## Audio::FMovingVectorAverager::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 50 · prototype

```
float Audio::FMovingVectorAverager::ProcessAudio(const VectorRegister4Float & Input,VectorRegister4Float & Output)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551995)

Комментарий исходника

```
Returns average amplitude across the internal buffer, and fills Output with the delay line output.
```

<a id="sym-1553701"></a>

## Audio::FMovingVectorAverager::FMovingVectorAverager

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 53 · prototype

```
Audio::FMovingVectorAverager::FMovingVectorAverager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1553702"></a>

## Audio::FSilenceDetection::FSilenceDetection

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 75 · prototype

```
Audio::FSilenceDetection::FSilenceDetection(float InOnsetThreshold,float InReleaseThreshold,int32 AttackDurationInSamples,int32 ReleaseDurationInSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551996)

Комментарий исходника

```
InOnsetThreshold is the minimum amplitude of a signal before we begin outputting audio, in linear gain.
InReleaseThreshold is the amplitude of the signal before we stop outputting audio, in linear gain.
AttackDurationInSamples is the amount of samples we average over when calculating our amplitude when the in audio is below the threshold.
ReleaseDurationInSamples is the amount of samples we average over when calculating our amplitude when the input audio is above the threshold.
```

<a id="sym-1553703"></a>

## Audio::FSilenceDetection::ProcessBuffer

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 81 · prototype

```
int32 Audio::FSilenceDetection::ProcessBuffer(const float * InAudio,float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551997)

Комментарий исходника

```
Buffers InAudio and renders any non-silent audio to OutAudio. Returns the number of samples written to OutAudio.
The number of samples returned will only be less than NumSamples if the signal becomes audible mid-buffer.
We do not return partial buffers when returning from an audible state to a silent state.
This should also work in place, i.e. if InAudio == OutAudio.
```

<a id="sym-1553704"></a>

## Audio::FSilenceDetection::SetThreshold

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 84 · prototype

```
void Audio::FSilenceDetection::SetThreshold(float InThreshold)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551998)

Комментарий исходника

```
Set the threshold of audibility, in terms of linear gain.
```

<a id="sym-1553705"></a>

## Audio::FSilenceDetection::GetCurrentAmplitude

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 87 · prototype

```
float Audio::FSilenceDetection::GetCurrentAmplitude()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551999)

Комментарий исходника

```
Returns the current estimate of the current amplitude of the input signal, in linear gain.
```

<a id="sym-1553706"></a>

## Audio::FSilenceDetection::FSilenceDetection

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 89 · prototype

```
Audio::FSilenceDetection::FSilenceDetection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1553707"></a>

## Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 110 · prototype

```
Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl(float InGainTarget,int32 InAdaptiveRate,float InGainMin=0.01f,float InGainMax=2.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1552000)

Комментарий исходника

```
InGainTarget is our target running linear gain.
InAdaptiveRate is the time it will take to respond to changes in amplitude, in numbers of buffer callbacks.
InGainMin is the most we will attenuate the input signal.
InGainMax is the most we will amplify the input signal.
```

<a id="sym-1553708"></a>

## Audio::FSlowAdaptiveGainControl::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 114 · prototype

```
float Audio::FSlowAdaptiveGainControl::ProcessAudio(float * InAudio,int32 NumSamples,float InAmplitude)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552001)

Комментарий исходника

```
Takes an amplitude estimate and an input buffer, and attenuates InAudio based on it.
Returns the linear gain applied to InAudio.
```

<a id="sym-1553709"></a>

## Audio::FSlowAdaptiveGainControl::SetAdaptiveRate

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 117 · prototype

```
void Audio::FSlowAdaptiveGainControl::SetAdaptiveRate(int32 InAdaptiveRate)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552002)

Комментарий исходника

```
Sets the responsiveness of the adaptive gain control, in number of buffer callbacks.
```

<a id="sym-1553710"></a>

## Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 120 · prototype

```
Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1553711"></a>

## Audio::FSlowAdaptiveGainControl::GetTargetGain

Source/Runtime/SignalProcessing/Public/DSP/VoiceProcessing.h, строка 122 · prototype

```
float Audio::FSlowAdaptiveGainControl::GetTargetGain(float InAmplitude)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552003)

<a id="sym-1553712"></a>

## Audio::FVolumeFader::FVolumeFader

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 32 · prototype

```
Audio::FVolumeFader::FVolumeFader()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552004)

<a id="sym-1553713"></a>

## Audio::FVolumeFader::Activate

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 37 · prototype

```
void Audio::FVolumeFader::Activate()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552006)

Комментарий исходника

```
Activates the fader if currently deactivated. Sets duration to indefinite (-1.0f)
```

<a id="sym-1553714"></a>

## Audio::FVolumeFader::Deactivate

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 43 · prototype

```
void Audio::FVolumeFader::Deactivate()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552007)

Комментарий исходника

```
Deactivates the fader, causing it to remain
at the current value and disregard update.
```

<a id="sym-1553715"></a>

## Audio::FVolumeFader::GetActiveDuration

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 48 · prototype

```
float Audio::FVolumeFader::GetActiveDuration() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552008)

Комментарий исходника

```
Gets time fader is to remain active (-1.0f if always active).
```

<a id="sym-1553716"></a>

## Audio::FVolumeFader::GetVolume

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 53 · prototype

```
float Audio::FVolumeFader::GetVolume() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552009)

Комментарий исходника

```
Returns current volume of fader
```

<a id="sym-1553717"></a>

## Audio::FVolumeFader::GetVolumeAfterTime

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 60 · prototype

```
float Audio::FVolumeFader::GetVolumeAfterTime(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552010)

Комментарий исходника

```
Returns the volume given the delta from the current time
into the future (Effectively like running to retrieve volume
but without actually updating internal state).
```

<a id="sym-1553718"></a>

## Audio::FVolumeFader::GetFadeDuration

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 65 · prototype

```
float Audio::FVolumeFader::GetFadeDuration() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552011)

Комментарий исходника

```
Returns the duration of the fade.
```

<a id="sym-1553719"></a>

## Audio::FVolumeFader::GetCurve

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 70 · prototype

```
EFaderCurve Audio::FVolumeFader::GetCurve() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552012)

Комментарий исходника

```
Returns the curve type of the fader
```

<a id="sym-1553720"></a>

## Audio::FVolumeFader::GetTargetVolume

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 75 · prototype

```
float Audio::FVolumeFader::GetTargetVolume() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552013)

Комментарий исходника

```
Returns the target volume of the fader
```

<a id="sym-1553721"></a>

## Audio::FVolumeFader::IsActive

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 80 · prototype

```
bool Audio::FVolumeFader::IsActive() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552014)

Комментарий исходника

```
Whether or not the fader is active.
```

<a id="sym-1553722"></a>

## Audio::FVolumeFader::IsFading

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 86 · prototype

```
bool Audio::FVolumeFader::IsFading() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552015)

Комментарий исходника

```
Returns whether or not the fader is currently
fading over time.
```

<a id="sym-1553723"></a>

## Audio::FVolumeFader::IsFadingIn

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 92 · prototype

```
bool Audio::FVolumeFader::IsFadingIn() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552016)

Комментарий исходника

```
Returns whether or not the fader is currently
fading over time and value is increasing.
```

<a id="sym-1553724"></a>

## Audio::FVolumeFader::IsFadingOut

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 98 · prototype

```
bool Audio::FVolumeFader::IsFadingOut() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552017)

Комментарий исходника

```
Returns whether or not the fader is currently
fading over time and value is decreasing.
```

<a id="sym-1553725"></a>

## Audio::FVolumeFader::SetActiveDuration

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 107 · prototype

```
void Audio::FVolumeFader::SetActiveDuration(float InDuration)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552018)

Комментарий исходника

```
Sets the duration the fader is to be active in the future,
after which point the fader is disabled.  When disabled,
fader will hold the current fade state until activated,
at which point it will continue applying the fade over the
remainder of the fade duration.
```

<a id="sym-1553726"></a>

## Audio::FVolumeFader::SetVolume

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 112 · prototype

```
void Audio::FVolumeFader::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552019)

Комментарий исходника

```
Sets the volume immediately, interrupting any currently active fade.
```

<a id="sym-1553727"></a>

## Audio::FVolumeFader::StartFade

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 117 · prototype

```
void Audio::FVolumeFader::StartFade(float InVolume,float InDuration,EFaderCurve InCurve)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552020)

Комментарий исходника

```
Applies a volume fade over time with the provided parameters.
```

<a id="sym-1553728"></a>

## Audio::FVolumeFader::StopFade

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 122 · prototype

```
void Audio::FVolumeFader::StopFade()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552021)

Комментарий исходника

```
Stops fade, maintaining the current value as the target.
```

<a id="sym-1553729"></a>

## Audio::FVolumeFader::Update

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 127 · prototype

```
void Audio::FVolumeFader::Update(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552022)

Комментарий исходника

```
Updates the fader's state with the given delta in time since last update.
```

<a id="sym-1553730"></a>

## Audio::FVolumeFader::AlphaToVolume

Source/Runtime/SignalProcessing/Public/DSP/VolumeFader.h, строка 131 · prototype

```
float Audio::FVolumeFader::AlphaToVolume(float InAlpha,EFaderCurve InCurve,float InStartingValue,float InTarget)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552005)

Комментарий исходника

```
Converts value to final resulting volume
```

<a id="sym-1553731"></a>

## WavFormatUtils::ChannelIdToMixerChannels

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 23 · prototype

```
UE_API bool WavFormatUtils::ChannelIdToMixerChannels(const TArray<FName> & InChannelIds,TArray<EAudioMixerChannel::Type> & OutChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552055)

Комментарий исходника

```
Convert Array of channel names into AudioMixer enum entries. If they match.
@param InChannelIds Array of Channel Names. 
@param OutChannels  Array of AudioMixerChannel enum entries.
@return true if all channels correctly mapped to an enum entry. false if it was a partial/fail.
```

<a id="sym-1553732"></a>

## WavFormatUtils::MixerChannelToChannelIds

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 30 · prototype

```
UE_API void WavFormatUtils::MixerChannelToChannelIds(const TArray<EAudioMixerChannel::Type> & InMixerChannels,TArray<FName> & OutChannelIds)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552057)

Комментарий исходника

```
Convert Array of AudioMixerChannel enum entries to an array of channel Ids (names).
@param InMixerChannels Array of AudioMixerChannel entries.
@param OutChannelIds Array of channel Ids (names).
```

<a id="sym-1553733"></a>

## WavFormatUtils::LexToStringWavChannelMask

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 37 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToStringWavChannelMask(const uint32 InSingleSpeakerMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552032)

Комментарий исходника

```
Convert a single speaker to a string that describes the mask. 
@param InSingleSpeakerMask Bitfield containing a single bit that describes which channel you want a description for. 
@return Pointer the text description or "Unknown WavBitMask".
```

<a id="sym-1553734"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 44 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToStringCommonFormat(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552033)

Комментарий исходника

```
Returns a string for the "common" name of this channel mask. Examples being. "Stereo (2.0)" etc. 
@param InChannelMask The channel mask to query.
@return Pointer to the text description. Or "Unknown WavFormat" if it fails to find one.
```

<a id="sym-1553735"></a>

## WavFormatUtils::LexToShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 51 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToShortString(const EAudioMixerChannel::Type InChannel)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552046)

Комментарий исходника

```
Get a short version of the AudioMixerChannel. i.e. FrontLeft -> FL.
@param InChannel AudioMixerEntry to query.
@return Pointer to the Description. "Unknown" otherwise.
```

<a id="sym-1553736"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 58 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToStringCommonFormat(const TArray<FName> & InChannelIds)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552034)

Комментарий исходника

```
Returns a string for the "common" name of this channel mask. Examples being. "Stereo (2.0)" etc.  
@param InChannelIds Array of Channel ID (Names).
@return Pointer to the text description. Or "Unknown WavFormat" if it fails to find one.
```

<a id="sym-1553737"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 65 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToStringCommonFormat(const TArray<EAudioMixerChannel::Type> & InChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552035)

Комментарий исходника

```
Returns a string for the "common" name of this channel mask. Examples being. "Stereo (2.0)" etc.  
@param InChannels Array of AudioMixerChannels. (enums).
@return Pointer to the text description. Or "Unknown WavFormat" if it fails to find one.
```

<a id="sym-1553738"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 72 · prototype

```
UE_API FString WavFormatUtils::MakePrettyString(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552042)

Комментарий исходника

```
Make a pretty string for logging of the Channel Mask. i.e. "FrontLeft, FrontRight"
@param InChannelMask ChannelMask to use
@return A Generated String.
```

<a id="sym-1553739"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 79 · prototype

```
UE_API FString WavFormatUtils::MakePrettyString(const TArray<EAudioMixerChannel::Type> & InArray)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552051)

Комментарий исходника

```
Make pretty string for logging of the AudioMixerChannel array. i.e. "FrontLeft, FrontRight".
@param InArray of AudioMixerChannel entries.
@return A Generated String.
```

<a id="sym-1553740"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 86 · prototype

```
UE_API FString WavFormatUtils::MakePrettyString(const TArray<FName> & InChannelIDs)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552053)

Комментарий исходника

```
Make pretty string for logging of the AudioMixerChannel array. i.e. "FrontLeft, FrontRight". 
@param InChannelIDs Array of ChannelIds. (names). 
@return A Generated String.
```

<a id="sym-1553741"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 92 · prototype

```
UE_API FString WavFormatUtils::MakePrettyShortString(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552047)

Комментарий исходника

```
Makes a pretty "short" string, i.e. abbreviated form. "FL, FR"
@return A Generated String.
```

<a id="sym-1553742"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 99 · prototype

```
UE_API FString WavFormatUtils::MakePrettyShortString(const TArray<EAudioMixerChannel::Type> & InChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552048)

Комментарий исходника

```
Makes a pretty "short" string, i.e. abbreviated form. "FL, FR" 
@param InChannels Array of AudioMixerChannel entries.
@return A Generated String.
```

<a id="sym-1553743"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 107 · prototype

```
UE_API FString WavFormatUtils::MakePrettyShortString(const TArray<FName> & InChannelIds)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552050)

Комментарий исходника

```
Makes a pretty "short" string, i.e. abbreviated form. "FL, FR"
NOTE: If this fails to map the AudioMixerChannels, it will just render the long form instead.
@param InChannelIds Array of Channel IDs (names). 
@return  A Generated String.
```

<a id="sym-1553744"></a>

## WavFormatUtils::ChannelMaskToMixerChannels

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 114 · prototype

```
UE_API TArray<EAudioMixerChannel::Type> WavFormatUtils::ChannelMaskToMixerChannels(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552039)

Комментарий исходника

```
Converts a Channel Mask into an Array of AudioMixerChannels 
@param InChannelMask The ChannelMask
@return Array of AudioMixerChannels.
```

<a id="sym-1553745"></a>

## WavFormatUtils::ChannelMaskToMixerChannel

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 121 · prototype

```
UE_API EAudioMixerChannel::Type WavFormatUtils::ChannelMaskToMixerChannel(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552038)

Комментарий исходника

```
Convert a single bit of a channel mask to AudioMixerChannel. NOTE. > 1 bit will assert.
@param InChannelMask The Single Channel mask.
@return AudioMixerChannel enum.
```

<a id="sym-1553746"></a>

## WavFormatUtils::MixerChannelsToChannelMask

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 128 · prototype

```
UE_API uint32 WavFormatUtils::MixerChannelsToChannelMask(const TArray<EAudioMixerChannel::Type> & InChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552040)

Комментарий исходника

```
Convert an Array of AudioMixerChannels to a ChannelMask
@param InChannels Array of AudioMixerChannel 
@return the ChannelMask.
```

<a id="sym-1553747"></a>

## WavFormatUtils::NumChannelsToMixerChannelsRef

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 137 · prototype

```
UE_API const TArray<EAudioMixerChannel::Type> & WavFormatUtils::NumChannelsToMixerChannelsRef(const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552037)

Комментарий исходника

```
NumChannels -> Array of AudioMixerChannels (ref version).
NOTE: This is an optimized form of NumChannelsToMixerChannels which caches statically the results. 
 As a result this is limited to <= 8 channels. > 8 will assert.
@param InNumChannels Num of Channels to use for lookup.
@return Array of AudioMixerChannels (const reference)
```

<a id="sym-1553748"></a>

## WavFormatUtils::NumChannelsToMixerChannels

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 146 · prototype

```
UE_API TOptional<TArray<EAudioMixerChannel::Type>> WavFormatUtils::NumChannelsToMixerChannels(const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552036)

Комментарий исходника

```
NumChannels -> Array of AudioMixerChannels. 
Attempts to map NumChannels to a particular AudioMixerChannel order. This is mainly for legacy reasons,
and a Bitmask/Array of channels is preferred for ambiguity reasons.
@param InNumChannels Num of Channels to use for lookup.
@return Array of AudioMixerChannels.
```

<a id="sym-1553749"></a>

## WavFormatUtils::NumChannelsToCommonChannelMask

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 155 · prototype

```
UE_API TOptional<uint32> WavFormatUtils::NumChannelsToCommonChannelMask(const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552041)

Комментарий исходника

```
NumChannels -> Bitmask
Attempts to map Num Of Channels to a bitmask. This is mainly for legacy reasons, and a bitmask/array 
is preferred for ambiguity reasons.
@param InNumChannels Num of Chanels to use for lookup.
@return Optional bitmask. Optional will not be set if a good mapping can't be found.
```

<a id="sym-1553750"></a>

## WavFormatUtils::LexToString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 160 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API const TCHAR * WavFormatUtils::LexToString(const EAudioSpeakers Speaker)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552065)

<a id="sym-1553751"></a>

## WavFormatUtils::LexToShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 161 · prototype

```
UE_API const TCHAR * WavFormatUtils::LexToShortString(const EAudioSpeakers InSpeaker)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552066)

<a id="sym-1553752"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 162 · prototype

```
UE_API FString WavFormatUtils::MakePrettyString(const TArray<EAudioSpeakers> & InSpeakers)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552067)

<a id="sym-1553753"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 163 · prototype

```
UE_API FString WavFormatUtils::MakePrettyShortString(const TArray<EAudioSpeakers> & InSpeakers)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552069)

<a id="sym-1553754"></a>

## WavFormatUtils::ChannelMaskToSpeakers

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 164 · prototype

```
UE_API TArray<EAudioSpeakers> WavFormatUtils::ChannelMaskToSpeakers(const uint32 InChannelMask)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552071)

<a id="sym-1553755"></a>

## WavFormatUtils::SpeakersToChannelMask

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 165 · prototype

```
UE_API uint32 WavFormatUtils::SpeakersToChannelMask(const TArray<EAudioSpeakers> & InSpeakers)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552073)

<a id="sym-1553756"></a>

## WavFormatUtils::SpeakersToMixerChannels

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 166 · prototype

```
UE_API TArray<EAudioMixerChannel::Type> WavFormatUtils::SpeakersToMixerChannels(const TArray<EAudioSpeakers> & InSpeakers)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552075)

<a id="sym-1553757"></a>

## WavFormatUtils::MixerChannelsToSpeakers

Source/Runtime/SignalProcessing/Public/DSP/WavFormatUtils.h, строка 167 · prototype

```
UE_API bool WavFormatUtils::MixerChannelsToSpeakers(const TArray<EAudioMixerChannel::Type> & InChannelIds,TArray<EAudioSpeakers> & OutSpeakers)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552060)

<a id="sym-1553758"></a>

## Audio::FWaveShaper::FWaveShaper

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 24 · prototype

```
Audio::FWaveShaper::FWaveShaper()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552078)

Комментарий исходника

```
Constructor
```

<a id="sym-1553759"></a>

## Audio::FWaveShaper::~FWaveShaper

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 27 · prototype

```
Audio::FWaveShaper::~FWaveShaper()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552079)

Комментарий исходника

```
Destructor
```

<a id="sym-1553760"></a>

## Audio::FWaveShaper::Init

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 30 · prototype

```
void Audio::FWaveShaper::Init(const float InSampleRate)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552080)

Комментарий исходника

```
Initialize the equalizer
```

<a id="sym-1553761"></a>

## Audio::FWaveShaper::SetAmount

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 33 · prototype

```
void Audio::FWaveShaper::SetAmount(const float InAmount)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552081)

Комментарий исходника

```
Sets the amount of wave shapping. 0.0 is no effect.
```

<a id="sym-1553762"></a>

## Audio::FWaveShaper::SetBias

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 36 · prototype

```
void Audio::FWaveShaper::SetBias(const float InBias)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552082)

Комментарий исходника

```
Set DC offset before processing
```

<a id="sym-1553763"></a>

## Audio::FWaveShaper::SetOutputGainDb

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 39 · prototype

```
void Audio::FWaveShaper::SetOutputGainDb(const float InGainDb)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552083)

Комментарий исходника

```
Sets the output gain of the waveshaper
```

<a id="sym-1553764"></a>

## Audio::FWaveShaper::SetOutputGainLinear

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 42 · prototype

```
void Audio::FWaveShaper::SetOutputGainLinear(const float InGainLinear)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552084)

Комментарий исходника

```
Sets the output gain of the waveshaper
```

<a id="sym-1553765"></a>

## Audio::FWaveShaper::SetType

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 44 · prototype

```
void Audio::FWaveShaper::SetType(const EWaveShaperType InType)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552085)

<a id="sym-1553766"></a>

## Audio::FWaveShaper::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 48 · prototype

```
void Audio::FWaveShaper::ProcessAudio(const float InSample,float & OutSample)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552086)

Комментарий исходника

```
Processes one Sample, using ATan
Deprecating in favor of ProcessAudioBuffer
```

<a id="sym-1553767"></a>

## Audio::FWaveShaper::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 51 · prototype

```
void Audio::FWaveShaper::ProcessAudioBuffer(const float * InBuffer,float * OutBuffer,int32 NumFrames)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552087)

Комментарий исходника

```
Process an entire buffer of audio
```

<a id="sym-1553768"></a>

## Audio::FWaveShaper::ProcessHardClip

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 63 · prototype

```
void Audio::FWaveShaper::ProcessHardClip(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552088)

<a id="sym-1553769"></a>

## Audio::FWaveShaper::ProcessTanh

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 64 · prototype

```
void Audio::FWaveShaper::ProcessTanh(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552092)

<a id="sym-1553770"></a>

## Audio::FWaveShaper::ProcessATan

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 65 · prototype

```
void Audio::FWaveShaper::ProcessATan(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552089)

<a id="sym-1553771"></a>

## Audio::FWaveShaper::ProcessCubic

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 66 · prototype

```
void Audio::FWaveShaper::ProcessCubic(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552090)

<a id="sym-1553772"></a>

## Audio::FWaveShaper::ProcessSin

Source/Runtime/SignalProcessing/Public/DSP/WaveShaper.h, строка 67 · prototype

```
void Audio::FWaveShaper::ProcessSin(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552091)

<a id="sym-1553773"></a>

## Audio::FWaveTableOsc::FWaveTableOsc

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 34 · prototype

```
Audio::FWaveTableOsc::FWaveTableOsc()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552093)

Комментарий исходника

```
Constructor
```

<a id="sym-1553774"></a>

## Audio::FWaveTableOsc::~FWaveTableOsc

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 37 · prototype

```
Audio::FWaveTableOsc::~FWaveTableOsc()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552094)

Комментарий исходника

```
Virtual Destructor
```

<a id="sym-1553775"></a>

## Audio::FWaveTableOsc::Init

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 40 · prototype

```
void Audio::FWaveTableOsc::Init(const float InSampleRate,const float InFrequencyHz)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552095)

Комментарий исходника

```
Initialize the wave table oscillator
```

<a id="sym-1553776"></a>

## Audio::FWaveTableOsc::SetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 43 · prototype

```
void Audio::FWaveTableOsc::SetSampleRate(const float InSampleRate)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552096)

Комментарий исходника

```
Sets the sample rate of the oscillator.
```

<a id="sym-1553777"></a>

## Audio::FWaveTableOsc::Reset

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 46 · prototype

```
void Audio::FWaveTableOsc::Reset()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552098)

Комментарий исходника

```
Resets the wave table read indices.
```

<a id="sym-1553778"></a>

## Audio::FWaveTableOsc::SetScaleAdd

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 49 · prototype

```
void Audio::FWaveTableOsc::SetScaleAdd(const float InScale,const float InAdd)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552097)

Комментарий исходника

```
Sets the amount to scale and add to the output of the wave table
```

<a id="sym-1553779"></a>

## Audio::FWaveTableOsc::GetType

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 52 · function

```
EWaveTable::Type Audio::FWaveTableOsc::GetType() const
```

AST · строки 52–52

```
52 Возвращает WaveTableType
```

<a id="sym-1553780"></a>

## Audio::FWaveTableOsc::SetFrequencyHz

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 55 · prototype

```
void Audio::FWaveTableOsc::SetFrequencyHz(const float InFrequencyHz)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552099)

Комментарий исходника

```
Sets the frequency of the wave table oscillator.
```

<a id="sym-1553781"></a>

## Audio::FWaveTableOsc::GetFrequencyHz

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 58 · function

```
float Audio::FWaveTableOsc::GetFrequencyHz() const
```

AST · строки 58–58

```
58 Возвращает FrequencyHz
```

<a id="sym-1553782"></a>

## Audio::FWaveTableOsc::GetTable

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 61 · prototype

```
TArray<float> & Audio::FWaveTableOsc::GetTable()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552101)

Комментарий исходника

```
Returns the internal table used in the wave table.
```

<a id="sym-1553783"></a>

## Audio::FWaveTableOsc::GetTable

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 62 · prototype

```
const TArray<float> & Audio::FWaveTableOsc::GetTable() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552102)

<a id="sym-1553784"></a>

## Audio::FWaveTableOsc::Generate

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 65 · prototype

```
void Audio::FWaveTableOsc::Generate(float * OutputNormalPhase,float * OutputQuadPhase=nullptr)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552103)

Комментарий исходника

```
Processes the wave table, outputs the normal and quad phase (optional) values
```

<a id="sym-1553785"></a>

## Audio::FWaveTableOsc::CreateWaveTable

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 68 · prototype

```
TSharedPtr<FWaveTableOsc> Audio::FWaveTableOsc::CreateWaveTable(const EWaveTable::Type WaveTableType,const int32 WaveTableSize=1024)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552104)

Комментарий исходника

```
Creates a wave table using internal factories for standard wave tables or uses custom wave table factor if it exists.
```

<a id="sym-1553786"></a>

## Audio::FWaveTableOsc::UpdateFrequency

Source/Runtime/SignalProcessing/Public/DSP/WaveTableOsc.h, строка 71 · prototype

```
void Audio::FWaveTableOsc::UpdateFrequency()
```

[Разбор связанной реализации](symbols-1553.md#sym-1552100)

<a id="sym-1553787"></a>

## Audio::TSampleBuffer::TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 43 · function

```
Audio::TSampleBuffer::TSampleBuffer()
```

AST · строки 43–49

```
44 Инициализирует — : NumSamples(0) , NumFrames(0) , NumChannels(0) , SampleRate(0) , SampleDuration(0.0f)
49 Пустое тело функции.
```

<a id="sym-1553788"></a>

## Audio::TSampleBuffer::TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 51 · function

```
Audio::TSampleBuffer::TSampleBuffer(const TSampleBuffer & Other)
```

AST · строки 51–62

```
53 Записывает в NumSamples значение Other.NumSamples
54 Записывает в NumFrames значение Other.NumFrames
55 Записывает в NumChannels значение Other.NumChannels
56 Записывает в SampleRate значение Other.SampleRate
57 Записывает в SampleDuration значение Other.SampleDuration
59 Вызывает RawPCMData.Reset(NumSamples)
60 Вызывает RawPCMData.AddUninitialized(NumSamples)
61 Вызывает FMemory::Memcpy(RawPCMData.GetData(), Other.RawPCMData.GetData(), NumSamples * sizeof(SampleType))
```

<a id="sym-1553789"></a>

## Audio::TSampleBuffer::TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 64 · function

```
Audio::TSampleBuffer::TSampleBuffer(const FAlignedFloatBuffer & InData,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 64–67

```
66 Записывает в *this значение TSampleBuffer(InData.GetData(), InData.Num(), InNumChannels, InSampleRate)
```

<a id="sym-1553790"></a>

## Audio::TSampleBuffer::TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 69 · function

```
Audio::TSampleBuffer::TSampleBuffer(const float * InBufferPtr,int32 InNumSamples,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 69–100

```
71 Записывает в NumSamples значение InNumSamples
72 Записывает в NumFrames значение NumSamples / InNumChannels
73 Записывает в NumChannels значение InNumChannels
74 Записывает в SampleRate значение InSampleRate
75 Записывает в SampleDuration значение ((float)NumFrames) / SampleRate
77 Вызывает RawPCMData.Reset(NumSamples)
78 Вызывает RawPCMData.AddUninitialized(NumSamples)
80 Если (std::is_same_v<SampleType, float>)
82   Вызывает FMemory::Memcpy(RawPCMData.GetData(), InBufferPtr, NumSamples * sizeof(float))
84 Иначе
84   Если (std::is_same_v<SampleType, int16>)
87     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
89       Записывает в RawPCMData[SampleIndex] значение (int16)(FMath::Clamp(InBufferPtr[SampleIndex], -1.0f, 1.0f) * 32767.0f)
92   Иначе
95     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
97       Записывает в RawPCMData[SampleIndex] значение (SampleType)(InBufferPtr[SampleIndex])
```

<a id="sym-1553791"></a>

## Audio::TSampleBuffer::TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 102 · function

```
Audio::TSampleBuffer::TSampleBuffer(const int16 * InBufferPtr,int32 InNumSamples,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 102–130

```
104 Записывает в NumSamples значение InNumSamples
105 Записывает в NumFrames значение NumSamples / InNumChannels
106 Записывает в NumChannels значение InNumChannels
107 Записывает в SampleRate значение InSampleRate
108 Записывает в SampleDuration значение ((float)NumFrames) / SampleRate
110 Вызывает RawPCMData.Reset(NumSamples)
111 Вызывает RawPCMData.AddUninitialized(NumSamples)
113 Если (std::is_same_v<SampleType, int16>)
115   Вызывает FMemory::Memcpy(RawPCMData.GetData(), InBufferPtr, NumSamples * sizeof(int16))
117 Иначе
117   Если (std::is_same_v<SampleType, float>)
120     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(InBufferPtr, NumSamples), RawPCMData)
122   Иначе
125     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
127       Записывает в RawPCMData[SampleIndex] значение (SampleType)(InBufferPtr[SampleIndex])
```

<a id="sym-1553792"></a>

## Audio::TSampleBuffer::operator =

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 133 · function

```
TSampleBuffer & Audio::TSampleBuffer::operator =(const TSampleBuffer & Other)
```

Границы Ctags · строки 133–147

```
135 Записывает в NumSamples значение Other.NumSamples
136 Записывает в NumFrames значение Other.NumFrames
137 Записывает в NumChannels значение Other.NumChannels
138 Записывает в SampleRate значение Other.SampleRate
139 Записывает в SampleDuration значение Other.SampleDuration
141 Вызывает RawPCMData.Reset(NumSamples)
142 Вызывает RawPCMData.AddUninitialized(NumSamples)
144 Вызывает FMemory::Memcpy(RawPCMData.GetData(), Other.RawPCMData.GetData(), NumSamples * sizeof(SampleType))
146 Возвращает *this
```

<a id="sym-1553793"></a>

## Audio::TSampleBuffer::operator =

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 151 · function

```
TSampleBuffer & Audio::TSampleBuffer::operator =(const TSampleBuffer<OtherSampleType> & Other)
```

Границы Ctags · строки 151–187

```
153 Записывает в NumSamples значение Other.NumSamples
154 Записывает в NumFrames значение Other.NumFrames
155 Записывает в NumChannels значение Other.NumChannels
156 Записывает в SampleRate значение Other.SampleRate
157 Записывает в SampleDuration значение Other.SampleDuration
159 Вызывает RawPCMData.Reset(NumSamples)
160 Вызывает RawPCMData.AddUninitialized(NumSamples)
162 Если (std::is_same_v<SampleType, OtherSampleType>)
165   Вызывает FMemory::Memcpy(RawPCMData.GetData(), Other.RawPCMData.GetData(), NumSamples * sizeof(SampleType))
167 Иначе
167   Если (std::is_same_v<SampleType, int16> && std::is_same_v<OtherSampleType, float>)
170     Вызывает Audio::ArrayFloatToPcm16(MakeArrayView(Other.RawPCMData), MakeArrayView(RawPCMData))
172   Иначе
172     Если (std::is_same_v<SampleType, float> && std::is_same_v<OtherSampleType, int16>)
175       Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(Other.RawPCMData), MakeArrayView(RawPCMData))
177     Иначе
180       Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
182         Записывает в RawPCMData[SampleIndex] значение (SampleType)Other.RawPCMData[SampleIndex]
186 Возвращает *this
```

<a id="sym-1553794"></a>

## Audio::TSampleBuffer::CopyFrom

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 190 · function

```
void Audio::TSampleBuffer::CopyFrom(const TArray<SampleType> & InArray,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 190–202

```
192 Записывает в NumSamples значение InArray.Num()
193 Записывает в NumFrames значение NumSamples / InNumChannels
194 Записывает в NumChannels значение InNumChannels
195 Записывает в SampleRate значение InSampleRate
196 Записывает в SampleDuration значение ((float)NumFrames) / SampleRate
198 Вызывает RawPCMData.Reset(NumSamples)
199 Вызывает RawPCMData.AddZeroed(NumSamples)
201 Вызывает FMemory::Memcpy(RawPCMData.GetData(), InArray.GetData(), NumSamples * sizeof(SampleType))
```

<a id="sym-1553795"></a>

## Audio::TSampleBuffer::Append

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 206 · function

```
void Audio::TSampleBuffer::Append(const OtherSampleType * InputBuffer,int32 InNumSamples)
```

AST · строки 206–240

```
208 Объявляет — int32 StartIndex = RawPCMData.AddUninitialized(InNumSamples);
210 Если (std::is_same_v<SampleType, OtherSampleType>)
212   Вызывает FMemory::Memcpy(&RawPCMData[StartIndex], InputBuffer, InNumSamples * sizeof(SampleType))
214 Иначе
216   Если (std::is_same_v<SampleType, int16> && std::is_same_v<OtherSampleType, float>)
219     Вызывает Audio::ArrayFloatToPcm16(MakeArrayView(InputBuffer, InNumSamples), MakeArrayView(&RawPCMData[StartIndex], InNumSamples))
221   Иначе
221     Если (std::is_same_v<SampleType, float> && std::is_same_v<OtherSampleType, int16>)
224       Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(InputBuffer, InNumSamples), MakeArrayView(&RawPCMData[StartIndex], InNumSamples))
226     Иначе
229       Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex++)
231         Записывает в RawPCMData[StartIndex + SampleIndex] значение InputBuffer[SampleIndex]
237 Обновляет NumSamples операцией += с InNumSamples
238 Записывает в NumFrames значение NumSamples / NumChannels
239 Записывает в SampleDuration значение (float)NumFrames / SampleRate
```

<a id="sym-1553796"></a>

## Audio::TSampleBuffer::Append

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 244 · function

```
void Audio::TSampleBuffer::Append(const OtherSampleType * InputBuffer,int32 InNumSamples,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 244–250

```
246 Записывает в NumChannels значение InNumChannels
247 Записывает в SampleRate значение InSampleRate
249 Вызывает Append(InputBuffer, InNumSamples)
```

<a id="sym-1553797"></a>

## Audio::TSampleBuffer::~TSampleBuffer

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 252 · prototype

```
Audio::TSampleBuffer::~TSampleBuffer()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1553798"></a>

## Audio::TSampleBuffer::Reset

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 254 · function

```
void Audio::TSampleBuffer::Reset()
```

AST · строки 254–262

```
256 Вызывает RawPCMData.Reset()
257 Записывает в NumSamples значение 0
258 Записывает в NumFrames значение 0
259 Записывает в NumChannels значение 0
260 Записывает в SampleRate значение 0.0f
261 Записывает в SampleDuration значение 0.0f
```

<a id="sym-1553799"></a>

## Audio::TSampleBuffer::GetData

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 265 · function

```
const SampleType * Audio::TSampleBuffer::GetData() const
```

Возвращает результат RawPCMData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает RawPCMData.GetData()
```

<a id="sym-1553800"></a>

## Audio::TSampleBuffer::GetArrayView

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 270 · function

```
TArrayView<SampleType> Audio::TSampleBuffer::GetArrayView()
```

Возвращает результат MakeArrayView с аргументами RawPCMData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает MakeArrayView(RawPCMData)
```

<a id="sym-1553801"></a>

## Audio::TSampleBuffer::GetArrayView

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 275 · function

```
TArrayView<const SampleType> Audio::TSampleBuffer::GetArrayView() const
```

Возвращает результат MakeArrayView с аргументами RawPCMData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает MakeArrayView(RawPCMData)
```

<a id="sym-1553802"></a>

## Audio::TSampleBuffer::GetNumSamples

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 281 · function

```
int32 Audio::TSampleBuffer::GetNumSamples() const
```

AST · строки 281–284

```
283 Возвращает NumSamples
```

<a id="sym-1553803"></a>

## Audio::TSampleBuffer::GetNumFrames

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 287 · function

```
int32 Audio::TSampleBuffer::GetNumFrames() const
```

AST · строки 287–290

```
289 Возвращает NumFrames
```

<a id="sym-1553804"></a>

## Audio::TSampleBuffer::GetNumChannels

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 293 · function

```
int32 Audio::TSampleBuffer::GetNumChannels() const
```

AST · строки 293–296

```
295 Возвращает NumChannels
```

<a id="sym-1553805"></a>

## Audio::TSampleBuffer::GetSampleRate

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 299 · function

```
int32 Audio::TSampleBuffer::GetSampleRate() const
```

AST · строки 299–302

```
301 Возвращает SampleRate
```

<a id="sym-1553806"></a>

## Audio::TSampleBuffer::GetSampleDuration

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 304 · function

```
float Audio::TSampleBuffer::GetSampleDuration() const
```

AST · строки 304–307

```
306 Возвращает SampleDuration
```

<a id="sym-1553807"></a>

## Audio::TSampleBuffer::MixBufferToChannels

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 309 · function

```
void Audio::TSampleBuffer::MixBufferToChannels(int32 InNumChannels)
```

AST · строки 309–343

```
311 Если (!RawPCMData.Num() || InNumChannels <= 0)
313   Завершает вызов без значения
316 Объявляет — TUniquePtr<SampleType[]> TempBuffer;
317 Вызывает TempBuffer.Reset(new SampleType[InNumChannels * NumFrames])
318 Вызывает FMemory::Memset(TempBuffer.Get(), 0, InNumChannels * NumFrames * sizeof(SampleType))
320 Объявляет — const SampleType* SrcBuffer = GetData();
324 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
326   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
328     Объявляет — const int32 DstSampleIndex = FrameIndex * InNumChannels + (ChannelIndex % InNumChannels);
329     Объявляет — const int32 SrcSampleIndex = FrameIndex * NumChannels + ChannelIndex;
331     Обновляет TempBuffer[DstSampleIndex] операцией += с SrcBuffer[SrcSampleIndex]
335 Записывает в NumChannels значение InNumChannels
336 Записывает в NumSamples значение NumFrames * NumChannels
339 Вызывает RawPCMData.Reset(NumSamples)
340 Вызывает RawPCMData.AddUninitialized(NumSamples)
342 Вызывает FMemory::Memcpy(RawPCMData.GetData(), TempBuffer.Get(), NumSamples * sizeof(SampleType))
```

<a id="sym-1553808"></a>

## Audio::TSampleBuffer::Clamp

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 345 · function

```
void Audio::TSampleBuffer::Clamp(float Ceiling=1.0f)
```

AST · строки 345–380

```
347 Если (std::is_same_v<SampleType, float>)
350   Объявляет — float ClampMin = Ceiling * -1.0f;
352   Цикл — for (int32 SampleIndex = 0; SampleIndex < RawPCMData.Num(); SampleIndex++)
354     Записывает в RawPCMData[SampleIndex] значение static_cast<SampleType>(FMath::Clamp<float>(RawPCMData[SampleIndex], ClampMin, Ceiling))
357 Иначе
357   Если (std::is_same_v<SampleType, int16>)
360     Записывает в Ceiling значение FMath::Clamp(Ceiling, 0.0f, 1.0f)
362     Объявляет — int16 ClampMax = static_cast<int16>(Ceiling * 32767.0f);
363     Объявляет — int16 ClampMin = static_cast<int16>(Ceiling * -32767.0f);
365     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
367       Записывает в RawPCMData[SampleIndex] значение FMath::Clamp<int16>(RawPCMData[SampleIndex], ClampMin, ClampMax)
370   Иначе
373     Объявляет — float ClampMin = Ceiling * -1.0f;
375     Цикл — for (int32 SampleIndex = 0; SampleIndex < RawPCMData.Num(); SampleIndex++)
377       Записывает в RawPCMData[SampleIndex] значение static_cast<SampleType>(FMath::Clamp<SampleType>(RawPCMData[SampleIndex], ClampMin, Ceiling))
```

<a id="sym-1553809"></a>

## Audio::TSampleBuffer::ZeroPad

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 386 · function

```
void Audio::TSampleBuffer::ZeroPad(int32 NumFramesToAppend=0)
```

AST · строки 386–396

```
388 Если (!NumFramesToAppend)
390   Записывает в NumFramesToAppend значение FMath::RoundUpToPowerOfTwo(NumFrames) - NumFrames
393 Вызывает RawPCMData.AddZeroed(NumFramesToAppend * NumChannels)
394 Обновляет NumFrames операцией += с NumFramesToAppend
395 Записывает в NumSamples значение NumFrames * NumChannels
```

<a id="sym-1553810"></a>

## Audio::TSampleBuffer::SetNumFrames

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 398 · function

```
void Audio::TSampleBuffer::SetNumFrames(int32 InNumFrames)
```

AST · строки 398–403

```
400 Вызывает RawPCMData.SetNum(InNumFrames * NumChannels)
401 Записывает в NumFrames значение RawPCMData.Num() / NumChannels
402 Записывает в NumSamples значение RawPCMData.Num()
```

<a id="sym-1553811"></a>

## Audio::TSampleBuffer::GetAudioFrameAtFractionalIndex

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 408 · function

```
float Audio::TSampleBuffer::GetAudioFrameAtFractionalIndex(float InIndex,TArray<SampleType> & OutFrame) const
```

AST · строки 408–415

```
410 Записывает в InIndex значение FMath::Fmod(InIndex, static_cast<float>(NumFrames))
412 Вызывает GetAudioFrameAtFractionalIndexInternal(InIndex, OutFrame)
414 Возвращает InIndex
```

<a id="sym-1553812"></a>

## Audio::TSampleBuffer::GetAudioFrameAtPhase

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 420 · function

```
float Audio::TSampleBuffer::GetAudioFrameAtPhase(float InPhase,TArray<SampleType> & OutFrame) const
```

AST · строки 420–427

```
422 Записывает в InPhase значение FMath::Fmod(InPhase, 1.0f)
424 Вызывает GetAudioFrameAtFractionalIndexInternal(InPhase * NumFrames, OutFrame)
426 Возвращает InPhase
```

<a id="sym-1553813"></a>

## Audio::TSampleBuffer::GetAudioFrameAtTime

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 433 · function

```
float Audio::TSampleBuffer::GetAudioFrameAtTime(float InTimeSec,TArray<SampleType> & OutFrame) const
```

AST · строки 433–445

```
435 Если (InTimeSec >= SampleDuration)
437   Обновляет InTimeSec операцией -= с SampleDuration
440 Вызывает check(InTimeSec >= 0.0f && InTimeSec <= SampleDuration)
442 Вызывает GetAudioFrameAtFractionalIndexInternal(NumSamples * (InTimeSec / SampleDuration), OutFrame)
444 Возвращает InTimeSec
```

<a id="sym-1553814"></a>

## Audio::TSampleBuffer::GetAudioFrameAtFractionalIndexInternal

Source/Runtime/SignalProcessing/Public/SampleBuffer.h, строка 450 · function

```
void Audio::TSampleBuffer::GetAudioFrameAtFractionalIndexInternal(float InIndex,TArray<SampleType> & OutFrame) const
```

AST · строки 450–486

```
452 Объявляет — const float Alpha = FMath::Fmod(InIndex, 1.0f);
453 Объявляет — const int32 WholeThisIndex = FMath::FloorToInt(InIndex);
454 Объявляет — int32 WholeNextIndex = WholeThisIndex + 1;
457 Если (WholeNextIndex == NumFrames)
459   Записывает в WholeNextIndex значение 0
463 Вызывает OutFrame.SetNumUninitialized(NumChannels)
465 Цикл — for (int32 i = 0; i < NumChannels; ++i)
467   Объявляет — float SampleA, SampleB;
469   Если (std::is_same_v<SampleType, float>)
471     Записывает в SampleA значение RawPCMData[(WholeThisIndex * NumChannels) + i]
472     Записывает в SampleB значение RawPCMData[(WholeNextIndex * NumChannels) + i]
473     Записывает в OutFrame[i] значение FMath::Lerp(SampleA, SampleB, Alpha)
475   Иначе
477     Записывает в SampleA значение static_cast<float>(RawPCMData[(WholeThisIndex * NumChannels) + i])
478     Записывает в SampleB значение static_cast<float>(RawPCMData[(WholeNextIndex * NumChannels) + i])
479     Записывает в OutFrame[i] значение static_cast<SampleType>(FMath::Lerp(SampleA, SampleB, Alpha))
```

<a id="sym-1553815"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SignalProcessing/Public/SignalProcessingModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSignalProcessing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1553816"></a>

## Audio::Tests::RunDelayOnImpulse

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 14 · function

```
TArray<float> Audio::Tests::RunDelayOnImpulse(FDelay & Delay,int32 NumSamples)
```

AST · строки 14–24

```
16 Объявляет — TArray<float> Outputs;
17 Вызывает Outputs.SetNumZeroed(NumSamples)
18 Записывает в Outputs[0] значение Delay.ProcessAudioSample(1.0f)
19 Цикл — for (int32 i = 1; i < NumSamples; ++i)
21   Записывает в Outputs[i] значение Delay.ProcessAudioSample(0.0f)
23 Возвращает Outputs
```

<a id="sym-1553817"></a>

## Audio::Tests::FDelayIntegerDelay::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 33 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayIntegerDelay,"System.SignalProcessing.Delay.IntegerDelay",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayIntegerDelay::RunTest(const FString &)
```

AST · строки 33–46

```
35 Объявляет — FDelay Delay;
36 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
37 Вызывает Delay.SetDelaySamples(2.0f)
39 Объявляет — const TArray<float> Out = RunDelayOnImpulse(Delay, 5);
41 Вызывает UTEST_EQUAL("2-sample delay: output[0] == 0", Out[0], 0.0f)
42 Вызывает UTEST_EQUAL("2-sample delay: output[1] == 0", Out[1], 0.0f)
43 Вызывает UTEST_EQUAL("2-sample delay: output[2] == 1", Out[2], 1.0f)
44 Вызывает UTEST_EQUAL("2-sample delay: output[3] == 0", Out[3], 0.0f)
45 Возвращает true
```

<a id="sym-1553818"></a>

## Audio::Tests::FDelayFractionalDelayInterpolation::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 57 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayFractionalDelayInterpolation,"System.SignalProcessing.Delay.FractionalDelayInterpolation",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayFractionalDelayInterpolation::RunTest(const FString &)
```

AST · строки 57–73

```
59 Объявляет — FDelay Delay;
60 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
61 Вызывает Delay.SetDelaySamples(1.25f)
63 Объявляет — const TArray<float> Out = RunDelayOnImpulse(Delay, 5);
65 Вызывает UTEST_EQUAL("1.25-sample delay: output[0] == 0", Out[0], 0.0f)
66 Вызывает UTEST_TRUE("1.25-sample delay: output[1] == 0.75", FMath::IsNearlyEqual(Out[1], 0.75f, 1e-6f))
67 Вызывает UTEST_TRUE("1.25-sample delay: output[2] == 0.25", FMath::IsNearlyEqual(Out[2], 0.25f, 1e-6f))
68 Вызывает UTEST_EQUAL("1.25-sample delay: output[3] == 0", Out[3], 0.0f)
70 Объявляет — const float Energy = Out[1] + Out[2];
71 Вызывает UTEST_TRUE("1.25-sample delay: total impulse energy preserved", FMath::IsNearlyEqual(Energy, 1.0f, 1e-6f))
72 Возвращает true
```

<a id="sym-1553819"></a>

## Audio::Tests::FDelaySubOneSampleDelay::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelaySubOneSampleDelay,"System.SignalProcessing.Delay.SubOneSampleDelay",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelaySubOneSampleDelay::RunTest(const FString &)
```

AST · строки 83–101

```
85 Объявляет — FDelay Delay;
86 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
87 Вызывает Delay.SetDelaySamples(0.5f)
89 Объявляет — const TArray<float> Out = RunDelayOnImpulse(Delay, 5);
91 Вызывает UTEST_TRUE("0.5-sample delay: output[0] == 0.5", FMath::IsNearlyEqual(Out[0], 0.5f, 1e-6f))
92 Вызывает UTEST_TRUE("0.5-sample delay: output[1] == 0.5", FMath::IsNearlyEqual(Out[1], 0.5f, 1e-6f))
93 Вызывает UTEST_EQUAL("0.5-sample delay: output[2] == 0", Out[2], 0.0f)
95 Объявляет — const float Energy = Out[0] + Out[1];
96 Вызывает UTEST_TRUE("0.5-sample delay: impulse energy preserved", FMath::IsNearlyEqual(Energy, 1.0f, 1e-6f))
98 Объявляет — const float Centroid = 0.f * Out[0] + 1.f * Out[1];
99 Вызывает UTEST_TRUE("0.5-sample delay: energy centroid at 0.5 samples", FMath::IsNearlyEqual(Centroid, 0.5f, 1e-6f))
100 Возвращает true
```

<a id="sym-1553820"></a>

## Audio::Tests::FDelayZeroDelay::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 108 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayZeroDelay,"System.SignalProcessing.Delay.ZeroDelay",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayZeroDelay::RunTest(const FString &)
```

AST · строки 108–117

```
110 Объявляет — FDelay Delay;
111 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
112 Вызывает Delay.SetDelaySamples(0.0f)
114 Вызывает UTEST_TRUE("Zero delay: output[0] == 0.5", FMath::IsNearlyEqual(Delay.ProcessAudioSample( 0.5f), 0.5f, 1e-6f))
115 Вызывает UTEST_TRUE("Zero delay: output[1] == -0.3", FMath::IsNearlyEqual(Delay.ProcessAudioSample(-0.3f), -0.3f, 1e-6f))
116 Возвращает true
```

<a id="sym-1553821"></a>

## Audio::Tests::FDelayResetClearsState::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 124 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayResetClearsState,"System.SignalProcessing.Delay.ResetClearsState",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayResetClearsState::RunTest(const FString &)
```

AST · строки 124–139

```
126 Объявляет — FDelay Delay;
127 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
128 Вызывает Delay.SetDelaySamples(2.0f)
130 Цикл — for (int32 i = 0; i < 10; ++i)
132   Вызывает Delay.ProcessAudioSample(1.0f)
135 Вызывает Delay.Reset()
137 Вызывает UTEST_EQUAL("Output is 0 on first sample after Reset()", Delay.ProcessAudioSample(0.0f), 0.0f)
138 Возвращает true
```

<a id="sym-1553822"></a>

## Audio::Tests::FDelayResetWithFade::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 147 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayResetWithFade,"System.SignalProcessing.Delay.ResetWithFade",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayResetWithFade::RunTest(const FString &)
```

AST · строки 147–172

```
149 Объявляет — FDelay Delay;
150 Вызывает Delay.Init(DelayTestSampleRate, 2.0f)
151 Вызывает Delay.SetDelaySamples(10.0f)
154 Цикл — for (int32 i = 0; i < 50; ++i)
156   Вызывает Delay.ProcessAudioSample(1.0f)
159 Вызывает Delay.ResetWithFade()
162 Объявляет — constexpr int32 DrainSamples = 64 + 10 + 10;
163 Цикл — for (int32 i = 0; i < DrainSamples; ++i)
165   Вызывает Delay.ProcessAudioSample(0.0f)
169 Вызывает UTEST_TRUE("ResetWithFade: output is silent after fade and delay drain", FMath::IsNearlyZero(Delay.ProcessAudioSample(0.0f), 1e-6f))
171 Возвращает true
```

<a id="sym-1553823"></a>

## Audio::Tests::FDelaySetEasedInitMatchesSetDelaySamples::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 180 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelaySetEasedInitMatchesSetDelaySamples,"System.SignalProcessing.Delay.SetEasedInitMatchesSetDelaySamples",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelaySetEasedInitMatchesSetDelaySamples::RunTest(const FString &)
```

AST · строки 180–209

```
183 Объявляет — constexpr float TargetDelayMsec = 20.0f;
184 Объявляет — constexpr float TargetDelaySamples = 2.0f;
185 Объявляет — constexpr int32 NumSamples = 6;
187 Объявляет — FDelay DelayA;
188 Вызывает DelayA.Init(DelayTestSampleRate, 0.5f)
189 Вызывает DelayA.SetEasedDelayMsec(TargetDelayMsec, /*bIsInit=*/true)
191 Объявляет — FDelay DelayB;
192 Вызывает DelayB.Init(DelayTestSampleRate, 0.5f)
193 Вызывает DelayB.SetDelaySamples(TargetDelaySamples)
195 Объявляет — const TArray<float> OutA = RunDelayOnImpulse(DelayA, NumSamples);
196 Объявляет — const TArray<float> OutB = RunDelayOnImpulse(DelayB, NumSamples);
198 Цикл — for (int32 i = 0; i < NumSamples; ++i)
200   Если (!FMath::IsNearlyEqual(OutA[i], OutB[i], 1e-6f))
202     Вызывает AddError(FString::Printf( TEXT("SetEasedDelayMsec(init) mismatch at sample %d: eased=%.8f direct=%.8f"), i, OutA[i], OutB[i]))
205     Возвращает false
208 Возвращает true
```

<a id="sym-1553824"></a>

## Audio::Tests::FDelayReadDelayAt::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 217 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayReadDelayAt,"System.SignalProcessing.Delay.ReadDelayAt",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayReadDelayAt::RunTest(const FString &)
```

AST · строки 217–243

```
219 Объявляет — FDelay Delay;
220 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
221 Вызывает Delay.SetDelaySamples(2.0f)
225 Вызывает Delay.ProcessAudioSample(1.0f)
226 Вызывает Delay.ProcessAudioSample(0.0f)
227 Вызывает Delay.ProcessAudioSample(0.0f)
230 Вызывает UTEST_TRUE("ReadDelayAt(30ms) == 1.0", FMath::IsNearlyEqual(Delay.ReadDelayAt(30.0f), 1.0f, 1e-6f))
234 Вызывает UTEST_TRUE("ReadDelayAt(20ms) == 0.0", FMath::IsNearlyEqual(Delay.ReadDelayAt(20.0f), 0.0f, 1e-6f))
239 Вызывает UTEST_TRUE("ReadDelayAt(25ms) == 0.5", FMath::IsNearlyEqual(Delay.ReadDelayAt(25.0f), 0.5f, 1e-6f))
242 Возвращает true
```

<a id="sym-1553825"></a>

## Audio::Tests::FDelayCircularBufferWrapAround::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 251 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayCircularBufferWrapAround,"System.SignalProcessing.Delay.CircularBufferWrapAround",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayCircularBufferWrapAround::RunTest(const FString &)
```

AST · строки 251–276

```
253 Объявляет — FDelay Delay;
254 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
255 Вызывает Delay.SetDelaySamples(3.0f)
258 Объявляет — constexpr int32 NumSamples = 100;
259 Объявляет — const TArray<float> Out = RunDelayOnImpulse(Delay, NumSamples);
261 Вызывает UTEST_EQUAL("Wrap: output[3] == 1.0", Out[3], 1.0f)
263 Цикл — for (int32 i = 0; i < NumSamples; ++i)
265   Если (i == 3)
267     Переходит к следующей итерации — continue;
269   Если (!FMath::IsNearlyZero(Out[i], 1e-6f))
271     Вызывает AddError(FString::Printf(TEXT("Wrap: spurious output %.8f at sample %d"), Out[i], i))
272     Возвращает false
275 Возвращает true
```

<a id="sym-1553826"></a>

## Audio::Tests::FDelayOutputAttenuation::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 284 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayOutputAttenuation,"System.SignalProcessing.Delay.OutputAttenuation",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayOutputAttenuation::RunTest(const FString &)
```

AST · строки 284–297

```
286 Объявляет — FDelay Delay;
287 Вызывает Delay.Init(DelayTestSampleRate, 0.5f)
288 Вызывает Delay.SetDelaySamples(1.0f)
289 Вызывает Delay.SetOutputAttenuationDB(-20.0f)
291 Объявляет — const TArray<float> Out = RunDelayOnImpulse(Delay, 4);
293 Вызывает UTEST_EQUAL("Attenuation: output[0] == 0", Out[0], 0.0f)
294 Вызывает UTEST_TRUE("Attenuation: output[1] == 0.1", FMath::IsNearlyEqual(Out[1], 0.1f, 1e-6f))
295 Вызывает UTEST_EQUAL("Attenuation: output[2] == 0", Out[2], 0.0f)
296 Возвращает true
```

<a id="sym-1553827"></a>

## Audio::Tests::FDelayProcessBufferMatchesSampleLoop::RunTest

Source/Runtime/SignalProcessing/Tests/DelayTests.cpp, строка 304 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDelayProcessBufferMatchesSampleLoop,"System.SignalProcessing.Delay.ProcessBufferMatchesSampleLoop",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FDelayProcessBufferMatchesSampleLoop::RunTest(const FString &)
```

AST · строки 304–341

```
306 Объявляет — constexpr int32 NumSamples = 64;
308 Объявляет — TArray<float> Input;
309 Вызывает Input.SetNumUninitialized(NumSamples)
310 Цикл — for (int32 i = 0; i < NumSamples; ++i)
312   Записывает в Input[i] значение ((i % 7) - 3) * 0.1f
315 Объявляет — FDelay DelayA;
316 Вызывает DelayA.Init(DelayTestSampleRate, 0.5f)
317 Вызывает DelayA.SetDelaySamples(1.25f)
318 Объявляет — TArray<float> OutputA;
319 Вызывает OutputA.SetNumZeroed(NumSamples)
320 Вызывает DelayA.ProcessAudioBuffer(Input.GetData(), NumSamples, OutputA.GetData())
322 Объявляет — FDelay DelayB;
323 Вызывает DelayB.Init(DelayTestSampleRate, 0.5f)
324 Вызывает DelayB.SetDelaySamples(1.25f)
325 Объявляет — TArray<float> OutputB;
326 Вызывает OutputB.SetNumZeroed(NumSamples)
327 Цикл — for (int32 i = 0; i < NumSamples; ++i)
329   Записывает в OutputB[i] значение DelayB.ProcessAudioSample(Input[i])
332 Цикл — for (int32 i = 0; i < NumSamples; ++i)
334   Если (!FMath::IsNearlyEqual(OutputA[i], OutputB[i], 1e-6f))
336     Вызывает AddError(FString::Printf(TEXT("Output mismatch at sample %d: buffer=%.8f sample=%.8f"), i, OutputA[i], OutputB[i]))
337     Возвращает false
340 Возвращает true
```

<a id="sym-1553828"></a>

## Audio::Tests::RunLPFConstantMono

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 17 · function

```
float Audio::Tests::RunLPFConstantMono(FInterpolatedLPF & Filter,float InputValue,int32 NumSamples)
```

AST · строки 17–25

```
19 Объявляет — float Output = 0.0f;
20 Цикл — for (int32 i = 0; i < NumSamples; ++i)
22   Вызывает Filter.ProcessAudioFrame(&InputValue, &Output)
24 Возвращает Output
```

<a id="sym-1553829"></a>

## Audio::Tests::RunHPFConstantMono

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 27 · function

```
float Audio::Tests::RunHPFConstantMono(FInterpolatedHPF & Filter,float InputValue,int32 NumSamples)
```

AST · строки 27–35

```
29 Объявляет — float Output = 0.0f;
30 Цикл — for (int32 i = 0; i < NumSamples; ++i)
32   Вызывает Filter.ProcessAudioFrame(&InputValue, &Output)
34 Возвращает Output
```

<a id="sym-1553830"></a>

## Audio::Tests::FInterpolatedLPFDCPassthrough::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 44 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFDCPassthrough,"System.SignalProcessing.InterpolatedLPF.DCPassthrough",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFDCPassthrough::RunTest(const FString &)
```

AST · строки 44–54

```
46 Объявляет — FInterpolatedLPF Filter;
47 Вызывает Filter.Init(TestSampleRate, 1)
48 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
51 Объявляет — const float Last = RunLPFConstantMono(Filter, 1.0f, 500);
52 Вызывает UTEST_TRUE("LPF output converges to 1.0 for DC input", FMath::IsNearlyEqual(Last, 1.0f, 1e-3f))
53 Возвращает true
```

<a id="sym-1553831"></a>

## Audio::Tests::FInterpolatedLPFResetClearsMemory::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 61 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFResetClearsMemory,"System.SignalProcessing.InterpolatedLPF.ResetClearsMemory",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFResetClearsMemory::RunTest(const FString &)
```

AST · строки 61–75

```
63 Объявляет — FInterpolatedLPF Filter;
64 Вызывает Filter.Init(TestSampleRate, 1)
65 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
66 Вызывает RunLPFConstantMono(Filter, 1.0f, 100)
68 Вызывает Filter.Reset()
70 Объявляет — float ZeroIn = 0.0f;
71 Объявляет — float Output = 0.0f;
72 Вызывает Filter.ProcessAudioFrame(&ZeroIn, &Output)
73 Вызывает UTEST_EQUAL("LPF output is 0 after Reset() + zero input", Output, 0.0f)
74 Возвращает true
```

<a id="sym-1553832"></a>

## Audio::Tests::FInterpolatedLPFBufferMatchesFrameLoop::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFBufferMatchesFrameLoop,"System.SignalProcessing.InterpolatedLPF.ProcessBufferMatchesFrameLoop",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFBufferMatchesFrameLoop::RunTest(const FString &)
```

AST · строки 83–123

```
85 Объявляет — constexpr int32 NumSamples = 128;
88 Объявляет — TArray<float> Input;
89 Вызывает Input.SetNumUninitialized(NumSamples)
90 Цикл — for (int32 i = 0; i < NumSamples; ++i)
92   Записывает в Input[i] значение ((i % 7) - 3) * 0.1f
96 Объявляет — FInterpolatedLPF FilterA;
97 Вызывает FilterA.Init(TestSampleRate, 1)
98 Вызывает FilterA.StartFrequencyInterpolation(TestCutoffHz)
99 Объявляет — TArray<float> OutputA;
100 Вызывает OutputA.SetNumZeroed(NumSamples)
101 Вызывает FilterA.ProcessAudioBuffer(Input.GetData(), OutputA.GetData(), NumSamples)
104 Объявляет — FInterpolatedLPF FilterB;
105 Вызывает FilterB.Init(TestSampleRate, 1)
106 Вызывает FilterB.StartFrequencyInterpolation(TestCutoffHz)
107 Объявляет — TArray<float> OutputB;
108 Вызывает OutputB.SetNumZeroed(NumSamples)
109 Цикл — for (int32 i = 0; i < NumSamples; ++i)
111   Вызывает FilterB.ProcessAudioFrame(&Input[i], &OutputB[i])
114 Цикл — for (int32 i = 0; i < NumSamples; ++i)
116   Если (!FMath::IsNearlyEqual(OutputA[i], OutputB[i], 1e-5f))
118     Вызывает AddError(FString::Printf(TEXT("LPF output mismatch at sample %d: buffer=%.8f frame=%.8f"), i, OutputA[i], OutputB[i]))
119     Возвращает false
122 Возвращает true
```

<a id="sym-1553833"></a>

## Audio::Tests::FInterpolatedLPFTwoChannelIndependence::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 131 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFTwoChannelIndependence,"System.SignalProcessing.InterpolatedLPF.TwoChannelIndependence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFTwoChannelIndependence::RunTest(const FString &)
```

AST · строки 131–147

```
133 Объявляет — FInterpolatedLPF Filter;
134 Вызывает Filter.Init(TestSampleRate, 2)
135 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
137 Объявляет — const float Frame[2] = { 1.0f, 0.0f };
138 Объявляет — float Out[2] = { 0.0f, 0.0f };
139 Цикл — for (int32 i = 0; i < 500; ++i)
141   Вызывает Filter.ProcessAudioFrame(Frame, Out)
144 Вызывает UTEST_TRUE("LPF 2-ch: Ch0 converges to 1.0", FMath::IsNearlyEqual(Out[0], 1.0f, 1e-3f))
145 Вызывает UTEST_TRUE("LPF 2-ch: Ch1 stays near 0.0", FMath::IsNearlyEqual(Out[1], 0.0f, 1e-3f))
146 Возвращает true
```

<a id="sym-1553834"></a>

## Audio::Tests::FInterpolatedLPFFirstFrequencyChangeIsInstant::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 154 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFFirstFrequencyChangeIsInstant,"System.SignalProcessing.InterpolatedLPF.FirstFrequencyChangeIsInstant",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFFirstFrequencyChangeIsInstant::RunTest(const FString &)
```

AST · строки 154–176

```
158 Объявляет — FInterpolatedLPF FilterSnap, FilterLong;
159 Вызывает FilterSnap.Init(TestSampleRate, 1)
160 Вызывает FilterLong.Init(TestSampleRate, 1)
162 Вызывает FilterSnap.StartFrequencyInterpolation(TestCutoffHz, 1)
163 Вызывает FilterLong.StartFrequencyInterpolation(TestCutoffHz, 100)
166 Вызывает UTEST_EQUAL("LPF: first freq change is instant regardless of InterpLength", FilterSnap.GetCutoffFrequency(), FilterLong.GetCutoffFrequency())
170 Объявляет — float Input = 0.5f;
171 Объявляет — float OutSnap = 0.0f, OutLong = 0.0f;
172 Вызывает FilterSnap.ProcessAudioFrame(&Input, &OutSnap)
173 Вызывает FilterLong.ProcessAudioFrame(&Input, &OutLong)
174 Вызывает UTEST_EQUAL("LPF: first-frame output identical regardless of initial InterpLength", OutSnap, OutLong)
175 Возвращает true
```

<a id="sym-1553835"></a>

## Audio::Tests::FInterpolatedHPFDCRejection::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedHPFDCRejection,"System.SignalProcessing.InterpolatedHPF.DCRejection",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedHPFDCRejection::RunTest(const FString &)
```

AST · строки 185–194

```
187 Объявляет — FInterpolatedHPF Filter;
188 Вызывает Filter.Init(TestSampleRate, 1)
189 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
191 Объявляет — const float Last = RunHPFConstantMono(Filter, 1.0f, 500);
192 Вызывает UTEST_TRUE("HPF output converges to 0 for DC input", FMath::Abs(Last) < 1e-3f)
193 Возвращает true
```

<a id="sym-1553836"></a>

## Audio::Tests::FInterpolatedHPFResetClearsMemory::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 201 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedHPFResetClearsMemory,"System.SignalProcessing.InterpolatedHPF.ResetClearsMemory",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedHPFResetClearsMemory::RunTest(const FString &)
```

AST · строки 201–215

```
203 Объявляет — FInterpolatedHPF Filter;
204 Вызывает Filter.Init(TestSampleRate, 1)
205 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
206 Вызывает RunHPFConstantMono(Filter, 1.0f, 100)
208 Вызывает Filter.Reset()
210 Объявляет — float ZeroIn = 0.0f;
211 Объявляет — float Output = 0.0f;
212 Вызывает Filter.ProcessAudioFrame(&ZeroIn, &Output)
213 Вызывает UTEST_EQUAL("HPF output is 0 after Reset() + zero input", Output, 0.0f)
214 Возвращает true
```

<a id="sym-1553837"></a>

## Audio::Tests::FInterpolatedHPFBufferMatchesFrameLoop::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 222 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedHPFBufferMatchesFrameLoop,"System.SignalProcessing.InterpolatedHPF.ProcessBufferMatchesFrameLoop",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedHPFBufferMatchesFrameLoop::RunTest(const FString &)
```

AST · строки 222–259

```
224 Объявляет — constexpr int32 NumSamples = 128;
226 Объявляет — TArray<float> Input;
227 Вызывает Input.SetNumUninitialized(NumSamples)
228 Цикл — for (int32 i = 0; i < NumSamples; ++i)
230   Записывает в Input[i] значение ((i % 7) - 3) * 0.1f
233 Объявляет — FInterpolatedHPF FilterA;
234 Вызывает FilterA.Init(TestSampleRate, 1)
235 Вызывает FilterA.StartFrequencyInterpolation(TestCutoffHz)
236 Объявляет — TArray<float> OutputA;
237 Вызывает OutputA.SetNumZeroed(NumSamples)
238 Вызывает FilterA.ProcessAudioBuffer(Input.GetData(), OutputA.GetData(), NumSamples)
240 Объявляет — FInterpolatedHPF FilterB;
241 Вызывает FilterB.Init(TestSampleRate, 1)
242 Вызывает FilterB.StartFrequencyInterpolation(TestCutoffHz)
243 Объявляет — TArray<float> OutputB;
244 Вызывает OutputB.SetNumZeroed(NumSamples)
245 Цикл — for (int32 i = 0; i < NumSamples; ++i)
247   Вызывает FilterB.ProcessAudioFrame(&Input[i], &OutputB[i])
250 Цикл — for (int32 i = 0; i < NumSamples; ++i)
252   Если (!FMath::IsNearlyEqual(OutputA[i], OutputB[i], 1e-5f))
254     Вызывает AddError(FString::Printf(TEXT("HPF output mismatch at sample %d: buffer=%.8f frame=%.8f"), i, OutputA[i], OutputB[i]))
255     Возвращает false
258 Возвращает true
```

<a id="sym-1553838"></a>

## Audio::Tests::FInterpolatedHPFTwoChannelIndependence::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 267 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedHPFTwoChannelIndependence,"System.SignalProcessing.InterpolatedHPF.TwoChannelIndependence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedHPFTwoChannelIndependence::RunTest(const FString &)
```

AST · строки 267–284

```
269 Объявляет — FInterpolatedHPF Filter;
270 Вызывает Filter.Init(TestSampleRate, 2)
271 Вызывает Filter.StartFrequencyInterpolation(TestCutoffHz)
274 Объявляет — const float Frame[2] = { 1.0f, -0.5f };
275 Объявляет — float Out[2] = { 0.0f, 0.0f };
276 Цикл — for (int32 i = 0; i < 500; ++i)
278   Вызывает Filter.ProcessAudioFrame(Frame, Out)
281 Вызывает UTEST_TRUE("HPF 2-ch: Ch0 converges to 0", FMath::Abs(Out[0]) < 1e-3f)
282 Вызывает UTEST_TRUE("HPF 2-ch: Ch1 converges to 0", FMath::Abs(Out[1]) < 1e-3f)
283 Возвращает true
```

<a id="sym-1553839"></a>

## Audio::Tests::FInterpolatedLPFAndHPFComplementary::RunTest

Source/Runtime/SignalProcessing/Tests/InterpolatedOnePoleTests.cpp, строка 296 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInterpolatedLPFAndHPFComplementary,"System.SignalProcessing.InterpolatedOnePole.LPFAndHPFComplementary",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool Audio::Tests::FInterpolatedLPFAndHPFComplementary::RunTest(const FString &)
```

AST · строки 296–317

```
298 Объявляет — FInterpolatedLPF LPF;
299 Объявляет — FInterpolatedHPF HPF;
300 Вызывает LPF.Init(TestSampleRate, 1)
301 Вызывает HPF.Init(TestSampleRate, 1)
302 Вызывает LPF.StartFrequencyInterpolation(TestCutoffHz)
303 Вызывает HPF.StartFrequencyInterpolation(TestCutoffHz)
305 Объявляет — float InputSample = 1.0f;
306 Объявляет — float LPFOut = 0.0f, HPFOut = 0.0f;
307 Цикл — for (int32 i = 0; i < 500; ++i)
309   Вызывает LPF.ProcessAudioFrame(&InputSample, &LPFOut)
310   Вызывает HPF.ProcessAudioFrame(&InputSample, &HPFOut)
314 Вызывает UTEST_TRUE("LPF converges to 1.0 for DC", FMath::IsNearlyEqual(LPFOut, 1.0f, 1e-3f))
315 Вызывает UTEST_TRUE("HPF converges to 0.0 for DC", FMath::Abs(HPFOut) < 1e-3f)
316 Возвращает true
```

<a id="sym-1553840"></a>

## SkinWeightAttributeNamePrefix

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 43 · function

```
FString SkinWeightAttributeNamePrefix()
```

AST · строки 43–46

```
45 Возвращает MeshAttribute::Vertex::SkinWeights.ToString() + TEXT("-")
```

<a id="sym-1553841"></a>

## FSkeletalMeshAttributes::FSkeletalMeshAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 53 · function

```
FSkeletalMeshAttributes::FSkeletalMeshAttributes(FMeshDescription & InMeshDescription)
```

AST · строки 53–65

```
53 Инициализирует — : FStaticMeshAttributes(InMeshDescription), FSkeletalMeshAttributesShared(InMeshDescription)
57 Если (MeshDescription.GetElements().Contains(BonesElementName))
59   Записывает в BoneElements значение MeshDescription.GetElements()[BonesElementName].Get()
61 Если (MeshDescription.GetElements().Contains(SourceGeometryPartElementName))
63   Записывает в SourceGeometryPartElements значение MeshDescription.GetElements()[SourceGeometryPartElementName].Get()
```

<a id="sym-1553842"></a>

## FSkeletalMeshAttributes::Register

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 67 · function

```
void FSkeletalMeshAttributes::Register(bool bKeepExistingAttribute)
```

AST · строки 67–96

```
69 Если (!MeshDescription.VertexAttributes().HasAttribute(MeshAttribute::Vertex::SkinWeights) || !bKeepExistingAttribute)
71   Вызывает MeshDescription.VertexAttributes().RegisterAttribute<int32[]>(MeshAttribute::Vertex::SkinWeights, 1, 0, EMeshAttributeFlags::Mandatory)
74 Если (MeshDescription.GetElements().Contains(BonesElementName) == false)
76   Записывает в BoneElementsShared значение BoneElements = MeshDescription.GetElements().Emplace(BonesElementName).Get()
79 Если (!BoneAttributes().HasAttribute(MeshAttribute::Bone::Name) || !bKeepExistingAttribute)
81   Вызывает BoneAttributes().RegisterAttribute<FName>(MeshAttribute::Bone::Name, 1, NAME_None, EMeshAttributeFlags::Mandatory)
84 Если (!BoneAttributes().HasAttribute(MeshAttribute::Bone::ParentIndex) || !bKeepExistingAttribute)
86   Вызывает BoneAttributes().RegisterAttribute<int32>(MeshAttribute::Bone::ParentIndex, 1, INDEX_NONE, EMeshAttributeFlags::Mandatory)
89 Если (!BoneAttributes().HasAttribute(MeshAttribute::Bone::Pose) || !bKeepExistingAttribute)
91   Вызывает BoneAttributes().RegisterAttribute<FTransform>(MeshAttribute::Bone::Pose, 1, FTransform::Identity, EMeshAttributeFlags::Mandatory)
95 Вызывает FStaticMeshAttributes::Register(bKeepExistingAttribute)
```

<a id="sym-1553843"></a>

## FSkeletalMeshAttributes::RegisterColorAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 98 · function

```
void FSkeletalMeshAttributes::RegisterColorAttribute()
```

AST · строки 98–102

```
100 Вызывает checkSlow(MeshDescription.GetElements().Contains(BonesElementName))
101 Вызывает BoneAttributes().RegisterAttribute<FVector4f>(MeshAttribute::Bone::Color, 1, FVector4f(1.0f, 1.0f, 1.0f, 1.0f), EMeshAttributeFlags::Mandatory)
```

<a id="sym-1553844"></a>

## FSkeletalMeshAttributes::RegisterImportPointIndexAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 105 · function

```
bool FSkeletalMeshAttributes::RegisterImportPointIndexAttribute()
```

AST · строки 105–108

```
107 Возвращает MeshDescription.VertexAttributes().RegisterAttribute<int32>(MeshAttribute::Vertex::ImportPointIndex, 1, INDEX_NONE).IsValid()
```

<a id="sym-1553845"></a>

## FSkeletalMeshAttributes::UnregisterImportPointIndexAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 111 · function

```
void FSkeletalMeshAttributes::UnregisterImportPointIndexAttribute()
```

AST · строки 111–114

```
113 Вызывает MeshDescription.VertexAttributes().UnregisterAttribute(MeshAttribute::Vertex::ImportPointIndex)
```

<a id="sym-1553846"></a>

## FSkeletalMeshAttributes::RegisterPolygonGroupParentAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 116 · function

```
bool FSkeletalMeshAttributes::RegisterPolygonGroupParentAttribute()
```

AST · строки 116–119

```
118 Возвращает MeshDescription.PolygonGroupAttributes().RegisterAttribute<int32>(MeshAttribute::PolygonGroup::ParentPolygonGroup, 1, INDEX_NONE).IsValid()
```

<a id="sym-1553847"></a>

## FSkeletalMeshAttributes::RegisterSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 121 · function

```
bool FSkeletalMeshAttributes::RegisterSkinWeightAttribute(const FName InProfileName)
```

AST · строки 121–140

```
123 Если (!IsValidSkinWeightProfileName(InProfileName))
125   Возвращает false
128 Объявляет — const FName AttributeName = CreateSkinWeightAttributeName(InProfileName);
129 Если (!ensure(AttributeName.IsValid()))
131   Возвращает false
134 Если (MeshDescription.VertexAttributes().HasAttribute(AttributeName))
136   Возвращает true
139 Возвращает MeshDescription.VertexAttributes().RegisterAttribute<int32[]>(AttributeName, 1, 0, EMeshAttributeFlags::None).IsValid()
```

<a id="sym-1553848"></a>

## FSkeletalMeshAttributes::UnregisterSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 142 · function

```
bool FSkeletalMeshAttributes::UnregisterSkinWeightAttribute(const FName InProfileName)
```

AST · строки 142–163

```
144 Если (!IsValidSkinWeightProfileName(InProfileName))
146   Возвращает false
149 Объявляет — const FName AttributeName = CreateSkinWeightAttributeName(InProfileName);
150 Если (!ensure(AttributeName.IsValid()))
152   Возвращает false
156 Если (!MeshDescription.VertexAttributes().HasAttribute(AttributeName))
158   Возвращает false
161 Вызывает MeshDescription.VertexAttributes().UnregisterAttribute(AttributeName)
162 Возвращает true
```

<a id="sym-1553849"></a>

## FSkeletalMeshAttributes::GetVertexSkinWeights

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 165 · function

```
FSkinWeightsVertexAttributesRef FSkeletalMeshAttributes::GetVertexSkinWeights(const FName InProfileName)
```

AST · строки 165–168

```
167 Возвращает MeshDescription.VertexAttributes().GetAttributesRef<TArrayAttribute<int32>>(CreateSkinWeightAttributeName(InProfileName))
```

<a id="sym-1553850"></a>

## FSkeletalMeshAttributes::GetVertexSkinWeightsFromAttributeName

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 171 · function

```
FSkinWeightsVertexAttributesRef FSkeletalMeshAttributes::GetVertexSkinWeightsFromAttributeName(const FName InAttributeName)
```

AST · строки 171–181

```
173 Если (IsSkinWeightAttribute(InAttributeName))
175   Возвращает MeshDescription.VertexAttributes().GetAttributesRef<TArrayAttribute<int32>>(InAttributeName)
177 Иначе
179   Возвращает {}
```

<a id="sym-1553851"></a>

## FSkeletalMeshAttributes::RegisterMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 184 · function

```
bool FSkeletalMeshAttributes::RegisterMorphTargetAttribute(const FName InMorphTargetName,const bool bIncludeNormals)
```

AST · строки 184–228

```
189 Если (InMorphTargetName.IsNone())
191   Возвращает false
194 Объявляет — const FName AttributeName = CreateMorphTargetAttributeName(InMorphTargetName);
195 Если (!ensure(AttributeName.IsValid()))
197   Возвращает false
201 Объявляет — TAttributesSet<FVertexID>& VertexAttributes = MeshDescription.VertexAttributes();
202 Объявляет — bool bSuccess = VertexAttributes.HasAttribute(AttributeName);
203 Если (!bSuccess)
205   Записывает в bSuccess значение VertexAttributes.RegisterAttribute<FVector3f>(AttributeName, 1, FVector3f::ZeroVector, EMeshAttributeFlags::None).IsValid()
208 Объявляет — TAttributesSet<FVertexInstanceID>& VertexInstanceAttributes = MeshDescription.VertexInstanceAttributes();
209 Если (bSuccess && bIncludeNormals)
212   Записывает в bSuccess значение VertexInstanceAttributes.RegisterAttribute<FVector3f>(AttributeName, 1, FVector3f::ZeroVector, EMeshAttributeFlags::None).IsValid()
213   Если (!bSuccess)
215     Вызывает VertexAttributes.UnregisterAttribute(AttributeName)
218 Иначе
221   Если (VertexInstanceAttributes.HasAttribute(AttributeName))
223     Вызывает VertexInstanceAttributes.UnregisterAttribute(AttributeName)
227 Возвращает bSuccess
```

<a id="sym-1553852"></a>

## FSkeletalMeshAttributes::UnregisterMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 231 · function

```
bool FSkeletalMeshAttributes::UnregisterMorphTargetAttribute(const FName InMorphTargetName)
```

AST · строки 231–259

```
233 Если (InMorphTargetName.IsNone())
235   Возвращает false
238 Объявляет — const FName AttributeName = CreateMorphTargetAttributeName(InMorphTargetName);
239 Если (!ensure(AttributeName.IsValid()))
241   Возвращает false
245 Если (!MeshDescription.VertexAttributes().HasAttribute(AttributeName))
247   Возвращает false
250 Вызывает MeshDescription.VertexAttributes().UnregisterAttribute(AttributeName)
253 Если (MeshDescription.VertexInstanceAttributes().HasAttribute(AttributeName))
255   Вызывает MeshDescription.VertexInstanceAttributes().UnregisterAttribute(AttributeName)
258 Возвращает true
```

<a id="sym-1553853"></a>

## FSkeletalMeshAttributes::GetVertexMorphPositionDelta

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 262 · function

```
TVertexAttributesRef<FVector3f> FSkeletalMeshAttributes::GetVertexMorphPositionDelta(const FName InMorphTargetName)
```

AST · строки 262–265

```
264 Возвращает MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553854"></a>

## FSkeletalMeshAttributes::GetVertexInstanceMorphNormalDelta

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 268 · function

```
TVertexInstanceAttributesRef<FVector3f> FSkeletalMeshAttributes::GetVertexInstanceMorphNormalDelta(const FName InMorphTargetName)
```

AST · строки 268–271

```
270 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553855"></a>

## FSkeletalMeshAttributes::Bones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 274 · function

```
FSkeletalMeshAttributes::FBoneArray & FSkeletalMeshAttributes::Bones()
```

Границы Ctags · строки 274–277

```
276 Возвращает static_cast<TMeshElementContainer<FBoneID>&>(BoneElements->Get())
```

<a id="sym-1553856"></a>

## FSkeletalMeshAttributes::BoneAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 279 · function

```
TAttributesSet<FBoneID> & FSkeletalMeshAttributes::BoneAttributes()
```

Границы Ctags · строки 279–282

```
281 Возвращает Bones().GetAttributes()
```

<a id="sym-1553857"></a>

## FSkeletalMeshAttributes::ReserveNewBones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 284 · function

```
void FSkeletalMeshAttributes::ReserveNewBones(const int InNumBones)
```

AST · строки 284–287

```
286 Вызывает BoneElements->Get().Reserve(InNumBones)
```

<a id="sym-1553858"></a>

## FSkeletalMeshAttributes::CreateBone

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 289 · function

```
FBoneID FSkeletalMeshAttributes::CreateBone()
```

AST · строки 289–292

```
291 Возвращает BoneElements->Get().Add()
```

<a id="sym-1553859"></a>

## FSkeletalMeshAttributes::CreateBone

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 294 · function

```
void FSkeletalMeshAttributes::CreateBone(const FBoneID BoneID)
```

AST · строки 294–297

```
296 Вызывает BoneElements->Get().Insert(BoneID)
```

<a id="sym-1553860"></a>

## FSkeletalMeshAttributes::DeleteBone

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 299 · function

```
void FSkeletalMeshAttributes::DeleteBone(const FBoneID BoneID)
```

AST · строки 299–302

```
301 Вызывает BoneElements->Get().Remove(BoneID)
```

<a id="sym-1553861"></a>

## FSkeletalMeshAttributes::GetBoneNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 304 · function

```
FSkeletalMeshAttributes::FBoneNameAttributesRef FSkeletalMeshAttributes::GetBoneNames()
```

AST · строки 304–307

```
306 Возвращает BoneAttributes().GetAttributesRef<FName>(MeshAttribute::Bone::Name)
```

<a id="sym-1553862"></a>

## FSkeletalMeshAttributes::GetBoneParentIndices

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 309 · function

```
FSkeletalMeshAttributes::FBoneParentIndexAttributesRef FSkeletalMeshAttributes::GetBoneParentIndices()
```

AST · строки 309–312

```
311 Возвращает BoneAttributes().GetAttributesRef<int32>(MeshAttribute::Bone::ParentIndex)
```

<a id="sym-1553863"></a>

## FSkeletalMeshAttributes::GetBonePoses

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 314 · function

```
FSkeletalMeshAttributes::FBonePoseAttributesRef FSkeletalMeshAttributes::GetBonePoses()
```

AST · строки 314–317

```
316 Возвращает BoneAttributes().GetAttributesRef<FTransform>(MeshAttribute::Bone::Pose)
```

<a id="sym-1553864"></a>

## FSkeletalMeshAttributes::GetBoneColors

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 319 · function

```
FSkeletalMeshAttributes::FBoneColorAttributesRef FSkeletalMeshAttributes::GetBoneColors()
```

AST · строки 319–322

```
321 Возвращает BoneAttributes().GetAttributesRef<FVector4f>(MeshAttribute::Bone::Color)
```

<a id="sym-1553865"></a>

## FSkeletalMeshAttributes::RegisterSourceGeometryPartsAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 324 · function

```
void FSkeletalMeshAttributes::RegisterSourceGeometryPartsAttributes()
```

AST · строки 324–333

```
326 Если (MeshDescription.GetElements().Contains(SourceGeometryPartElementName) == false)
328   Записывает в SourceGeometryPartElementsShared значение SourceGeometryPartElements = MeshDescription.GetElements().Emplace(SourceGeometryPartElementName).Get()
331 Вызывает SourceGeometryPartAttributes().RegisterAttribute<FName>(MeshAttribute::SourceGeometryPart::Name, 1, NAME_None, EMeshAttributeFlags::Mandatory)
332 Вызывает SourceGeometryPartAttributes().RegisterAttribute<int32[2]>(MeshAttribute::SourceGeometryPart::VertexOffsetAndCount, 1, {0}, EMeshAttributeFlags::Mandatory)
```

<a id="sym-1553866"></a>

## FSkeletalMeshAttributes::SourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 335 · function

```
FSkeletalMeshAttributesShared::FSourceGeometryPartArray & FSkeletalMeshAttributes::SourceGeometryParts()
```

Границы Ctags · строки 335–343

```
337 Если (!ensure(HasSourceGeometryParts()))
339   Объявляет — static FSourceGeometryPartArray Empty;
340   Возвращает Empty
342 Возвращает static_cast<FSourceGeometryPartArray&>(SourceGeometryPartElements->Get())
```

<a id="sym-1553867"></a>

## FSkeletalMeshAttributes::SourceGeometryPartAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 345 · function

```
TAttributesSet<FSourceGeometryPartID> & FSkeletalMeshAttributes::SourceGeometryPartAttributes()
```

Границы Ctags · строки 345–353

```
347 Если (!ensure(HasSourceGeometryParts()))
349   Объявляет — static TAttributesSet<FSourceGeometryPartID> Empty;
350   Возвращает Empty
352 Возвращает SourceGeometryParts().GetAttributes()
```

<a id="sym-1553868"></a>

## FSkeletalMeshAttributes::CreateSourceGeometryPart

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 355 · function

```
FSourceGeometryPartID FSkeletalMeshAttributes::CreateSourceGeometryPart()
```

AST · строки 355–363

```
357 Если (!ensure(HasSourceGeometryParts()))
359   Возвращает {}
362 Возвращает SourceGeometryParts().Add()
```

<a id="sym-1553869"></a>

## FSkeletalMeshAttributes::DeleteSourceGeometryPart

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 365 · function

```
void FSkeletalMeshAttributes::DeleteSourceGeometryPart(FSourceGeometryPartID InSourceGeometryPartID)
```

AST · строки 365–371

```
367 Если (ensure(HasSourceGeometryParts()))
369   Возвращает SourceGeometryParts().Remove(InSourceGeometryPartID)
```

<a id="sym-1553870"></a>

## FSkeletalMeshAttributes::GetSourceGeometryPartNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 373 · function

```
FSkeletalMeshAttributesShared::FSourceGeometryPartNameRef FSkeletalMeshAttributes::GetSourceGeometryPartNames()
```

AST · строки 373–380

```
375 Если (!ensure(HasSourceGeometryParts()))
377   Возвращает FSourceGeometryPartNameRef{}
379 Возвращает SourceGeometryPartAttributes().GetAttributesRef<FName>(MeshAttribute::SourceGeometryPart::Name)
```

<a id="sym-1553871"></a>

## FSkeletalMeshAttributes::GetSourceGeometryPartVertexOffsetAndCounts

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 382 · function

```
FSkeletalMeshAttributesShared::FSourceGeometryPartVertexOffsetAndCountRef FSkeletalMeshAttributes::GetSourceGeometryPartVertexOffsetAndCounts()
```

AST · строки 382–389

```
384 Если (!ensure(HasSourceGeometryParts()))
386   Возвращает FSourceGeometryPartVertexOffsetAndCountRef{}
388 Возвращает SourceGeometryPartAttributes().GetAttributesRef<TArrayView<int32>>(MeshAttribute::SourceGeometryPart::VertexOffsetAndCount)
```

<a id="sym-1553872"></a>

## FSkeletalMeshAttributesShared::FSkeletalMeshAttributesShared

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 396 · function

```
FSkeletalMeshAttributesShared::FSkeletalMeshAttributesShared(const FMeshDescription & InMeshDescription)
```

AST · строки 396–407

```
396 Инициализирует — : MeshDescriptionShared(InMeshDescription)
399 Если (MeshDescriptionShared.GetElements().Contains(BonesElementName))
401   Записывает в BoneElementsShared значение MeshDescriptionShared.GetElements()[BonesElementName].Get()
403 Если (MeshDescriptionShared.GetElements().Contains(SourceGeometryPartElementName))
405   Записывает в SourceGeometryPartElementsShared значение MeshDescriptionShared.GetElements()[SourceGeometryPartElementName].Get()
```

<a id="sym-1553873"></a>

## FSkeletalMeshAttributesShared::GetVertexSkinWeights

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 409 · function

```
FSkinWeightsVertexAttributesConstRef FSkeletalMeshAttributesShared::GetVertexSkinWeights(const FName InProfileName) const
```

AST · строки 409–412

```
411 Возвращает MeshDescriptionShared.VertexAttributes().GetAttributesRef<TArrayAttribute<int32>>(CreateSkinWeightAttributeName(InProfileName))
```

<a id="sym-1553874"></a>

## FSkeletalMeshAttributesShared::GetVertexSkinWeightsFromAttributeName

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 414 · function

```
FSkinWeightsVertexAttributesConstRef FSkeletalMeshAttributesShared::GetVertexSkinWeightsFromAttributeName(const FName InAttributeName) const
```

AST · строки 414–422

```
416 Если (IsSkinWeightAttribute(InAttributeName))
418   Возвращает MeshDescriptionShared.VertexAttributes().GetAttributesRef<TArrayAttribute<int32>>(InAttributeName)
421 Возвращает {}
```

<a id="sym-1553875"></a>

## FSkeletalMeshAttributesShared::GetSkinWeightProfileNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 424 · function

```
TArray<FName> FSkeletalMeshAttributesShared::GetSkinWeightProfileNames(const bool bInUserDefinedOnly) const
```

AST · строки 424–451

```
426 Объявляет — TArray<FName> AllAttributeNames;
427 Вызывает MeshDescriptionShared.VertexAttributes().GetAttributeNames(AllAttributeNames)
429 Объявляет — TArray<FName> SkinWeightProfileNames;
430 Объявляет — bool bHasDefault = false;
432 Перебор — for (const FName AttributeName: AllAttributeNames)
434   Если (AttributeName == MeshAttribute::Vertex::SkinWeights)
436     Записывает в bHasDefault значение true
438   Иначе
438     Если (IsSkinWeightAttribute(AttributeName))
440       Вызывает SkinWeightProfileNames.Add(GetProfileNameFromAttribute(AttributeName))
444 Вызывает SkinWeightProfileNames.Sort([](const FName A, const FName B) -> bool { return A.FastLess(B); })
445 Если (bHasDefault && !bInUserDefinedOnly)
447   Вызывает SkinWeightProfileNames.Insert(DefaultSkinWeightProfileName, 0)
450 Возвращает SkinWeightProfileNames
```

<a id="sym-1553876"></a>

## FSkeletalMeshAttributesShared::GetSkinWeightProfileNames::__anon0e7132510102

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 444 · function

```
bool FSkeletalMeshAttributesShared::GetSkinWeightProfileNames::__anon0e7132510102(const FName A, const FName B)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — []
444 Возвращает A.FastLess(B)
```

<a id="sym-1553877"></a>

## FSkeletalMeshAttributesShared::IsValidSkinWeightProfileName

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 453 · function

```
bool FSkeletalMeshAttributesShared::IsValidSkinWeightProfileName(const FName InProfileName)
```

AST · строки 453–456

```
455 Возвращает !InProfileName.IsNone() && !InProfileName.IsEqual(DefaultSkinWeightProfileName, ENameCase::IgnoreCase)
```

<a id="sym-1553878"></a>

## FSkeletalMeshAttributesShared::IsSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 458 · function

```
bool FSkeletalMeshAttributesShared::IsSkinWeightAttribute(const FName InAttributeName)
```

AST · строки 458–462

```
460 Возвращает InAttributeName == MeshAttribute::Vertex::SkinWeights || InAttributeName.ToString().StartsWith(SkinWeightAttributeNamePrefix())
```

<a id="sym-1553879"></a>

## FSkeletalMeshAttributesShared::GetProfileNameFromAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 464 · function

```
FName FSkeletalMeshAttributesShared::GetProfileNameFromAttribute(const FName InAttributeName)
```

AST · строки 464–480

```
466 Если (InAttributeName == MeshAttribute::Vertex::SkinWeights)
468   Возвращает DefaultSkinWeightProfileName
471 Объявляет — const FString Prefix = SkinWeightAttributeNamePrefix();
472 Если (InAttributeName.ToString().StartsWith(Prefix))
474   Возвращает FName(InAttributeName.ToString().Mid(Prefix.Len()))
476 Иначе
478   Возвращает NAME_None
```

<a id="sym-1553880"></a>

## FSkeletalMeshAttributesShared::CreateSkinWeightAttributeName

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 482 · function

```
FName FSkeletalMeshAttributesShared::CreateSkinWeightAttributeName(const FName InProfileName)
```

AST · строки 482–491

```
485 Если (InProfileName.IsNone() || InProfileName.IsEqual(FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName, ENameCase::IgnoreCase))
487   Возвращает MeshAttribute::Vertex::SkinWeights
490 Возвращает FName(SkinWeightAttributeNamePrefix() + InProfileName.ToString())
```

<a id="sym-1553881"></a>

## FSkeletalMeshAttributesShared::CreateMorphTargetAttributeName

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 493 · function

```
FName FSkeletalMeshAttributesShared::CreateMorphTargetAttributeName(const FName InMorphTargetName)
```

AST · строки 493–501

```
495 Если (ensure(!InMorphTargetName.IsNone()))
497   Возвращает FName(MorphTargetAttributeNamePrefix + InMorphTargetName.ToString())
500 Возвращает NAME_None
```

<a id="sym-1553882"></a>

## FSkeletalMeshAttributesShared::GetMorphTargetNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 504 · function

```
TArray<FName> FSkeletalMeshAttributesShared::GetMorphTargetNames() const
```

AST · строки 504–518

```
506 Объявляет — TArray<FName> AllAttributeNames;
507 Вызывает MeshDescriptionShared.VertexAttributes().GetAttributeNames(AllAttributeNames)
509 Объявляет — TArray<FName> AllMorphTargetNames;
510 Перебор — for (const FName AttributeName: AllAttributeNames)
512   Если (IsMorphTargetAttribute(AttributeName))
514     Вызывает AllMorphTargetNames.Add(GetMorphTargetNameFromAttribute(AttributeName))
517 Возвращает AllMorphTargetNames
```

<a id="sym-1553883"></a>

## FSkeletalMeshAttributesShared::IsMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 520 · function

```
bool FSkeletalMeshAttributesShared::IsMorphTargetAttribute(const FName InAttributeName)
```

AST · строки 520–523

```
522 Возвращает InAttributeName.ToString().StartsWith(MorphTargetAttributeNamePrefix)
```

<a id="sym-1553884"></a>

## FSkeletalMeshAttributesShared::GetMorphTargetNameFromAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 525 · function

```
FName FSkeletalMeshAttributesShared::GetMorphTargetNameFromAttribute(const FName InAttributeName)
```

AST · строки 525–532

```
527 Если (ensure(IsMorphTargetAttribute(InAttributeName)))
529   Возвращает FName(InAttributeName.ToString().Mid(MorphTargetAttributeNamePrefix.Len()))
531 Возвращает NAME_None
```

<a id="sym-1553885"></a>

## FSkeletalMeshAttributesShared::GetVertexMorphPositionDelta

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 534 · function

```
TVertexAttributesConstRef<FVector3f> FSkeletalMeshAttributesShared::GetVertexMorphPositionDelta(const FName InMorphTargetName) const
```

AST · строки 534–537

```
536 Возвращает MeshDescriptionShared.VertexAttributes().GetAttributesRef<FVector3f>(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553886"></a>

## FSkeletalMeshAttributesShared::GetVertexInstanceMorphNormalDelta

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 539 · function

```
TVertexInstanceAttributesConstRef<FVector3f> FSkeletalMeshAttributesShared::GetVertexInstanceMorphNormalDelta(const FName InMorphTargetName) const
```

AST · строки 539–542

```
541 Возвращает MeshDescriptionShared.VertexInstanceAttributes().GetAttributesRef<FVector3f>(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553887"></a>

## FSkeletalMeshAttributesShared::HasMorphTargetPositionsAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 544 · function

```
bool FSkeletalMeshAttributesShared::HasMorphTargetPositionsAttribute(const FName InMorphTargetName) const
```

AST · строки 544–547

```
546 Возвращает MeshDescriptionShared.VertexAttributes().HasAttribute(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553888"></a>

## FSkeletalMeshAttributesShared::HasMorphTargetNormalsAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 549 · function

```
bool FSkeletalMeshAttributesShared::HasMorphTargetNormalsAttribute(const FName InMorphTargetName) const
```

AST · строки 549–552

```
551 Возвращает MeshDescriptionShared.VertexInstanceAttributes().HasAttribute(CreateMorphTargetAttributeName(InMorphTargetName))
```

<a id="sym-1553889"></a>

## FSkeletalMeshAttributesShared::HasBoneColorAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 555 · function

```
bool FSkeletalMeshAttributesShared::HasBoneColorAttribute() const
```

AST · строки 555–558

```
557 Возвращает BoneAttributes().HasAttribute(MeshAttribute::Bone::Color)
```

<a id="sym-1553890"></a>

## FSkeletalMeshAttributesShared::HasBoneNameAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 560 · function

```
bool FSkeletalMeshAttributesShared::HasBoneNameAttribute() const
```

AST · строки 560–563

```
562 Возвращает BoneAttributes().HasAttribute(MeshAttribute::Bone::Name)
```

<a id="sym-1553891"></a>

## FSkeletalMeshAttributesShared::HasBonePoseAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 565 · function

```
bool FSkeletalMeshAttributesShared::HasBonePoseAttribute() const
```

AST · строки 565–568

```
567 Возвращает BoneAttributes().HasAttribute(MeshAttribute::Bone::Pose)
```

<a id="sym-1553892"></a>

## FSkeletalMeshAttributesShared::HasBoneParentIndexAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 570 · function

```
bool FSkeletalMeshAttributesShared::HasBoneParentIndexAttribute() const
```

AST · строки 570–573

```
572 Возвращает BoneAttributes().HasAttribute(MeshAttribute::Bone::ParentIndex)
```

<a id="sym-1553893"></a>

## FSkeletalMeshAttributesShared::Bones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 575 · function

```
const FSkeletalMeshAttributesShared::FBoneArray & FSkeletalMeshAttributesShared::Bones() const
```

Границы Ctags · строки 575–578

```
577 Возвращает static_cast<const TMeshElementContainer<FBoneID>&>(BoneElementsShared->Get())
```

<a id="sym-1553894"></a>

## FSkeletalMeshAttributesShared::BoneAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 580 · function

```
const TAttributesSet<FBoneID> & FSkeletalMeshAttributesShared::BoneAttributes() const
```

Границы Ctags · строки 580–583

```
582 Возвращает Bones().GetAttributes()
```

<a id="sym-1553895"></a>

## FSkeletalMeshAttributesShared::GetNumBones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 585 · function

```
int32 FSkeletalMeshAttributesShared::GetNumBones() const
```

AST · строки 585–588

```
587 Возвращает HasBones() ? BoneElementsShared->Get().Num() : 0
```

<a id="sym-1553896"></a>

## FSkeletalMeshAttributesShared::IsBoneValid

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 590 · function

```
bool FSkeletalMeshAttributesShared::IsBoneValid(const FBoneID BoneID) const
```

AST · строки 590–593

```
592 Возвращает BoneElementsShared->Get().IsValid(BoneID.GetValue())
```

<a id="sym-1553897"></a>

## FSkeletalMeshAttributesShared::GetBoneNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 595 · function

```
FSkeletalMeshAttributesShared::FBoneNameAttributesConstRef FSkeletalMeshAttributesShared::GetBoneNames() const
```

AST · строки 595–598

```
597 Возвращает BoneAttributes().GetAttributesRef<FName>(MeshAttribute::Bone::Name)
```

<a id="sym-1553898"></a>

## FSkeletalMeshAttributesShared::GetBoneParentIndices

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 600 · function

```
FSkeletalMeshAttributesShared::FBoneParentIndexAttributesConstRef FSkeletalMeshAttributesShared::GetBoneParentIndices() const
```

AST · строки 600–603

```
602 Возвращает BoneAttributes().GetAttributesRef<int32>(MeshAttribute::Bone::ParentIndex)
```

<a id="sym-1553899"></a>

## FSkeletalMeshAttributesShared::GetBonePoses

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 605 · function

```
FSkeletalMeshAttributesShared::FBonePoseAttributesConstRef FSkeletalMeshAttributesShared::GetBonePoses() const
```

AST · строки 605–608

```
607 Возвращает BoneAttributes().GetAttributesRef<FTransform>(MeshAttribute::Bone::Pose)
```

<a id="sym-1553900"></a>

## FSkeletalMeshAttributesShared::GetBoneColors

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 610 · function

```
FSkeletalMeshAttributesShared::FBoneColorAttributesConstRef FSkeletalMeshAttributesShared::GetBoneColors() const
```

AST · строки 610–613

```
612 Возвращает BoneAttributes().GetAttributesRef<FVector4f>(MeshAttribute::Bone::Color)
```

<a id="sym-1553901"></a>

## FSkeletalMeshAttributesShared::SourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 615 · function

```
const FSkeletalMeshAttributesShared::FSourceGeometryPartArray & FSkeletalMeshAttributesShared::SourceGeometryParts() const
```

Границы Ctags · строки 615–623

```
617 Если (!ensure(HasSourceGeometryParts()))
619   Объявляет — static FSourceGeometryPartArray Empty;
620   Возвращает Empty
622 Возвращает static_cast<const FSourceGeometryPartArray&>(SourceGeometryPartElementsShared->Get())
```

<a id="sym-1553902"></a>

## FSkeletalMeshAttributesShared::SourceGeometryPartAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 625 · function

```
const TAttributesSet<FSourceGeometryPartID> & FSkeletalMeshAttributesShared::SourceGeometryPartAttributes() const
```

Границы Ctags · строки 625–633

```
627 Если (!ensure(HasSourceGeometryParts()))
629   Объявляет — static TAttributesSet<FSourceGeometryPartID> Empty;
630   Возвращает Empty
632 Возвращает SourceGeometryParts().GetAttributes()
```

<a id="sym-1553903"></a>

## FSkeletalMeshAttributesShared::GetNumSourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 635 · function

```
int32 FSkeletalMeshAttributesShared::GetNumSourceGeometryParts() const
```

AST · строки 635–638

```
637 Возвращает HasSourceGeometryParts() ? SourceGeometryPartElementsShared->Get().Num() : 0
```

<a id="sym-1553904"></a>

## FSkeletalMeshAttributesShared::IsSourceGeometryPartValid

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 640 · function

```
bool FSkeletalMeshAttributesShared::IsSourceGeometryPartValid(const FSourceGeometryPartID InSourceGeometryPartID) const
```

AST · строки 640–647

```
642 Если (!ensure(HasSourceGeometryParts()))
644   Возвращает false
646 Возвращает SourceGeometryParts().IsValid(InSourceGeometryPartID)
```

<a id="sym-1553905"></a>

## FSkeletalMeshAttributesShared::GetSourceGeometryPartNames

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 649 · function

```
FSkeletalMeshAttributesShared::FSourceGeometryPartNameConstRef FSkeletalMeshAttributesShared::GetSourceGeometryPartNames() const
```

AST · строки 649–656

```
651 Если (!ensure(HasSourceGeometryParts()))
653   Возвращает FSourceGeometryPartNameConstRef{}
655 Возвращает SourceGeometryPartAttributes().GetAttributesRef<FName>(MeshAttribute::SourceGeometryPart::Name)
```

<a id="sym-1553906"></a>

## FSkeletalMeshAttributesShared::GetSourceGeometryPartVertexOffsetAndCounts

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshAttributes.cpp, строка 658 · function

```
FSkeletalMeshAttributesShared::FSourceGeometryPartVertexOffsetAndCountConstRef FSkeletalMeshAttributesShared::GetSourceGeometryPartVertexOffsetAndCounts() const
```

AST · строки 658–665

```
660 Если (!ensure(HasSourceGeometryParts()))
662   Возвращает FSourceGeometryPartVertexOffsetAndCountConstRef{}
664 Возвращает SourceGeometryPartAttributes().GetAttributesRef<TArrayView<int32>>(MeshAttribute::SourceGeometryPart::VertexOffsetAndCount)
```

<a id="sym-1553907"></a>

## USkeletalMeshDescription::RegisterAttributes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshDescription.cpp, строка 7 · function

```
void USkeletalMeshDescription::RegisterAttributes()
```

AST · строки 7–11

```
9 Записывает в RequiredAttributes значение MakeUnique<FSkeletalMeshAttributes>(GetMeshDescription())
10 Вызывает RequiredAttributes->Register()
```

<a id="sym-1553908"></a>

## FSkeletalMeshDescriptionModule::FSkeletalMeshDescriptionModule

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshDescriptionModule.cpp, строка 10 · function

```
FSkeletalMeshDescriptionModule::FSkeletalMeshDescriptionModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1553909"></a>

## FSkeletalMeshDescriptionModule::StartupModule

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshDescriptionModule.cpp, строка 14 · function

```
void FSkeletalMeshDescriptionModule::StartupModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-1553910"></a>

## FSkeletalMeshDescriptionModule::ShutdownModule

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshDescriptionModule.cpp, строка 19 · function

```
void FSkeletalMeshDescriptionModule::ShutdownModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-1553911"></a>

## IMPLEMENT_MODULE

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshDescriptionModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FSkeletalMeshDescriptionModule,SkeletalMeshDescription)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1553912"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshOperations)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1553913"></a>

## UE::Private::FCreateAndCopyAttributeValues::FCreateAndCopyAttributeValues

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 23 · function

```
UE::Private::FCreateAndCopyAttributeValues::FCreateAndCopyAttributeValues(const FMeshDescription & InSourceMesh,FMeshDescription & InTargetMesh,TArray<FName> & InTargetCustomAttributeNames,int32 InTargetVertexIndexOffset)
```

AST · строки 23–32

```
28 Инициализирует — : SourceMesh(InSourceMesh) , TargetMesh(InTargetMesh) , TargetCustomAttributeNames(InTargetCustomAttributeNames) , TargetVertexIndexOffset(InTargetVertexIndexOffset)
32 Пустое тело функции.
```

<a id="sym-1553914"></a>

## UE::Private::FCreateAndCopyAttributeValues::operator ()

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 34 · function

```
void UE::Private::FCreateAndCopyAttributeValues::operator ()(const FName InAttributeName,TVertexAttributesConstRef<T> InSrcAttribute)
```

AST · строки 34–55

```
37 Если (FSkeletalMeshAttributes::IsReservedAttributeName(InAttributeName))
39   Завершает вызов без значения
41 Объявляет — TAttributesSet<FVertexID>& VertexAttributes = TargetMesh.VertexAttributes();
42 Объявляет — const bool bAppend = TargetCustomAttributeNames.Contains(InAttributeName);
43 Если (!bAppend)
45   Вызывает VertexAttributes.RegisterAttribute<T>(InAttributeName, InSrcAttribute.GetNumChannels(), InSrcAttribute.GetDefaultValue(), InSrcAttribute.GetFlags())
46   Вызывает TargetCustomAttributeNames.Add(InAttributeName)
49 Объявляет — TVertexAttributesRef<T> TargetVertexAttributes = VertexAttributes.GetAttributesRef<T>(InAttributeName);
50 Перебор — for (const FVertexID SourceVertexID : SourceMesh.Vertices().GetElementIDs())
52   Объявляет — const FVertexID TargetVertexID = FVertexID(TargetVertexIndexOffset + SourceVertexID.GetValue());
53   Вызывает TargetVertexAttributes.Set(TargetVertexID, InSrcAttribute.Get(SourceVertexID))
```

<a id="sym-1553915"></a>

## UE::Private::FCreateAndCopyAttributeValues::operator ()

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 58 · function

```
void UE::Private::FCreateAndCopyAttributeValues::operator ()(const FName,TVertexAttributesConstRef<TArrayAttribute<T>>)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1553916"></a>

## UE::Private::FCreateAndCopyAttributeValues::operator ()

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 59 · function

```
void UE::Private::FCreateAndCopyAttributeValues::operator ()(const FName,TVertexAttributesConstRef<TArrayView<T>>)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1553917"></a>

## FSkeletalMeshOperations::AppendSkinWeight

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 71 · function

```
void FSkeletalMeshOperations::AppendSkinWeight(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,FSkeletalMeshAppendSettings & AppendSettings)
```

AST · строки 71–117

```
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FSkeletalMeshOperations::AppendSkinWeight")
74 Объявляет — FSkeletalMeshConstAttributes SourceSkeletalMeshAttributes(SourceMesh);
76 Объявляет — FSkeletalMeshAttributes TargetSkeletalMeshAttributes(TargetMesh);
77 Объявляет — constexpr bool bKeepExistingAttribute = true;
78 Вызывает TargetSkeletalMeshAttributes.Register(bKeepExistingAttribute)
80 Объявляет — FSkinWeightsVertexAttributesConstRef SourceVertexSkinWeights = SourceSkeletalMeshAttributes.GetVertexSkinWeights();
81 Объявляет — FSkinWeightsVertexAttributesRef TargetVertexSkinWeights = TargetSkeletalMeshAttributes.GetVertexSkinWeights();
83 Вызывает TargetMesh.SuspendVertexIndexing()
86 Если (AppendSettings.bAppendVertexAttributes)
88   Объявляет — TArray<FName> TargetCustomAttributeNames;
89   Вызывает TargetMesh.VertexAttributes().GetAttributeNames(TargetCustomAttributeNames)
91   Вызывает SourceMesh.VertexAttributes().ForEachByType<float>(UE::Private::FCreateAndCopyAttributeValues<float>(SourceMesh, TargetMesh, TargetCustomAttributeNames, AppendSettings.SourceVertexIDOffset))
92   Вызывает SourceMesh.VertexAttributes().ForEachByType<FVector2f>(UE::Private::FCreateAndCopyAttributeValues<FVector2f>(SourceMesh, TargetMesh, TargetCustomAttributeNames, AppendSettings.SourceVertexIDOffset))
93   Вызывает SourceMesh.VertexAttributes().ForEachByType<FVector3f>(UE::Private::FCreateAndCopyAttributeValues<FVector3f>(SourceMesh, TargetMesh, TargetCustomAttributeNames, AppendSettings.SourceVertexIDOffset))
94   Вызывает SourceMesh.VertexAttributes().ForEachByType<FVector4f>(UE::Private::FCreateAndCopyAttributeValues<FVector4f>(SourceMesh, TargetMesh, TargetCustomAttributeNames, AppendSettings.SourceVertexIDOffset))
97 Перебор — for (const FVertexID SourceVertexID : SourceMesh.Vertices().GetElementIDs())
99   Объявляет — const FVertexID TargetVertexID = FVertexID(AppendSettings.SourceVertexIDOffset + SourceVertexID.GetValue());
100   Объявляет — FVertexBoneWeightsConst SourceBoneWeights = SourceVertexSkinWeights.Get(SourceVertexID);
101   Объявляет — TArray<UE::AnimationCore::FBoneWeight> TargetBoneWeights;
102   Объявляет — const int32 InfluenceCount = SourceBoneWeights.Num();
103   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
105     Объявляет — const FBoneIndexType SourceBoneIndex = SourceBoneWeights[InfluenceIndex].GetBoneIndex();
106     Если (AppendSettings.SourceRemapBoneIndex.IsValidIndex(SourceBoneIndex))
108       Объявляет — UE::AnimationCore::FBoneWeight& TargetBoneWeight = TargetBoneWeights.AddDefaulted_GetRef();
109       Вызывает TargetBoneWeight.SetBoneIndex(AppendSettings.SourceRemapBoneIndex[SourceBoneIndex])
110       Вызывает TargetBoneWeight.SetRawWeight(SourceBoneWeights[InfluenceIndex].GetRawWeight())
113   Вызывает TargetVertexSkinWeights.Set(TargetVertexID, TargetBoneWeights)
116 Вызывает TargetMesh.ResumeVertexIndexing()
```

<a id="sym-1553918"></a>

## FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 120 · function

```
bool FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh(const FMeshDescription & InSourceMesh,FMeshDescription & InTargetMesh,const FName InSourceProfile,const FName InTargetProfile,const TMap<int32,int32> * SourceBoneIndexToTargetBoneIndexMap)
```

AST · строки 120–234

```
129 Объявляет — using namespace UE::AnimationCore;
130 Объявляет — using namespace UE::Geometry;
132 Объявляет — FSkeletalMeshConstAttributes SourceAttributes(InSourceMesh);
133 Объявляет — FSkeletalMeshAttributes TargetAttributes(InTargetMesh);
135 Объявляет — FSkinWeightsVertexAttributesConstRef SourceWeights = SourceAttributes.GetVertexSkinWeights(InSourceProfile);
136 Объявляет — FSkinWeightsVertexAttributesRef TargetWeights = TargetAttributes.GetVertexSkinWeights(InTargetProfile);
137 Объявляет — TVertexAttributesConstRef<FVector3f> TargetPositions = TargetAttributes.GetVertexPositions();
139 Если (!SourceWeights.IsValid() || !TargetWeights.IsValid())
141   Возвращает false
144 Объявляет — FMeshDescriptionTriangleMeshAdapter MeshAdapter(&InSourceMesh);
145 Объявляет — TMeshAABBTree3<FMeshDescriptionTriangleMeshAdapter> BVH(&MeshAdapter);
147 Объявляет — auto RemapBoneWeights = [SourceBoneIndexToTargetBoneIndexMap](const FVertexBoneWeightsConst& InWeights) -> FBoneWeights { TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount>> Weights; if (SourceBoneIndexToTargetBoneIndexMap) { for (FBoneWeight OriginalWeight: InWeights) { if (const int32* BoneIndexPtr = SourceBoneIndexToTargetBoneIndexMap->Find(OriginalWeight.GetBoneIndex())) { FBoneWeight NewWeight(static_cast<FBoneIndexType>(*BoneIndexPtr), OriginalWeight.GetRawWeight()); Weights.Add(NewWeight); } } if (Weights.IsEmpty()) { const FBoneWeight RootBoneWeight(0, 1.0f); Weights.Add(RootBoneWeight); } } else { for (FBoneWeight Weight: InWeights) { Weights.Add(Weight); } } return FBoneWeights::Create(Weights); };
178 Объявляет — auto InterpolateWeights = [&MeshAdapter, &SourceWeights, &RemapBoneWeights](int32 InTriangleIndex, const FVector3d& InTargetPoint) -> FBoneWeights { const FDistPoint3Triangle3d Query = TMeshQueries<FMeshDescriptionTriangleMeshAdapter>::TriangleDistance(MeshAdapter, InTriangleIndex, InTargetPoint); const FIndex3i TriangleVertexes = MeshAdapter.GetTriangle(InTriangleIndex); const FVector3f BaryCoords(VectorUtil::BarycentricCoords(Query.ClosestTrianglePoint, MeshAdapter.GetVertex(TriangleVertexes.A), MeshAdapter.GetVertex(TriangleVertexes.B), MeshAdapter.GetVertex(TriangleVertexes.C))); const FBoneWeights WeightsA = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.A)); const FBoneWeights WeightsB = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.B)); const FBoneWeights WeightsC = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.C)); FBoneWeights BoneWeights = FBoneWeights::Blend(WeightsA, WeightsB, WeightsC, BaryCoords.X, BaryCoords.Y, BaryCoords.Z); // Blending can leave us with zero weights. Let's strip them out here. BoneWeights.Renormalize(); return BoneWeights; };
195 Объявляет — TArray<FBoneWeights> TargetBoneWeights;
196 Вызывает TargetBoneWeights.SetNum(InTargetMesh.Vertices().GetArraySize())
198 Вызывает ParallelFor(InTargetMesh.Vertices().GetArraySize(), [&BVH, &InTargetMesh, &TargetPositions, &TargetBoneWeights, &InterpolateWeights](int32 InVertexIndex) { const FVertexID VertexID(InVertexIndex); if (!InTargetMesh.Vertices().IsValid(VertexID)) { return; } const FVector3d TargetPoint(TargetPositions.Get(VertexID)); const IMeshSpatial::FQueryOptions Options; double NearestDistanceSquared; const int32 NearestTriangleIndex = BVH.FindNearestTriangle(TargetPoint, NearestDistanceSquared, Options); if (!ensure(NearestTriangleIndex != IndexConstants::InvalidID)) { return; } TargetBoneWeights[InVertexIndex] = InterpolateWeights(NearestTriangleIndex, TargetPoint); })
221 Перебор — for (FVertexID TargetVertexID: InTargetMesh.Vertices().GetElementIDs())
223   Объявляет — FBoneWeights& BoneWeights = TargetBoneWeights[TargetVertexID];
224   Если (BoneWeights.Num() == 0)
227     Вызывает BoneWeights.SetBoneWeight(FBoneIndexType{0}, 1.0)
230   Вызывает TargetWeights.Set(TargetVertexID, BoneWeights)
233 Возвращает true
```

<a id="sym-1553919"></a>

## FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0102

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 148 · function

```
FBoneWeights FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0102(const FVertexBoneWeightsConst& InWeights)
```

Лямбда AST · строки 148–176

```
147 Захват лямбды — [SourceBoneIndexToTargetBoneIndexMap]
149 Объявляет — TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount>> Weights;
151 Если (SourceBoneIndexToTargetBoneIndexMap)
153   Перебор — for (FBoneWeight OriginalWeight: InWeights)
155     Если (const int32* BoneIndexPtr = SourceBoneIndexToTargetBoneIndexMap->Find(OriginalWeight.GetBoneIndex()))
157       Объявляет — FBoneWeight NewWeight(static_cast<FBoneIndexType>(*BoneIndexPtr), OriginalWeight.GetRawWeight());
158       Вызывает Weights.Add(NewWeight)
162   Если (Weights.IsEmpty())
164     Объявляет — const FBoneWeight RootBoneWeight(0, 1.0f);
165     Вызывает Weights.Add(RootBoneWeight)
168 Иначе
170   Перебор — for (FBoneWeight Weight: InWeights)
172     Вызывает Weights.Add(Weight)
175 Возвращает FBoneWeights::Create(Weights)
```

<a id="sym-1553920"></a>

## FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0202

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 179 · function

```
FBoneWeights FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0202(int32 InTriangleIndex, const FVector3d& InTargetPoint)
```

Лямбда AST · строки 179–193

```
178 Захват лямбды — [&MeshAdapter, &SourceWeights, &RemapBoneWeights]
180 Объявляет — const FDistPoint3Triangle3d Query = TMeshQueries<FMeshDescriptionTriangleMeshAdapter>::TriangleDistance(MeshAdapter, InTriangleIndex, InTargetPoint);
182 Объявляет — const FIndex3i TriangleVertexes = MeshAdapter.GetTriangle(InTriangleIndex);
183 Объявляет — const FVector3f BaryCoords(VectorUtil::BarycentricCoords(Query.ClosestTrianglePoint, MeshAdapter.GetVertex(TriangleVertexes.A), MeshAdapter.GetVertex(TriangleVertexes.B), MeshAdapter.GetVertex(TriangleVertexes.C)));
184 Объявляет — const FBoneWeights WeightsA = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.A));
185 Объявляет — const FBoneWeights WeightsB = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.B));
186 Объявляет — const FBoneWeights WeightsC = RemapBoneWeights(SourceWeights.Get(TriangleVertexes.C));
188 Объявляет — FBoneWeights BoneWeights = FBoneWeights::Blend(WeightsA, WeightsB, WeightsC, BaryCoords.X, BaryCoords.Y, BaryCoords.Z);
191 Вызывает BoneWeights.Renormalize()
192 Возвращает BoneWeights
```

<a id="sym-1553921"></a>

## FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0302

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 199 · function

```
FSkeletalMeshOperations::CopySkinWeightAttributeFromMesh::__anonc1a666ce0302(int32 InVertexIndex)
```

Лямбда AST · строки 199–218

```
198 Захват лямбды — [&BVH, &InTargetMesh, &TargetPositions, &TargetBoneWeights, &InterpolateWeights]
200 Объявляет — const FVertexID VertexID(InVertexIndex);
201 Если (!InTargetMesh.Vertices().IsValid(VertexID))
203   Завершает вызов без значения
206 Объявляет — const FVector3d TargetPoint(TargetPositions.Get(VertexID));
208 Объявляет — const IMeshSpatial::FQueryOptions Options;
209 Объявляет — double NearestDistanceSquared;
210 Объявляет — const int32 NearestTriangleIndex = BVH.FindNearestTriangle(TargetPoint, NearestDistanceSquared, Options);
212 Если (!ensure(NearestTriangleIndex != IndexConstants::InvalidID))
214   Завершает вызов без значения
217 Записывает в TargetBoneWeights[InVertexIndex] значение InterpolateWeights(NearestTriangleIndex, TargetPoint)
```

<a id="sym-1553922"></a>

## FSkeletalMeshOperations::RemapBoneIndicesOnSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 236 · function

```
bool FSkeletalMeshOperations::RemapBoneIndicesOnSkinWeightAttribute(FMeshDescription & InMesh,TConstArrayView<int32> InBoneIndexMapping)
```

AST · строки 236–271

```
238 Объявляет — using namespace UE::AnimationCore;
240 Объявляет — FSkeletalMeshAttributes MeshAttributes(InMesh);
243 Объявляет — FBoneWeightsSettings Settings;
244 Вызывает Settings.SetNormalizeType(EBoneWeightNormalizeType::None)
246 Объявляет — TArray<FBoneWeight> NewBoneWeights;
247 Перебор — for (const FName AttributeName: MeshAttributes.GetSkinWeightProfileNames())
249   Объявляет — FSkinWeightsVertexAttributesRef SkinWeights(MeshAttributes.GetVertexSkinWeights(AttributeName));
251   Перебор — for (FVertexID VertexID: InMesh.Vertices().GetElementIDs())
253     Объявляет — FVertexBoneWeights OldBoneWeights = SkinWeights.Get(VertexID);
254     Вызывает NewBoneWeights.Reset(OldBoneWeights.Num())
256     Перебор — for (FBoneWeight BoneWeight: OldBoneWeights)
258       Если (!ensure(InBoneIndexMapping.IsValidIndex(BoneWeight.GetBoneIndex())))
260         Возвращает false
263       Вызывает BoneWeight.SetBoneIndex(InBoneIndexMapping[BoneWeight.GetBoneIndex()])
264       Вызывает NewBoneWeights.Add(BoneWeight)
267     Вызывает SkinWeights.Set(VertexID, FBoneWeights::Create(NewBoneWeights, Settings))
270 Возвращает true
```

<a id="sym-1553923"></a>

## UE::Impl::PoseMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 275 · function

```
void UE::Impl::PoseMesh(FMeshDescription & InOutTargetMesh,TConstArrayView<FMatrix44f> InRefToUserTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights,bool bInSkipRecomputeNormalsTangents=false)
```

AST · строки 275–500

```
283 Операция — struct FMorphInfo { TVertexAttributesRef<FVector3f> PositionDelta; TVertexInstanceAttributesRef<FVector3f> NormalDelta; float Weight = 0.0f; }
290 Объявляет — FSkeletalMeshAttributes Attributes(InOutTargetMesh);
293 Если (InOutTargetMesh.NeedsCompact())
295   Объявляет — FElementIDRemappings Remappings;
296   Вызывает InOutTargetMesh.Compact(Remappings)
298 Иначе
301   Вызывает InOutTargetMesh.BuildVertexIndexers()
304 Объявляет — TVertexAttributesRef<FVector3f> PositionAttribute = Attributes.GetVertexPositions();
305 Объявляет — TVertexInstanceAttributesRef<FVector3f> NormalAttribute = Attributes.GetVertexInstanceNormals();
306 Объявляет — TVertexInstanceAttributesRef<FVector3f> TangentAttribute = Attributes.GetVertexInstanceTangents();
307 Объявляет — TVertexInstanceAttributesRef<float> BinormalSignsAttribute = Attributes.GetVertexInstanceBinormalSigns();
311 Объявляет — TArray<FMorphInfo> MorphInfos;
312 Объявляет — bool bAllMorphNormalsValid = true;
313 Перебор — for (const TPair<FName, float>& Item: InMorphTargetWeights)
315   Объявляет — const FName MorphName{Item.Key};
316   Объявляет — const float MorphWeight{Item.Value};
317   Объявляет — TVertexAttributesRef<FVector3f> PositionDelta = Attributes.GetVertexMorphPositionDelta(MorphName);
320   Если (PositionDelta.IsValid() && !FMath::IsNearlyZero(MorphWeight))
322     Объявляет — TVertexInstanceAttributesRef<FVector3f> NormalDelta = Attributes.GetVertexInstanceMorphNormalDelta(MorphName);
323     Если (!NormalDelta.IsValid())
325       Записывает в bAllMorphNormalsValid значение false
327     Объявляет — FMorphInfo MorphInfo;
328     Записывает в MorphInfo.PositionDelta значение PositionDelta
329     Записывает в MorphInfo.NormalDelta значение NormalDelta
330     Записывает в MorphInfo.Weight значение MorphWeight
331     Вызывает MorphInfos.Add(MorphInfo)
336 Если (!MorphInfos.IsEmpty())
338   Операция — struct FMorphProcessContext { TSet<FVertexInstanceID> DirtyVertexInstances; TArray<FVertexID> Neighbors; }
343   Объявляет — TArray<FMorphProcessContext> Contexts;
344   Вызывает ParallelForWithTaskContext(Contexts, InOutTargetMesh.Vertices().Num(), [&Mesh=InOutTargetMesh, &PositionAttribute, &MorphInfos, bAllMorphNormalsValid, bInSkipRecomputeNormalsTangents](FMorphProcessContext& Context, int32 Index) { const FVertexID VertexID{Index}; FVector3f Position = PositionAttribute.Get(VertexID); bool bMoved = false; for (const FMorphInfo& MorphInfo: MorphInfos) { const FVector3f PositionDelta = MorphInfo.PositionDelta.Get(VertexID) * MorphInfo.Weight; if (!PositionDelta.IsNearlyZero()) { Position += PositionDelta; bMoved = true; } } // If we need to re-generate the normals, store which vertices got moved _and_ their neighbors, since the whole // triangle moved, which affects neighboring vertices of the moved vertex. if (bMoved) { PositionAttribute.Set(VertexID, Position); if (!bAllMorphNormalsValid && !bInSkipRecomputeNormalsTangents) { Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(VertexID)); Mesh.GetVertexAdjacentVertices(VertexID, Context.Neighbors); for (const FVertexID NeighborVertexID: Context.Neighbors) { Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(NeighborVertexID)); } } } })
380   Если (bAllMorphNormalsValid)
382     Вызывает ParallelForWithTaskContext(Contexts, InOutTargetMesh.VertexInstances().Num(), [&MorphInfos, &NormalAttribute, &TangentAttribute, &BinormalSignsAttribute, bInSkipRecomputeNormalsTangents](FMorphProcessContext& Context, int32 Index) { FVertexInstanceID VertexInstanceID{Index}; FVector3f Normal = NormalAttribute.Get(VertexInstanceID); FVector3f Tangent = TangentAttribute.Get(VertexInstanceID); FVector3f Binormal = FVector3f::CrossProduct(Normal, Tangent) * BinormalSignsAttribute.Get(VertexInstanceID); bool bMoved = false; for (const FMorphInfo& MorphInfo: MorphInfos) { const FVector3f NormalDelta = MorphInfo.NormalDelta.Get(VertexInstanceID) * MorphInfo.Weight; if (!NormalDelta.IsNearlyZero()) { Normal += NormalDelta; bMoved = true; } } if (bMoved) { if (Normal.Normalize()) { // Badly named function. This orthonormalizes X & Y using Z as the control. FVector3f::CreateOrthonormalBasis(Tangent, Binormal, Normal); NormalAttribute.Set(VertexInstanceID, Normal); TangentAttribute.Set(VertexInstanceID, Tangent); const float BinormalSign = FMatrix44f(Tangent, Binormal, Normal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f; BinormalSignsAttribute.Set(VertexInstanceID, BinormalSign); } else { if (!bInSkipRecomputeNormalsTangents) { // Something went wrong. Reconstruct the normal from the tangent and binormal. Context.DirtyVertexInstances.Add(VertexInstanceID); } } } })
426   Если (!bInSkipRecomputeNormalsTangents)
429     Объявляет — TSet<FVertexInstanceID> DirtyVertexInstances;
430     Перебор — for (const FMorphProcessContext& ProcessContext: Contexts)
432       Вызывает DirtyVertexInstances.Append(ProcessContext.DirtyVertexInstances)
435     Если (!DirtyVertexInstances.IsEmpty())
438       Перебор — for (const FVertexInstanceID VertexInstanceID: DirtyVertexInstances)
440         Вызывает NormalAttribute.Set(VertexInstanceID, FVector3f::ZeroVector)
443       Вызывает FSkeletalMeshOperations::ComputeTriangleTangentsAndNormals(InOutTargetMesh, UE_SMALL_NUMBER, nullptr)
446       Вызывает FSkeletalMeshOperations::ComputeTangentsAndNormals(InOutTargetMesh, EComputeNTBsFlags::WeightedNTBs)
449       Вызывает Attributes.UnregisterTriangleNormalAndTangentAttributes()
454 Объявляет — using namespace UE::AnimationCore;
458 Объявляет — TArray<FMatrix44f> RefToUserTransformsNormal;
459 Вызывает RefToUserTransformsNormal.Reserve(InRefToUserTransforms.Num())
460 Перебор — for (const FMatrix44f& Mat: InRefToUserTransforms)
462   Вызывает RefToUserTransformsNormal.Add(Mat.Inverse().GetTransposed())
465 Объявляет — FSkinWeightsVertexAttributesRef SkinWeightAttribute = Attributes.GetVertexSkinWeights(InSkinWeightProfile);
466 Вызывает ParallelFor(InOutTargetMesh.Vertices().Num(), [&Mesh=InOutTargetMesh, &PositionAttribute, &NormalAttribute, &TangentAttribute, &SkinWeightAttribute, &RefToUserTransforms=InRefToUserTransforms, &RefToUserTransformsNormal](int32 Index) { const FVertexID VertexID(Index); const FVertexBoneWeights BoneWeights = SkinWeightAttribute.Get(VertexID); const FVector3f Position = PositionAttribute.Get(VertexID); FVector3f SkinnedPosition = FVector3f::ZeroVector; for (const FBoneWeight BW: BoneWeights) { SkinnedPosition += RefToUserTransforms[BW.GetBoneIndex()].TransformPosition(Position) * BW.GetWeight(); } PositionAttribute.Set(VertexID, SkinnedPosition); for (const FVertexInstanceID VertexInstanceID: Mesh.GetVertexVertexInstanceIDs(VertexID)) { const FVector3f Normal = NormalAttribute.Get(VertexInstanceID); const FVector3f Tangent = TangentAttribute.Get(VertexInstanceID); FVector3f SkinnedNormal = FVector3f::ZeroVector; FVector3f SkinnedTangent = FVector3f::ZeroVector; for (const FBoneWeight BW: BoneWeights) { SkinnedNormal += RefToUserTransformsNormal[BW.GetBoneIndex()].TransformVector(Normal) * BW.GetWeight(); SkinnedTangent += RefToUserTransforms[BW.GetBoneIndex()].TransformVector(Tangent) * BW.GetWeight(); } SkinnedNormal.Normalize(); SkinnedTangent.Normalize(); NormalAttribute.Set(VertexInstanceID, SkinnedNormal); TangentAttribute.Set(VertexInstanceID, SkinnedTangent); } })
```

<a id="sym-1553924"></a>

## UE::Impl::PoseMesh::__anonc1a666ce0402

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 346 · function

```
UE::Impl::PoseMesh::__anonc1a666ce0402(FMorphProcessContext& Context, int32 Index)
```

Лямбда AST · строки 346–378

```
345 Захват лямбды — [&Mesh=InOutTargetMesh, &PositionAttribute, &MorphInfos, bAllMorphNormalsValid, bInSkipRecomputeNormalsTangents]
347 Объявляет — const FVertexID VertexID{Index};
349 Объявляет — FVector3f Position = PositionAttribute.Get(VertexID);
350 Объявляет — bool bMoved = false;
351 Перебор — for (const FMorphInfo& MorphInfo: MorphInfos)
353   Объявляет — const FVector3f PositionDelta = MorphInfo.PositionDelta.Get(VertexID) * MorphInfo.Weight;
354   Если (!PositionDelta.IsNearlyZero())
356     Обновляет Position операцией += с PositionDelta
357     Записывает в bMoved значение true
363 Если (bMoved)
365   Вызывает PositionAttribute.Set(VertexID, Position)
367   Если (!bAllMorphNormalsValid && !bInSkipRecomputeNormalsTangents)
369     Вызывает Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(VertexID))
371     Вызывает Mesh.GetVertexAdjacentVertices(VertexID, Context.Neighbors)
372     Перебор — for (const FVertexID NeighborVertexID: Context.Neighbors)
374       Вызывает Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(NeighborVertexID))
```

<a id="sym-1553925"></a>

## UE::Impl::PoseMesh::__anonc1a666ce0502

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 384 · function

```
UE::Impl::PoseMesh::__anonc1a666ce0502(FMorphProcessContext& Context, int32 Index)
```

Лямбда AST · строки 384–423

```
383 Захват лямбды — [&MorphInfos, &NormalAttribute, &TangentAttribute, &BinormalSignsAttribute, bInSkipRecomputeNormalsTangents]
385 Объявляет — FVertexInstanceID VertexInstanceID{Index};
387 Объявляет — FVector3f Normal = NormalAttribute.Get(VertexInstanceID);
388 Объявляет — FVector3f Tangent = TangentAttribute.Get(VertexInstanceID);
389 Объявляет — FVector3f Binormal = FVector3f::CrossProduct(Normal, Tangent) * BinormalSignsAttribute.Get(VertexInstanceID);
391 Объявляет — bool bMoved = false;
392 Перебор — for (const FMorphInfo& MorphInfo: MorphInfos)
394   Объявляет — const FVector3f NormalDelta = MorphInfo.NormalDelta.Get(VertexInstanceID) * MorphInfo.Weight;
395   Если (!NormalDelta.IsNearlyZero())
397     Обновляет Normal операцией += с NormalDelta
398     Записывает в bMoved значение true
402 Если (bMoved)
404   Если (Normal.Normalize())
407     Вызывает FVector3f::CreateOrthonormalBasis(Tangent, Binormal, Normal)
409     Вызывает NormalAttribute.Set(VertexInstanceID, Normal)
410     Вызывает TangentAttribute.Set(VertexInstanceID, Tangent)
411     Объявляет — const float BinormalSign = FMatrix44f(Tangent, Binormal, Normal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f;
412     Вызывает BinormalSignsAttribute.Set(VertexInstanceID, BinormalSign)
414   Иначе
416     Если (!bInSkipRecomputeNormalsTangents)
419       Вызывает Context.DirtyVertexInstances.Add(VertexInstanceID)
```

<a id="sym-1553926"></a>

## UE::Impl::PoseMesh::__anonc1a666ce0602

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 468 · function

```
UE::Impl::PoseMesh::__anonc1a666ce0602(int32 Index)
```

Лямбда AST · строки 468–499

```
467 Захват лямбды — [&Mesh=InOutTargetMesh, &PositionAttribute, &NormalAttribute, &TangentAttribute, &SkinWeightAttribute, &RefToUserTransforms=InRefToUserTransforms, &RefToUserTransformsNormal]
469 Объявляет — const FVertexID VertexID(Index);
470 Объявляет — const FVertexBoneWeights BoneWeights = SkinWeightAttribute.Get(VertexID);
471 Объявляет — const FVector3f Position = PositionAttribute.Get(VertexID);
472 Объявляет — FVector3f SkinnedPosition = FVector3f::ZeroVector;
474 Перебор — for (const FBoneWeight BW: BoneWeights)
476   Обновляет SkinnedPosition операцией += с RefToUserTransforms[BW.GetBoneIndex()].TransformPosition(Position) * BW.GetWeight()
478 Вызывает PositionAttribute.Set(VertexID, SkinnedPosition)
480 Перебор — for (const FVertexInstanceID VertexInstanceID: Mesh.GetVertexVertexInstanceIDs(VertexID))
482   Объявляет — const FVector3f Normal = NormalAttribute.Get(VertexInstanceID);
483   Объявляет — const FVector3f Tangent = TangentAttribute.Get(VertexInstanceID);
484   Объявляет — FVector3f SkinnedNormal = FVector3f::ZeroVector;
485   Объявляет — FVector3f SkinnedTangent = FVector3f::ZeroVector;
487   Перебор — for (const FBoneWeight BW: BoneWeights)
489     Обновляет SkinnedNormal операцией += с RefToUserTransformsNormal[BW.GetBoneIndex()].TransformVector(Normal) * BW.GetWeight()
490     Обновляет SkinnedTangent операцией += с RefToUserTransforms[BW.GetBoneIndex()].TransformVector(Tangent) * BW.GetWeight()
493   Вызывает SkinnedNormal.Normalize()
494   Вызывает SkinnedTangent.Normalize()
496   Вызывает NormalAttribute.Set(VertexInstanceID, SkinnedNormal)
497   Вызывает TangentAttribute.Set(VertexInstanceID, SkinnedTangent)
```

<a id="sym-1553927"></a>

## UE::Impl::UnposeMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 502 · function

```
void UE::Impl::UnposeMesh(FMeshDescription & InOutTargetMesh,const FMeshDescription & InRefMesh,TConstArrayView<FMatrix44f> InRefToUserTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights)
```

AST · строки 502–732

```
510 Операция — struct FMorphInfo { TVertexAttributesConstRef<FVector3f> PositionDelta; TVertexInstanceAttributesConstRef<FVector3f> NormalDelta; float Weight = 0.0f; }
517 Объявляет — FSkeletalMeshAttributes Attributes(InOutTargetMesh);
518 Объявляет — FSkeletalMeshConstAttributes RefAttributes(InRefMesh);
521 Если (InOutTargetMesh.NeedsCompact())
523   Объявляет — FElementIDRemappings Remappings;
524   Вызывает InOutTargetMesh.Compact(Remappings)
526 Иначе
529   Вызывает InOutTargetMesh.BuildVertexIndexers()
532 Объявляет — TVertexAttributesRef<FVector3f> PositionAttribute = Attributes.GetVertexPositions();
533 Объявляет — TVertexInstanceAttributesRef<FVector3f> NormalAttribute = Attributes.GetVertexInstanceNormals();
534 Объявляет — TVertexInstanceAttributesRef<FVector3f> TangentAttribute = Attributes.GetVertexInstanceTangents();
535 Объявляет — TVertexInstanceAttributesRef<float> BinormalSignsAttribute = Attributes.GetVertexInstanceBinormalSigns();
540 Объявляет — using namespace UE::AnimationCore;
544 Объявляет — TArray<FMatrix44f> RefToUserTransformsNormal;
545 Вызывает RefToUserTransformsNormal.Reserve(InRefToUserTransforms.Num())
546 Перебор — for (const FMatrix44f& Mat : InRefToUserTransforms)
548   Вызывает RefToUserTransformsNormal.Add(Mat.Inverse().GetTransposed())
551 Объявляет — FSkinWeightsVertexAttributesRef SkinWeightAttribute = Attributes.GetVertexSkinWeights(InSkinWeightProfile);
552 Вызывает ParallelFor(InOutTargetMesh.Vertices().Num(), [&Mesh = InOutTargetMesh, &PositionAttribute, &NormalAttribute, &TangentAttribute, &SkinWeightAttribute, &RefToUserTransforms = InRefToUserTransforms, &RefToUserTransformsNormal](int32 Index) { const FVertexID VertexID(Index); const FVertexBoneWeights BoneWeights = SkinWeightAttribute.Get(VertexID); const FVector3f Position = PositionAttribute.Get(VertexID); FMatrix44f SkinMatrix = FMatrix44f(FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector); SkinMatrix.M[3][3] = 0.0f; for (const FBoneWeight BW : BoneWeights) { SkinMatrix += RefToUserTransforms[BW.GetBoneIndex()] * BW.GetWeight(); } FVector3f SkinnedPosition = SkinMatrix.Inverse().TransformPosition(Position); PositionAttribute.Set(VertexID, SkinnedPosition); for (const FVertexInstanceID VertexInstanceID : Mesh.GetVertexVertexInstanceIDs(VertexID)) { const FVector3f Normal = NormalAttribute.Get(VertexInstanceID); const FVector3f Tangent = TangentAttribute.Get(VertexInstanceID); FVector3f SkinnedNormal = FVector3f::ZeroVector; FVector3f SkinnedTangent = FVector3f::ZeroVector; for (const FBoneWeight BW : BoneWeights) { SkinnedNormal += RefToUserTransformsNormal[BW.GetBoneIndex()].TransformVector(Normal) * BW.GetWeight(); SkinnedTangent += RefToUserTransforms[BW.GetBoneIndex()].TransformVector(Tangent) * BW.GetWeight(); } SkinnedNormal.Normalize(); SkinnedTangent.Normalize(); NormalAttribute.Set(VertexInstanceID, SkinnedNormal); TangentAttribute.Set(VertexInstanceID, SkinnedTangent); } })
593 Объявляет — TArray<FMorphInfo> MorphInfos;
594 Объявляет — bool bAllMorphNormalsValid = true;
595 Перебор — for (const TPair<FName, float>& Item : InMorphTargetWeights)
597   Объявляет — const FName MorphName{ Item.Key };
598   Объявляет — const float MorphWeight{ Item.Value };
599   Объявляет — TVertexAttributesConstRef<FVector3f> PositionDelta = RefAttributes.GetVertexMorphPositionDelta(MorphName);
602   Если (PositionDelta.IsValid() && !FMath::IsNearlyZero(MorphWeight))
604     Объявляет — TVertexInstanceAttributesConstRef<FVector3f> NormalDelta = RefAttributes.GetVertexInstanceMorphNormalDelta(MorphName);
605     Если (!NormalDelta.IsValid())
607       Записывает в bAllMorphNormalsValid значение false
609     Объявляет — FMorphInfo MorphInfo;
610     Записывает в MorphInfo.PositionDelta значение PositionDelta
611     Записывает в MorphInfo.NormalDelta значение NormalDelta
612     Записывает в MorphInfo.Weight значение MorphWeight
613     Вызывает MorphInfos.Add(MorphInfo)
619 Если (!MorphInfos.IsEmpty())
621   Операция — struct FMorphProcessContext { TSet<FVertexInstanceID> DirtyVertexInstances; TArray<FVertexID> Neighbors; }
626   Объявляет — TArray<FMorphProcessContext> Contexts;
627   Вызывает ParallelForWithTaskContext(Contexts, InOutTargetMesh.Vertices().Num(), [&Mesh = InOutTargetMesh, &PositionAttribute, &MorphInfos, bAllMorphNormalsValid](FMorphProcessContext& Context, int32 Index) { const FVertexID VertexID{ Index }; FVector3f Position = PositionAttribute.Get(VertexID); bool bMoved = false; for (const FMorphInfo& MorphInfo : MorphInfos) { const FVector3f PositionDelta = MorphInfo.PositionDelta.Get(VertexID) * MorphInfo.Weight * -1.0; if (!PositionDelta.IsNearlyZero()) { Position += PositionDelta; bMoved = true; } } // If we need to re-generate the normals, store which vertices got moved _and_ their neighbors, since the whole // triangle moved, which affects neighboring vertices of the moved vertex. if (bMoved) { PositionAttribute.Set(VertexID, Position); if (!bAllMorphNormalsValid) { Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(VertexID)); Mesh.GetVertexAdjacentVertices(VertexID, Context.Neighbors); for (const FVertexID NeighborVertexID : Context.Neighbors) { Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(NeighborVertexID)); } } } })
663   Если (bAllMorphNormalsValid)
665     Вызывает ParallelForWithTaskContext(Contexts, InOutTargetMesh.VertexInstances().Num(), [&MorphInfos, &NormalAttribute, &TangentAttribute, &BinormalSignsAttribute](FMorphProcessContext& Context, int32 Index) { FVertexInstanceID VertexInstanceID{Index}; FVector3f Normal = NormalAttribute.Get(VertexInstanceID); FVector3f Tangent = TangentAttribute.Get(VertexInstanceID); FVector3f Binormal = FVector3f::CrossProduct(Normal, Tangent) * BinormalSignsAttribute.Get(VertexInstanceID); bool bMoved = false; for (const FMorphInfo& MorphInfo: MorphInfos) { const FVector3f NormalDelta = MorphInfo.NormalDelta.Get(VertexInstanceID) * MorphInfo.Weight * -1.0f; if (!NormalDelta.IsNearlyZero()) { Normal += NormalDelta; bMoved = true; } } if (bMoved) { if (Normal.Normalize()) { // Badly named function. This orthonormalizes X & Y using Z as the control. FVector3f::CreateOrthonormalBasis(Tangent, Binormal, Normal); NormalAttribute.Set(VertexInstanceID, Normal); TangentAttribute.Set(VertexInstanceID, Tangent); const float BinormalSign = FMatrix44f(Tangent, Binormal, Normal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f; BinormalSignsAttribute.Set(VertexInstanceID, BinormalSign); } else { // Something went wrong. Reconstruct the normal from the tangent and binormal. Context.DirtyVertexInstances.Add(VertexInstanceID); } } })
707   Объявляет — TSet<FVertexInstanceID> DirtyVertexInstances;
708   Перебор — for (const FMorphProcessContext& ProcessContext: Contexts)
710     Вызывает DirtyVertexInstances.Append(ProcessContext.DirtyVertexInstances)
713   Если (!DirtyVertexInstances.IsEmpty())
716     Перебор — for (const FVertexInstanceID VertexInstanceID: DirtyVertexInstances)
718       Вызывает NormalAttribute.Set(VertexInstanceID, FVector3f::ZeroVector)
721     Вызывает FSkeletalMeshOperations::ComputeTriangleTangentsAndNormals(InOutTargetMesh, UE_SMALL_NUMBER, nullptr)
724     Вызывает FSkeletalMeshOperations::ComputeTangentsAndNormals(InOutTargetMesh, EComputeNTBsFlags::WeightedNTBs)
727     Вызывает InOutTargetMesh.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Normal)
728     Вызывает InOutTargetMesh.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Tangent)
729     Вызывает InOutTargetMesh.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Binormal)
```

<a id="sym-1553928"></a>

## UE::Impl::UnposeMesh::__anonc1a666ce0702

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 554 · function

```
UE::Impl::UnposeMesh::__anonc1a666ce0702(int32 Index)
```

Лямбда AST · строки 554–588

```
553 Захват лямбды — [&Mesh = InOutTargetMesh, &PositionAttribute, &NormalAttribute, &TangentAttribute, &SkinWeightAttribute, &RefToUserTransforms = InRefToUserTransforms, &RefToUserTransformsNormal]
555 Объявляет — const FVertexID VertexID(Index);
556 Объявляет — const FVertexBoneWeights BoneWeights = SkinWeightAttribute.Get(VertexID);
557 Объявляет — const FVector3f Position = PositionAttribute.Get(VertexID);
559 Объявляет — FMatrix44f SkinMatrix = FMatrix44f(FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector);
560 Записывает в SkinMatrix.M[3][3] значение 0.0f
562 Перебор — for (const FBoneWeight BW : BoneWeights)
564   Обновляет SkinMatrix операцией += с RefToUserTransforms[BW.GetBoneIndex()] * BW.GetWeight()
566 Объявляет — FVector3f SkinnedPosition = SkinMatrix.Inverse().TransformPosition(Position);
567 Вызывает PositionAttribute.Set(VertexID, SkinnedPosition)
569 Перебор — for (const FVertexInstanceID VertexInstanceID : Mesh.GetVertexVertexInstanceIDs(VertexID))
571   Объявляет — const FVector3f Normal = NormalAttribute.Get(VertexInstanceID);
572   Объявляет — const FVector3f Tangent = TangentAttribute.Get(VertexInstanceID);
573   Объявляет — FVector3f SkinnedNormal = FVector3f::ZeroVector;
574   Объявляет — FVector3f SkinnedTangent = FVector3f::ZeroVector;
576   Перебор — for (const FBoneWeight BW : BoneWeights)
578     Обновляет SkinnedNormal операцией += с RefToUserTransformsNormal[BW.GetBoneIndex()].TransformVector(Normal) * BW.GetWeight()
579     Обновляет SkinnedTangent операцией += с RefToUserTransforms[BW.GetBoneIndex()].TransformVector(Tangent) * BW.GetWeight()
582   Вызывает SkinnedNormal.Normalize()
583   Вызывает SkinnedTangent.Normalize()
585   Вызывает NormalAttribute.Set(VertexInstanceID, SkinnedNormal)
586   Вызывает TangentAttribute.Set(VertexInstanceID, SkinnedTangent)
```

<a id="sym-1553929"></a>

## UE::Impl::UnposeMesh::__anonc1a666ce0802

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 629 · function

```
UE::Impl::UnposeMesh::__anonc1a666ce0802(FMorphProcessContext& Context, int32 Index)
```

Лямбда AST · строки 629–661

```
628 Захват лямбды — [&Mesh = InOutTargetMesh, &PositionAttribute, &MorphInfos, bAllMorphNormalsValid]
630 Объявляет — const FVertexID VertexID{ Index };
632 Объявляет — FVector3f Position = PositionAttribute.Get(VertexID);
633 Объявляет — bool bMoved = false;
634 Перебор — for (const FMorphInfo& MorphInfo : MorphInfos)
636   Объявляет — const FVector3f PositionDelta = MorphInfo.PositionDelta.Get(VertexID) * MorphInfo.Weight * -1.0;
637   Если (!PositionDelta.IsNearlyZero())
639     Обновляет Position операцией += с PositionDelta
640     Записывает в bMoved значение true
646 Если (bMoved)
648   Вызывает PositionAttribute.Set(VertexID, Position)
650   Если (!bAllMorphNormalsValid)
652     Вызывает Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(VertexID))
654     Вызывает Mesh.GetVertexAdjacentVertices(VertexID, Context.Neighbors)
655     Перебор — for (const FVertexID NeighborVertexID : Context.Neighbors)
657       Вызывает Context.DirtyVertexInstances.Append(Mesh.GetVertexVertexInstanceIDs(NeighborVertexID))
```

<a id="sym-1553930"></a>

## UE::Impl::UnposeMesh::__anonc1a666ce0902

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 667 · function

```
UE::Impl::UnposeMesh::__anonc1a666ce0902(FMorphProcessContext& Context, int32 Index)
```

Лямбда AST · строки 667–703

```
666 Захват лямбды — [&MorphInfos, &NormalAttribute, &TangentAttribute, &BinormalSignsAttribute]
668 Объявляет — FVertexInstanceID VertexInstanceID{Index};
670 Объявляет — FVector3f Normal = NormalAttribute.Get(VertexInstanceID);
671 Объявляет — FVector3f Tangent = TangentAttribute.Get(VertexInstanceID);
672 Объявляет — FVector3f Binormal = FVector3f::CrossProduct(Normal, Tangent) * BinormalSignsAttribute.Get(VertexInstanceID);
674 Объявляет — bool bMoved = false;
675 Перебор — for (const FMorphInfo& MorphInfo: MorphInfos)
677   Объявляет — const FVector3f NormalDelta = MorphInfo.NormalDelta.Get(VertexInstanceID) * MorphInfo.Weight * -1.0f;
678   Если (!NormalDelta.IsNearlyZero())
680     Обновляет Normal операцией += с NormalDelta
681     Записывает в bMoved значение true
685 Если (bMoved)
687   Если (Normal.Normalize())
690     Вызывает FVector3f::CreateOrthonormalBasis(Tangent, Binormal, Normal)
692     Вызывает NormalAttribute.Set(VertexInstanceID, Normal)
693     Вызывает TangentAttribute.Set(VertexInstanceID, Tangent)
694     Объявляет — const float BinormalSign = FMatrix44f(Tangent, Binormal, Normal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f;
695     Вызывает BinormalSignsAttribute.Set(VertexInstanceID, BinormalSign)
697   Иначе
700     Вызывает Context.DirtyVertexInstances.Add(VertexInstanceID)
```

<a id="sym-1553931"></a>

## FSkeletalMeshOperations::GetPosedMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 736 · function

```
bool FSkeletalMeshOperations::GetPosedMesh(const FMeshDescription & InSourceMesh,FMeshDescription & OutTargetMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights)
```

AST · строки 736–806

```
745 Объявляет — FSkeletalMeshConstAttributes Attributes(InSourceMesh);
746 Если (!Attributes.HasBonePoseAttribute() || !Attributes.HasBoneParentIndexAttribute())
748   Возвращает false
751 Если (!Attributes.GetVertexSkinWeights(InSkinWeightProfile).IsValid())
753   Возвращает false
756 Если (Attributes.GetNumBones() != InComponentSpaceTransforms.Num())
758   Возвращает false
765 Объявляет — TArray<FMatrix44f> RefToUserTransforms;
766 Объявляет — TArray<FMatrix44f> RefPoseTransforms;
768 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesConstRef BonePoseAttribute = Attributes.GetBonePoses();
769 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesConstRef ParentBoneIndexAttribute = Attributes.GetBoneParentIndices();
770 Вызывает RefToUserTransforms.SetNumUninitialized(Attributes.GetNumBones())
771 Вызывает RefPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
773 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
775   Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
776   Записывает в RefPoseTransforms[BoneIndex] значение FMatrix44f{BonePoseAttribute.Get(BoneIndex).ToMatrixWithScale()}
778   Если (ParentBoneIndex != INDEX_NONE)
780     Записывает в RefPoseTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex] * RefPoseTransforms[ParentBoneIndex]
783   Записывает в RefToUserTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex].Inverse() * FMatrix44f{InComponentSpaceTransforms[BoneIndex].ToMatrixWithScale()}
787 Записывает в OutTargetMesh значение InSourceMesh
788 Вызывает UE::Impl::PoseMesh(OutTargetMesh, RefToUserTransforms, InSkinWeightProfile, InMorphTargetWeights)
791 Объявляет — FSkeletalMeshAttributes WriteAttributes(OutTargetMesh);
792 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef WriteBonePoseAttribute = WriteAttributes.GetBonePoses();
793 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
795   Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
796   Объявляет — FTransform RefPoseTransform = InComponentSpaceTransforms[BoneIndex];
798   Если (ParentBoneIndex != INDEX_NONE)
800     Записывает в RefPoseTransform значение RefPoseTransform.GetRelativeTransform(InComponentSpaceTransforms[ParentBoneIndex])
802   Вызывает WriteBonePoseAttribute.Set(BoneIndex, RefPoseTransform)
805 Возвращает true
```

<a id="sym-1553932"></a>

## FSkeletalMeshOperations::GetPosedMeshInPlace

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 808 · function

```
bool FSkeletalMeshOperations::GetPosedMeshInPlace(FMeshDescription & InOutTargetMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights,bool bInSkipRecomputeNormalsTangents,bool bInWriteBonePose)
```

AST · строки 808–876

```
812 Объявляет — FSkeletalMeshConstAttributes Attributes(InOutTargetMesh);
813 Если (!Attributes.HasBonePoseAttribute() || !Attributes.HasBoneParentIndexAttribute())
815   Возвращает false
818 Если (!Attributes.GetVertexSkinWeights(InSkinWeightProfile).IsValid())
820   Возвращает false
823 Если (Attributes.GetNumBones() != InComponentSpaceTransforms.Num())
825   Возвращает false
832 Объявляет — TArray<FMatrix44f> RefToUserTransforms;
833 Объявляет — TArray<FMatrix44f> RefPoseTransforms;
835 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesConstRef BonePoseAttribute = Attributes.GetBonePoses();
836 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesConstRef ParentBoneIndexAttribute = Attributes.GetBoneParentIndices();
837 Вызывает RefToUserTransforms.SetNumUninitialized(Attributes.GetNumBones())
838 Вызывает RefPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
840 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
842   Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
843   Записывает в RefPoseTransforms[BoneIndex] значение FMatrix44f{BonePoseAttribute.Get(BoneIndex).ToMatrixWithScale()}
845   Если (ParentBoneIndex != INDEX_NONE)
847     Записывает в RefPoseTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex] * RefPoseTransforms[ParentBoneIndex]
850   Записывает в RefToUserTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex].Inverse() * FMatrix44f{InComponentSpaceTransforms[BoneIndex].ToMatrixWithScale()}
854 Вызывает UE::Impl::PoseMesh(InOutTargetMesh, RefToUserTransforms, InSkinWeightProfile, InMorphTargetWeights, bInSkipRecomputeNormalsTangents)
856 Если (bInWriteBonePose)
859   Объявляет — FSkeletalMeshAttributes WriteAttributes(InOutTargetMesh);
860   Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef WriteBonePoseAttribute = WriteAttributes.GetBonePoses();
861   Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
863     Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
864     Объявляет — FTransform RefPoseTransform = InComponentSpaceTransforms[BoneIndex];
866     Если (ParentBoneIndex != INDEX_NONE)
868       Записывает в RefPoseTransform значение RefPoseTransform.GetRelativeTransform(InComponentSpaceTransforms[ParentBoneIndex])
870     Вызывает WriteBonePoseAttribute.Set(BoneIndex, RefPoseTransform)
875 Возвращает true
```

<a id="sym-1553933"></a>

## FSkeletalMeshOperations::GetPosedMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 879 · function

```
bool FSkeletalMeshOperations::GetPosedMesh(const FMeshDescription & InSourceMesh,FMeshDescription & OutTargetMesh,const TMap<FName,FTransform> & InBoneSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights)
```

AST · строки 879–952

```
888 Объявляет — FSkeletalMeshConstAttributes Attributes(InSourceMesh);
889 Если (!Attributes.HasBoneNameAttribute() || !Attributes.HasBonePoseAttribute() || !Attributes.HasBoneParentIndexAttribute())
891   Возвращает false
894 Если (!Attributes.GetVertexSkinWeights(InSkinWeightProfile).IsValid())
896   Возвращает false
899 Объявляет — TArray<FMatrix44f> RefToUserTransforms;
900 Объявляет — TArray<FMatrix44f> RefPoseTransforms;
901 Объявляет — TArray<FMatrix44f> UserPoseTransforms;
903 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesConstRef BoneNameAttribute = Attributes.GetBoneNames();
904 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesConstRef BonePoseAttribute = Attributes.GetBonePoses();
905 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesConstRef ParentBoneIndexAttribute = Attributes.GetBoneParentIndices();
907 Вызывает RefToUserTransforms.SetNumUninitialized(Attributes.GetNumBones())
908 Вызывает RefPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
909 Вызывает UserPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
911 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
913   Объявляет — const FName BoneName = BoneNameAttribute.Get(BoneIndex);
914   Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
915   Записывает в RefPoseTransforms[BoneIndex] значение FMatrix44f{BonePoseAttribute.Get(BoneIndex).ToMatrixWithScale()}
916   Если (const FTransform* UserTransform = InBoneSpaceTransforms.Find(BoneName))
918     Записывает в UserPoseTransforms[BoneIndex] значение FMatrix44f{UserTransform->ToMatrixWithScale()}
922   Иначе
924     Записывает в UserPoseTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex]
927   Если (ParentBoneIndex != INDEX_NONE)
929     Записывает в RefPoseTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex] * RefPoseTransforms[ParentBoneIndex]
930     Записывает в UserPoseTransforms[BoneIndex] значение UserPoseTransforms[BoneIndex] * UserPoseTransforms[ParentBoneIndex]
933   Записывает в RefToUserTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex].Inverse() * UserPoseTransforms[BoneIndex]
937 Записывает в OutTargetMesh значение InSourceMesh
938 Вызывает UE::Impl::PoseMesh(OutTargetMesh, RefToUserTransforms, InSkinWeightProfile, InMorphTargetWeights)
940 Объявляет — FSkeletalMeshAttributes WriteAttributes(OutTargetMesh);
941 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef WriteBonePoseAttribute = WriteAttributes.GetBonePoses();
942 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
944   Объявляет — const FName BoneName = BoneNameAttribute.Get(BoneIndex);
945   Если (const FTransform* UserTransform = InBoneSpaceTransforms.Find(BoneName))
947     Вызывает WriteBonePoseAttribute.Set(BoneIndex, *UserTransform)
951 Возвращает true
```

<a id="sym-1553934"></a>

## FSkeletalMeshOperations::GetUnposedMesh

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 954 · function

```
bool FSkeletalMeshOperations::GetUnposedMesh(const FMeshDescription & InPosedMesh,const FMeshDescription & InRefMesh,TArray<FTransform> & RefBoneTransforms,FMeshDescription & OutUnposedMesh,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights)
```

AST · строки 954–1019

```
965 Объявляет — FSkeletalMeshConstAttributes Attributes(InPosedMesh);
966 Если (!Attributes.HasBonePoseAttribute() || !Attributes.HasBoneParentIndexAttribute())
968   Возвращает false
971 Если (!Attributes.GetVertexSkinWeights(InSkinWeightProfile).IsValid())
973   Возвращает false
976 Если (Attributes.GetNumBones() != InComponentSpaceTransforms.Num())
978   Возвращает false
985 Объявляет — TArray<FMatrix44f> RefToUserTransforms;
986 Объявляет — TArray<FMatrix44f> RefPoseTransforms;
988 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesConstRef ParentBoneIndexAttribute = Attributes.GetBoneParentIndices();
989 Вызывает RefToUserTransforms.SetNumUninitialized(Attributes.GetNumBones())
990 Вызывает RefPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
992 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
994   Объявляет — FTransform ReferenceBoneTransform = RefBoneTransforms[BoneIndex];
995   Записывает в RefPoseTransforms[BoneIndex] значение FMatrix44f{ ReferenceBoneTransform.ToMatrixWithScale() }
996   Записывает в RefToUserTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex].Inverse() * FMatrix44f { InComponentSpaceTransforms[BoneIndex].ToMatrixWithScale() }
1000 Записывает в OutUnposedMesh значение InPosedMesh
1001 Вызывает UE::Impl::UnposeMesh(OutUnposedMesh, InRefMesh, RefToUserTransforms, InSkinWeightProfile, InMorphTargetWeights)
1004 Объявляет — FSkeletalMeshAttributes WriteAttributes(OutUnposedMesh);
1005 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef WriteBonePoseAttribute = WriteAttributes.GetBonePoses();
1006 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
1008   Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
1009   Объявляет — FTransform RefPoseTransform = InComponentSpaceTransforms[BoneIndex];
1011   Если (ParentBoneIndex != INDEX_NONE)
1013     Записывает в RefPoseTransform значение RefPoseTransform.GetRelativeTransform(InComponentSpaceTransforms[ParentBoneIndex])
1015   Вызывает WriteBonePoseAttribute.Set(BoneIndex, RefPoseTransform)
1018 Возвращает true
```

<a id="sym-1553935"></a>

## FSkeletalMeshOperations::GetUnposedMeshInPlace

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1021 · function

```
bool FSkeletalMeshOperations::GetUnposedMeshInPlace(FMeshDescription & InOutTargetMesh,const FMeshDescription & InRefMesh,TArray<FTransform> & RefBoneTransforms,TConstArrayView<FTransform> InComponentSpaceTransforms,const FName InSkinWeightProfile,const TMap<FName,float> & InMorphTargetWeights,bool bInWriteBonePose)
```

AST · строки 1021–1081

```
1026 Объявляет — FSkeletalMeshConstAttributes Attributes(InOutTargetMesh);
1027 Если (!Attributes.HasBonePoseAttribute() || !Attributes.HasBoneParentIndexAttribute())
1029   Возвращает false
1032 Если (!Attributes.GetVertexSkinWeights(InSkinWeightProfile).IsValid())
1034   Возвращает false
1037 Если (Attributes.GetNumBones() != InComponentSpaceTransforms.Num())
1039   Возвращает false
1046 Объявляет — TArray<FMatrix44f> RefToUserTransforms;
1047 Объявляет — TArray<FMatrix44f> RefPoseTransforms;
1049 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesConstRef ParentBoneIndexAttribute = Attributes.GetBoneParentIndices();
1050 Вызывает RefToUserTransforms.SetNumUninitialized(Attributes.GetNumBones())
1051 Вызывает RefPoseTransforms.SetNumUninitialized(Attributes.GetNumBones())
1053 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
1055   Объявляет — FTransform ReferenceBoneTransform = RefBoneTransforms[BoneIndex];
1056   Записывает в RefPoseTransforms[BoneIndex] значение FMatrix44f{ ReferenceBoneTransform.ToMatrixWithScale() }
1057   Записывает в RefToUserTransforms[BoneIndex] значение RefPoseTransforms[BoneIndex].Inverse() * FMatrix44f { InComponentSpaceTransforms[BoneIndex].ToMatrixWithScale() }
1060 Вызывает UE::Impl::UnposeMesh(InOutTargetMesh, InRefMesh, RefToUserTransforms, InSkinWeightProfile, InMorphTargetWeights)
1062 Если (bInWriteBonePose)
1065   Объявляет — FSkeletalMeshAttributes WriteAttributes(InOutTargetMesh);
1066   Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef WriteBonePoseAttribute = WriteAttributes.GetBonePoses();
1067   Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.GetNumBones(); BoneIndex++)
1069     Объявляет — const int32 ParentBoneIndex = ParentBoneIndexAttribute.Get(BoneIndex);
1070     Объявляет — FTransform RefPoseTransform = InComponentSpaceTransforms[BoneIndex];
1072     Если (ParentBoneIndex != INDEX_NONE)
1074       Записывает в RefPoseTransform значение RefPoseTransform.GetRelativeTransform(InComponentSpaceTransforms[ParentBoneIndex])
1076     Вызывает WriteBonePoseAttribute.Set(BoneIndex, RefPoseTransform)
1080 Возвращает true
```

<a id="sym-1553936"></a>

## FSkeletalMeshOperations::ConvertHardEdgesToSmoothMasks

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1083 · function

```
void FSkeletalMeshOperations::ConvertHardEdgesToSmoothMasks(const FMeshDescription & InMeshDescription,TArray<uint32> & OutSmoothMasks)
```

AST · строки 1083–1138

```
1088 Вызывает OutSmoothMasks.SetNumZeroed(InMeshDescription.Triangles().Num())
1090 Объявляет — TSet<FTriangleID> ProcessedTriangles;
1091 Объявляет — TArray<FTriangleID> TriangleQueue;
1092 Объявляет — uint32 CurrentSmoothMask = 1;
1094 Объявляет — const TEdgeAttributesConstRef<bool> IsEdgeHard = InMeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
1096 Перебор — for (FTriangleID SeedTriangleID : InMeshDescription.Triangles().GetElementIDs())
1098   Если (ProcessedTriangles.Contains(SeedTriangleID))
1100     Переходит к следующей итерации — continue;
1103   Вызывает TriangleQueue.Push(SeedTriangleID)
1104   Цикл с условием — while (!TriangleQueue.IsEmpty())
1106     Объявляет — const FTriangleID TriangleID = TriangleQueue.Pop(EAllowShrinking::No);
1107     Объявляет — TArrayView<const FEdgeID> TriangleEdges = InMeshDescription.GetTriangleEdges(TriangleID);
1109     Записывает в OutSmoothMasks[TriangleID.GetValue()] значение CurrentSmoothMask
1110     Вызывает ProcessedTriangles.Add(TriangleID)
1112     Перебор — for (const FEdgeID EdgeID : TriangleEdges)
1114       Если (!IsEdgeHard.Get(EdgeID))
1116         Объявляет — TArrayView<const FTriangleID> ConnectedTriangles = InMeshDescription.GetEdgeConnectedTriangleIDs(EdgeID);
1117         Перебор — for (const FTriangleID NeighborTriangleID : ConnectedTriangles)
1119           Если (!ProcessedTriangles.Contains(NeighborTriangleID))
1121             Вызывает TriangleQueue.Push(NeighborTriangleID)
1128   Обновляет CurrentSmoothMask операцией <<= с 1
1129   Если (CurrentSmoothMask == 0)
1133     Вызывает OutSmoothMasks.SetNumZeroed(InMeshDescription.Triangles().Num())
1134     Вызывает FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(InMeshDescription, OutSmoothMasks)
1135     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1553937"></a>

## FSkeletalMeshOperations::FixVertexInstanceStructure

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1140 · function

```
void FSkeletalMeshOperations::FixVertexInstanceStructure(FMeshDescription & SourceMeshDescription,FMeshDescription & TargetMeshDescription,const TArray<uint32> & SourceSmoothingMasks,TArray<uint32> & TargetFaceSmoothingMasks)
```

AST с фрагментами · строки 1140–1381

```
1142 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixVertexInstanceStructure)
1144 Если (!ensure(TargetMeshDescription.IsEmpty()))
1146   Завершает вызов без значения
1149 Операция — struct FMeshAttributesHelper { FSkeletalMeshAttributes MeshAttributes; //For read/write TPolygonGroupAttributesRef<FName> PolygonGroupMaterialSlotNames; //For read/write Vertex attributes: TVertexAttributesRef<FVector3f> Positions; FSkinWeightsVertexAttributesRef SkinWeights; //For read/write VertexInstance attributes TVertexInstanceAttributesRef<FVector3f> Normals; TVertexInstanceAttributesRef<FVector3f> Tangents; TVertexInstanceAttributesRef<float> BinormalSigns; TVertexInstanceAttributesRef<FVector4f> Colors; TVertexInstanceAttributesRef<FVector2f> UVs; // For read/write of Polygon attributes TPolygonAttributesRef<FName> PolygonObjectNames; //GeometryParts FSkeletalMeshAttributes::FSourceGeometryPartNameRef GeometryPartNames; FSkeletalMeshAttributes::FSourceGeometryPartVertexOffsetAndCountRef GeometryPartVertexOffsetAndCounts; //For read only int32 NumUVChannels; int32 NumberOfMorphTargets; TArray<FName> MorphTargetNames; //Primarily important for the Source (or do we just move it outside of the helper?) TArray<TVertexAttributesRef<FVector3f>> MorphPositionDeltas; //Vertex, SourceMeshMorphPosDeltas[0] belongs to -> SourceMorphTargetNames[0] and so on.. TArray<TVertexInstanceAttributesRef<FVector3f>> MorphNormalDeltas; //VertexInstance, SourceMeshMorphPosDeltas[0] belongs to -> SourceMorphTargetNames[0] and so on.. FMeshAttributesHelper(FMeshDescription& SourceMeshDescription, const FMeshDescription* MeshDescriptionTemplate = nullptr) : MeshAttributes(SourceMeshDescription) { if (MeshDescriptionTemplate) { MeshAttributes.Register(); FSkeletalMeshConstAttributes TemplateAttributes(*MeshDescriptionTemplate); if (TemplateAttributes.GetPolygonObjectNames().IsValid()) { MeshAttributes.RegisterPolygonObjectNameAttribute(); } if (TemplateAttributes.HasSourceGeometryParts()) { MeshAttributes.RegisterSourceGeometryPartsAttributes(); } for (const FName& MorphTargetName : TemplateAttributes.GetMorphTargetNames()) { MeshAttributes.RegisterMorphTargetAttribute(MorphTargetName, TemplateAttributes.HasMorphTargetNormalsAttribute(MorphTargetName)); } } PolygonGroupMaterialSlotNames = MeshAttributes.GetPolygonGroupMaterialSlotNames(); Positions = MeshAttributes.GetVertexPositions(); SkinWeights = MeshAttributes.GetVertexSkinWeights(); Normals = MeshAttributes.GetVertexInstanceNormals(); Tangents = MeshAttributes.GetVertexInstanceTangents(); BinormalSigns = MeshAttributes.GetVertexInstanceBinormalSigns(); Colors = MeshAttributes.GetVertexInstanceColors(); UVs = MeshAttributes.GetVertexInstanceUVs(); PolygonObjectNames = MeshAttributes.GetPolygonObjectNames(); GeometryPartNames = MeshAttributes.GetSourceGeometryPartNames(); GeometryPartVertexOffsetAndCounts = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts(); NumUVChannels = UVs.GetNumChannels(); MorphTargetNames = MeshAttributes.GetMorphTargetNames(); NumberOfMorphTargets = MorphTargetNames.Num(); MorphPositionDeltas.Reserve(NumberOfMorphTargets); MorphNormalDeltas.Reserve(NumberOfMorphTargets); for (const FName& MorphTargetName : MorphTargetNames) { MorphPositionDeltas.Add(MeshAttributes.GetVertexMorphPositionDelta(MorphTargetName)); MorphNormalDeltas.Add(MeshAttributes.GetVertexInstanceMorphNormalDelta(MorphTargetName)); } } }
1235 Объявляет — FMeshAttributesHelper Source(SourceMeshDescription);
1237 Объявляет — FMeshAttributesHelper Target(TargetMeshDescription, &SourceMeshDescription);
1239 Объявляет — const int32 TriangleCount = SourceMeshDescription.Triangles().Num();
1240 Объявляет — const int32 VertexInstanceCount = TriangleCount * 3;
1241 Объявляет — const int32 VertexCount = SourceMeshDescription.Vertices().Num();
1242 Вызывает TargetMeshDescription.ReserveNewPolygonGroups(Source.PolygonGroupMaterialSlotNames.GetNumElements())
1243 Вызывает TargetMeshDescription.ReserveNewPolygons(SourceMeshDescription.Polygons().Num())
1244 Вызывает TargetMeshDescription.ReserveNewTriangles(TriangleCount)
1245 Вызывает TargetMeshDescription.ReserveNewVertexInstances(VertexInstanceCount)
1246 Вызывает TargetMeshDescription.ReserveNewVertices(VertexCount)
1248 Вызывает Target.UVs.SetNumChannels(Source.NumUVChannels)
1250 Объявляет — TMap<FVertexID, FVertexID> SourceToTargetVertexIDMap;
1251 Вызывает SourceToTargetVertexIDMap.Reserve(VertexCount)
1254 Цикл — for (size_t PolygonGroupIndex = 0; PolygonGroupIndex < Source.PolygonGroupMaterialSlotNames.GetNumElements(); PolygonGroupIndex++)
1256   Объявляет — FPolygonGroupID PolygonGroupID = TargetMeshDescription.CreatePolygonGroup();
1257   Записывает в Target.PolygonGroupMaterialSlotNames[PolygonGroupID] значение Source.PolygonGroupMaterialSlotNames[PolygonGroupIndex]
1261 Перебор — for (FVertexID SourceVertexID : SourceMeshDescription.Vertices().GetElementIDs())
1263   Объявляет — FVertexID TargetVertexID = TargetMeshDescription.CreateVertex();
1266   Записывает в Target.Positions[TargetVertexID] значение Source.Positions[SourceVertexID]
1269   Объявляет — FVertexBoneWeights VertexBoneWeights = Source.SkinWeights.Get(SourceVertexID);
1270   Объявляет — TArray<UE::AnimationCore::FBoneWeight> BoneWeights;
1271   Вызывает BoneWeights.Reserve(VertexBoneWeights.Num())
1272   Перебор — for (const UE::AnimationCore::FBoneWeight BoneWeight : VertexBoneWeights)
1274     Вызывает BoneWeights.Add(BoneWeight)
1276   Вызывает Target.SkinWeights.Set(TargetVertexID, BoneWeights)
1278   Вызывает SourceToTargetVertexIDMap.Add(SourceVertexID, TargetVertexID)
1281 Объявляет — auto CopyVertexInstance = [&](FVertexInstanceID SourceVertexInstanceID, FVertexInstanceID TargetVertexInstanceID) { Target.Normals[TargetVertexInstanceID] = Source.Normals[SourceVertexInstanceID]; Target.Tangents[TargetVertexInstanceID] = Source.Tangents[SourceVertexInstanceID]; Target.BinormalSigns[TargetVertexInstanceID] = Source.BinormalSigns[SourceVertexInstanceID]; Target.Colors[TargetVertexInstanceID] = Source.Colors[SourceVertexInstanceID]; for (int32 UVIndex = 0; UVIndex < Source.NumUVChannels; ++UVIndex) { Target.UVs.Set(TargetVertexInstanceID, UVIndex, Source.UVs.Get(SourceVertexInstanceID, UVIndex)); } };
1293 Вызывает TargetFaceSmoothingMasks.SetNumZeroed(SourceMeshDescription.Triangles().Num())
1295 Объявляет — TArray<TPair<int32, int32>> SourceToTargetVertexInstanceIDs;
1296 Вызывает SourceToTargetVertexInstanceIDs.Reserve(SourceMeshDescription.Triangles().Num() * 3)
1298 Перебор — for (FPolygonID PolygonID : SourceMeshDescription.Polygons().GetElementIDs())
1300   Объявляет — FPolygonGroupID PolygonGroupID = SourceMeshDescription.GetPolygonPolygonGroup(PolygonID);
1302   Объявляет — TArray<FVertexInstanceID> SourceVertexInstanceIDs = SourceMeshDescription.GetPolygonVertexInstances(PolygonID);
1304   Объявляет — TArray<FVertexInstanceID> TargetVertexInstanceIDs;
1305   Вызывает TargetVertexInstanceIDs.SetNum(SourceVertexInstanceIDs.Num())
1307   Цикл — for (int32 Corner = 0; Corner < SourceVertexInstanceIDs.Num(); ++Corner)
1309     Объявляет — FVertexInstanceID SourceVertexInstanceID = SourceVertexInstanceIDs[Corner];
1311     Объявляет — FVertexID SourceParentVertexID = SourceMeshDescription.GetVertexInstanceVertex(SourceVertexInstanceID);
1312     Объявляет — FVertexID TargetParentVertexID = SourceToTargetVertexIDMap[SourceParentVertexID];
1314     Объявляет — FVertexInstanceID TargetVertexInstanceID = TargetMeshDescription.CreateVertexInstance(TargetParentVertexID);
1317     Вызывает CopyVertexInstance(SourceVertexInstanceID, TargetVertexInstanceID)
1319     Записывает в TargetVertexInstanceIDs[Corner] значение TargetVertexInstanceID
1320     Вызывает SourceToTargetVertexInstanceIDs.Add(TPair<int32, int32>(SourceVertexInstanceID, TargetVertexInstanceID))
1323   Объявляет — FPolygonID TargetPolygonId = TargetMeshDescription.CreatePolygon(PolygonGroupID, TargetVertexInstanceIDs);
1325   Если (Target.PolygonObjectNames.IsValid())
1327     Вызывает Target.PolygonObjectNames.Set(TargetPolygonId, Source.PolygonObjectNames.Get(PolygonID))
1331   Объявляет — TArrayView<const FTriangleID> SourceTriangleIDs = SourceMeshDescription.GetPolygonTriangles(PolygonID);
1332   Объявляет — TArrayView<const FTriangleID> TargetTriangleIDs = TargetMeshDescription.GetPolygonTriangles(TargetPolygonId);
1334   Если (ensure(SourceTriangleIDs.Num() == TargetTriangleIDs.Num()))
1336     Цикл — for (int32 TriangleIndex = 0; TriangleIndex < SourceTriangleIDs.Num(); ++TriangleIndex)
1338       Если (SourceSmoothingMasks.IsValidIndex(SourceTriangleIDs[TriangleIndex].GetValue()))
1340         Если (ensure(TargetFaceSmoothingMasks.IsValidIndex(TargetTriangleIDs[TriangleIndex].GetValue())))
1342           Записывает в TargetFaceSmoothingMasks[TargetTriangleIDs[TriangleIndex].GetValue()] значение SourceSmoothingMasks[SourceTriangleIDs[TriangleIndex].GetValue()]
1350 Цикл — for (size_t MorphTargetIndex = 0; MorphTargetIndex < Source.NumberOfMorphTargets; MorphTargetIndex++)
1352   Перебор — for (const TPair<FVertexID, FVertexID>& Entry : SourceToTargetVertexIDMap)
1354     Записывает в Target.MorphPositionDeltas[MorphTargetIndex][Entry.Value] значение Source.MorphPositionDeltas[MorphTargetIndex][Entry.Key]
1359 Цикл — for (size_t MorphTargetIndex = 0; MorphTargetIndex < Source.NumberOfMorphTargets; MorphTargetIndex++)
1361   Если (Source.MorphNormalDeltas[MorphTargetIndex].IsValid())
1363     Перебор — for (const TPair<int32, int32>& Entry : SourceToTargetVertexInstanceIDs)
1365       Записывает в Target.MorphNormalDeltas[MorphTargetIndex][Entry.Value] значение Source.MorphNormalDeltas[MorphTargetIndex][Entry.Key]
1371 Перебор — for (const FSourceGeometryPartID GeometryPartID : Source.MeshAttributes.SourceGeometryParts().GetElementIDs())
1373   Объявляет — FName Name = Source.GeometryPartNames.Get(GeometryPartID);
1374   Объявляет — TArrayView<const int32> OffsetAndCount = Source.GeometryPartVertexOffsetAndCounts.Get(GeometryPartID);
1376   Объявляет — FSourceGeometryPartID PartID = Target.MeshAttributes.CreateSourceGeometryPart();
1378   Вызывает Target.GeometryPartNames.Set(PartID, Name)
1379   Вызывает Target.GeometryPartVertexOffsetAndCounts.Set(PartID, { OffsetAndCount[0], OffsetAndCount[1]})
```

<a id="sym-1553938"></a>

## FSkeletalMeshOperations::FixVertexInstanceStructure::FMeshAttributesHelper::FMeshAttributesHelper

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1181 · function

```
FSkeletalMeshOperations::FixVertexInstanceStructure::FMeshAttributesHelper::FMeshAttributesHelper(FMeshDescription & SourceMeshDescription,const FMeshDescription * MeshDescriptionTemplate=nullptr)
```

AST · строки 1181–1232

```
1182 Инициализирует — : MeshAttributes(SourceMeshDescription)
1184 Если (MeshDescriptionTemplate)
1186   Вызывает MeshAttributes.Register()
1188   Объявляет — FSkeletalMeshConstAttributes TemplateAttributes(*MeshDescriptionTemplate);
1189   Если (TemplateAttributes.GetPolygonObjectNames().IsValid())
1191     Вызывает MeshAttributes.RegisterPolygonObjectNameAttribute()
1193   Если (TemplateAttributes.HasSourceGeometryParts())
1195     Вызывает MeshAttributes.RegisterSourceGeometryPartsAttributes()
1198   Перебор — for (const FName& MorphTargetName : TemplateAttributes.GetMorphTargetNames())
1200     Вызывает MeshAttributes.RegisterMorphTargetAttribute(MorphTargetName, TemplateAttributes.HasMorphTargetNormalsAttribute(MorphTargetName))
1204 Записывает в PolygonGroupMaterialSlotNames значение MeshAttributes.GetPolygonGroupMaterialSlotNames()
1206 Записывает в Positions значение MeshAttributes.GetVertexPositions()
1207 Записывает в SkinWeights значение MeshAttributes.GetVertexSkinWeights()
1209 Записывает в Normals значение MeshAttributes.GetVertexInstanceNormals()
1210 Записывает в Tangents значение MeshAttributes.GetVertexInstanceTangents()
1211 Записывает в BinormalSigns значение MeshAttributes.GetVertexInstanceBinormalSigns()
1212 Записывает в Colors значение MeshAttributes.GetVertexInstanceColors()
1213 Записывает в UVs значение MeshAttributes.GetVertexInstanceUVs()
1215 Записывает в PolygonObjectNames значение MeshAttributes.GetPolygonObjectNames()
1217 Записывает в GeometryPartNames значение MeshAttributes.GetSourceGeometryPartNames()
1218 Записывает в GeometryPartVertexOffsetAndCounts значение MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts()
1220 Записывает в NumUVChannels значение UVs.GetNumChannels()
1222 Записывает в MorphTargetNames значение MeshAttributes.GetMorphTargetNames()
1224 Записывает в NumberOfMorphTargets значение MorphTargetNames.Num()
1225 Вызывает MorphPositionDeltas.Reserve(NumberOfMorphTargets)
1226 Вызывает MorphNormalDeltas.Reserve(NumberOfMorphTargets)
1227 Перебор — for (const FName& MorphTargetName : MorphTargetNames)
1229   Вызывает MorphPositionDeltas.Add(MeshAttributes.GetVertexMorphPositionDelta(MorphTargetName))
1230   Вызывает MorphNormalDeltas.Add(MeshAttributes.GetVertexInstanceMorphNormalDelta(MorphTargetName))
```

<a id="sym-1553939"></a>

## FSkeletalMeshOperations::FixVertexInstanceStructure::__anonc1a666ce0a02

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1282 · function

```
FSkeletalMeshOperations::FixVertexInstanceStructure::__anonc1a666ce0a02(FVertexInstanceID SourceVertexInstanceID, FVertexInstanceID TargetVertexInstanceID)
```

Лямбда AST · строки 1282–1291

```
1281 Захват лямбды — [&]
1283 Записывает в Target.Normals[TargetVertexInstanceID] значение Source.Normals[SourceVertexInstanceID]
1284 Записывает в Target.Tangents[TargetVertexInstanceID] значение Source.Tangents[SourceVertexInstanceID]
1285 Записывает в Target.BinormalSigns[TargetVertexInstanceID] значение Source.BinormalSigns[SourceVertexInstanceID]
1286 Записывает в Target.Colors[TargetVertexInstanceID] значение Source.Colors[SourceVertexInstanceID]
1287 Цикл — for (int32 UVIndex = 0; UVIndex < Source.NumUVChannels; ++UVIndex)
1289   Вызывает Target.UVs.Set(TargetVertexInstanceID, UVIndex, Source.UVs.Get(SourceVertexInstanceID, UVIndex))
```

<a id="sym-1553940"></a>

## FSkeletalMeshOperations::ValidateFixComputeMeshDescriptionData

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1383 · function

```
void FSkeletalMeshOperations::ValidateFixComputeMeshDescriptionData(FMeshDescription & MeshDescription,const TArray<uint32> & FaceSmoothingMasks,int32 LODIndex,const bool bComputeWeightedNormals,const FString & SkeletalMeshPath)
```

AST · строки 1383–1424

```
1394 Вызывает FSkeletalMeshOperations::ConvertSmoothGroupToHardEdges(FaceSmoothingMasks, MeshDescription)
1397 Вызывает FSkeletalMeshOperations::ValidateAndFixData(MeshDescription, SkeletalMeshPath)
1399 Объявляет — bool bHasInvalidNormals, bHasInvalidTangents;
1400 Вызывает FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents(MeshDescription, bHasInvalidNormals, bHasInvalidTangents)
1401 Если (bHasInvalidNormals || bHasInvalidTangents)
1404   Вызывает FSkeletalMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription, UE_SMALL_NUMBER, !SkeletalMeshPath.IsEmpty() ? *SkeletalMeshPath : nullptr)
1406   Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::None;
1407   Если (bComputeWeightedNormals)
1409     Обновляет ComputeNTBsOptions операцией |= с EComputeNTBsFlags::WeightedNTBs
1414   Вызывает FSkeletalMeshOperations::ComputeTangentsAndNormals(MeshDescription, ComputeNTBsOptions)
1417   Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Normal)
1418   Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Tangent)
1419   Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Binormal)
1422 Вызывает MeshDescription.RebuildIndexers()
```

<a id="sym-1553941"></a>

## FSkeletalMeshOperations::ValidateAndFixInfluences

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1426 · function

```
void FSkeletalMeshOperations::ValidateAndFixInfluences(FMeshDescription & MeshDescription,bool & bOutInfluenceCountLimitHit)
```

AST · строки 1426–1495

```
1433 Объявляет — FSkeletalMeshAttributes MeshAttributes(MeshDescription);
1434 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttributes.GetVertexSkinWeights();
1436 Записывает в bOutInfluenceCountLimitHit значение false
1438 Если (!VertexSkinWeights.IsValid())
1440   Завершает вызов без значения
1443 Перебор — for (FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
1445   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(VertexID);
1446   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
1448   Если (InfluenceCount == 0)
1450     Вызывает VertexSkinWeights.Set(VertexID, { UE::AnimationCore::FBoneWeight(0, 1.f) })
1451     Переходит к следующей итерации — continue;
1454   Объявляет — TArray<UE::AnimationCore::FBoneWeight> BoneWeightArray;
1455   Вызывает BoneWeightArray.Reserve(InfluenceCount)
1457   Объявляет — float TotalWeight = 0.0f;
1458   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
1460     Вызывает BoneWeightArray.Add(BoneWeights[InfluenceIndex])
1461     Обновляет TotalWeight операцией += с BoneWeights[InfluenceIndex].GetWeight()
1464   Если (InfluenceCount && (TotalWeight != 1.0f))
1466     Объявляет — float OneOverTotalWeight = 1.f / TotalWeight;
1468     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
1470       Вызывает BoneWeightArray[InfluenceIndex].SetWeight(BoneWeights[InfluenceIndex].GetWeight() * OneOverTotalWeight)
1474   Если (InfluenceCount > MAX_TOTAL_INFLUENCES)
1476     Записывает в bOutInfluenceCountLimitHit значение true
1479   Вызывает BoneWeightArray.Sort([](const UE::AnimationCore::FBoneWeight& A, const UE::AnimationCore::FBoneWeight& B) { if (A.GetWeight() < B.GetWeight()) return false; else if (A.GetWeight() > B.GetWeight()) return true; else if (A.GetBoneIndex() > B.GetBoneIndex()) return false; else if (A.GetBoneIndex() < B.GetBoneIndex()) return true; else return false; })
1489   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
1491     Вызывает BoneWeights[InfluenceIndex].SetBoneIndex(BoneWeightArray[InfluenceIndex].GetBoneIndex())
1492     Вызывает BoneWeights[InfluenceIndex].SetRawWeight(BoneWeightArray[InfluenceIndex].GetRawWeight())
```

<a id="sym-1553942"></a>

## FSkeletalMeshOperations::ValidateAndFixInfluences::__anonc1a666ce0b02

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1480 · function

```
FSkeletalMeshOperations::ValidateAndFixInfluences::__anonc1a666ce0b02(const UE::AnimationCore::FBoneWeight& A, const UE::AnimationCore::FBoneWeight& B)
```

Лямбда AST · строки 1480–1486

```
1479 Захват лямбды — []
1481 Если (A.GetWeight() < B.GetWeight())
1481   Возвращает false
1482 Иначе
1482   Если (A.GetWeight() > B.GetWeight())
1482     Возвращает true
1483   Иначе
1483     Если (A.GetBoneIndex() > B.GetBoneIndex())
1483       Возвращает false
1484     Иначе
1484       Если (A.GetBoneIndex() < B.GetBoneIndex())
1484         Возвращает true
1485       Иначе
1485         Возвращает false
```

<a id="sym-1553943"></a>

## RigApplicationHelpers::FVertexInfo::FVertexInfo

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1504 · function

```
RigApplicationHelpers::FVertexInfo::FVertexInfo(const FVector3f & InPosition,const FVertexID InVertexID)
```

AST · строки 1504–1508

```
1505 Инициализирует — : Position(InPosition) , VertexID(InVertexID)
1507 Пустое тело функции.
```

<a id="sym-1553944"></a>

## RigApplicationHelpers::FVertexInfoOctreeSemantics::GetBoundingBox

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1528 · function

```
FBoxCenterAndExtent RigApplicationHelpers::FVertexInfoOctreeSemantics::GetBoundingBox(const FVertexInfo & Element)
```

AST · строки 1528–1531

```
1530 Возвращает FBoxCenterAndExtent(FVector(Element.Position), FVector::ZeroVector)
```

<a id="sym-1553945"></a>

## RigApplicationHelpers::FVertexInfoOctreeSemantics::AreElementsEqual

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1541 · function

```
bool RigApplicationHelpers::FVertexInfoOctreeSemantics::AreElementsEqual(const FVertexInfo & A,const FVertexInfo & B)
```

AST · строки 1541–1544

```
1543 Возвращает (A.Position == B.Position && A.VertexID == B.VertexID)
```

<a id="sym-1553946"></a>

## RigApplicationHelpers::FVertexInfoOctreeSemantics::SetElementId

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1547 · function

```
void RigApplicationHelpers::FVertexInfoOctreeSemantics::SetElementId(const FVertexInfo & Element,FOctreeElementId2 Id)
```

AST · строки 1547–1549

```
1548 Пустое тело функции.
```

<a id="sym-1553947"></a>

## RigApplicationHelpers::FIndexAndZ::FIndexAndZ

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1560 · function

```
RigApplicationHelpers::FIndexAndZ::FIndexAndZ(int32 InIndex,const FVector3f & V)
```

AST · строки 1560–1564

```
1562 Записывает в Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
1563 Записывает в Index значение InIndex
```

<a id="sym-1553948"></a>

## RigApplicationHelpers::FCompareIndexAndZ::operator ()

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1570 · function

```
bool RigApplicationHelpers::FCompareIndexAndZ::operator ()(FIndexAndZ const & A,FIndexAndZ const & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 1570–1570

```
1570 Возвращает A.Z < B.Z
```

<a id="sym-1553949"></a>

## RigApplicationHelpers::PointsEqual

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1573 · function

```
bool RigApplicationHelpers::PointsEqual(const FVector3f & V1,const FVector3f & V2,float ComparisonThreshold)
```

AST · строки 1573–1582

```
1575 Если (FMath::Abs(V1.X - V2.X) > ComparisonThreshold || FMath::Abs(V1.Y - V2.Y) > ComparisonThreshold || FMath::Abs(V1.Z - V2.Z) > ComparisonThreshold)
1579   Возвращает false
1581 Возвращает true
```

<a id="sym-1553950"></a>

## RigApplicationHelpers::FindMatchingPositionVertexIndexes

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1584 · function

```
void RigApplicationHelpers::FindMatchingPositionVertexIndexes(const FVector3f & Position,const TArray<FIndexAndZ> & SortedPositions,TVertexAttributesRef<const FVector3f> RigVertexPositions,float ComparisonThreshold,TArray<int32> & OutResults)
```

AST · строки 1584–1663

```
1589 Объявляет — int32 SortedPositionNumber = SortedPositions.Num();
1590 Вызывает OutResults.Empty()
1591 Если (SortedPositionNumber == 0)
1594   Завершает вызов без значения
1596 Объявляет — FIndexAndZ PositionIndexAndZ(INDEX_NONE, Position);
1597 Объявляет — int32 SortedIndex;
1598 Объявляет — int32 LastTopIndex = SortedPositions.Num();
1599 Объявляет — int32 LastBottomIndex = 0;
1602 Объявляет — double Increments = ((double)SortedPositions[SortedPositionNumber - 1].Z - (double)SortedPositions[0].Z) / (double)SortedPositionNumber;
1605 Если (!FMath::IsNearlyZero(Increments))
1607   Записывает в SortedIndex значение FMath::RoundToInt(((double)PositionIndexAndZ.Z - (double)SortedPositions[0].Z) / Increments)
1609 Иначе
1611   Записывает в SortedIndex значение LastTopIndex
1615 Цикл — for (int32 SearchIterationCount = 0; SortedPositions.IsValidIndex(SortedIndex); ++SearchIterationCount)
1617   Если (LastTopIndex - LastBottomIndex < 5)
1619     Выходит из ближайшего цикла или switch — break;
1621   Если (FMath::Abs(PositionIndexAndZ.Z - SortedPositions[SortedIndex].Z) < ComparisonThreshold)
1624     Записывает в LastTopIndex значение SortedIndex
1625     Записывает в SortedIndex значение LastBottomIndex + ((LastTopIndex - LastBottomIndex) / 2)
1626     Если (SortedIndex <= LastBottomIndex)
1628       Выходит из ближайшего цикла или switch — break;
1631   Иначе
1631     Если (PositionIndexAndZ.Z > SortedPositions[SortedIndex].Z + ComparisonThreshold)
1633       Записывает в LastBottomIndex значение SortedIndex
1634       Записывает в SortedIndex значение SortedIndex + FMath::Max(((LastTopIndex - SortedIndex) / 2), 1)
1636     Иначе
1638       Записывает в LastTopIndex значение SortedIndex
1639       Записывает в SortedIndex значение SortedIndex - FMath::Max(((SortedIndex - LastBottomIndex) / 2), 1)
1645 Цикл — for (int32 i = LastBottomIndex; i < SortedPositionNumber; i++)
1648   Если (PositionIndexAndZ.Z > SortedPositions[i].Z + ComparisonThreshold)
1650     Переходит к следующей итерации — continue;
1653   Если (SortedPositions[i].Z > PositionIndexAndZ.Z + ComparisonThreshold)
1654     Выходит из ближайшего цикла или switch — break;
1657   Объявляет — const FVector3f& PositionA = RigVertexPositions[SortedPositions[i].Index];
1658   Если (PointsEqual(PositionA, Position, ComparisonThreshold))
1660     Вызывает OutResults.Add(SortedPositions[i].Index)
```

<a id="sym-1553951"></a>

## RigApplicationHelpers::GetSmallestDeltaBetweenTriangleLists

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1665 · function

```
float RigApplicationHelpers::GetSmallestDeltaBetweenTriangleLists(TArray<const FTriangleID> * RigTriangles,TArray<const FTriangleID> * GeoTriangles,TTriangleAttributesRef<TArrayView<const FVertexID>> RigTriangleVertices,TTriangleAttributesRef<TArrayView<const FVertexID>> GeoTriangleVertices,TVertexAttributesRef<const FVector3f> RigVertexPositions,TVertexAttributesRef<const FVector3f> GeoVertexPositions)
```

AST · строки 1665–1696

```
1669 Объявляет — float SmallestTriangleDeltaSum = FLT_MAX;
1671 Перебор — for (const FTriangleID& RigTriangle : *RigTriangles)
1673   Объявляет — const FVector3f RigPointA = RigVertexPositions[RigTriangleVertices[RigTriangle][0]];
1674   Объявляет — const FVector3f RigPointB = RigVertexPositions[RigTriangleVertices[RigTriangle][1]];
1675   Объявляет — const FVector3f RigPointC = RigVertexPositions[RigTriangleVertices[RigTriangle][2]];
1677   Перебор — for (const FTriangleID& GeoTriangle : *GeoTriangles)
1679     Объявляет — const FVector3f GeoPointA = GeoVertexPositions[GeoTriangleVertices[GeoTriangle][0]];
1680     Объявляет — const FVector3f GeoPointB = GeoVertexPositions[GeoTriangleVertices[GeoTriangle][1]];
1681     Объявляет — const FVector3f GeoPointC = GeoVertexPositions[GeoTriangleVertices[GeoTriangle][2]];
1683     Объявляет — float TriangleDeltaSum = (GeoPointA - RigPointA).Size() + (GeoPointB - RigPointB).Size() + (GeoPointC - RigPointC).Size();
1688     Если (SmallestTriangleDeltaSum > TriangleDeltaSum)
1690       Записывает в SmallestTriangleDeltaSum значение TriangleDeltaSum
1695 Возвращает SmallestTriangleDeltaSum
```

<a id="sym-1553952"></a>

## RigApplicationHelpers::FindNearestVertexIndices

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1698 · function

```
void RigApplicationHelpers::FindNearestVertexIndices(TVertexInfoPosOctree & VertexInfoPosOctree,const FVector3f & SearchPosition,TArray<FVertexInfo> & OutNearestVertices)
```

AST · строки 1698–1729

```
1700 Вызывает OutNearestVertices.Empty()
1701 Объявляет — const float OctreeExtent = VertexInfoPosOctree.GetRootBounds().Extent.Size3();
1703 Объявляет — FVector Extend(FMath::Max(UE_KINDA_SMALL_NUMBER, OctreeExtent * 0.005f));
1711 Цикл — for (int32 PassIndex = 0; PassIndex < 5; ++PassIndex)
1714   Вызывает VertexInfoPosOctree.FindElementsWithBoundsTest(FBoxCenterAndExtent((FVector)SearchPosition, Extend), [&OutNearestVertices](const FVertexInfo& VertexInfo) { // Add all of the elements in the current node to the list of points to consider for closest point calculations OutNearestVertices.Add(VertexInfo); })
1719   Если (OutNearestVertices.Num() == 0)
1721     Объявляет — float ExtentPercent = 0.05f * ((float)PassIndex + 1.0f);
1722     Записывает в Extend значение FVector(FMath::Max(UE_KINDA_SMALL_NUMBER, OctreeExtent * ExtentPercent))
1724   Иначе
1726     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1553953"></a>

## RigApplicationHelpers::FindNearestVertexIndices::__anonc1a666ce0f02

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1715 · function

```
RigApplicationHelpers::FindNearestVertexIndices::__anonc1a666ce0f02(const FVertexInfo& VertexInfo)
```

Лямбда AST · строки 1715–1718

```
1714 Захват лямбды — [&OutNearestVertices]
1717 Вызывает OutNearestVertices.Add(VertexInfo)
```

<a id="sym-1553954"></a>

## FSkeletalMeshOperations::ApplyRigToGeo

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1732 · function

```
void FSkeletalMeshOperations::ApplyRigToGeo(FMeshDescription & RigMeshDescription,FMeshDescription & GeoMeshDescription)
```

AST · строки 1732–1926

```
1742 Объявляет — using namespace RigApplicationHelpers;
1744 Объявляет — FSkeletalMeshAttributes RigAttributes(RigMeshDescription);
1745 Объявляет — FSkeletalMeshAttributes GeoAttributes(GeoMeshDescription);
1747 Объявляет — TMap<const FVertexID, TArray<const FTriangleID>> RigVertexToTriangleIDs;
1748 Объявляет — TMap<const FVertexID, TArray<const FTriangleID>> GeoVertexToTriangleIDs;
1750 Объявляет — TTriangleAttributesRef<TArrayView<const FVertexID>> RigTriangleVertices = RigAttributes.GetTriangleVertexIndices();
1751 Объявляет — TTriangleAttributesRef<TArrayView<const FVertexID>> GeoTriangleVertices = GeoAttributes.GetTriangleVertexIndices();
1753 Объявляет — TVertexAttributesRef<const FVector3f> RigVertexPositions = RigAttributes.GetVertexPositions();
1754 Объявляет — TVertexAttributesRef<const FVector3f> GeoVertexPositions = GeoAttributes.GetVertexPositions();
1757 Перебор — for (FTriangleID TriangleID : RigMeshDescription.Triangles().GetElementIDs())
1759   Объявляет — TArrayView<const FVertexID> VertexIndices = RigTriangleVertices[TriangleID];
1761   Перебор — for (const FVertexID& VertexID : VertexIndices)
1763     Объявляет — TArray<const FTriangleID>& Triangles = RigVertexToTriangleIDs.FindOrAdd(VertexID);
1764     Вызывает Triangles.Add(TriangleID)
1767 Перебор — for (FTriangleID TriangleID : GeoMeshDescription.Triangles().GetElementIDs())
1769   Объявляет — TArrayView<const FVertexID> VertexIndices = GeoTriangleVertices[TriangleID];
1771   Перебор — for (const FVertexID& VertexID : VertexIndices)
1773     Объявляет — TArray<const FTriangleID>& Triangles = GeoVertexToTriangleIDs.FindOrAdd(VertexID);
1774     Вызывает Triangles.Add(TriangleID)
1779 Объявляет — FBox3f Bounds(ForceInitToZero);
1781 Перебор — for (const FVertexID VertexID : RigMeshDescription.Vertices().GetElementIDs())
1783   Объявляет — const FVector3f& Position = RigVertexPositions[VertexID];
1784   Обновляет Bounds операцией += с Position
1786 Перебор — for (const FVertexID VertexID : GeoMeshDescription.Vertices().GetElementIDs())
1788   Объявляет — const FVector3f& Position = GeoVertexPositions[VertexID];
1789   Обновляет Bounds операцией += с Position
1793 Объявляет — TVertexInfoPosOctree RigVertPosOctree(FVector(Bounds.GetCenter()), Bounds.GetExtent().GetMax());
1794 Объявляет — TArray<FIndexAndZ> SortedPositions;
1798 Перебор — for (const FVertexID VertexID : RigMeshDescription.Vertices().GetElementIDs())
1800   Объявляет — const FVector3f& Position = RigVertexPositions[VertexID];
1801   Вызывает RigVertPosOctree.AddElement(FVertexInfo(Position, VertexID))
1802   Вызывает SortedPositions.Add(FIndexAndZ(VertexID.GetValue(), Position))
1805 Вызывает SortedPositions.Sort(FCompareIndexAndZ())
1808 Объявляет — TMap<int32, int32> GeoToRigMap;
1809 Вызывает GeoToRigMap.Reserve(RigMeshDescription.Vertices().Num())
1811 Перебор — for (const FVertexID VertexID : GeoMeshDescription.Vertices().GetElementIDs())
1813   Объявляет — TArray<const FTriangleID>* GeoTriangles = GeoVertexToTriangleIDs.Find(VertexID);
1815   Если (!GeoTriangles)
1817     Переходит к следующей итерации — continue;
1820   Объявляет — const FVector3f& SearchPosition = GeoVertexPositions[VertexID];
1828   Объявляет — TArray<int32> VertexCandidates;
1829   Вызывает FindMatchingPositionVertexIndexes(SearchPosition, SortedPositions, RigVertexPositions, UE_THRESH_POINTS_ARE_SAME, VertexCandidates)
1834   Объявляет — bool bFoundMatch = false;
1836   Если (VertexCandidates.Num() > 0)
1838     Объявляет — int32 BestVertexIndexCandidate = INDEX_NONE;
1839     Объявляет — float LowestTriangleDeltaSum = 0;
1841     Перебор — for (int32 VertexCandidate : VertexCandidates)
1843       Объявляет — TArray<const FTriangleID>* RigTriangles = RigVertexToTriangleIDs.Find(VertexCandidate);
1845       Если (!RigTriangles)
1847         Переходит к следующей итерации — continue;
1850       Объявляет — float CandidateSmallestTriangleDelta = GetSmallestDeltaBetweenTriangleLists(RigTriangles, GeoTriangles, RigTriangleVertices, GeoTriangleVertices, RigVertexPositions, GeoVertexPositions);
1852       Если (BestVertexIndexCandidate == INDEX_NONE || LowestTriangleDeltaSum > CandidateSmallestTriangleDelta)
1854         Записывает в BestVertexIndexCandidate значение VertexCandidate
1855         Записывает в LowestTriangleDeltaSum значение CandidateSmallestTriangleDelta
1859     Если (BestVertexIndexCandidate != INDEX_NONE)
1861       Вызывает GeoToRigMap.Add(VertexID, BestVertexIndexCandidate)
1862       Записывает в bFoundMatch значение true
1866   Если (!bFoundMatch)
1871     Объявляет — int32 BestVertexIndexCandidate = INDEX_NONE;
1872     Объявляет — float LowestTriangleDeltaSum = 0;
1874     Объявляет — TArray<FVertexInfo> NearestVertices;
1875     Вызывает FindNearestVertexIndices(RigVertPosOctree, SearchPosition, NearestVertices)
1877     Перебор — for (const FVertexInfo& VertexInfoCandidate : NearestVertices)
1879       Объявляет — int32 VertexCandidate = VertexInfoCandidate.VertexID;
1880       Объявляет — TArray<const FTriangleID>* RigTriangles = RigVertexToTriangleIDs.Find(VertexCandidate);
1882       Если (!RigTriangles)
1884         Переходит к следующей итерации — continue;
1887       Объявляет — float CandidateSmallestTriangleDelta = GetSmallestDeltaBetweenTriangleLists(RigTriangles, GeoTriangles, RigTriangleVertices, GeoTriangleVertices, RigVertexPositions, GeoVertexPositions);
1889       Если (BestVertexIndexCandidate == INDEX_NONE || LowestTriangleDeltaSum > CandidateSmallestTriangleDelta)
1891         Записывает в BestVertexIndexCandidate значение VertexCandidate
1892         Записывает в LowestTriangleDeltaSum значение CandidateSmallestTriangleDelta
1896     Если (BestVertexIndexCandidate != INDEX_NONE)
1898       Вызывает GeoToRigMap.Add(VertexID, BestVertexIndexCandidate)
1903 Объявляет — FSkinWeightsVertexAttributesRef RigVertexSkinWeights = RigAttributes.GetVertexSkinWeights();
1904 Объявляет — FSkinWeightsVertexAttributesRef GeoVertexSkinWeights = GeoAttributes.GetVertexSkinWeights();
1905 Перебор — for (const FVertexID VertexID : GeoMeshDescription.Vertices().GetElementIDs())
1907   Объявляет — const int32* RigVertexID = GeoToRigMap.Find(VertexID);
1909   Если (RigVertexID)
1911     Объявляет — FVertexBoneWeights VertexBoneWeights = RigVertexSkinWeights.Get(*RigVertexID);
1913     Объявляет — TArray<UE::AnimationCore::FBoneWeight> BoneWeights;
1914     Перебор — for (const UE::AnimationCore::FBoneWeight BoneWeight : VertexBoneWeights)
1916       Вызывает BoneWeights.Add(BoneWeight)
1918     Вызывает GeoVertexSkinWeights.Set(VertexID, BoneWeights)
1920   Иначе
1923     Вызывает GeoVertexSkinWeights.Set(VertexID, { UE::AnimationCore::FBoneWeight(0, 1.f) })
```

<a id="sym-1553955"></a>

## FSkeletalMeshOperations::PruneBoneWeights

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1928 · function

```
void FSkeletalMeshOperations::PruneBoneWeights(FMeshDescription & InOutMeshDescription,const UE::AnimationCore::FBoneWeightsSettings & InBoneWeightSettings,TConstArrayView<FName> InProfileNames)
```

AST · строки 1928–1960

```
1934 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
1935 Объявляет — TArray<FName> ProfileNames = Attributes.GetSkinWeightProfileNames();
1937 Если (!InProfileNames.IsEmpty())
1939   Записывает в ProfileNames значение ProfileNames.FilterByPredicate([&InProfileNames](const FName ProfileName) -> bool { return InProfileNames.Contains(ProfileName); })
1945 Вызывает ParallelFor(ProfileNames.Num(), [&InOutMeshDescription, &InBoneWeightSettings, &ProfileNames](int32 ProfileIndex) { using namespace UE::AnimationCore; const FName ProfileName = ProfileNames[ProfileIndex]; FSkeletalMeshAttributes Attributes(InOutMeshDescription); FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName); for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs()) { FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID); VertexBoneWeights.Renormalize(InBoneWeightSettings); } })
```

<a id="sym-1553956"></a>

## FSkeletalMeshOperations::PruneBoneWeights::__anonc1a666ce1002

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1940 · function

```
bool FSkeletalMeshOperations::PruneBoneWeights::__anonc1a666ce1002(const FName ProfileName)
```

Лямбда AST · строки 1940–1942

```
1939 Захват лямбды — [&InProfileNames]
1941 Возвращает InProfileNames.Contains(ProfileName)
```

<a id="sym-1553957"></a>

## FSkeletalMeshOperations::PruneBoneWeights::__anonc1a666ce1102

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1946 · function

```
FSkeletalMeshOperations::PruneBoneWeights::__anonc1a666ce1102(int32 ProfileIndex)
```

Лямбда AST · строки 1946–1959

```
1945 Захват лямбды — [&InOutMeshDescription, &InBoneWeightSettings, &ProfileNames]
1947 Объявляет — using namespace UE::AnimationCore;
1949 Объявляет — const FName ProfileName = ProfileNames[ProfileIndex];
1950 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
1951 Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName);
1953 Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
1955   Объявляет — FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID);
1957   Вызывает VertexBoneWeights.Renormalize(InBoneWeightSettings)
```

<a id="sym-1553958"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1963 · function

```
void FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount(FMeshDescription & InOutMeshDescription,const int32 InMaxBoneCount,TConstArrayView<FName> InProfileNames)
```

AST · строки 1963–2273

```
1969 Если (InOutMeshDescription.Triangles().Num() == 0)
1971   Завершает вызов без значения
1975 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
1976 Если (!Attributes.HasBones() || Attributes.GetNumBones() <= InMaxBoneCount)
1978   Завершает вызов без значения
1981 Объявляет — TArray<FName> ProfileNames = Attributes.GetSkinWeightProfileNames();
1983 Если (!InProfileNames.IsEmpty())
1985   Записывает в ProfileNames значение ProfileNames.FilterByPredicate([&InProfileNames](const FName ProfileName) -> bool { return InProfileNames.Contains(ProfileName); })
1991 Объявляет — TArray<FSkinWeightsVertexAttributesRef> SkinWeightAttributes;
1992 Перебор — for (FName ProfileName : ProfileNames)
1994   Вызывает SkinWeightAttributes.Add(Attributes.GetVertexSkinWeights(ProfileName))
1997 Операция — struct FTrianglePatch { TArray<FTriangleID> Triangles; TSet<FBoneIndexType> UniqueBoneSet; }
2003 Объявляет — TArray<TArray<FTrianglePatch>> TrianglePatchGroups;
2004 Объявляет — TArray<TArrayView<const FTriangleID>> GroupedTriangles;
2006 Вызывает TrianglePatchGroups.SetNum(InOutMeshDescription.PolygonGroups().GetArraySize())
2007 Вызывает GroupedTriangles.SetNum(InOutMeshDescription.PolygonGroups().GetArraySize())
2009 Перебор — for (FPolygonGroupID PolygonGroupID: InOutMeshDescription.PolygonGroups().GetElementIDs())
2011   Записывает в GroupedTriangles[PolygonGroupID] значение InOutMeshDescription.GetPolygonGroupTriangles(PolygonGroupID)
2016 Вызывает ParallelFor(InOutMeshDescription.PolygonGroups().GetArraySize(), [&TrianglePatchGroups, &GroupedTriangles, &Mesh=InOutMeshDescription, &SkinWeightAttributes, InMaxBoneCount](int32 InGroupIndex) -> void { FPolygonGroupID PolygonGroupID(InGroupIndex); if (!Mesh.PolygonGroups().IsValid(PolygonGroupID)) { return; } TArrayView<const FTriangleID> GroupTriangles = GroupedTriangles[InGroupIndex]; if (GroupTriangles.IsEmpty()) { return; } TBitArray<> VisitedTriangles; TDeque<FTriangleID> TriangleQueue; VisitedTriangles.SetNum(Mesh.Triangles().GetArraySize(), false); int32 CurrentTriangleIndex = 0; TriangleQueue.PushLast(GroupTriangles[CurrentTriangleIndex]); VisitedTriangles[GroupTriangles[CurrentTriangleIndex]] = true; CurrentTriangleIndex++; TSet<FBoneIndexType> TriangleBoneSet; auto PopulateBoneSetForTriangle = [&SkinWeightAttributes, &Mesh, &TriangleBoneSet](FTriangleID InTriangleID) -> void { TriangleBoneSet.Empty(); for (const FVertexID VertexID: Mesh.GetTriangleVertices(InTriangleID)) { for (FSkinWeightsVertexAttributesRef SkinWeightAttribute: SkinWeightAttributes) { for (UE::AnimationCore::FBoneWeight BoneWeight: SkinWeightAttribute.Get(VertexID)) { TriangleBoneSet.Add(BoneWeight.GetBoneIndex()); } } } }; while (!TriangleQueue.IsEmpty()) { FTriangleID TriangleID = TriangleQueue.First(); TriangleQueue.PopFirst(); FPolygonGroupID GroupID = Mesh.GetTrianglePolygonGroup(TriangleID); TArray<FTrianglePatch>& PatchListForGroup = TrianglePatchGroups[GroupID]; if (PatchListForGroup.IsEmpty()) { PatchListForGroup.AddDefaulted(); } FTrianglePatch& CurrentPatch = PatchListForGroup.Last(); PopulateBoneSetForTriangle(TriangleID); if (CurrentPatch.UniqueBoneSet.Includes(TriangleBoneSet)) { CurrentPatch.Triangles.Add(TriangleID); } else { // If the union of the patch's bone set and the triangle's bone set exceeds the maximum, start a new patch // and reset the triangle queue. That way we can start a new seed patch that grows radially from the seed // triangle, rather than just cleaning up whatever disjointed triangles might remain in the queue. TSet<FBoneIndexType> CombinedBoneSet = CurrentPatch.UniqueBoneSet; CombinedBoneSet.Append(TriangleBoneSet); if (CombinedBoneSet.Num() > InMaxBoneCount) { FTrianglePatch& NewPatch = PatchListForGroup.AddDefaulted_GetRef(); NewPatch.UniqueBoneSet = TriangleBoneSet; NewPatch.Triangles.Add(TriangleID); // Mark all triangles in the queue as unvisited before we clear it. for (const FTriangleID QueuedTriangleID: TriangleQueue) { VisitedTriangles[QueuedTriangleID] = false; } TriangleQueue.Empty(); } else { CurrentPatch.UniqueBoneSet = MoveTemp(CombinedBoneSet); CurrentPatch.Triangles.Add(TriangleID); } } // First try to find neighbors of the same polygon group ID and add them to the queue. // The reason we stick with same polygon group ID is so that we can try to maintain as // large of a contiguous patch as possible. If we just spread over all possible polygon IDs // the traversal would end up being more disjointed. for (FEdgeID EdgeID : Mesh.GetTriangleEdges(TriangleID)) { for (FTriangleID ConnectedTriangleID : Mesh.GetEdgeConnectedTriangleIDs(EdgeID)) { if (ConnectedTriangleID != TriangleID && !VisitedTriangles[ConnectedTriangleID]) { FPolygonGroupID ConnectedGroupID = Mesh.GetTrianglePolygonGroup(ConnectedTriangleID); if (ConnectedGroupID == GroupID) { TriangleQueue.PushLast(ConnectedTriangleID); VisitedTriangles[ConnectedTriangleID] = true; } } } } // We didn't find a neighboring triangle to add. Go down the list of triangles until we find one we haven't // visited yet. if (TriangleQueue.IsEmpty()) { while (CurrentTriangleIndex < GroupTriangles.Num() && VisitedTriangles[GroupTriangles[CurrentTriangleIndex]]) { ++CurrentTriangleIndex; } if (CurrentTriangleIndex != GroupTriangles.Num()) { // Create a new patch group for this new set of triangles. This helps with merging later. PatchListForGroup.AddDefaulted(); TriangleQueue.PushLast(GroupTriangles[CurrentTriangleIndex]); VisitedTriangles[GroupTriangles[CurrentTriangleIndex]] = true; ++CurrentTriangleIndex; } } } })
2145 Вызывает ParallelFor(TrianglePatchGroups.Num(), [&TrianglePatchGroups, InMaxBoneCount](int32 InGroupIndex) { TArray<FTrianglePatch>& PatchListForGroup = TrianglePatchGroups[InGroupIndex]; if (PatchListForGroup.Num() <= 1) { return; } // Iteratively go through each patch pair, calculate a distance score between them and merge patches with // the lowest score until we run out of patches to merge. TArray<TPair<int32 /* Patch Index */, int32 /* Distance Score */>> CandidatePatchDistances; CandidatePatchDistances.Reserve(PatchListForGroup.Num()); for (int32 PatchIndexA = 0; PatchIndexA < (PatchListForGroup.Num() - 1); ++PatchIndexA) { FTrianglePatch& TargetPatch = PatchListForGroup[PatchIndexA]; if (TargetPatch.Triangles.IsEmpty()) { continue; } CandidatePatchDistances.Empty(); for (int32 PatchIndexB = PatchIndexA + 1; PatchIndexB < PatchListForGroup.Num(); ++PatchIndexB) { FTrianglePatch& MergePatch = PatchListForGroup[PatchIndexB]; if (MergePatch.Triangles.IsEmpty()) { continue; } CandidatePatchDistances.Emplace(PatchIndexB, 0); for (FBoneIndexType BoneIndex : MergePatch.UniqueBoneSet) { if (!TargetPatch.UniqueBoneSet.Contains(BoneIndex)) { CandidatePatchDistances.Last().Value++; } } } // Sort by score and merge until we exceed the unique bone count CandidatePatchDistances.StableSort([](const TPair<int32, int32>& A, const TPair<int32, int32>& B) { return A.Value < B.Value; }); for (const TPair<int32, int32>& PatchDistance: CandidatePatchDistances) { FTrianglePatch& MergePatch = PatchListForGroup[PatchDistance.Key]; TSet<FBoneIndexType> CandidateBoneSet = TargetPatch.UniqueBoneSet.Union(MergePatch.UniqueBoneSet); if (CandidateBoneSet.Num() <= InMaxBoneCount) { TargetPatch.Triangles.Append(MergePatch.Triangles); TargetPatch.UniqueBoneSet = MoveTemp(CandidateBoneSet); MergePatch.Triangles.Empty(); } } } })
2208 Объявляет — int32 RequiredNewGroupCount = 0;
2209 Перебор — for (const TArray<FTrianglePatch>& PatchListForGroup : TrianglePatchGroups)
2211   Цикл — for (int32 PatchIndex = 1; PatchIndex < PatchListForGroup.Num(); ++PatchIndex)
2213     Объявляет — const FTrianglePatch& TrianglePatch = PatchListForGroup[PatchIndex];
2214     Если (!TrianglePatch.Triangles.IsEmpty())
2216       Операция — RequiredNewGroupCount++
2222 Если (RequiredNewGroupCount == 0)
2224   Завершает вызов без значения
2229 Вызывает Attributes.RegisterPolygonGroupParentAttribute()
2231 Вызывает InOutMeshDescription.ReserveNewPolygonGroups(RequiredNewGroupCount)
2233 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
2234 Объявляет — TPolygonGroupAttributesRef<int32> PolygonGroupParents = Attributes.GetPolygonGroupParents();
2236 Вызывает InOutMeshDescription.SuspendPolygonGroupIndexing()
2239 Цикл — for (int32 PatchGroupIndex = 0; PatchGroupIndex < TrianglePatchGroups.Num(); ++PatchGroupIndex)
2241   Объявляет — const TArray<FTrianglePatch>& PatchListForGroup = TrianglePatchGroups[PatchGroupIndex];
2242   Если (PatchListForGroup.IsEmpty())
2244     Переходит к следующей итерации — continue;
2247   Объявляет — FPolygonGroupID PolygonGroupID(PatchGroupIndex);
2248   Объявляет — FName MaterialName = PolygonGroupImportedMaterialSlotNames[PolygonGroupID];
2250   Цикл — for (int32 PatchIndex = 1; PatchIndex < PatchListForGroup.Num(); ++PatchIndex)
2252     Объявляет — const FTrianglePatch& TrianglePatch = PatchListForGroup[PatchIndex];
2253     Если (TrianglePatch.Triangles.IsEmpty())
2255       Переходит к следующей итерации — continue;
2258     Объявляет — const FPolygonGroupID PatchPolygonGroupID = InOutMeshDescription.CreatePolygonGroup();
2260     Записывает в PolygonGroupParents[PatchPolygonGroupID] значение PolygonGroupID
2261     Записывает в PolygonGroupImportedMaterialSlotNames[PatchPolygonGroupID] значение MaterialName
2263     Перебор — for (const FTriangleID TriangleID: TrianglePatch.Triangles)
2265       Объявляет — const FPolygonID PolygonID = InOutMeshDescription.GetTrianglePolygon(TriangleID);
2266       Вызывает InOutMeshDescription.SetPolygonPolygonGroup(PolygonID, PatchPolygonGroupID)
2271 Вызывает InOutMeshDescription.ResumePolygonGroupIndexing()
2272 Вызывает InOutMeshDescription.BuildPolygonGroupIndexers()
```

<a id="sym-1553959"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1202

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 1986 · function

```
bool FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1202(const FName ProfileName)
```

Лямбда AST · строки 1986–1988

```
1985 Захват лямбды — [&InProfileNames]
1987 Возвращает InProfileNames.Contains(ProfileName)
```

<a id="sym-1553960"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1302

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2017 · function

```
void FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1302(int32 InGroupIndex)
```

Лямбда AST · строки 2017–2142

```
2016 Захват лямбды — [&TrianglePatchGroups, &GroupedTriangles, &Mesh=InOutMeshDescription, &SkinWeightAttributes, InMaxBoneCount]
2018 Объявляет — FPolygonGroupID PolygonGroupID(InGroupIndex);
2019 Если (!Mesh.PolygonGroups().IsValid(PolygonGroupID))
2021   Завершает вызов без значения
2024 Объявляет — TArrayView<const FTriangleID> GroupTriangles = GroupedTriangles[InGroupIndex];
2025 Если (GroupTriangles.IsEmpty())
2027   Завершает вызов без значения
2030 Объявляет — TBitArray<> VisitedTriangles;
2031 Объявляет — TDeque<FTriangleID> TriangleQueue;
2032 Вызывает VisitedTriangles.SetNum(Mesh.Triangles().GetArraySize(), false)
2034 Объявляет — int32 CurrentTriangleIndex = 0;
2035 Вызывает TriangleQueue.PushLast(GroupTriangles[CurrentTriangleIndex])
2036 Записывает в VisitedTriangles[GroupTriangles[CurrentTriangleIndex]] значение true
2037 Операция — CurrentTriangleIndex++
2039 Объявляет — TSet<FBoneIndexType> TriangleBoneSet;
2041 Объявляет — auto PopulateBoneSetForTriangle = [&SkinWeightAttributes, &Mesh, &TriangleBoneSet](FTriangleID InTriangleID) -> void { TriangleBoneSet.Empty(); for (const FVertexID VertexID: Mesh.GetTriangleVertices(InTriangleID)) { for (FSkinWeightsVertexAttributesRef SkinWeightAttribute: SkinWeightAttributes) { for (UE::AnimationCore::FBoneWeight BoneWeight: SkinWeightAttribute.Get(VertexID)) { TriangleBoneSet.Add(BoneWeight.GetBoneIndex()); } } } };
2056 Цикл с условием — while (!TriangleQueue.IsEmpty())
2058   Объявляет — FTriangleID TriangleID = TriangleQueue.First();
2059   Вызывает TriangleQueue.PopFirst()
2060   Объявляет — FPolygonGroupID GroupID = Mesh.GetTrianglePolygonGroup(TriangleID);
2062   Объявляет — TArray<FTrianglePatch>& PatchListForGroup = TrianglePatchGroups[GroupID];
2063   Если (PatchListForGroup.IsEmpty())
2065     Вызывает PatchListForGroup.AddDefaulted()
2067   Объявляет — FTrianglePatch& CurrentPatch = PatchListForGroup.Last();
2069   Вызывает PopulateBoneSetForTriangle(TriangleID)
2070   Если (CurrentPatch.UniqueBoneSet.Includes(TriangleBoneSet))
2072     Вызывает CurrentPatch.Triangles.Add(TriangleID)
2074   Иначе
2079     Объявляет — TSet<FBoneIndexType> CombinedBoneSet = CurrentPatch.UniqueBoneSet;
2080     Вызывает CombinedBoneSet.Append(TriangleBoneSet)
2081     Если (CombinedBoneSet.Num() > InMaxBoneCount)
2083       Объявляет — FTrianglePatch& NewPatch = PatchListForGroup.AddDefaulted_GetRef();
2084       Записывает в NewPatch.UniqueBoneSet значение TriangleBoneSet
2085       Вызывает NewPatch.Triangles.Add(TriangleID)
2088       Перебор — for (const FTriangleID QueuedTriangleID: TriangleQueue)
2090         Записывает в VisitedTriangles[QueuedTriangleID] значение false
2092       Вызывает TriangleQueue.Empty()
2095     Иначе
2097       Записывает в CurrentPatch.UniqueBoneSet значение MoveTemp(CombinedBoneSet)
2098       Вызывает CurrentPatch.Triangles.Add(TriangleID)
2106   Перебор — for (FEdgeID EdgeID : Mesh.GetTriangleEdges(TriangleID))
2108     Перебор — for (FTriangleID ConnectedTriangleID : Mesh.GetEdgeConnectedTriangleIDs(EdgeID))
2110       Если (ConnectedTriangleID != TriangleID && !VisitedTriangles[ConnectedTriangleID])
2112         Объявляет — FPolygonGroupID ConnectedGroupID = Mesh.GetTrianglePolygonGroup(ConnectedTriangleID);
2113         Если (ConnectedGroupID == GroupID)
2115           Вызывает TriangleQueue.PushLast(ConnectedTriangleID)
2116           Записывает в VisitedTriangles[ConnectedTriangleID] значение true
2124   Если (TriangleQueue.IsEmpty())
2126     Цикл с условием — while (CurrentTriangleIndex < GroupTriangles.Num() && VisitedTriangles[GroupTriangles[CurrentTriangleIndex]])
2128       Операция — ++CurrentTriangleIndex
2131     Если (CurrentTriangleIndex != GroupTriangles.Num())
2134       Вызывает PatchListForGroup.AddDefaulted()
2136       Вызывает TriangleQueue.PushLast(GroupTriangles[CurrentTriangleIndex])
2137       Записывает в VisitedTriangles[GroupTriangles[CurrentTriangleIndex]] значение true
2138       Операция — ++CurrentTriangleIndex
```

<a id="sym-1553961"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1302::__anonc1a666ce1402

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2042 · function

```
void FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1302::__anonc1a666ce1402(FTriangleID InTriangleID)
```

Лямбда AST · строки 2042–2054

```
2041 Захват лямбды — [&SkinWeightAttributes, &Mesh, &TriangleBoneSet]
2043 Вызывает TriangleBoneSet.Empty()
2044 Перебор — for (const FVertexID VertexID: Mesh.GetTriangleVertices(InTriangleID))
2046   Перебор — for (FSkinWeightsVertexAttributesRef SkinWeightAttribute: SkinWeightAttributes)
2048     Перебор — for (UE::AnimationCore::FBoneWeight BoneWeight: SkinWeightAttribute.Get(VertexID))
2050       Вызывает TriangleBoneSet.Add(BoneWeight.GetBoneIndex())
```

<a id="sym-1553962"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1502

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2146 · function

```
FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1502(int32 InGroupIndex)
```

Лямбда AST · строки 2146–2204

```
2145 Захват лямбды — [&TrianglePatchGroups, InMaxBoneCount]
2147 Объявляет — TArray<FTrianglePatch>& PatchListForGroup = TrianglePatchGroups[InGroupIndex];
2148 Если (PatchListForGroup.Num() <= 1)
2150   Завершает вызов без значения
2155 Объявляет — TArray<TPair<int32 /* Patch Index */, int32 /* Distance Score */>> CandidatePatchDistances;
2156 Вызывает CandidatePatchDistances.Reserve(PatchListForGroup.Num())
2158 Цикл — for (int32 PatchIndexA = 0; PatchIndexA < (PatchListForGroup.Num() - 1); ++PatchIndexA)
2160   Объявляет — FTrianglePatch& TargetPatch = PatchListForGroup[PatchIndexA];
2161   Если (TargetPatch.Triangles.IsEmpty())
2163     Переходит к следующей итерации — continue;
2166   Вызывает CandidatePatchDistances.Empty()
2168   Цикл — for (int32 PatchIndexB = PatchIndexA + 1; PatchIndexB < PatchListForGroup.Num(); ++PatchIndexB)
2170     Объявляет — FTrianglePatch& MergePatch = PatchListForGroup[PatchIndexB];
2171     Если (MergePatch.Triangles.IsEmpty())
2173       Переходит к следующей итерации — continue;
2176     Вызывает CandidatePatchDistances.Emplace(PatchIndexB, 0)
2177     Перебор — for (FBoneIndexType BoneIndex : MergePatch.UniqueBoneSet)
2179       Если (!TargetPatch.UniqueBoneSet.Contains(BoneIndex))
2181         Операция — CandidatePatchDistances.Last().Value++
2187   Вызывает CandidatePatchDistances.StableSort([](const TPair<int32, int32>& A, const TPair<int32, int32>& B) { return A.Value < B.Value; })
2192   Перебор — for (const TPair<int32, int32>& PatchDistance: CandidatePatchDistances)
2194     Объявляет — FTrianglePatch& MergePatch = PatchListForGroup[PatchDistance.Key];
2195     Объявляет — TSet<FBoneIndexType> CandidateBoneSet = TargetPatch.UniqueBoneSet.Union(MergePatch.UniqueBoneSet);
2196     Если (CandidateBoneSet.Num() <= InMaxBoneCount)
2198       Вызывает TargetPatch.Triangles.Append(MergePatch.Triangles)
2199       Записывает в TargetPatch.UniqueBoneSet значение MoveTemp(CandidateBoneSet)
2200       Вызывает MergePatch.Triangles.Empty()
```

<a id="sym-1553963"></a>

## FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1502::__anonc1a666ce1602

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2188 · function

```
FSkeletalMeshOperations::PartitionByMaximumUniqueBoneIndexCount::__anonc1a666ce1502::__anonc1a666ce1602(const TPair<int32, int32>& A, const TPair<int32, int32>& B)
```

Лямбда AST · строки 2188–2190

```
2187 Захват лямбды — []
2189 Возвращает A.Value < B.Value
```

<a id="sym-1553964"></a>

## FSkeletalMeshOperations::RemoveBones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2276 · function

```
void FSkeletalMeshOperations::RemoveBones(FMeshDescription & InOutMeshDescription,TConstArrayView<FName> InBoneNames,const UE::AnimationCore::FBoneWeightsSettings & InBoneWeightSettings,TConstArrayView<FName> InProfileNames)
```

AST · строки 2276–2436

```
2283 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
2286 Если (InBoneNames.IsEmpty() || !Attributes.HasBones() || !Attributes.HasBoneNameAttribute() || !Attributes.HasBoneParentIndexAttribute())
2288   Завершает вызов без значения
2294 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesRef BoneNamesAttrib = Attributes.GetBoneNames();
2295 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentsAttrib = Attributes.GetBoneParentIndices();
2297 Операция — struct FBoneInfo { FName ParentBoneName; bool bToRemove = false; FBoneID OriginalID; TArray<FName> Children; }
2305 Объявляет — TMap<FName, FBoneInfo> BoneInfoMap;
2306 Объявляет — FName RootBoneName;
2308 Перебор — for (FBoneID BoneID: Attributes.Bones().GetElementIDs())
2310   Объявляет — const FName BoneName = BoneNamesAttrib.Get(BoneID);
2311   Объявляет — const int32 ParentBoneIndex = BoneParentsAttrib.Get(BoneID);
2313   Объявляет — FBoneInfo BoneInfo;
2314   Записывает в BoneInfo.ParentBoneName значение Attributes.Bones().IsValid(ParentBoneIndex) ? BoneNamesAttrib.Get(ParentBoneIndex) : NAME_None
2315   Записывает в BoneInfo.OriginalID значение BoneID.GetValue()
2316   Вызывает BoneInfoMap.Emplace(BoneName, BoneInfo)
2318   Если (BoneInfo.ParentBoneName == NAME_None)
2320     Если (RootBoneName != NAME_None)
2322       Вызывает UE_LOGF(LogSkeletalMeshOperations, Error, "Multiple root bones found: %ls and %ls", *RootBoneName.ToString(), *BoneName.ToString())
2323       Завершает вызов без значения
2325     Записывает в RootBoneName значение BoneName
2330 Перебор — for (const TPair<FName, FBoneInfo>& Item: BoneInfoMap)
2332   Объявляет — const FName BoneName = Item.Key;
2333   Объявляет — const FBoneInfo& BoneInfo = Item.Value;
2334   Если (BoneInfo.ParentBoneName != NAME_None)
2336     Объявляет — FBoneInfo& ParentBoneInfo = BoneInfoMap[BoneInfo.ParentBoneName];
2337     Вызывает ParentBoneInfo.Children.Add(BoneName)
2342 Перебор — for (const FName BoneName: InBoneNames)
2345   Если (BoneName == RootBoneName)
2347     Переходит к следующей итерации — continue;
2350   Объявляет — TQueue<FName> BoneMarkingQueue;
2351   Вызывает BoneMarkingQueue.Enqueue(BoneName)
2353   Объявляет — FName BoneToRemove;
2354   Цикл с условием — while (BoneMarkingQueue.Peek(BoneToRemove))
2356     Вызывает BoneMarkingQueue.Pop()
2358     Если (FBoneInfo* BoneInfo = BoneInfoMap.Find(BoneToRemove); BoneInfo != nullptr)
2361       Записывает в BoneInfo->bToRemove значение true
2363       Перебор — for (const FName ChildBoneName: BoneInfo->Children)
2365         Вызывает BoneMarkingQueue.Enqueue(ChildBoneName)
2373 Объявляет — TMap<FBoneIndexType, FBoneIndexType> RemappedBoneIndices;
2375 Перебор — for (const TPair<FName, FBoneInfo>& Item: BoneInfoMap)
2377   Объявляет — const FBoneInfo* BoneInfo = &Item.Value;
2378   Объявляет — const FBoneID FromBoneID = BoneInfo->OriginalID;
2380   Цикл с условием — while (BoneInfo->bToRemove)
2382     Вызывает check(!BoneInfo->ParentBoneName.IsNone())
2383     Записывает в BoneInfo значение BoneInfoMap.Find(BoneInfo->ParentBoneName)
2386   Вызывает RemappedBoneIndices.Add(FromBoneID, BoneInfo->OriginalID)
2389 Объявляет — TArray<FName> ProfileNames = Attributes.GetSkinWeightProfileNames();
2390 Если (!InProfileNames.IsEmpty())
2392   Записывает в ProfileNames значение ProfileNames.FilterByPredicate([&InProfileNames](const FName ProfileName) -> bool { return InProfileNames.Contains(ProfileName); })
2400 Вызывает ParallelFor(ProfileNames.Num(), [&InOutMeshDescription, &InBoneWeightSettings, &RemappedBoneIndices, &ProfileNames](int32 ProfileIndex) { using namespace UE::AnimationCore; const FName ProfileName = ProfileNames[ProfileIndex]; FSkeletalMeshAttributes Attributes(InOutMeshDescription); FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName); TMap<FBoneIndexType, uint16> BoneWeightMap; TArray<FBoneWeight> BoneWeights; for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs()) { BoneWeightMap.Reset(); BoneWeights.Reset(); FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID); for (const FBoneWeight& BoneWeight: VertexBoneWeights) { if (const FBoneIndexType* RemappedBoneIndex = RemappedBoneIndices.Find(BoneWeight.GetBoneIndex())) { // We can sum up the values here into an uint16 without risking an overflow, since // the weights are already normalized and will never exceed max uint16. BoneWeightMap.FindOrAdd(*RemappedBoneIndex) += BoneWeight.GetRawWeight(); } } for (const TPair<FBoneIndexType, uint16>& BoneWeightPair : BoneWeightMap) { BoneWeights.Add(FBoneWeight(BoneWeightPair.Key, BoneWeightPair.Value)); } SkinWeights.Set(VertexID, BoneWeights, InBoneWeightSettings); } })
```

<a id="sym-1553965"></a>

## FSkeletalMeshOperations::RemoveBones::__anonc1a666ce1702

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2393 · function

```
bool FSkeletalMeshOperations::RemoveBones::__anonc1a666ce1702(const FName ProfileName)
```

Лямбда AST · строки 2393–2395

```
2392 Захват лямбды — [&InProfileNames]
2394 Возвращает InProfileNames.Contains(ProfileName)
```

<a id="sym-1553966"></a>

## FSkeletalMeshOperations::RemoveBones::__anonc1a666ce1802

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2401 · function

```
FSkeletalMeshOperations::RemoveBones::__anonc1a666ce1802(int32 ProfileIndex)
```

Лямбда AST · строки 2401–2435

```
2400 Захват лямбды — [&InOutMeshDescription, &InBoneWeightSettings, &RemappedBoneIndices, &ProfileNames]
2402 Объявляет — using namespace UE::AnimationCore;
2404 Объявляет — const FName ProfileName = ProfileNames[ProfileIndex];
2405 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
2406 Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName);
2408 Объявляет — TMap<FBoneIndexType, uint16> BoneWeightMap;
2409 Объявляет — TArray<FBoneWeight> BoneWeights;
2411 Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
2413   Вызывает BoneWeightMap.Reset()
2414   Вызывает BoneWeights.Reset()
2416   Объявляет — FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID);
2418   Перебор — for (const FBoneWeight& BoneWeight: VertexBoneWeights)
2420     Если (const FBoneIndexType* RemappedBoneIndex = RemappedBoneIndices.Find(BoneWeight.GetBoneIndex()))
2424       Обновляет BoneWeightMap.FindOrAdd(*RemappedBoneIndex) операцией += с BoneWeight.GetRawWeight()
2428   Перебор — for (const TPair<FBoneIndexType, uint16>& BoneWeightPair : BoneWeightMap)
2430     Вызывает BoneWeights.Add(FBoneWeight(BoneWeightPair.Key, BoneWeightPair.Value))
2433   Вызывает SkinWeights.Set(VertexID, BoneWeights, InBoneWeightSettings)
```

<a id="sym-1553967"></a>

## FSkeletalMeshOperations::RemoveUnusedBones

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2439 · function

```
void FSkeletalMeshOperations::RemoveUnusedBones(FMeshDescription & InOutMeshDescription)
```

AST · строки 2439–2605

```
2441 Объявляет — FSkeletalMeshAttributes Attributes(InOutMeshDescription);
2444 Если (!Attributes.HasBones() || !Attributes.HasBoneNameAttribute())
2446   Завершает вызов без значения
2449 Объявляет — TArray<FName> ProfileNames = Attributes.GetSkinWeightProfileNames();
2451 Объявляет — TArray<TSet<FBoneIndexType>> BoneIndexSets;
2452 Вызывает ParallelForWithTaskContext(BoneIndexSets, ProfileNames.Num(), [&InOutMeshDescription, &ProfileNames](TSet<FBoneIndexType>& BoneIndexes, int32 ProfileIndex) { using namespace UE::AnimationCore; const FName ProfileName = ProfileNames[ProfileIndex]; FSkeletalMeshConstAttributes Attributes(InOutMeshDescription); FSkinWeightsVertexAttributesConstRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName); for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs()) { FVertexBoneWeightsConst VertexBoneWeights = SkinWeights.Get(VertexID); for (const FBoneWeight& BoneWeight: VertexBoneWeights) { BoneIndexes.Add(BoneWeight.GetBoneIndex()); } } })
2471 Объявляет — TSet<FBoneIndexType> UsedBoneIndexes;
2472 Перебор — for (const TSet<FBoneIndexType>& BoneIndexes: BoneIndexSets)
2474   Вызывает UsedBoneIndexes.Append(BoneIndexes)
2478 Перебор — for (const FBoneIndexType BoneIndex: UsedBoneIndexes)
2480   Если (!Attributes.Bones().IsValid(FBoneID(BoneIndex)))
2482     Вызывает UE_LOGF(LogSkeletalMeshOperations, Error, "Found invalid bone index %d (only %d bones defined)", BoneIndex, Attributes.Bones().Num())
2483     Завершает вызов без значения
2488 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesConstRef BoneNameAttr = Attributes.GetBoneNames();
2489 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentIndexAttr = Attributes.GetBoneParentIndices();
2490 Объявляет — TSet<FBoneID> ParentsFound;
2491 Объявляет — TSet<FBoneIndexType> UsedParentBoneIndexes;
2492 Объявляет — int32 RootBoneIndex = INDEX_NONE;
2493 Перебор — for (const FBoneIndexType BoneIndex: UsedBoneIndexes)
2495   Объявляет — FBoneID BoneID(BoneIndex);
2496   Вызывает ParentsFound.Reset()
2498   Цикл — for (;;)
2500     Объявляет — FBoneID ParentBoneID = FBoneID(BoneParentIndexAttr.Get(BoneID));
2501     Если (ParentsFound.Contains(ParentBoneID))
2503       Вызывает UE_LOGF(LogSkeletalMeshOperations, Error, "Bone hierarchy is cyclical (with bone '%ls' [%d])", *BoneNameAttr.Get(ParentBoneID).ToString(), ParentBoneID.GetValue())
2505       Завершает вызов без значения
2508     Если (ParentBoneID.GetValue() == INDEX_NONE)
2510       Если (RootBoneIndex != INDEX_NONE && BoneID.GetValue() != RootBoneIndex)
2512         Вызывает UE_LOGF(LogSkeletalMeshOperations, Error, "Found a duplicate root bone %d (first found root %d)", BoneID.GetValue(), RootBoneIndex)
2513         Завершает вызов без значения
2517       Записывает в RootBoneIndex значение BoneID.GetValue()
2518       Выходит из ближайшего цикла или switch — break;
2520     Если (!Attributes.Bones().IsValid(ParentBoneID))
2522       Вызывает UE_LOGF(LogSkeletalMeshOperations, Error, "Found invalid bone index %d (only %d bones defined)", ParentBoneID.GetValue(), Attributes.Bones().Num())
2523       Завершает вызов без значения
2526     Записывает в BoneID значение ParentBoneID
2527     Вызывает UsedParentBoneIndexes.Add(BoneID.GetValue())
2528     Вызывает ParentsFound.Add(BoneID.GetValue())
2532 Вызывает UsedBoneIndexes.Append(UsedParentBoneIndexes)
2535 Объявляет — TArray<FBoneIndexType> BoneIndexMapping;
2536 Объявляет — FBoneIndexType CurrentIndex = 0;
2541 Цикл — for (int32 BoneIndex = 0; BoneIndex < Attributes.Bones().GetArraySize(); ++BoneIndex)
2543   Объявляет — const FBoneID BoneID(BoneIndex);
2545   Если (UsedBoneIndexes.Contains(BoneID.GetValue()))
2547     Вызывает BoneIndexMapping.Add(CurrentIndex++)
2549   Иначе
2551     Вызывает BoneIndexMapping.Add(INDEX_NONE)
2556 Вызывает ParallelFor(ProfileNames.Num(), [&InOutMeshDescription, &Attributes, &BoneIndexMapping, &ProfileNames](int32 ProfileIndex) { using namespace UE::AnimationCore; const FName ProfileName = ProfileNames[ProfileIndex]; FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName); TArray<FBoneWeight> BoneWeights; BoneWeights.Reserve(MaxInlineBoneWeightCount); for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs()) { FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID); BoneWeights.Reset(); for (FBoneWeight BoneWeight: VertexBoneWeights) { BoneWeight.SetBoneIndex(BoneIndexMapping[BoneWeight.GetBoneIndex()]); BoneWeights.Add(BoneWeight); } SkinWeights.SetRaw(VertexID, BoneWeights); } })
2580 Перебор — for (const FBoneID BoneID: Attributes.Bones().GetElementIDs())
2582   Если (UsedBoneIndexes.Contains(BoneID.GetValue()))
2584     Объявляет — const int32 ParentBoneIndex = BoneParentIndexAttr.Get(BoneID);
2588     Если (BoneIndexMapping.IsValidIndex(ParentBoneIndex) && BoneIndexMapping[ParentBoneIndex] != INDEX_NONE)
2590       Вызывает BoneParentIndexAttr.Set(BoneID, BoneIndexMapping[ParentBoneIndex])
2593   Иначе
2597     Вызывает Attributes.Bones().Remove(BoneID)
2603 Объявляет — TSparseArray<int32> CompactionRemapping;
2604 Вызывает Attributes.Bones().Compact(CompactionRemapping)
```

<a id="sym-1553968"></a>

## FSkeletalMeshOperations::RemoveUnusedBones::__anonc1a666ce1902

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2453 · function

```
FSkeletalMeshOperations::RemoveUnusedBones::__anonc1a666ce1902(TSet<FBoneIndexType>& BoneIndexes, int32 ProfileIndex)
```

Лямбда AST · строки 2453–2469

```
2452 Захват лямбды — [&InOutMeshDescription, &ProfileNames]
2454 Объявляет — using namespace UE::AnimationCore;
2456 Объявляет — const FName ProfileName = ProfileNames[ProfileIndex];
2457 Объявляет — FSkeletalMeshConstAttributes Attributes(InOutMeshDescription);
2458 Объявляет — FSkinWeightsVertexAttributesConstRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName);
2460 Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
2462   Объявляет — FVertexBoneWeightsConst VertexBoneWeights = SkinWeights.Get(VertexID);
2464   Перебор — for (const FBoneWeight& BoneWeight: VertexBoneWeights)
2466     Вызывает BoneIndexes.Add(BoneWeight.GetBoneIndex())
```

<a id="sym-1553969"></a>

## FSkeletalMeshOperations::RemoveUnusedBones::__anonc1a666ce1a02

Source/Runtime/SkeletalMeshDescription/Private/SkeletalMeshOperations.cpp, строка 2557 · function

```
FSkeletalMeshOperations::RemoveUnusedBones::__anonc1a666ce1a02(int32 ProfileIndex)
```

Лямбда AST · строки 2557–2577

```
2556 Захват лямбды — [&InOutMeshDescription, &Attributes, &BoneIndexMapping, &ProfileNames]
2558 Объявляет — using namespace UE::AnimationCore;
2560 Объявляет — const FName ProfileName = ProfileNames[ProfileIndex];
2561 Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights(ProfileName);
2562 Объявляет — TArray<FBoneWeight> BoneWeights;
2563 Вызывает BoneWeights.Reserve(MaxInlineBoneWeightCount)
2565 Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
2567   Объявляет — FVertexBoneWeights VertexBoneWeights = SkinWeights.Get(VertexID);
2568   Вызывает BoneWeights.Reset()
2569   Перебор — for (FBoneWeight BoneWeight: VertexBoneWeights)
2571     Вызывает BoneWeight.SetBoneIndex(BoneIndexMapping[BoneWeight.GetBoneIndex()])
2572     Вызывает BoneWeights.Add(BoneWeight)
2575   Вызывает SkinWeights.SetRaw(VertexID, BoneWeights)
```

<a id="sym-1553970"></a>

## FSkeletalMeshAttributesShared::FSkeletalMeshAttributesShared

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 97 · prototype

```
FSkeletalMeshAttributesShared::FSkeletalMeshAttributesShared(const FMeshDescription & InMeshDescription)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553872)

<a id="sym-1553971"></a>

## FSkeletalMeshAttributesShared::GetPolygonGroupParents

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 102 · function

```
TPolygonGroupAttributesConstRef<int32> FSkeletalMeshAttributesShared::GetPolygonGroupParents() const
```

AST · строки 102–102

```
102 Возвращает MeshDescriptionShared.PolygonGroupAttributes().GetAttributesRef<int32>(MeshAttribute::PolygonGroup::ParentPolygonGroup)
```

<a id="sym-1553972"></a>

## FSkeletalMeshAttributesShared::GetSkinWeightProfileNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 112 · prototype

```
TArray<FName> FSkeletalMeshAttributesShared::GetSkinWeightProfileNames(const bool bInUserDefinedOnly=false) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553875)

Комментарий исходника

```
Returns the list of all registered skin weight profile names on this mesh.
 \param bInUserDefinedOnly Only return user-defined profiles, not the default profile.
 \return The list of the profile names.
```

<a id="sym-1553973"></a>

## FSkeletalMeshAttributesShared::IsValidSkinWeightProfileName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 116 · prototype

```
bool FSkeletalMeshAttributesShared::IsValidSkinWeightProfileName(const FName InProfileName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553877)

Комментарий исходника

```
Returns \c true if the given identifier is a valid profile name. If the name is empty, or matches the default profile,
then the profile name is considered invalid.
```

<a id="sym-1553974"></a>

## FSkeletalMeshAttributesShared::IsSkinWeightAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 119 · prototype

```
bool FSkeletalMeshAttributesShared::IsSkinWeightAttribute(const FName InAttributeName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553878)

Комментарий исходника

```
Helper function that indicates whether an attribute name represents a skin weight attribute.
```

<a id="sym-1553975"></a>

## FSkeletalMeshAttributesShared::GetProfileNameFromAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 123 · prototype

```
FName FSkeletalMeshAttributesShared::GetProfileNameFromAttribute(const FName InAttributeName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553879)

Комментарий исходника

```
Returns a skin profile name from the attribute name, if the attribute name is a valid skin weights
attribute.
```

<a id="sym-1553976"></a>

## FSkeletalMeshAttributesShared::GetVertexSkinWeights

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 125 · prototype

```
FSkinWeightsVertexAttributesConstRef FSkeletalMeshAttributesShared::GetVertexSkinWeights(const FName InProfileName=NAME_None) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553873)

<a id="sym-1553977"></a>

## FSkeletalMeshAttributesShared::GetVertexSkinWeightsFromAttributeName

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 127 · prototype

```
FSkinWeightsVertexAttributesConstRef FSkeletalMeshAttributesShared::GetVertexSkinWeightsFromAttributeName(const FName InAttributeName=NAME_None) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553874)

<a id="sym-1553978"></a>

## FSkeletalMeshAttributesShared::GetMorphTargetNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 134 · prototype

```
TArray<FName> FSkeletalMeshAttributesShared::GetMorphTargetNames() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553882)

Комментарий исходника

```
Returns the list of all registered morph targets on this mesh.
```

<a id="sym-1553979"></a>

## FSkeletalMeshAttributesShared::IsMorphTargetAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 137 · prototype

```
bool FSkeletalMeshAttributesShared::IsMorphTargetAttribute(const FName InAttributeName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553883)

Комментарий исходника

```
Returns \c true if the given attribute name refers to a morph target attribute.
```

<a id="sym-1553980"></a>

## FSkeletalMeshAttributesShared::GetMorphTargetNameFromAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 140 · prototype

```
FName FSkeletalMeshAttributesShared::GetMorphTargetNameFromAttribute(const FName InAttributeName)
```

[Разбор связанной реализации](symbols-1554.md#sym-1553884)

Комментарий исходника

```
Returns the name of a morph target given the attribute name. If the given attribute name is invalid, \c NAME_None is returned.
```

<a id="sym-1553981"></a>

## FSkeletalMeshAttributesShared::GetVertexMorphPositionDelta

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 144 · prototype

```
TVertexAttributesConstRef<FVector3f> FSkeletalMeshAttributesShared::GetVertexMorphPositionDelta(const FName InMorphTargetName) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553885)

Комментарий исходника

```
Returns a read-only vertex position delta attribute for the given morph target. The delta is the difference between the point position of the
mesh and the point position of the morphed mesh. Adding this value to the point position of the mesh will return the morph point position.
```

<a id="sym-1553982"></a>

## FSkeletalMeshAttributesShared::GetVertexInstanceMorphNormalDelta

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 150 · prototype

```
TVertexInstanceAttributesConstRef<FVector3f> FSkeletalMeshAttributesShared::GetVertexInstanceMorphNormalDelta(const FName InMorphTargetName) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553886)

Комментарий исходника

```
Returns a read-only vertex instance normal delta attribute for the given morph target. The delta is the difference between the normal vector
of the mesh and the normal vector of the desired morphed mesh. Adding this value to the normal vector of the mesh will return the morph's
normal vector for this vertex instance.
If the morph was not registered to include normals, this will return an invalid attribute.
```

<a id="sym-1553983"></a>

## FSkeletalMeshAttributesShared::HasMorphTargetPositionsAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 152 · prototype

```
bool FSkeletalMeshAttributesShared::HasMorphTargetPositionsAttribute(const FName InMorphTargetName) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553887)

<a id="sym-1553984"></a>

## FSkeletalMeshAttributesShared::HasMorphTargetNormalsAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 154 · prototype

```
bool FSkeletalMeshAttributesShared::HasMorphTargetNormalsAttribute(const FName InMorphTargetName) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553888)

<a id="sym-1553985"></a>

## FSkeletalMeshAttributesShared::HasBoneColorAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 160 · prototype

```
bool FSkeletalMeshAttributesShared::HasBoneColorAttribute() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553889)

<a id="sym-1553986"></a>

## FSkeletalMeshAttributesShared::HasBoneNameAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 162 · prototype

```
bool FSkeletalMeshAttributesShared::HasBoneNameAttribute() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553890)

<a id="sym-1553987"></a>

## FSkeletalMeshAttributesShared::HasBonePoseAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 164 · prototype

```
bool FSkeletalMeshAttributesShared::HasBonePoseAttribute() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553891)

<a id="sym-1553988"></a>

## FSkeletalMeshAttributesShared::HasBoneParentIndexAttribute

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 166 · prototype

```
bool FSkeletalMeshAttributesShared::HasBoneParentIndexAttribute() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553892)

<a id="sym-1553989"></a>

## FSkeletalMeshAttributesShared::Bones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 168 · prototype

```
const FBoneArray & FSkeletalMeshAttributesShared::Bones() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 582](symbols-1554.md#sym-1553894)

<a id="sym-1553990"></a>

## FSkeletalMeshAttributesShared::BoneAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 170 · prototype

```
const TAttributesSet<FBoneID> & FSkeletalMeshAttributesShared::BoneAttributes() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553894)

<a id="sym-1553991"></a>

## FSkeletalMeshAttributesShared::HasBones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 173 · function

```
bool FSkeletalMeshAttributesShared::HasBones() const
```

Результат определяет оператор != для левого операнда BoneElementsShared и правого операнда nullptr.

AST · строки 173–176

```
175 Возвращает BoneElementsShared != nullptr
```

<a id="sym-1553992"></a>

## FSkeletalMeshAttributesShared::GetNumBones

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 179 · prototype

```
int32 FSkeletalMeshAttributesShared::GetNumBones() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553895)

Комментарий исходника

```
@return the number of the bones. 0 if bone element does not exist in the FMeshDescription.
```

<a id="sym-1553993"></a>

## FSkeletalMeshAttributesShared::IsBoneValid

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 182 · prototype

```
bool FSkeletalMeshAttributesShared::IsBoneValid(const FBoneID BoneID) const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553896)

Комментарий исходника

```
@return true, if the passed bone ID is valid
```

<a id="sym-1553994"></a>

## FSkeletalMeshAttributesShared::GetBoneNames

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 184 · prototype

```
FBoneNameAttributesConstRef FSkeletalMeshAttributesShared::GetBoneNames() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553897)

<a id="sym-1553995"></a>

## FSkeletalMeshAttributesShared::GetBoneParentIndices

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 186 · prototype

```
FBoneParentIndexAttributesConstRef FSkeletalMeshAttributesShared::GetBoneParentIndices() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553898)

<a id="sym-1553996"></a>

## FSkeletalMeshAttributesShared::GetBonePoses

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 188 · prototype

```
FBonePoseAttributesConstRef FSkeletalMeshAttributesShared::GetBonePoses() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553899)

<a id="sym-1553997"></a>

## FSkeletalMeshAttributesShared::GetBoneColors

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 190 · prototype

```
FBoneColorAttributesConstRef FSkeletalMeshAttributesShared::GetBoneColors() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553900)

<a id="sym-1553998"></a>

## FSkeletalMeshAttributesShared::HasSourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 194 · function

```
bool FSkeletalMeshAttributesShared::HasSourceGeometryParts() const
```

Результат определяет оператор != для левого операнда SourceGeometryPartElementsShared и правого операнда nullptr.

AST · строки 194–197

```
196 Возвращает SourceGeometryPartElementsShared != nullptr
```

<a id="sym-1553999"></a>

## FSkeletalMeshAttributesShared::SourceGeometryParts

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 199 · prototype

```
const FSourceGeometryPartArray & FSkeletalMeshAttributesShared::SourceGeometryParts() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 632](symbols-1554.md#sym-1553902) · [строка 646](symbols-1554.md#sym-1553904)

<a id="sym-1554000"></a>

## FSkeletalMeshAttributesShared::SourceGeometryPartAttributes

Source/Runtime/SkeletalMeshDescription/Public/SkeletalMeshAttributes.h, строка 201 · prototype

```
const TAttributesSet<FSourceGeometryPartID> & FSkeletalMeshAttributesShared::SourceGeometryPartAttributes() const
```

[Разбор связанной реализации](symbols-1554.md#sym-1553902)

