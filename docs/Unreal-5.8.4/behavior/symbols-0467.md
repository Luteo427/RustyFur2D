# Записи 466001–467000

[По модулям](README.md) · [Предыдущий том](symbols-0466.md) · [Следующий том](symbols-0468.md)

<a id="sym-466001"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnFrameCaptured

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 41 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::OnFrameCaptured()
```

[Разбор связанной реализации](symbols-0467.md#sym-466385)

<a id="sym-466002"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnWebRtcFpsChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 43 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::OnWebRtcFpsChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466375)

<a id="sym-466003"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnDecoupleFramerateChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Internal/VideoSourceGroup.h, строка 44 · prototype

```
UE_API void UE::PixelStreaming2::FVideoSourceGroup::OnDecoupleFramerateChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0467.md#sym-466377)

<a id="sym-466004"></a>

## UE::PixelStreaming2::FMixAudioTask::FMixAudioTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 17 · function

```
UE::PixelStreaming2::FMixAudioTask::FMixAudioTask(TSharedPtr<FAudioCapturer> Capturer)
```

AST · строки 17–20

```
18 Инициализирует — : Capturer(Capturer)
19 Пустое тело функции.
```

<a id="sym-466005"></a>

## UE::PixelStreaming2::FMixAudioTask::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 22 · function

```
void UE::PixelStreaming2::FMixAudioTask::Tick(float DeltaMs)
```

AST · строки 22–31

```
24 Если (!Capturer.IsValid())
26   Завершает вызов без значения
29 Объявляет — TSharedPtr<FAudioCapturer> PinnedCapturer = Capturer.Pin();
30 Вызывает PinnedCapturer->ProcessAudio()
```

<a id="sym-466006"></a>

## UE::PixelStreaming2::FMixAudioTask::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 33 · function

```
const FString & UE::PixelStreaming2::FMixAudioTask::GetName() const
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FString TaskName = TEXT("MixAudioTask");
36 Возвращает TaskName
```

<a id="sym-466007"></a>

## UE::PixelStreaming2::FAudioCapturer::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 43 · function

```
void UE::PixelStreaming2::FAudioCapturer::Initialize()
```

AST · строки 43–61

```
46 Если (GEngine)
49   Записывает в MixerTask значение FPixelStreamingTickableTask::Create<FMixAudioTask>(AsShared())
50   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get(); AudioDeviceManager != nullptr)
52     Объявляет — TWeakPtr<FAudioCapturer> LocalAudioCapturer = AsWeak();
53     Вызывает AudioDeviceManager->IterateOverAllDevices([LocalAudioCapturer](Audio::FDeviceId AudioDeviceId, FAudioDevice*) { if (TSharedPtr<FAudioCapturer> Pin = LocalAudioCapturer.Pin()) { Pin->CreateAudioProducer(AudioDeviceId); } })
```

<a id="sym-466008"></a>

## UE::PixelStreaming2::FAudioCapturer::Initialize::__anon63ddf4920102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 53 · function

```
UE::PixelStreaming2::FAudioCapturer::Initialize::__anon63ddf4920102(Audio::FDeviceId AudioDeviceId, FAudioDevice*)
```

Лямбда AST · строки 53–58

```
53 Захват лямбды — [LocalAudioCapturer]
54 Если (TSharedPtr<FAudioCapturer> Pin = LocalAudioCapturer.Pin())
56   Вызывает Pin->CreateAudioProducer(AudioDeviceId)
```

<a id="sym-466009"></a>

## UE::PixelStreaming2::FAudioCapturer::FAudioCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 63 · function

```
UE::PixelStreaming2::FAudioCapturer::FAudioCapturer(const int32 SampleRate,const int32 NumChannels,const float SampleSizeInSeconds)
```

AST · строки 63–68

```
64 Инициализирует — : SampleRate(SampleRate) , NumChannels(NumChannels) , SampleSizeSeconds(SampleSizeInSeconds)
67 Пустое тело функции.
```

<a id="sym-466010"></a>

## UE::PixelStreaming2::FAudioCapturer::CreateAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 70 · function

```
void UE::PixelStreaming2::FAudioCapturer::CreateAudioProducer(Audio::FDeviceId AudioDeviceId)
```

AST · строки 70–77

```
73 Объявляет — TSharedPtr<FAudioProducer> AudioInput = FAudioProducer::Create(AudioDeviceId, GetSampleRate(), GetNumChannels(), MakeShared<Audio::FPatchOutput, ESPMode::ThreadSafe>(GetMaxBufferSize()));
74 Вызывает EngineAudioProducers.Add(AudioDeviceId, AudioInput)
76 Вызывает AddNewInput(*AudioInput.Get())
```

<a id="sym-466011"></a>

## UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 79 · function

```
void UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer(Audio::FDeviceId AudioDeviceId)
```

AST · строки 79–88

```
81 Объявляет — TSharedPtr<FAudioProducer> AudioInput;
82 Если (!EngineAudioProducers.RemoveAndCopyValue(AudioDeviceId, AudioInput) || !AudioInput.IsValid())
84   Завершает вызов без значения
87 Вызывает RemovePatch(*AudioInput.Get())
```

<a id="sym-466012"></a>

## UE::PixelStreaming2::FAudioCapturer::AddAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 90 · function

```
void UE::PixelStreaming2::FAudioCapturer::AddAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

AST · строки 90–96

```
92 Объявляет — TSharedPtr<FAudioProducer> AudioInput = FAudioProducer::Create(AudioProducer, GetSampleRate(), GetNumChannels(), MakeShared<Audio::FPatchOutput, ESPMode::ThreadSafe>(GetMaxBufferSize()));
93 Вызывает UserAudioProducers.Add(AudioProducer, AudioInput)
95 Вызывает AddNewInput(*AudioInput.Get())
```

<a id="sym-466013"></a>

## UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 98 · function

```
void UE::PixelStreaming2::FAudioCapturer::RemoveAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

AST · строки 98–107

```
100 Объявляет — TSharedPtr<FAudioProducer> AudioInput;
101 Если (!UserAudioProducers.RemoveAndCopyValue(AudioProducer, AudioInput) || !AudioInput.IsValid())
103   Завершает вызов без значения
106 Вызывает RemovePatch(*AudioInput.Get())
```

<a id="sym-466014"></a>

## UE::PixelStreaming2::FAudioCapturer::PushAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 109 · function

```
void UE::PixelStreaming2::FAudioCapturer::PushAudio(const float * AudioData,int32 InNumSamples,int32 InNumChannels,int32 InSampleRate)
```

AST · строки 109–114

```
111 Объявляет — Audio::TSampleBuffer<int16_t> Buffer(AudioData, InNumSamples, InNumChannels, InSampleRate);
113 Вызывает OnAudioBuffer.Broadcast(Buffer.GetData(), Buffer.GetNumSamples(), Buffer.GetNumChannels(), Buffer.GetSampleRate())
```

<a id="sym-466015"></a>

## UE::PixelStreaming2::FAudioCapturer::OnDebugDumpAudioChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 116 · function

```
void UE::PixelStreaming2::FAudioCapturer::OnDebugDumpAudioChanged(IConsoleVariable * Var)
```

AST · строки 116–122

```
118 Если (!Var->GetBool())
120   Вызывает WriteDebugAudio()
```

<a id="sym-466016"></a>

## UE::PixelStreaming2::FAudioCapturer::OnEnginePreExit

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 124 · function

```
void UE::PixelStreaming2::FAudioCapturer::OnEnginePreExit()
```

AST · строки 124–131

```
127 Если (UPixelStreaming2PluginSettings::CVarDebugDumpAudio.GetValueOnAnyThread())
129   Вызывает WriteDebugAudio()
```

<a id="sym-466017"></a>

## UE::PixelStreaming2::FAudioCapturer::WriteDebugAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 133 · function

```
void UE::PixelStreaming2::FAudioCapturer::WriteDebugAudio()
```

AST · строки 133–146

```
136 Если (DebugDumpAudioBuffer.GetSampleDuration() <= 0.f)
138   Завершает вызов без значения
141 Объявляет — Audio::FSoundWavePCMWriter Writer;
142 Объявляет — FString FilePath = TEXT("");
143 Вызывает Writer.SynchronouslyWriteToWavFile(DebugDumpAudioBuffer, TEXT("PixelStreamingMixedAudio"), TEXT(""), &FilePath)
144 Вызывает UE_LOGFMT(LogPixelStreaming2, Log, "Saving audio sample to: {0}", FilePath)
145 Вызывает DebugDumpAudioBuffer.Reset()
```

<a id="sym-466018"></a>

## UE::PixelStreaming2::FAudioCapturer::GetSampleRate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 148 · function

```
int32 UE::PixelStreaming2::FAudioCapturer::GetSampleRate() const
```

AST · строки 148–151

```
150 Возвращает SampleRate
```

<a id="sym-466019"></a>

## UE::PixelStreaming2::FAudioCapturer::GetNumChannels

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 153 · function

```
int32 UE::PixelStreaming2::FAudioCapturer::GetNumChannels() const
```

AST · строки 153–156

```
155 Возвращает NumChannels
```

<a id="sym-466020"></a>

## UE::PixelStreaming2::FAudioCapturer::GetMaxBufferSize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 158 · function

```
int32 UE::PixelStreaming2::FAudioCapturer::GetMaxBufferSize() const
```

AST · строки 158–161

```
160 Возвращает NumChannels * SampleRate * SampleSizeSeconds
```

<a id="sym-466021"></a>

## UE::PixelStreaming2::FAudioCapturer::ProcessAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioCapturer.cpp, строка 163 · function

```
void UE::PixelStreaming2::FAudioCapturer::ProcessAudio()
```

AST · строки 163–188

```
165 Объявляет — int32 TargetNumSamples = MaxNumberOfSamplesThatCanBePopped();
166 Если (TargetNumSamples < 0)
168   Завершает вызов без значения
171 Объявляет — Audio::VectorOps::FAlignedFloatBuffer MixingBuffer;
172 Вызывает MixingBuffer.SetNumUninitialized(GetMaxBufferSize())
174 Объявляет — int32 NumSamplesPopped = PopAudio(MixingBuffer.GetData(), TargetNumSamples, false /* bUseLatestAudio */);
175 Если (NumSamplesPopped == 0)
177   Завершает вызов без значения
180 Если (UPixelStreaming2PluginSettings::CVarDebugDumpAudio.GetValueOnAnyThread())
183   Объявляет — Audio::TSampleBuffer<int16_t> Buffer(MixingBuffer.GetData(), NumSamplesPopped, GetNumChannels(), GetSampleRate());
184   Вызывает DebugDumpAudioBuffer.Append(Buffer.GetData(), Buffer.GetNumSamples(), Buffer.GetNumChannels(), Buffer.GetSampleRate())
187 Вызывает PushAudio(MixingBuffer.GetData(), NumSamplesPopped, GetNumChannels(), GetSampleRate())
```

<a id="sym-466022"></a>

## UE::PixelStreaming2::FAudioProducer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 13 · function

```
TSharedPtr<FAudioProducer> UE::PixelStreaming2::FAudioProducer::Create(Audio::FDeviceId InAudioDeviceId,int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

AST · строки 13–25

```
15 Объявляет — TSharedPtr<FAudioProducer> Listener = TSharedPtr<FAudioProducer>(new FAudioProducer(TargetSampleRate, TargetNumChannels, PatchOutput));
16 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get(); AudioDeviceManager != nullptr)
18   Если (FAudioDevice* AudioDevice = AudioDeviceManager->GetAudioDeviceRaw(InAudioDeviceId); AudioDevice != nullptr)
20     Вызывает AudioDevice->RegisterSubmixBufferListener(Listener.ToSharedRef(), AudioDevice->GetMainSubmixObject())
24 Возвращает Listener
```

<a id="sym-466023"></a>

## UE::PixelStreaming2::FAudioProducer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 27 · function

```
TSharedPtr<FAudioProducer> UE::PixelStreaming2::FAudioProducer::Create(TSharedPtr<IPixelStreaming2AudioProducer> InAudioProducer,int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

AST · строки 27–33

```
29 Объявляет — TSharedPtr<FAudioProducer> Listener = TSharedPtr<FAudioProducer>(new FAudioProducer(TargetSampleRate, TargetNumChannels, PatchOutput));
30 Вызывает InAudioProducer->OnAudioPushed.AddSP(Listener.ToSharedRef(), &FAudioProducer::OnPushedAudio)
32 Возвращает Listener
```

<a id="sym-466024"></a>

## UE::PixelStreaming2::FAudioProducer::FAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 35 · function

```
UE::PixelStreaming2::FAudioProducer::FAudioProducer(int32 TargetSampleRate,int32 TargetNumChannels,const Audio::FPatchOutputStrongPtr & PatchOutput)
```

AST · строки 35–41

```
36 Инициализирует — : FPatchInput(PatchOutput) , TargetSampleRate(TargetSampleRate) , TargetNumChannels(TargetNumChannels) , bIsMuted(false)
40 Пустое тело функции.
```

<a id="sym-466025"></a>

## UE::PixelStreaming2::FAudioProducer::OnNewSubmixBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 43 · function

```
void UE::PixelStreaming2::FAudioProducer::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

Передаёт управление OnRawAudio с аргументами AudioData, NumSamples, NumChannels, SampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnRawAudio(AudioData, NumSamples, NumChannels, SampleRate)
```

<a id="sym-466026"></a>

## UE::PixelStreaming2::FAudioProducer::OnPushedAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 48 · function

```
void UE::PixelStreaming2::FAudioProducer::OnPushedAudio(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

Передаёт управление OnRawAudio с аргументами AudioData, NumSamples, NumChannels, SampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnRawAudio(AudioData, NumSamples, NumChannels, SampleRate)
```

<a id="sym-466027"></a>

## UE::PixelStreaming2::FAudioProducer::OnRawAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioProducer.cpp, строка 53 · function

```
void UE::PixelStreaming2::FAudioProducer::OnRawAudio(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

AST · строки 53–83

```
55 Если (bIsMuted)
57   Завершает вызов без значения
60 Объявляет — TRawAudio<const float> RawAudio = { .Data = AudioData, .NumSamples = NumSamples, .SampleRate = SampleRate, .NumChannels = NumChannels };
67 Объявляет — Audio::FAlignedFloatBuffer ProcessedAudioData;
68 Объявляет — FProcessedAudio ProcessedAudio = { .Data = ProcessedAudioData, .NumSamples = 0, .SampleRate = TargetSampleRate, .NumChannels = TargetNumChannels, .Gain = UPixelStreaming2PluginSettings::CVarWebRTCAudioGain.GetValueOnAnyThread() };
76 Если (!ProcessAudio(RawAudio, ProcessedAudio))
78   Вызывает UE_LOGFMT(LogPixelStreaming2, Warning, "FAudioProducer::OnRawAudio: Failed to process audio data.")
79   Завершает вызов без значения
82 Вызывает PushAudio(ProcessedAudio.Data.GetData(), ProcessedAudio.NumSamples)
```

<a id="sym-466028"></a>

## UE::PixelStreaming2::FAudioSink::~FAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 10 · function

```
UE::PixelStreaming2::FAudioSink::~FAudioSink()
```

AST · строки 10–22

```
12 Объявляет — FScopeLock Lock(&AudioConsumersCS);
13 Цикл — for (auto Iter = AudioConsumers.CreateIterator(); Iter; ++Iter)
15   Объявляет — TWeakPtrVariant<IPixelStreaming2AudioConsumer> AudioConsumer = *Iter;
16   Вызывает Iter.RemoveCurrent()
17   Если (TStrongPtrVariant<IPixelStreaming2AudioConsumer> PinnedAudioConsumer = AudioConsumer.Pin(); PinnedAudioConsumer.IsValid())
19     Вызывает PinnedAudioConsumer.Get()->OnAudioConsumerRemoved()
```

<a id="sym-466029"></a>

## UE::PixelStreaming2::FAudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 24 · function

```
void UE::PixelStreaming2::FAudioSink::AddAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

AST · строки 24–36

```
26 Объявляет — FScopeLock Lock(&AudioConsumersCS);
28 Если (!AudioConsumers.Contains(AudioConsumer))
30   Вызывает AudioConsumers.Add(AudioConsumer)
31   Если (TStrongPtrVariant<IPixelStreaming2AudioConsumer> PinnedAudioConsumer = AudioConsumer.Pin(); PinnedAudioConsumer.IsValid())
33     Вызывает PinnedAudioConsumer.Get()->OnAudioConsumerAdded()
```

<a id="sym-466030"></a>

## UE::PixelStreaming2::FAudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 38 · function

```
void UE::PixelStreaming2::FAudioSink::RemoveAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

AST · строки 38–50

```
40 Объявляет — FScopeLock Lock(&AudioConsumersCS);
41 Если (AudioConsumers.Contains(AudioConsumer))
43   Вызывает AudioConsumers.Remove(AudioConsumer)
45   Если (TStrongPtrVariant<IPixelStreaming2AudioConsumer> PinnedAudioConsumer = AudioConsumer.Pin(); PinnedAudioConsumer.IsValid())
47     Вызывает PinnedAudioConsumer.Get()->OnAudioConsumerRemoved()
```

<a id="sym-466031"></a>

## UE::PixelStreaming2::FAudioSink::HasAudioConsumers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 52 · function

```
bool UE::PixelStreaming2::FAudioSink::HasAudioConsumers()
```

AST · строки 52–55

```
54 Возвращает AudioConsumers.Num() > 0
```

<a id="sym-466032"></a>

## UE::PixelStreaming2::FAudioSink::OnAudioData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 57 · function

```
void UE::PixelStreaming2::FAudioSink::OnAudioData(int16_t * AudioData,uint32 NumFrames,uint32 NumChannels,uint32 SampleRate)
```

AST · строки 57–78

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FAudioSink::OnData", PixelStreaming2Channel)
64 Если (!HasAudioConsumers() || bIsMuted || IsEngineExitRequested())
66   Завершает вызов без значения
70 Объявляет — FScopeLock Lock(&AudioConsumersCS);
71 Перебор — for (TWeakPtrVariant<IPixelStreaming2AudioConsumer> AudioConsumer : AudioConsumers)
73   Если (TStrongPtrVariant<IPixelStreaming2AudioConsumer> PinnedAudioConsumer = AudioConsumer.Pin(); PinnedAudioConsumer.IsValid())
75     Вызывает PinnedAudioConsumer.Get()->ConsumeRawPCM(AudioData, SampleRate, NumChannels, NumFrames)
```

<a id="sym-466033"></a>

## UE::PixelStreaming2::FAudioSink::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSink.cpp, строка 80 · function

```
void UE::PixelStreaming2::FAudioSink::SetMuted(bool bInIsMuted)
```

Выполняет присваивание bIsMuted из bInIsMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в bIsMuted значение bInIsMuted
```

<a id="sym-466034"></a>

## UE::PixelStreaming2::FAudioSource::OnAudioBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSource.cpp, строка 7 · function

```
void UE::PixelStreaming2::FAudioSource::OnAudioBuffer(const int16_t * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate)
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-466035"></a>

## UE::PixelStreaming2::FAudioSource::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/AudioSource.cpp, строка 11 · function

```
void UE::PixelStreaming2::FAudioSource::SetMuted(bool bInIsMuted)
```

Выполняет присваивание bIsMuted из bInIsMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в bIsMuted значение bInIsMuted
```

<a id="sym-466036"></a>

## UPixelStreaming2AudioComponent::UPixelStreaming2AudioComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 17 · function

```
UPixelStreaming2AudioComponent::UPixelStreaming2AudioComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–29

```
18 Инициализирует — : Super(ObjectInitializer) , PlayerToHear(FString()) , bAutoFindPeer(true) , AudioSink(nullptr) , SoundGenerator(MakeShared<UE::PixelStreaming2::FSoundGenerator, ESPMode::ThreadSafe>())
24 Записывает в PreferredBufferLength значение 512u
25 Записывает в NumChannels значение 2
26 Записывает в PrimaryComponentTick.bCanEverTick значение true
27 Вызывает SetComponentTickEnabled(true)
28 Записывает в bAutoActivate значение true
```

<a id="sym-466037"></a>

## UPixelStreaming2AudioComponent::CreateSoundGenerator

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 31 · function

```
ISoundGeneratorPtr UPixelStreaming2AudioComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 31–36

```
33 Вызывает SoundGenerator->Initialize(InParams)
34 Вызывает Initialize(InParams.SampleRate)
35 Возвращает SoundGenerator
```

<a id="sym-466038"></a>

## UPixelStreaming2AudioComponent::OnBeginGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 38 · function

```
void UPixelStreaming2AudioComponent::OnBeginGenerate()
```

Выполняет присваивание SoundGenerator->bGeneratingAudio из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в SoundGenerator->bGeneratingAudio значение true
```

<a id="sym-466039"></a>

## UPixelStreaming2AudioComponent::OnEndGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 43 · function

```
void UPixelStreaming2AudioComponent::OnEndGenerate()
```

Выполняет присваивание SoundGenerator->bGeneratingAudio из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в SoundGenerator->bGeneratingAudio значение false
```

<a id="sym-466040"></a>

## UPixelStreaming2AudioComponent::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 48 · function

```
void UPixelStreaming2AudioComponent::BeginDestroy()
```

AST · строки 48–53

```
50 Вызывает Super::BeginDestroy()
51 Вызывает Reset()
52 Записывает в SoundGenerator значение nullptr
```

<a id="sym-466041"></a>

## UPixelStreaming2AudioComponent::ListenTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 55 · function

```
bool UPixelStreaming2AudioComponent::ListenTo(FString PlayerToListenTo)
```

AST · строки 55–63

```
57 Объявляет — IPixelStreaming2Module& PixelStreaming2Module = IPixelStreaming2Module::Get();
58 Если (!PixelStreaming2Module.IsReady())
60   Возвращает false
62 Возвращает StreamerListenTo(PixelStreaming2Module.GetDefaultStreamerID(), PlayerToListenTo)
```

<a id="sym-466042"></a>

## UPixelStreaming2AudioComponent::StreamerListenTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 65 · function

```
bool UPixelStreaming2AudioComponent::StreamerListenTo(FString StreamerId,FString PlayerToListenTo)
```

AST · строки 65–121

```
67 Если (!IPixelStreaming2Module::IsAvailable())
69   Вызывает UE_LOGF(LogPixelStreaming2, Verbose, "Pixel Streaming audio component could not listen to anything because Pixel Streaming module is not loaded. This is expected on dedicated servers.")
70   Возвращает false
73 Объявляет — IPixelStreaming2Module& PixelStreaming2Module = IPixelStreaming2Module::Get();
74 Если (!PixelStreaming2Module.IsReady())
76   Возвращает false
79 Записывает в PlayerToHear значение PlayerToListenTo
81 Если (StreamerId == FString())
83   Объявляет — FString DefaultStreamerId = PixelStreaming2Module.GetDefaultStreamerID();
85   Объявляет — TArray<FString> StreamerIds = PixelStreaming2Module.GetStreamerIds();
86   Если (StreamerIds.Contains(DefaultStreamerId))
88     Записывает в StreamerToHear значение DefaultStreamerId
90   Иначе
90     Если (StreamerIds.Num() > 0)
92       Записывает в StreamerToHear значение StreamerIds[0]
95 Иначе
97   Записывает в StreamerToHear значение StreamerId
100 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = PixelStreaming2Module.FindStreamer(StreamerToHear);
101 Если (!Streamer)
103   Возвращает false
106 Объявляет — TWeakPtr<IPixelStreaming2AudioSink> CandidateSink = WillListenToAnyPlayer() ? Streamer->GetUnlistenedAudioSink() : Streamer->GetPeerAudioSink(FString(PlayerToHear));
108 Если (!CandidateSink.IsValid())
110   Возвращает false
113 Записывает в AudioSink значение CandidateSink
115 Если (TSharedPtr<IPixelStreaming2AudioSink> PinnedSink = AudioSink.Pin())
117   Вызывает PinnedSink->AddAudioConsumer(TWeakPtrVariant<IPixelStreaming2AudioConsumer>(this))
120 Возвращает true
```

<a id="sym-466043"></a>

## UPixelStreaming2AudioComponent::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 123 · function

```
void UPixelStreaming2AudioComponent::Reset()
```

AST · строки 123–139

```
125 Записывает в PlayerToHear значение FString()
126 Записывает в StreamerToHear значение FString()
127 Если (SoundGenerator)
129   Записывает в SoundGenerator->bShouldGenerateAudio значение false
130   Вызывает SoundGenerator->EmptyBuffers()
133 Если (TSharedPtr<IPixelStreaming2AudioSink> PinnedSink = AudioSink.Pin())
135   Вызывает PinnedSink->RemoveAudioConsumer(TWeakPtrVariant<IPixelStreaming2AudioConsumer>(this))
138 Записывает в AudioSink значение nullptr
```

<a id="sym-466044"></a>

## UPixelStreaming2AudioComponent::IsListeningToPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 141 · function

```
bool UPixelStreaming2AudioComponent::IsListeningToPlayer()
```

AST · строки 141–144

```
143 Возвращает SoundGenerator->bShouldGenerateAudio
```

<a id="sym-466045"></a>

## UPixelStreaming2AudioComponent::WillListenToAnyPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 146 · function

```
bool UPixelStreaming2AudioComponent::WillListenToAnyPlayer()
```

AST · строки 146–149

```
148 Возвращает PlayerToHear == FString()
```

<a id="sym-466046"></a>

## UPixelStreaming2AudioComponent::ConsumeRawPCM

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 151 · function

```
void UPixelStreaming2AudioComponent::ConsumeRawPCM(const int16_t * AudioData,int SampleRate,size_t InNumChannels,size_t NumFrames)
```

AST · строки 151–160

```
154 Если (!SoundGenerator || !SoundGenerator->IsInitialized())
156   Завершает вызов без значения
159 Вызывает SoundGenerator->AddAudio(AudioData, SampleRate, InNumChannels, NumFrames)
```

<a id="sym-466047"></a>

## UPixelStreaming2AudioComponent::OnAudioConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 162 · function

```
void UPixelStreaming2AudioComponent::OnAudioConsumerAdded()
```

AST · строки 162–166

```
164 Записывает в SoundGenerator->bShouldGenerateAudio значение true
165 Вызывает Start()
```

<a id="sym-466048"></a>

## UPixelStreaming2AudioComponent::OnAudioConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 168 · function

```
void UPixelStreaming2AudioComponent::OnAudioConsumerRemoved()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Reset()
```

<a id="sym-466049"></a>

## UPixelStreaming2AudioComponent::TickComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.cpp, строка 173 · function

```
void UPixelStreaming2AudioComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 173–200

```
176 Объявляет — bool bPixelStreaming2Loaded = IPixelStreaming2Module::IsAvailable();
179 Если (IsRunningCommandlet())
181   Завершает вызов без значения
185 Если (!bAutoFindPeer)
187   Завершает вызов без значения
191 Если (IsListeningToPlayer())
193   Завершает вызов без значения
196 Если (StreamerListenTo(StreamerToHear, PlayerToHear))
198   Вызывает UE_LOGF(LogPixelStreaming2, Log, "PixelStreaming2 audio component found a WebRTC peer to listen to.")
```

<a id="sym-466050"></a>

## UPixelStreaming2AudioComponent::UPixelStreaming2AudioComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 26 · prototype

```
UPixelStreaming2AudioComponent::UPixelStreaming2AudioComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466036)

<a id="sym-466051"></a>

## UPixelStreaming2AudioComponent::OnBeginGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 29 · prototype

```
void UPixelStreaming2AudioComponent::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-0467.md#sym-466038)

Комментарий исходника

```
~ Begin USynthComponent interface
```

<a id="sym-466052"></a>

## UPixelStreaming2AudioComponent::OnEndGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 30 · prototype

```
void UPixelStreaming2AudioComponent::OnEndGenerate()
```

[Разбор связанной реализации](symbols-0467.md#sym-466039)

<a id="sym-466053"></a>

## UPixelStreaming2AudioComponent::CreateSoundGenerator

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 31 · prototype

```
ISoundGeneratorPtr UPixelStreaming2AudioComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0467.md#sym-466037)

<a id="sym-466054"></a>

## UPixelStreaming2AudioComponent::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 35 · prototype

```
void UPixelStreaming2AudioComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0467.md#sym-466040)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-466055"></a>

## UPixelStreaming2AudioComponent::TickComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 39 · prototype

```
void UPixelStreaming2AudioComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0467.md#sym-466049)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-466056"></a>

## UPixelStreaming2AudioComponent::ListenTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 71 · prototype

```
bool UPixelStreaming2AudioComponent::ListenTo(FString PlayerToListenTo)
```

[Разбор связанной реализации](symbols-0467.md#sym-466041)

Комментарий исходника

```
Listen to a specific player on the default streamer. If the player is not found this component will be silent.
```

<a id="sym-466057"></a>

## UPixelStreaming2AudioComponent::StreamerListenTo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 75 · prototype

```
bool UPixelStreaming2AudioComponent::StreamerListenTo(FString StreamerId,FString PlayerToListenTo)
```

[Разбор связанной реализации](symbols-0467.md#sym-466042)

Комментарий исходника

```
Listen to a specific player. If the player is not found this component will be silent.
```

<a id="sym-466058"></a>

## UPixelStreaming2AudioComponent::IsListeningToPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 79 · prototype

```
bool UPixelStreaming2AudioComponent::IsListeningToPlayer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466044)

Комментарий исходника

```
True if listening to a connected WebRTC peer through Pixel Streaming.
```

<a id="sym-466059"></a>

## UPixelStreaming2AudioComponent::WillListenToAnyPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 81 · prototype

```
bool UPixelStreaming2AudioComponent::WillListenToAnyPlayer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466045)

<a id="sym-466060"></a>

## UPixelStreaming2AudioComponent::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 85 · prototype

```
void UPixelStreaming2AudioComponent::Reset()
```

[Разбор связанной реализации](symbols-0467.md#sym-466043)

Комментарий исходника

```
Stops listening to any connected player/peer and resets internal state so component is ready to listen again.
```

<a id="sym-466061"></a>

## UPixelStreaming2AudioComponent::ConsumeRawPCM

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 88 · prototype

```
void UPixelStreaming2AudioComponent::ConsumeRawPCM(const int16_t * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

[Разбор связанной реализации](symbols-0467.md#sym-466046)

Комментарий исходника

```
~ Begin IPixelStreaming2AudioConsumer interface
```

<a id="sym-466062"></a>

## UPixelStreaming2AudioComponent::OnAudioConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 89 · prototype

```
void UPixelStreaming2AudioComponent::OnAudioConsumerAdded()
```

[Разбор связанной реализации](symbols-0467.md#sym-466047)

<a id="sym-466063"></a>

## UPixelStreaming2AudioComponent::OnAudioConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2AudioComponent.h, строка 90 · prototype

```
void UPixelStreaming2AudioComponent::OnAudioConsumerRemoved()
```

[Разбор связанной реализации](symbols-0467.md#sym-466048)

<a id="sym-466064"></a>

## GetStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 13 · function

```
TSharedPtr<IPixelStreaming2Streamer> GetStreamer(FString StreamerId)
```

AST · строки 13–25

```
15 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(StreamerId);
16 Если (Streamer)
18   Возвращает Streamer
20 Иначе
22   Вызывает UE_LOGF(LogPixelStreaming2, Error, "Unable to get streamer with id %ls", *StreamerId)
23   Возвращает nullptr
```

<a id="sym-466065"></a>

## UPixelStreaming2Blueprints::SendResponse

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 27 · function

```
void UPixelStreaming2Blueprints::SendResponse(FString Descriptor)
```

AST · строки 27–30

```
29 Вызывает StreamerSendResponse(GetDefaultStreamerID(), Descriptor)
```

<a id="sym-466066"></a>

## UPixelStreaming2Blueprints::StreamerSendResponse

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 33 · function

```
void UPixelStreaming2Blueprints::StreamerSendResponse(FString StreamerId,FString Descriptor)
```

AST · строки 33–39

```
35 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
37   Вызывает Streamer->SendAllPlayersMessage(TEXT("Response"), Descriptor)
```

<a id="sym-466067"></a>

## UPixelStreaming2Blueprints::SendFileAsByteArray

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 41 · function

```
void UPixelStreaming2Blueprints::SendFileAsByteArray(TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

AST · строки 41–44

```
43 Вызывает StreamerSendFileAsByteArray(GetDefaultStreamerID(), ByteArray, MimeType, FileExtension)
```

<a id="sym-466068"></a>

## UPixelStreaming2Blueprints::StreamerSendFileAsByteArray

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 46 · function

```
void UPixelStreaming2Blueprints::StreamerSendFileAsByteArray(FString StreamerId,TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

AST · строки 46–53

```
48 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
50   Объявляет — const TArray64<uint8> LargeByteArray(ByteArray);
51   Вызывает Streamer->SendFileData(LargeByteArray, MimeType, FileExtension)
```

<a id="sym-466069"></a>

## UPixelStreaming2Blueprints::SendFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 55 · function

```
void UPixelStreaming2Blueprints::SendFile(FString FilePath,FString MimeType,FString FileExtension)
```

AST · строки 55–58

```
57 Вызывает StreamerSendFile(GetDefaultStreamerID(), FilePath, MimeType, FileExtension)
```

<a id="sym-466070"></a>

## UPixelStreaming2Blueprints::StreamerSendFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 60 · function

```
void UPixelStreaming2Blueprints::StreamerSendFile(FString StreamerId,FString FilePath,FString MimeType,FString FileExtension)
```

AST · строки 60–75

```
62 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
64   Объявляет — TArray64<uint8> ByteData;
65   Объявляет — bool bSuccess = FFileHelper::LoadFileToArray(ByteData, *FilePath);
66   Если (bSuccess)
68     Вызывает Streamer->SendFileData(ByteData, MimeType, FileExtension)
70   Иначе
72     Вызывает UE_LOGF(LogPixelStreaming2, Error, "FileHelper failed to load file data")
```

<a id="sym-466071"></a>

## UPixelStreaming2Blueprints::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 77 · function

```
void UPixelStreaming2Blueprints::ForceKeyFrame()
```

AST · строки 77–80

```
79 Вызывает StreamerForceKeyFrame(GetDefaultStreamerID())
```

<a id="sym-466072"></a>

## UPixelStreaming2Blueprints::StreamerForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 82 · function

```
void UPixelStreaming2Blueprints::StreamerForceKeyFrame(FString StreamerId)
```

AST · строки 82–88

```
84 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
86   Вызывает Streamer->ForceKeyFrame()
```

<a id="sym-466073"></a>

## UPixelStreaming2Blueprints::FreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 90 · function

```
void UPixelStreaming2Blueprints::FreezeFrame(UTexture2D * Texture)
```

AST · строки 90–93

```
92 Вызывает StreamerFreezeStream(GetDefaultStreamerID(), Texture)
```

<a id="sym-466074"></a>

## UPixelStreaming2Blueprints::StreamerFreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 95 · function

```
void UPixelStreaming2Blueprints::StreamerFreezeStream(FString StreamerId,UTexture2D * Texture)
```

AST · строки 95–101

```
97 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
99   Вызывает Streamer->FreezeStream(Texture)
```

<a id="sym-466075"></a>

## UPixelStreaming2Blueprints::UnfreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 103 · function

```
void UPixelStreaming2Blueprints::UnfreezeFrame()
```

AST · строки 103–106

```
105 Вызывает StreamerUnfreezeStream(GetDefaultStreamerID())
```

<a id="sym-466076"></a>

## UPixelStreaming2Blueprints::StreamerUnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 108 · function

```
void UPixelStreaming2Blueprints::StreamerUnfreezeStream(FString StreamerId)
```

AST · строки 108–114

```
110 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
112   Вызывает Streamer->UnfreezeStream()
```

<a id="sym-466077"></a>

## UPixelStreaming2Blueprints::KickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 116 · function

```
void UPixelStreaming2Blueprints::KickPlayer(FString PlayerId)
```

AST · строки 116–119

```
118 Вызывает StreamerKickPlayer(GetDefaultStreamerID(), PlayerId)
```

<a id="sym-466078"></a>

## UPixelStreaming2Blueprints::StreamerKickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 121 · function

```
void UPixelStreaming2Blueprints::StreamerKickPlayer(FString StreamerId,FString PlayerId)
```

AST · строки 121–127

```
123 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
125   Вызывает Streamer->KickPlayer(PlayerId)
```

<a id="sym-466079"></a>

## UPixelStreaming2Blueprints::GetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 129 · function

```
TArray<FString> UPixelStreaming2Blueprints::GetConnectedPlayers()
```

AST · строки 129–132

```
131 Возвращает StreamerGetConnectedPlayers(GetDefaultStreamerID())
```

<a id="sym-466080"></a>

## UPixelStreaming2Blueprints::StreamerGetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 134 · function

```
TArray<FString> UPixelStreaming2Blueprints::StreamerGetConnectedPlayers(FString StreamerId)
```

AST · строки 134–145

```
136 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = GetStreamer(StreamerId))
138   Возвращает Streamer->GetConnectedPlayers()
140 Иначе
142   Вызывает UE_LOGF(LogPixelStreaming2, Error, "No streamer found with specified id - %ls. Returning no connected players.", *StreamerId)
143   Возвращает {}
```

<a id="sym-466081"></a>

## UPixelStreaming2Blueprints::GetDefaultStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 147 · function

```
FString UPixelStreaming2Blueprints::GetDefaultStreamerID()
```

AST · строки 147–150

```
149 Возвращает IPixelStreaming2Module::Get().GetDefaultStreamerID()
```

<a id="sym-466082"></a>

## UPixelStreaming2Blueprints::GetJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 152 · function

```
void UPixelStreaming2Blueprints::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

Передаёт управление UE::PixelStreaming2::ExtractJsonFromDescriptor с аргументами Descriptor, FieldName, StringValue, Success. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает UE::PixelStreaming2::ExtractJsonFromDescriptor(Descriptor, FieldName, StringValue, Success)
```

<a id="sym-466083"></a>

## UPixelStreaming2Blueprints::AddJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 157 · function

```
void UPixelStreaming2Blueprints::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

Передаёт управление UE::PixelStreaming2::ExtendJsonWithField с аргументами Descriptor, FieldName, StringValue, NewDescriptor, Success. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UE::PixelStreaming2::ExtendJsonWithField(Descriptor, FieldName, StringValue, NewDescriptor, Success)
```

<a id="sym-466084"></a>

## UPixelStreaming2Blueprints::GetDelegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.cpp, строка 162 · function

```
UPixelStreaming2Delegates * UPixelStreaming2Blueprints::GetDelegates()
```

Возвращает результат UPixelStreaming2Delegates::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает UPixelStreaming2Delegates::Get()
```

<a id="sym-466085"></a>

## UPixelStreaming2Blueprints::SendResponse

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 19 · prototype

```
void UPixelStreaming2Blueprints::SendResponse(FString Descriptor)
```

[Разбор связанной реализации](symbols-0467.md#sym-466065)

<a id="sym-466086"></a>

## UPixelStreaming2Blueprints::StreamerSendResponse

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 23 · prototype

```
void UPixelStreaming2Blueprints::StreamerSendResponse(FString StreamerId,FString Descriptor)
```

[Разбор связанной реализации](symbols-0467.md#sym-466066)

<a id="sym-466087"></a>

## UPixelStreaming2Blueprints::SendFileAsByteArray

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 33 · prototype

```
void UPixelStreaming2Blueprints::SendFileAsByteArray(TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0467.md#sym-466067)

Комментарий исходника

```
Send a specified byte array over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param   ByteArray       The raw data that will be sent over the data channel
@param   MimeType        The mime type of the file. Used for reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-466088"></a>

## UPixelStreaming2Blueprints::StreamerSendFileAsByteArray

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 44 · prototype

```
void UPixelStreaming2Blueprints::StreamerSendFileAsByteArray(FString StreamerId,TArray<uint8> ByteArray,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0467.md#sym-466068)

Комментарий исходника

```
Send a specified byte array over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param	StreamerId		The streamer use when sending the data
@param   ByteArray       The raw data that will be sent over the data channel
@param   MimeType        The mime type of the file. Used for reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-466089"></a>

## UPixelStreaming2Blueprints::SendFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 54 · prototype

```
void UPixelStreaming2Blueprints::SendFile(FString Filepath,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0467.md#sym-466069)

Комментарий исходника

```
Send a specified file over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param   FilePath        The path to the file that will be sent
@param   MimeType        The mime type of the file. Used for file reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-466090"></a>

## UPixelStreaming2Blueprints::StreamerSendFile

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 65 · prototype

```
void UPixelStreaming2Blueprints::StreamerSendFile(FString StreamerId,FString Filepath,FString MimeType,FString FileExtension)
```

[Разбор связанной реализации](symbols-0467.md#sym-466070)

Комментарий исходника

```
Send a specified file over the WebRTC peer connection data channel. The extension and mime type are used for file reconstruction on the front end

@param	StreamerId		The streamer use when sending the data
@param   FilePath        The path to the file that will be sent
@param   MimeType        The mime type of the file. Used for file reconstruction on the front end
@param   FileExtension   The file extension. Used for file reconstruction on the front end
```

<a id="sym-466091"></a>

## UPixelStreaming2Blueprints::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 71 · prototype

```
void UPixelStreaming2Blueprints::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466071)

Комментарий исходника

```
Force a key frame to be sent to the default streamer (if there is one).
```

<a id="sym-466092"></a>

## UPixelStreaming2Blueprints::StreamerForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 77 · prototype

```
void UPixelStreaming2Blueprints::StreamerForceKeyFrame(FString StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466072)

Комментарий исходника

```
Force a key frame to be sent to the specified streamer.
```

<a id="sym-466093"></a>

## UPixelStreaming2Blueprints::FreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 84 · prototype

```
void UPixelStreaming2Blueprints::FreezeFrame(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466073)

Комментарий исходника

```
Freeze the video stream of the default streamer (if there is one).
@param   Texture         The freeze frame to display. If null then show the last frame that was streamed.
```

<a id="sym-466094"></a>

## UPixelStreaming2Blueprints::UnfreezeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 90 · prototype

```
void UPixelStreaming2Blueprints::UnfreezeFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466075)

Комментарий исходника

```
Unfreeze the video stream of the default streamer (if there is one).
```

<a id="sym-466095"></a>

## UPixelStreaming2Blueprints::StreamerFreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 98 · prototype

```
void UPixelStreaming2Blueprints::StreamerFreezeStream(FString StreamerId,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466074)

Комментарий исходника

```
Freeze the video stream of the specified video stream.
@param	StreamerId		The id of the streamer to freeze.
@param   Texture         The freeze frame to display. If null then show the last frame that was streamed.
```

<a id="sym-466096"></a>

## UPixelStreaming2Blueprints::StreamerUnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 105 · prototype

```
void UPixelStreaming2Blueprints::StreamerUnfreezeStream(FString StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466076)

Комментарий исходника

```
Unfreeze the video stream of the specified streamer.
@param StreamerId		The id of the streamer to unfreeze.
```

<a id="sym-466097"></a>

## UPixelStreaming2Blueprints::KickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 112 · prototype

```
void UPixelStreaming2Blueprints::KickPlayer(FString PlayerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466077)

Комментарий исходника

```
Kick a player that is connected to the default streamer (if there is a default streamer).
@param   PlayerId         The ID of the player to kick.
```

<a id="sym-466098"></a>

## UPixelStreaming2Blueprints::StreamerKickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 120 · prototype

```
void UPixelStreaming2Blueprints::StreamerKickPlayer(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466078)

Комментарий исходника

```
Kick a player connected to the specified streamer.
@param	StreamerId		The streamer which the player belongs
@param   PlayerId        The ID of the player to kick.
```

<a id="sym-466099"></a>

## UPixelStreaming2Blueprints::GetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 128 · prototype

```
TArray<FString> UPixelStreaming2Blueprints::GetConnectedPlayers()
```

[Разбор связанной реализации](symbols-0467.md#sym-466079)

Комментарий исходника

```
@brief Get the connected players

@return TArray<FString> The connected players
```

<a id="sym-466100"></a>

## UPixelStreaming2Blueprints::StreamerGetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 137 · prototype

```
TArray<FString> UPixelStreaming2Blueprints::StreamerGetConnectedPlayers(FString StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466080)

Комментарий исходника

```
@brief Get the connected players

@param StreamerId	The streamer whose list of players you wish to get
@return TArray<FString> The connected players
```

<a id="sym-466101"></a>

## UPixelStreaming2Blueprints::GetDefaultStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 143 · prototype

```
FString UPixelStreaming2Blueprints::GetDefaultStreamerID()
```

[Разбор связанной реализации](symbols-0467.md#sym-466081)

Комментарий исходника

```
Get the default Streamer ID
```

<a id="sym-466102"></a>

## UPixelStreaming2Blueprints::GetJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 157 · prototype

```
void UPixelStreaming2Blueprints::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

[Разбор связанной реализации](symbols-0467.md#sym-466082)

Комментарий исходника

```
Helper function to extract a string field from a JSON descriptor of a
UI interaction given its field name.
The field name may be hierarchical, delimited by a period. For example,
to access the Width value of a Resolution command above you should use
"Resolution.Width" to get the width value.
@param Descriptor - The UI interaction JSON descriptor.
@param FieldName - The name of the field to look for in the JSON.
@param StringValue - The string value associated with the field name.
@param Success - True if the field exists in the JSON data.
```

<a id="sym-466103"></a>

## UPixelStreaming2Blueprints::AddJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 169 · prototype

```
void UPixelStreaming2Blueprints::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

[Разбор связанной реализации](symbols-0467.md#sym-466083)

Комментарий исходника

```
Helper function to add a string field to a JSON descriptor. This produces
a new descriptor which may then be chained to add further string fields.
@param Descriptor - The initial JSON descriptor which may be blank initially.
@param FieldName - The name of the field to add to the JSON.
@param StringValue - The string value associated with the field name.
@param NewDescriptor - The JSON descriptor with the string field added.
@param Success - True if the string field could be added successfully.
```

<a id="sym-466104"></a>

## UPixelStreaming2Blueprints::GetDelegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2Blueprints.h, строка 177 · prototype

```
UPixelStreaming2Delegates * UPixelStreaming2Blueprints::GetDelegates()
```

[Разбор связанной реализации](symbols-0467.md#sym-466084)

Комментарий исходника

```
Get the singleton. This allows application-specific blueprints to bind
to delegates of interest.
```

<a id="sym-466105"></a>

## UPixelStreaming2Input::UPixelStreaming2Input

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 16 · function

```
UPixelStreaming2Input::UPixelStreaming2Input(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bAutoActivate значение true
20 Записывает в PrimaryComponentTick.bCanEverTick значение true
21 Вызывает SetComponentTickEnabled(true)
```

<a id="sym-466106"></a>

## UPixelStreaming2Input::BeginPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 24 · function

```
void UPixelStreaming2Input::BeginPlay()
```

AST · строки 24–29

```
26 Вызывает Super::BeginPlay()
28 Вызывает UE::PixelStreaming2::InputComponents.Add(reinterpret_cast<uintptr_t>(this), this)
```

<a id="sym-466107"></a>

## UPixelStreaming2Input::EndPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 31 · function

```
void UPixelStreaming2Input::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 31–36

```
33 Вызывает Super::EndPlay(EndPlayReason)
35 Вызывает UE::PixelStreaming2::InputComponents.Remove(reinterpret_cast<uintptr_t>(this))
```

<a id="sym-466108"></a>

## UPixelStreaming2Input::SendPixelStreaming2Response

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 38 · function

```
void UPixelStreaming2Input::SendPixelStreaming2Response(const FString & Descriptor)
```

AST · строки 38–49

```
40 Вызывает IPixelStreaming2Module::Get().ForEachStreamer([&Descriptor, this](TSharedPtr<IPixelStreaming2Streamer> Streamer) { TSharedPtr<IPixelStreaming2InputHandler> Handler = Streamer->GetInputHandler().Pin(); if (!Handler) { UE_LOGF(LogPixelStreaming2, Error, "Pixel Streaming input handler was null when sending response message."); return; } Streamer->SendAllPlayersMessage(EPixelStreaming2FromStreamerMessage::Response, Descriptor); })
```

<a id="sym-466109"></a>

## UPixelStreaming2Input::SendPixelStreaming2Response::__anon32a930b20102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 40 · function

```
UPixelStreaming2Input::SendPixelStreaming2Response::__anon32a930b20102(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 40–48

```
40 Захват лямбды — [&Descriptor, this]
41 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> Handler = Streamer->GetInputHandler().Pin();
42 Если (!Handler)
44   Вызывает UE_LOGF(LogPixelStreaming2, Error, "Pixel Streaming input handler was null when sending response message.")
45   Завершает вызов без значения
47 Вызывает Streamer->SendAllPlayersMessage(EPixelStreaming2FromStreamerMessage::Response, Descriptor)
```

<a id="sym-466110"></a>

## UPixelStreaming2Input::GetJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 51 · function

```
void UPixelStreaming2Input::GetJsonStringValue(FString Descriptor,FString FieldName,FString & StringValue,bool & Success)
```

Передаёт управление UE::PixelStreaming2::ExtractJsonFromDescriptor с аргументами Descriptor, FieldName, StringValue, Success. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает UE::PixelStreaming2::ExtractJsonFromDescriptor(Descriptor, FieldName, StringValue, Success)
```

<a id="sym-466111"></a>

## UPixelStreaming2Input::AddJsonStringValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2InputComponent.cpp, строка 56 · function

```
void UPixelStreaming2Input::AddJsonStringValue(const FString & Descriptor,FString FieldName,FString StringValue,FString & NewDescriptor,bool & Success)
```

Передаёт управление UE::PixelStreaming2::ExtendJsonWithField с аргументами Descriptor, FieldName, StringValue, NewDescriptor, Success. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает UE::PixelStreaming2::ExtendJsonWithField(Descriptor, FieldName, StringValue, NewDescriptor, Success)
```

<a id="sym-466112"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::FPixelStreaming2MediaTextureResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 28 · function

```
UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::FPixelStreaming2MediaTextureResource(TWeakObjectPtr<UPixelStreaming2MediaTexture> Owner)
```

AST · строки 28–31

```
29 Инициализирует — : MediaTexture(Owner)
30 Пустое тело функции.
```

<a id="sym-466113"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::~FPixelStreaming2MediaTextureResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 33 · function

```
UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::~FPixelStreaming2MediaTextureResource()
```

Передаёт управление TextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-466114"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::InitRHI

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 38 · function

```
void UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 38–48

```
40 Объявляет — TStrongObjectPtr<UPixelStreaming2MediaTexture> PinnedMediaTexture = MediaTexture.Pin();
41 Если (PinnedMediaTexture.IsValid())
43   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer( (ESamplerFilter)UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetSamplerFilter(PinnedMediaTexture.Get()), AM_Border, AM_Border, AM_Wrap);
46   Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
```

<a id="sym-466115"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::ReleaseRHI

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 50 · function

```
void UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::ReleaseRHI()
```

AST · строки 50–59

```
52 Вызывает TextureRHI.SafeRelease()
54 Объявляет — TStrongObjectPtr<UPixelStreaming2MediaTexture> PinnedMediaTexture = MediaTexture.Pin();
55 Если (PinnedMediaTexture.IsValid())
57   Вызывает RHIClearTextureReference(PinnedMediaTexture->TextureReference.TextureReferenceRHI)
```

<a id="sym-466116"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetSizeX

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 61 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetSizeX() const
```

AST · строки 61–64

```
63 Возвращает TextureRHI.IsValid() ? TextureRHI->GetSizeXYZ().X : 0
```

<a id="sym-466117"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetSizeY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 66 · function

```
uint32 UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetSizeY() const
```

AST · строки 66–69

```
68 Возвращает TextureRHI.IsValid() ? TextureRHI->GetSizeXYZ().Y : 0
```

<a id="sym-466118"></a>

## UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetResourceSize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 71 · function

```
SIZE_T UE::PixelStreaming2::FPixelStreaming2MediaTextureResource::GetResourceSize()
```

AST · строки 71–74

```
73 Возвращает CalcTextureSize(GetSizeX(), GetSizeY(), EPixelFormat::PF_A8R8G8B8, 1)
```

<a id="sym-466119"></a>

## UPixelStreaming2MediaTexture::UPixelStreaming2MediaTexture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 81 · function

```
UPixelStreaming2MediaTexture::UPixelStreaming2MediaTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 81–85

```
82 Инициализирует — : Super(ObjectInitializer)
84 Вызывает SetResource(nullptr)
```

<a id="sym-466120"></a>

## UPixelStreaming2MediaTexture::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 87 · function

```
void UPixelStreaming2MediaTexture::BeginDestroy()
```

AST · строки 87–92

```
89 Вызывает SetResource(nullptr)
91 Вызывает Super::BeginDestroy()
```

<a id="sym-466121"></a>

## UPixelStreaming2MediaTexture::GetResourceSizeEx

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 94 · function

```
void UPixelStreaming2MediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 94–102

```
96 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
98 Если (CurrentResource)
100   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(CurrentResource->GetResourceSize())
```

<a id="sym-466122"></a>

## UPixelStreaming2MediaTexture::CreateResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 104 · function

```
FTextureResource * UPixelStreaming2MediaTexture::CreateResource()
```

AST · строки 104–116

```
106 Если (CurrentResource)
108   Вызывает SetResource(nullptr)
109   Записывает в CurrentResource значение nullptr
112 Записывает в CurrentResource значение new UE::PixelStreaming2::FPixelStreaming2MediaTextureResource(this)
113 Вызывает InitializeResources()
115 Возвращает CurrentResource
```

<a id="sym-466123"></a>

## UPixelStreaming2MediaTexture::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 118 · function

```
void UPixelStreaming2MediaTexture::ConsumeFrame(FTextureRHIRef Frame)
```

AST · строки 118–126

```
120 Вызывает AsyncTask(ENamedThreads::GetRenderThread(), [this, Frame]() { FScopeLock Lock(&RenderSyncContext); FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get(); UpdateTextureReference(RHICmdList, Frame); })
```

<a id="sym-466124"></a>

## UPixelStreaming2MediaTexture::ConsumeFrame::__anonf9ea70e00102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 120 · function

```
UPixelStreaming2MediaTexture::ConsumeFrame::__anonf9ea70e00102()
```

Лямбда AST · строки 120–125

```
120 Захват лямбды — [this, Frame]
121 Объявляет — FScopeLock Lock(&RenderSyncContext);
123 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
124 Вызывает UpdateTextureReference(RHICmdList, Frame)
```

<a id="sym-466125"></a>

## UPixelStreaming2MediaTexture::GetResource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 128 · function

```
const FTextureResource * UPixelStreaming2MediaTexture::GetResource() const
```

AST · строки 128–131

```
130 Возвращает CurrentResource
```

<a id="sym-466126"></a>

## UPixelStreaming2MediaTexture::InitializeResources

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 133 · function

```
void UPixelStreaming2MediaTexture::InitializeResources()
```

AST · строки 133–154

```
135 Вызывает ENQUEUE_RENDER_COMMAND(FPixelStreamingMediaTextureUpdateTextureReference) ([this](FRHICommandListImmediate& RHICmdList) { // Set the default video texture to reference nothing FTextureRHIRef ShaderTexture2D; FTextureRHIRef RenderableTexture; FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), DEFAULT_WIDTH, DEFAULT_HEIGHT, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f))) .SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable) .SetInitialState(ERHIAccess::SRVMask); RenderableTexture = RHICmdList.CreateTexture(RenderTargetTextureDesc); ShaderTexture2D = RenderableTexture; CurrentResource->TextureRHI = RenderableTexture; RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI); })
```

<a id="sym-466127"></a>

## UPixelStreaming2MediaTexture::InitializeResources::__anonf9ea70e00202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 136 · function

```
UPixelStreaming2MediaTexture::InitializeResources::__anonf9ea70e00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 136–153

```
136 Захват лямбды — [this]
138 Объявляет — FTextureRHIRef ShaderTexture2D;
139 Объявляет — FTextureRHIRef RenderableTexture;
141 Объявляет — FRHITextureCreateDesc RenderTargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT(""), DEFAULT_WIDTH, DEFAULT_HEIGHT, EPixelFormat::PF_B8G8R8A8) .SetClearValue(FClearValueBinding(FLinearColor(0.0f, 0.0f, 0.0f))) .SetFlags(ETextureCreateFlags::ShaderResource | TexCreate_RenderTargetable) .SetInitialState(ERHIAccess::SRVMask);
147 Записывает в RenderableTexture значение RHICmdList.CreateTexture(RenderTargetTextureDesc)
148 Записывает в ShaderTexture2D значение RenderableTexture
150 Записывает в CurrentResource->TextureRHI значение RenderableTexture
152 Вызывает RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI)
```

<a id="sym-466128"></a>

## UPixelStreaming2MediaTexture::UpdateTextureReference

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2MediaTexture.cpp, строка 156 · function

```
void UPixelStreaming2MediaTexture::UpdateTextureReference(FRHICommandList & RHICmdList,FTextureRHIRef Reference)
```

AST · строки 156–176

```
158 Если (CurrentResource)
160   Если (Reference.IsValid() && CurrentResource->TextureRHI != Reference)
162     Записывает в CurrentResource->TextureRHI значение Reference
163     Вызывает RHICmdList.UpdateTextureReference(TextureReference.TextureReferenceRHI, CurrentResource->TextureRHI)
165   Иначе
165     Если (!Reference.IsValid())
167       Если (CurrentResource)
169         Вызывает InitializeResources()
172         Вызывает FlushRenderingCommands()
```

<a id="sym-466129"></a>

## UPixelStreaming2StreamerComponent::UPixelStreaming2StreamerComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 13 · function

```
UPixelStreaming2StreamerComponent::UPixelStreaming2StreamerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-466130"></a>

## UPixelStreaming2StreamerComponent::BeginPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 18 · function

```
void UPixelStreaming2StreamerComponent::BeginPlay()
```

AST · строки 18–25

```
20 Вызывает Super::BeginPlay()
21 Если (Streamer)
23   Вызывает SetupStreamerInput()
```

<a id="sym-466131"></a>

## UPixelStreaming2StreamerComponent::EndPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 27 · function

```
void UPixelStreaming2StreamerComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 27–34

```
29 Вызывает Super::EndPlay(EndPlayReason)
30 Если (Streamer)
32   Вызывает IPixelStreaming2Module::Get().DeleteStreamer(Streamer)
```

<a id="sym-466132"></a>

## UPixelStreaming2StreamerComponent::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 36 · function

```
FString UPixelStreaming2StreamerComponent::GetId()
```

AST · строки 36–43

```
38 Если (Streamer)
40   Возвращает Streamer->GetId()
42 Возвращает ""
```

<a id="sym-466133"></a>

## UPixelStreaming2StreamerComponent::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 45 · function

```
void UPixelStreaming2StreamerComponent::StartStreaming()
```

AST · строки 45–79

```
47 Если (!Streamer)
49   Вызывает CreateStreamer()
52 Если (VideoProducer && VideoProducer->GetVideoProducer())
54   Вызывает Streamer->SetVideoProducer(VideoProducer->GetVideoProducer())
56 Иначе
58   Вызывает Streamer->SetVideoProducer(UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture())
61 Вызывает Streamer->SetCoupleFramerate(CoupleFramerate)
63 Если (StreamFPSOverride > 0)
65   Вызывает Streamer->SetStreamFPS(StreamFPSOverride)
68 Если (UsePixelStreamingURL)
70   Объявляет — FString ServerURL;
71   Вызывает FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingURL="), ServerURL)
72   Вызывает Streamer->SetConnectionURL(ServerURL)
74 Иначе
76   Вызывает Streamer->SetConnectionURL(SignallingServerURL)
78 Вызывает Streamer->StartStreaming()
```

<a id="sym-466134"></a>

## UPixelStreaming2StreamerComponent::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 81 · function

```
void UPixelStreaming2StreamerComponent::StopStreaming()
```

AST · строки 81–87

```
83 Если (Streamer)
85   Вызывает Streamer->StopStreaming()
```

<a id="sym-466135"></a>

## UPixelStreaming2StreamerComponent::IsStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 89 · function

```
bool UPixelStreaming2StreamerComponent::IsStreaming()
```

AST · строки 89–92

```
91 Возвращает Streamer && Streamer->IsStreaming()
```

<a id="sym-466136"></a>

## UPixelStreaming2StreamerComponent::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 94 · function

```
void UPixelStreaming2StreamerComponent::ForceKeyFrame()
```

AST · строки 94–100

```
96 Если (Streamer)
98   Вызывает Streamer->ForceKeyFrame()
```

<a id="sym-466137"></a>

## UPixelStreaming2StreamerComponent::FreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 102 · function

```
void UPixelStreaming2StreamerComponent::FreezeStream(UTexture2D * Texture)
```

AST · строки 102–108

```
104 Если (Streamer)
106   Вызывает Streamer->FreezeStream(Texture)
```

<a id="sym-466138"></a>

## UPixelStreaming2StreamerComponent::UnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 110 · function

```
void UPixelStreaming2StreamerComponent::UnfreezeStream()
```

AST · строки 110–116

```
112 Если (Streamer)
114   Вызывает Streamer->UnfreezeStream()
```

<a id="sym-466139"></a>

## UPixelStreaming2StreamerComponent::SendAllPlayersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 118 · function

```
void UPixelStreaming2StreamerComponent::SendAllPlayersMessage(FString MessageType,const FString & Descriptor)
```

AST · строки 118–124

```
120 Если (Streamer)
122   Вызывает Streamer->SendAllPlayersMessage(MessageType, Descriptor)
```

<a id="sym-466140"></a>

## UPixelStreaming2StreamerComponent::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 126 · function

```
void UPixelStreaming2StreamerComponent::SendPlayerMessage(FString PlayerId,FString MessageType,const FString & Descriptor)
```

AST · строки 126–132

```
128 Если (Streamer)
130   Вызывает Streamer->SendPlayerMessage(PlayerId, MessageType, Descriptor)
```

<a id="sym-466141"></a>

## UPixelStreaming2StreamerComponent::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 134 · function

```
void UPixelStreaming2StreamerComponent::CreateStreamer()
```

AST · строки 134–141

```
136 Записывает в Streamer значение IPixelStreaming2Module::Get().CreateStreamer(StreamerId)
137 Вызывает Streamer->OnStreamingStarted().AddUObject(this, &UPixelStreaming2StreamerComponent::StreamingStarted)
138 Вызывает Streamer->OnStreamingStopped().AddUObject(this, &UPixelStreaming2StreamerComponent::StreamingStopped)
140 Вызывает SetupStreamerInput()
```

<a id="sym-466142"></a>

## UPixelStreaming2StreamerComponent::StreamingStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 143 · function

```
void UPixelStreaming2StreamerComponent::StreamingStarted(IPixelStreaming2Streamer *)
```

Передаёт управление OnStreamingStarted.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnStreamingStarted.Broadcast()
```

<a id="sym-466143"></a>

## UPixelStreaming2StreamerComponent::StreamingStopped

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 148 · function

```
void UPixelStreaming2StreamerComponent::StreamingStopped(IPixelStreaming2Streamer *)
```

Передаёт управление OnStreamingStopped.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnStreamingStopped.Broadcast()
```

<a id="sym-466144"></a>

## UPixelStreaming2StreamerComponent::SetupStreamerInput

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.cpp, строка 153 · function

```
void UPixelStreaming2StreamerComponent::SetupStreamerInput()
```

AST · строки 153–169

```
155 Если (!GIsEditor)
158   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
160     Объявляет — TSharedPtr<FSceneViewport> TargetViewport = GameEngine->SceneViewport;
161     Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = Streamer->GetInputHandler().Pin();
162     Если (TargetViewport.IsValid() && InputHandler.IsValid())
164       Вызывает InputHandler->SetTargetViewport(TargetViewport->GetViewportWidget())
165       Вызывает InputHandler->SetTargetWindow(TargetViewport->FindWindow())
```

<a id="sym-466145"></a>

## UPixelStreaming2StreamerComponent::BeginPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 17 · prototype

```
void UPixelStreaming2StreamerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0467.md#sym-466130)

<a id="sym-466146"></a>

## UPixelStreaming2StreamerComponent::EndPlay

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 18 · prototype

```
void UPixelStreaming2StreamerComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0467.md#sym-466131)

<a id="sym-466147"></a>

## UPixelStreaming2StreamerComponent::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 21 · prototype

```
FString UPixelStreaming2StreamerComponent::GetId()
```

[Разбор связанной реализации](symbols-0467.md#sym-466132)

<a id="sym-466148"></a>

## UPixelStreaming2StreamerComponent::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 24 · prototype

```
void UPixelStreaming2StreamerComponent::StartStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466133)

<a id="sym-466149"></a>

## UPixelStreaming2StreamerComponent::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 27 · prototype

```
void UPixelStreaming2StreamerComponent::StopStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466134)

<a id="sym-466150"></a>

## UPixelStreaming2StreamerComponent::IsStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 30 · prototype

```
bool UPixelStreaming2StreamerComponent::IsStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466135)

<a id="sym-466151"></a>

## UPixelStreaming2StreamerComponent::DECLARE_EVENT

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 32 · prototype

```
UPixelStreaming2StreamerComponent::DECLARE_EVENT(UPixelStreaming2StreamerComponent,FStreamingStartedEvent)
```

Явное объявление · строки 32–32

```
Объявляет событие. Аргументы объявления — (UPixelStreaming2StreamerComponent,FStreamingStartedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-466152"></a>

## UPixelStreaming2StreamerComponent::DECLARE_EVENT

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 35 · prototype

```
UPixelStreaming2StreamerComponent::DECLARE_EVENT(UPixelStreaming2StreamerComponent,FStreamingStoppedEvent)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (UPixelStreaming2StreamerComponent,FStreamingStoppedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-466153"></a>

## UPixelStreaming2StreamerComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 38 · prototype

```
UPixelStreaming2StreamerComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnInputReceived,FString,uint8,TArray<uint8>)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputReceived,FString,uint8,TArray<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-466154"></a>

## UPixelStreaming2StreamerComponent::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 42 · prototype

```
void UPixelStreaming2StreamerComponent::ForceKeyFrame()
```

[Разбор связанной реализации](symbols-0467.md#sym-466136)

<a id="sym-466155"></a>

## UPixelStreaming2StreamerComponent::FreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 45 · prototype

```
void UPixelStreaming2StreamerComponent::FreezeStream(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0467.md#sym-466137)

<a id="sym-466156"></a>

## UPixelStreaming2StreamerComponent::UnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 48 · prototype

```
void UPixelStreaming2StreamerComponent::UnfreezeStream()
```

[Разбор связанной реализации](symbols-0467.md#sym-466138)

<a id="sym-466157"></a>

## UPixelStreaming2StreamerComponent::SendAllPlayersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 51 · prototype

```
void UPixelStreaming2StreamerComponent::SendAllPlayersMessage(FString MessageType,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0467.md#sym-466139)

<a id="sym-466158"></a>

## UPixelStreaming2StreamerComponent::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 54 · prototype

```
void UPixelStreaming2StreamerComponent::SendPlayerMessage(FString PlayerId,FString MessageType,const FString & Descriptor)
```

[Разбор связанной реализации](symbols-0467.md#sym-466140)

<a id="sym-466159"></a>

## UPixelStreaming2StreamerComponent::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 77 · prototype

```
void UPixelStreaming2StreamerComponent::CreateStreamer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466141)

<a id="sym-466160"></a>

## UPixelStreaming2StreamerComponent::SetupStreamerInput

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 78 · prototype

```
void UPixelStreaming2StreamerComponent::SetupStreamerInput()
```

[Разбор связанной реализации](symbols-0467.md#sym-466144)

<a id="sym-466161"></a>

## UPixelStreaming2StreamerComponent::StreamingStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 80 · prototype

```
void UPixelStreaming2StreamerComponent::StreamingStarted(IPixelStreaming2Streamer *)
```

[Разбор связанной реализации](symbols-0467.md#sym-466142)

<a id="sym-466162"></a>

## UPixelStreaming2StreamerComponent::StreamingStopped

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2StreamerComponent.h, строка 81 · prototype

```
void UPixelStreaming2StreamerComponent::StreamingStopped(IPixelStreaming2Streamer *)
```

[Разбор связанной реализации](symbols-0467.md#sym-466143)

<a id="sym-466163"></a>

## UPixelStreaming2VideoComponent::UPixelStreaming2VideoComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 15 · function

```
UPixelStreaming2VideoComponent::UPixelStreaming2VideoComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–25

```
16 Инициализирует — : Super(ObjectInitializer) , PlayerToWatch(FString()) , bAutoFindPeer(true) , VideoSink(nullptr) , bIsWatchingPlayer(false)
22 Записывает в PrimaryComponentTick.bCanEverTick значение true
23 Вызывает SetComponentTickEnabled(true)
24 Записывает в bAutoActivate значение true
```

<a id="sym-466164"></a>

## UPixelStreaming2VideoComponent::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 27 · function

```
void UPixelStreaming2VideoComponent::BeginDestroy()
```

AST · строки 27–31

```
29 Вызывает Super::BeginDestroy()
30 Вызывает Reset()
```

<a id="sym-466165"></a>

## UPixelStreaming2VideoComponent::Watch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 33 · function

```
bool UPixelStreaming2VideoComponent::Watch(FString PlayerId)
```

AST · строки 33–41

```
35 Объявляет — IPixelStreaming2Module& PixelStreaming2Module = IPixelStreaming2Module::Get();
36 Если (!PixelStreaming2Module.IsReady())
38   Возвращает false
40 Возвращает StreamerWatch(PixelStreaming2Module.GetDefaultStreamerID(), PlayerId)
```

<a id="sym-466166"></a>

## UPixelStreaming2VideoComponent::StreamerWatch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 43 · function

```
bool UPixelStreaming2VideoComponent::StreamerWatch(FString StreamerId,FString PlayerId)
```

AST · строки 43–99

```
45 Если (!IPixelStreaming2Module::IsAvailable())
47   Вызывает UE_LOGF(LogPixelStreaming2, Verbose, "Pixel Streaming video component could not watch anything because Pixel Streaming module is not loaded. This is expected on dedicated servers.")
48   Возвращает false
51 Объявляет — IPixelStreaming2Module& PixelStreaming2Module = IPixelStreaming2Module::Get();
52 Если (!PixelStreaming2Module.IsReady())
54   Возвращает false
57 Записывает в PlayerToWatch значение PlayerId
59 Если (StreamerId == FString())
61   Объявляет — FString DefaultStreamerId = PixelStreaming2Module.GetDefaultStreamerID();
63   Объявляет — TArray<FString> StreamerIds = PixelStreaming2Module.GetStreamerIds();
64   Если (StreamerIds.Contains(DefaultStreamerId))
66     Записывает в StreamerToWatch значение DefaultStreamerId
68   Иначе
68     Если (StreamerIds.Num() > 0)
70       Записывает в StreamerToWatch значение StreamerIds[0]
73 Иначе
75   Записывает в StreamerToWatch значение StreamerId
78 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = PixelStreaming2Module.FindStreamer(StreamerToWatch);
79 Если (!Streamer)
81   Возвращает false
84 Объявляет — TWeakPtr<IPixelStreaming2VideoSink> CandidateSink = WillWatchAnyPlayer() ? Streamer->GetUnwatchedVideoSink() : Streamer->GetPeerVideoSink(FString(PlayerToWatch));
86 Если (!CandidateSink.IsValid())
88   Возвращает false
91 Записывает в VideoSink значение CandidateSink
93 Если (TSharedPtr<IPixelStreaming2VideoSink> PinnedSink = VideoSink.Pin(); PinnedSink)
95   Вызывает PinnedSink->AddVideoConsumer(TWeakPtrVariant<IPixelStreaming2VideoConsumer>(this))
98 Возвращает true
```

<a id="sym-466167"></a>

## UPixelStreaming2VideoComponent::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 101 · function

```
void UPixelStreaming2VideoComponent::Reset()
```

AST · строки 101–113

```
103 Записывает в PlayerToWatch значение FString()
104 Записывает в StreamerToWatch значение FString()
105 Записывает в bIsWatchingPlayer значение false
107 Если (TSharedPtr<IPixelStreaming2VideoSink> PinnedSink = VideoSink.Pin(); PinnedSink)
109   Вызывает PinnedSink->RemoveVideoConsumer(TWeakPtrVariant<IPixelStreaming2VideoConsumer>(this))
112 Записывает в VideoSink значение nullptr
```

<a id="sym-466168"></a>

## UPixelStreaming2VideoComponent::IsWatchingPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 115 · function

```
bool UPixelStreaming2VideoComponent::IsWatchingPlayer()
```

AST · строки 115–118

```
117 Возвращает bIsWatchingPlayer
```

<a id="sym-466169"></a>

## UPixelStreaming2VideoComponent::WillWatchAnyPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 120 · function

```
bool UPixelStreaming2VideoComponent::WillWatchAnyPlayer()
```

AST · строки 120–123

```
122 Возвращает PlayerToWatch == FString()
```

<a id="sym-466170"></a>

## UPixelStreaming2VideoComponent::TickComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 125 · function

```
void UPixelStreaming2VideoComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 125–151

```
127 Объявляет — bool bPixelStreaming2Loaded = IPixelStreaming2Module::IsAvailable();
130 Если (IsRunningCommandlet())
132   Завершает вызов без значения
136 Если (!bAutoFindPeer)
138   Завершает вызов без значения
142 Если (IsWatchingPlayer())
144   Завершает вызов без значения
147 Если (StreamerWatch(StreamerToWatch, PlayerToWatch))
149   Вызывает UE_LOGF(LogPixelStreaming2, Log, "PixelStreaming2 video component found a WebRTC peer to watch.")
```

<a id="sym-466171"></a>

## UPixelStreaming2VideoComponent::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 153 · function

```
void UPixelStreaming2VideoComponent::ConsumeFrame(FTextureRHIRef Frame)
```

AST · строки 153–159

```
155 Если (TObjectPtr<UPixelStreaming2MediaTexture> LocalVideoConsumer = VideoConsumer; LocalVideoConsumer)
157   Вызывает LocalVideoConsumer->ConsumeFrame(Frame)
```

<a id="sym-466172"></a>

## UPixelStreaming2VideoComponent::OnVideoConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 161 · function

```
void UPixelStreaming2VideoComponent::OnVideoConsumerAdded()
```

Выполняет присваивание bIsWatchingPlayer из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в bIsWatchingPlayer значение true
```

<a id="sym-466173"></a>

## UPixelStreaming2VideoComponent::OnVideoConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.cpp, строка 166 · function

```
void UPixelStreaming2VideoComponent::OnVideoConsumerRemoved()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Reset()
```

<a id="sym-466174"></a>

## UPixelStreaming2VideoComponent::UPixelStreaming2VideoComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 24 · prototype

```
UPixelStreaming2VideoComponent::UPixelStreaming2VideoComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0467.md#sym-466163)

<a id="sym-466175"></a>

## UPixelStreaming2VideoComponent::BeginDestroy

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 27 · prototype

```
void UPixelStreaming2VideoComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0467.md#sym-466164)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-466176"></a>

## UPixelStreaming2VideoComponent::TickComponent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 31 · prototype

```
void UPixelStreaming2VideoComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0467.md#sym-466170)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-466177"></a>

## UPixelStreaming2VideoComponent::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 35 · prototype

```
void UPixelStreaming2VideoComponent::ConsumeFrame(FTextureRHIRef Frame)
```

[Разбор связанной реализации](symbols-0467.md#sym-466171)

Комментарий исходника

```
~ Begin IPixelStreaming2VideoConsumer interface
```

<a id="sym-466178"></a>

## UPixelStreaming2VideoComponent::OnVideoConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 36 · prototype

```
void UPixelStreaming2VideoComponent::OnVideoConsumerAdded()
```

[Разбор связанной реализации](symbols-0467.md#sym-466172)

<a id="sym-466179"></a>

## UPixelStreaming2VideoComponent::OnVideoConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 37 · prototype

```
void UPixelStreaming2VideoComponent::OnVideoConsumerRemoved()
```

[Разбор связанной реализации](symbols-0467.md#sym-466173)

<a id="sym-466180"></a>

## UPixelStreaming2VideoComponent::Watch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 76 · prototype

```
bool UPixelStreaming2VideoComponent::Watch(FString PlayerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466165)

Комментарий исходника

```
Watch a specific player on the default streamer. If the player is not found this component won't produce video.
```

<a id="sym-466181"></a>

## UPixelStreaming2VideoComponent::StreamerWatch

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 80 · prototype

```
bool UPixelStreaming2VideoComponent::StreamerWatch(FString StreamerId,FString PlayerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466166)

Комментарий исходника

```
Watch a specific player. If the player is not found this component won't produce video.
```

<a id="sym-466182"></a>

## UPixelStreaming2VideoComponent::IsWatchingPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 84 · prototype

```
bool UPixelStreaming2VideoComponent::IsWatchingPlayer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466168)

Комментарий исходника

```
True if watching a connected WebRTC peer through Pixel Streaming.
```

<a id="sym-466183"></a>

## UPixelStreaming2VideoComponent::WillWatchAnyPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 86 · prototype

```
bool UPixelStreaming2VideoComponent::WillWatchAnyPlayer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466169)

<a id="sym-466184"></a>

## UPixelStreaming2VideoComponent::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoComponent.h, строка 90 · prototype

```
void UPixelStreaming2VideoComponent::Reset()
```

[Разбор связанной реализации](symbols-0467.md#sym-466167)

Комментарий исходника

```
Stops watching any connected player/peer and resets internal state so component is ready to watch again.
```

<a id="sym-466185"></a>

## UPixelStreaming2VideoProducerBase::UPixelStreaming2VideoProducerBase

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 15 · function

```
UPixelStreaming2VideoProducerBase::UPixelStreaming2VideoProducerBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-466186"></a>

## UPixelStreaming2VideoProducerBackBuffer::UPixelStreaming2VideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 23 · function

```
UPixelStreaming2VideoProducerBackBuffer::UPixelStreaming2VideoProducerBackBuffer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-466187"></a>

## UPixelStreaming2VideoProducerBackBuffer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 28 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerBackBuffer::GetVideoProducer()
```

AST · строки 28–46

```
30 Если (!VideoProducer)
33   Объявляет — bool bIsGame = false;
34   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("game"), bIsGame)
35   Если (GIsEditor && !bIsGame)
37     Записывает в VideoProducer значение UE::PixelStreaming2::FVideoProducerPIEViewport::Create()
39   Иначе
41     Записывает в VideoProducer значение UE::PixelStreaming2::FVideoProducerBackBuffer::Create()
45 Возвращает VideoProducer
```

<a id="sym-466188"></a>

## UPixelStreaming2VideoProducerMediaCapture::UPixelStreaming2VideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 51 · function

```
UPixelStreaming2VideoProducerMediaCapture::UPixelStreaming2VideoProducerMediaCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–54

```
52 Инициализирует — : Super(ObjectInitializer)
53 Пустое тело функции.
```

<a id="sym-466189"></a>

## UPixelStreaming2VideoProducerMediaCapture::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 56 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerMediaCapture::GetVideoProducer()
```

AST · строки 56–74

```
58 Если (!VideoProducer)
61   Объявляет — bool bIsGame = false;
62   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("game"), bIsGame)
63   Если (GIsEditor && !bIsGame)
65     Записывает в VideoProducer значение UE::PixelStreaming2::FVideoProducerPIEViewport::Create()
67   Иначе
69     Записывает в VideoProducer значение UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture()
73 Возвращает VideoProducer
```

<a id="sym-466190"></a>

## UPixelStreaming2VideoProducerRenderTarget::UPixelStreaming2VideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 79 · function

```
UPixelStreaming2VideoProducerRenderTarget::UPixelStreaming2VideoProducerRenderTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–82

```
80 Инициализирует — : Super(ObjectInitializer)
81 Пустое тело функции.
```

<a id="sym-466191"></a>

## UPixelStreaming2VideoProducerRenderTarget::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Blueprints/PixelStreaming2VideoProducer.cpp, строка 84 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UPixelStreaming2VideoProducerRenderTarget::GetVideoProducer()
```

AST · строки 84–91

```
86 Если (!VideoProducer)
88   Записывает в VideoProducer значение UE::PixelStreaming2::FVideoProducerRenderTarget::Create(Target)
90 Возвращает VideoProducer
```

<a id="sym-466192"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466193"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466194"></a>

## UPixelStreaming2Delegates::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Delegates.cpp, строка 9 · function

```
UPixelStreaming2Delegates * UPixelStreaming2Delegates::Get()
```

AST · строки 9–17

```
11 Если (Singleton == nullptr && !IsEngineExitRequested())
13   Записывает в Singleton значение NewObject<UPixelStreaming2Delegates>()
14   Вызывает Singleton->AddToRoot()
16 Возвращает Singleton
```

<a id="sym-466195"></a>

## UPixelStreaming2Delegates::~UPixelStreaming2Delegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Delegates.cpp, строка 19 · function

```
UPixelStreaming2Delegates::~UPixelStreaming2Delegates()
```

Выполняет присваивание Singleton из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в Singleton значение nullptr
```

<a id="sym-466196"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 13 · function

```
FWriteFenceParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2D,Texture)
```

Передаёт управление HandleCapturedFrame с аргументами InTexture, InUserData. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 13–23

```
22 Вызывает HandleCapturedFrame(InTexture, InUserData)
```

<a id="sym-466197"></a>

## UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 25 · function

```
void UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST с фрагментами · строки 25–132

```
35 Объявляет — bool bRequiresFormatConversion = InSourceTexture->Desc.Format != OutputTexture->Desc.Format;
36 Если (InSourceTexture->Desc.Format == OutputTexture->Desc.Format && InSourceTexture->Desc.Extent.X == OutputTexture->Desc.Extent.X && InSourceTexture->Desc.Extent.Y == OutputTexture->Desc.Extent.Y)
41   Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), InSourceTexture, OutputTexture, FRDGDrawTextureInfo())
48 Иначе
50   Ветка препроцессора — #if PLATFORM_APPLE
52     Объявляет — FRDGTextureRef StagingTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(FIntPoint(OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y), OutputTexture->Desc.Format, OutputTexture->Desc.ClearValue, ETextureCreateFlags::RenderTargetable), TEXT("PixelStreamingMediaIOCapture Staging"));
53     Объявляет — FScreenPassTextureViewport StagingViewport(StagingTexture);
56   Объявляет — FScreenPassTextureViewport InputViewport(InSourceTexture);
57   Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
59   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
60   Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
63   Объявляет — int32 MediaConversionOperation = 0;
64   Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
65   Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(MediaConversionOperation)
68   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InSourceTexture->Desc.Extent);
70   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
71   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = PixelShader->AllocateAndSetParameters( GraphBuilder, InSourceTexture, #if PLATFORM_APPLE StagingTexture #else OutputTexture #endif );
81   Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
82   Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
84   Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("PixelStreaming2MediaIOCapture Swizzle"), FScreenPassViewInfo(), #if PLATFORM_APPLE StagingViewport, #else OutputViewport, #endif InputViewport, VertexShader, PixelShader, PixelShaderParameters)
99   Ветка препроцессора — #if PLATFORM_APPLE
101     Вызывает AddDrawTexturePass( GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), StagingTexture, OutputTexture, FRDGDrawTextureInfo())
110 Если (UseExperimentalScheduling() && ShouldCaptureRHIResource())
112   Объявляет — TWeakObjectPtr<UPixelStreaming2MediaIOCapture> WeakThis(this);
114   Объявляет — FWriteFenceParameters* PassParams = GraphBuilder.AllocParameters<FWriteFenceParameters>();
115   Записывает в PassParams->Texture значение OutputTexture
118   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UPixelStreaming2MediaIOCapture WriteFence"), PassParams, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [WeakThis, PassParams](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (TStrongObjectPtr<UPixelStreaming2MediaIOCapture> This = WeakThis.Pin()) { FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("UPixelStreaming2MediaIOCapture Fence")); This->Fences.Add(reinterpret_cast<uintptr_t>(PassParams->Texture->GetRHI()), Fence); RHICmdList.WriteGPUFence(Fence); } })
```

<a id="sym-466198"></a>

## UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread::__anonf8ff6be40102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 122 · function

```
UPixelStreaming2MediaIOCapture::OnCustomCapture_RenderingThread::__anonf8ff6be40102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 122–129

```
122 Захват лямбды — [WeakThis, PassParams]
123 Если (TStrongObjectPtr<UPixelStreaming2MediaIOCapture> This = WeakThis.Pin())
125   Объявляет — FGPUFenceRHIRef Fence = GDynamicRHI->RHICreateGPUFence(TEXT("UPixelStreaming2MediaIOCapture Fence"));
126   Вызывает This->Fences.Add(reinterpret_cast<uintptr_t>(PassParams->Texture->GetRHI()), Fence)
127   Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-466199"></a>

## UPixelStreaming2MediaIOCapture::InitializeCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 134 · function

```
bool UPixelStreaming2MediaIOCapture::InitializeCapture()
```

AST · строки 134–143

```
136 Вызывает UE_LOGF(LogPixelStreaming2, Log, "Initializing Media IO capture for Pixel Streaming.")
137 Записывает в bViewportResized значение false
138 Записывает в bDoGPUCopy значение true
140 Вызывает SetState(EMediaCaptureState::Capturing)
142 Возвращает true
```

<a id="sym-466200"></a>

## UPixelStreaming2MediaIOCapture::StopCaptureImpl

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 145 · function

```
void UPixelStreaming2MediaIOCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

AST · строки 145–148

```
146 Пустое тело функции.
```

<a id="sym-466201"></a>

## UPixelStreaming2MediaIOCapture::GetOutputTextureFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 150 · function

```
ETextureCreateFlags UPixelStreaming2MediaIOCapture::GetOutputTextureFlags() const
```

AST · строки 150–168

```
152 Ветка препроцессора — #if PLATFORM_APPLE
153   Возвращает TexCreate_CPUReadback
154   Ветка препроцессора — #else
155     Объявляет — ETextureCreateFlags Flags = TexCreate_RenderTargetable | TexCreate_UAV;
157     Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
159       Обновляет Flags операцией |= с TexCreate_External
161     Иначе
161       Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
163         Обновляет Flags операцией |= с TexCreate_Shared
166     Возвращает Flags
```

<a id="sym-466202"></a>

## UPixelStreaming2MediaIOCapture::WaitForGPU

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 170 · function

```
void UPixelStreaming2MediaIOCapture::WaitForGPU(FRHITexture * InRHITexture)
```

AST · строки 170–204

```
172 Объявляет — constexpr float SleepTimeSeconds = 50 * 1E-6f;
173 Объявляет — FGPUFenceRHIRef Fence;
175 Объявляет — double MaxWaitTime = FPlatformTime::Seconds() + 0.1;
176 Цикл с условием — while (!Fences.RemoveAndCopyValue(reinterpret_cast<uintptr_t>(InRHITexture), Fence))
178   Если (FPlatformTime::Seconds() >= MaxWaitTime)
180     Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "UPixelStreaming2MediaIOCapture::WaitForGPU: Timed out waiting for fence to be added in pass!")
181     Завершает вызов без значения
184   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
187 Если (!Fence.IsValid())
189   Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "UPixelStreaming2MediaIOCapture::WaitForGPU: Found fence is invalid!")
190   Завершает вызов без значения
193 Записывает в MaxWaitTime значение FPlatformTime::Seconds() + 0.1
194 Цикл с условием — while (!Fence->Poll())
196   Если (FPlatformTime::Seconds() >= MaxWaitTime)
198     Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "UPixelStreaming2MediaIOCapture::WaitForGPU: Timed out waiting for fence to be written!")
199     Завершает вызов без значения
202   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
```

<a id="sym-466203"></a>

## UPixelStreaming2MediaIOCapture::GetCaptureFrameUserData_GameThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 206 · function

```
TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UPixelStreaming2MediaIOCapture::GetCaptureFrameUserData_GameThread()
```

AST · строки 206–213

```
208 Объявляет — TSharedPtr<UE::PixelStreaming2::FVideoProducerUserData> UserData = MakeShared<UE::PixelStreaming2::FVideoProducerUserData>();
209 Записывает в UserData->ProducerName значение TEXT("FVideoProducerMediaCapture")
210 Записывает в UserData->ProductionBeginCycles значение FPlatformTime::Cycles64()
212 Возвращает UserData
```

<a id="sym-466204"></a>

## UPixelStreaming2MediaIOCapture::PostInitializeCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 215 · function

```
bool UPixelStreaming2MediaIOCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 215–224

```
217 Записывает в SceneViewport значение TWeakPtr<FSceneViewport>(InSceneViewport)
218 Вызывает OnCaptureViewportInitialized.Broadcast()
221 Вызывает InSceneViewport->ViewportResizedEvent.AddUObject(this, &UPixelStreaming2MediaIOCapture::ViewportResized)
223 Возвращает true
```

<a id="sym-466205"></a>

## UPixelStreaming2MediaIOCapture::ViewportResized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 226 · function

```
void UPixelStreaming2MediaIOCapture::ViewportResized(FViewport * Viewport,uint32 ResizeCode)
```

AST · строки 226–247

```
228 Записывает в bViewportResized значение true
231 Если (!CaptureResolution)
233   Завершает вызов без значения
237 Если (Viewport->GetSizeXY() == *CaptureResolution)
239   Завершает вызов без значения
242 Если (GetState() == EMediaCaptureState::Capturing)
244   Вызывает UE_LOGF(LogPixelStreaming2, Warning, "Stopping PixelStreaming MediaIO capture because viewport was resized.")
245   Вызывает StopCapture(false)
```

<a id="sym-466206"></a>

## UPixelStreaming2MediaIOCapture::HandleCapturedFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 249 · function

```
void UPixelStreaming2MediaIOCapture::HandleCapturedFrame(FTextureRHIRef InTexture,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData)
```

AST · строки 249–259

```
251 Объявляет — TSharedPtr<IPixelStreaming2VideoProducer> VideoProducerPtr = VideoProducer.Pin();
252 Если (VideoProducerPtr)
254   Объявляет — TSharedPtr<UE::PixelStreaming2::FVideoProducerUserData> UserData = StaticCastSharedPtr<UE::PixelStreaming2::FVideoProducerUserData>(InUserData);
255   Записывает в UserData->ProductionEndCycles значение FPlatformTime::Cycles64()
256   Вызывает UpdateCaptureResolution(InTexture->GetDesc().Extent.X, InTexture->GetDesc().Extent.Y)
257   Вызывает VideoProducerPtr->PushFrame(FPixelCaptureInputFrameRHI(InTexture, UserData))
```

<a id="sym-466207"></a>

## UPixelStreaming2MediaIOCapture::UpdateCaptureResolution

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2MediaIOCapture.cpp, строка 261 · function

```
void UPixelStreaming2MediaIOCapture::UpdateCaptureResolution(int32 Width,int32 Height)
```

AST · строки 261–269

```
263 Если (!CaptureResolution)
265   Записывает в CaptureResolution значение MakeUnique<FIntPoint>()
267 Записывает в CaptureResolution->X значение Width
268 Записывает в CaptureResolution->Y значение Height
```

<a id="sym-466208"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 25 · function

```
FPixelStreaming2Module * UE::PixelStreaming2::FPixelStreaming2Module::GetModule()
```

AST · строки 25–33

```
27 Если (!PixelStreaming2Module)
29   Записывает в PixelStreaming2Module значение FModuleManager::Get().LoadModulePtr<FPixelStreaming2Module>("PixelStreaming2")
32 Возвращает PixelStreaming2Module
```

<a id="sym-466209"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 35 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::StartupModule()
```

AST с фрагментами · строки 35–137

```
37 Если (!IsStreamingSupported())
39   Завершает вызов без значения
42 Если (!FSlateApplication::IsInitialized())
44   Завершает вызов без значения
47 Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
49 Если (!( RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12 || RHIType == ERHIInterfaceType::Vulkan || RHIType == ERHIInterfaceType::Metal #if PLATFORM_ANDROID || RHIType == ERHIInterfaceType::OpenGL #endif ))
59   Ветка препроцессора — #if !WITH_DEV_AUTOMATION_TESTS
60     Вызывает UE_LOGF(LogPixelStreaming2, Warning, "Only D3D11/D3D12/Vulkan/Metal/OpenGL(Android only) Dynamic RHI is supported. Detected %ls", GDynamicRHI != nullptr ? GDynamicRHI->GetName() : TEXT("[null]"))
62   Завершает вызов без значения
66 Записывает в PixelStreamingThread значение GetOrCreatePixelStreamingThread()
68 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddLambda([this]() { if (!IsPlatformSupported()) { return; } if (!ensure(GEngine != nullptr)) { return; } // Make sure streaming is stopped before modules are unloaded. FCoreDelegates::OnEnginePreExit.AddLambda([this]() { StopStreaming(); }); FApp::SetUnfocusedVolumeMultiplier(1.0f); // HACK (Eden.Harris): Until or if we ever find a workaround for fencing, we need to ensure capture always uses a fence. // If we don't then we get frequent and intermittent stuttering as textures are rendered to while being encoded.
			// From testing NVENC + CUDA pathway seems acceptable without a fence in most cases so we use the faster, unsafer path there.
			if (IsRHIDeviceAMD())
			{
				if (!UPixelStreaming2PluginSettings::CVarCaptureUseFence.GetValueOnAnyThread())
				{
					UE_LOGFMT(LogPixelStreaming2, Warning, "AMD GPU Device detected, setting PixelStreaming2.CaptureUseFence to true to avoid screen tearing in stream.");
				}

				UPixelStreaming2PluginSettings::CVarCaptureUseFence.AsVariable()->Set(true);
			}

			bModuleReady = true;
			ReadyEvent.Broadcast(*this);

			// This is called after the ready event is broadcast so that other modules have a chance to initialize
			// themselves before streamer creation
			if (!GIsEditor && UPixelStreaming2PluginSettings::CVarInitializeDefaultStreamer.GetValueOnAnyThread())
			{
				// We don't want to create the default streamer when using the editor InitDefaultStreamer(); if (UPixelStreaming2PluginSettings::CVarAutoStartStream.GetValueOnAnyThread()) { DefaultStreamer->StartStreaming(); } } // Extra Initialisations post loading console commands TWeakPtr<IPixelStreaming2Streamer> WeakDefaultStreamer = DefaultStreamer; IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StartStreaming"), TEXT("Start all streaming sessions"), FConsoleCommandDelegate::CreateLambda([WeakDefaultStreamer]() { if (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer) { PinnedDefaultStreamer->StartStreaming(); } })); IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StopStreaming"), TEXT("End any existing streaming sessions."), FConsoleCommandDelegate::CreateLambda([WeakDefaultStreamer]() { if (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer) { PinnedDefaultStreamer->StopStreaming(); } })); })
```

<a id="sym-466210"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 68 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102()
```

Лямбда AST · строки 68–136

```
68 Захват лямбды — [this]
69 Если (!IsPlatformSupported())
71   Завершает вызов без значения
74 Если (!ensure(GEngine != nullptr))
76   Завершает вызов без значения
80 Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([this]() { StopStreaming(); })
84 Вызывает FApp::SetUnfocusedVolumeMultiplier(1.0f)
89 Если (IsRHIDeviceAMD())
91   Если (!UPixelStreaming2PluginSettings::CVarCaptureUseFence.GetValueOnAnyThread())
93     Вызывает UE_LOGFMT(LogPixelStreaming2, Warning, "AMD GPU Device detected, setting PixelStreaming2.CaptureUseFence to true to avoid screen tearing in stream.")
96   Вызывает UPixelStreaming2PluginSettings::CVarCaptureUseFence.AsVariable()->Set(true)
99 Записывает в bModuleReady значение true
100 Вызывает ReadyEvent.Broadcast(*this)
104 Если (!GIsEditor && UPixelStreaming2PluginSettings::CVarInitializeDefaultStreamer.GetValueOnAnyThread())
107   Вызывает InitDefaultStreamer()
109   Если (UPixelStreaming2PluginSettings::CVarAutoStartStream.GetValueOnAnyThread())
111     Вызывает DefaultStreamer->StartStreaming()
116 Объявляет — TWeakPtr<IPixelStreaming2Streamer> WeakDefaultStreamer = DefaultStreamer;
117 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StartStreaming"), TEXT("Start all streaming sessions"), FConsoleCommandDelegate::CreateLambda([WeakDefaultStreamer]() { if (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer) { PinnedDefaultStreamer->StartStreaming(); } }))
127 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("PixelStreaming.StopStreaming"), TEXT("End any existing streaming sessions."), FConsoleCommandDelegate::CreateLambda([WeakDefaultStreamer]() { if (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer) { PinnedDefaultStreamer->StopStreaming(); } }))
```

<a id="sym-466211"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 80 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0202()
```

Лямбда AST · строки 80–82

```
80 Захват лямбды — [this]
81 Вызывает StopStreaming()
```

<a id="sym-466212"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 120 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0302()
```

Лямбда AST · строки 120–125

```
120 Захват лямбды — [WeakDefaultStreamer]
121 Если (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer)
123   Вызывает PinnedDefaultStreamer->StartStreaming()
```

<a id="sym-466213"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 130 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StartupModule::__anoncc2aa05e0102::__anoncc2aa05e0402()
```

Лямбда AST · строки 130–135

```
130 Захват лямбды — [WeakDefaultStreamer]
131 Если (TSharedPtr<IPixelStreaming2Streamer> PinnedDefaultStreamer = WeakDefaultStreamer.Pin(); PinnedDefaultStreamer)
133   Вызывает PinnedDefaultStreamer->StopStreaming()
```

<a id="sym-466214"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 139 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::ShutdownModule()
```

AST · строки 139–155

```
141 Если (!IsStreamingSupported())
143   Завершает вызов без значения
149 Вызывает DefaultStreamer.Reset()
151 Вызывает Streamers.Empty()
154 Вызывает PixelStreamingThread.Reset()
```

<a id="sym-466215"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 157 · function

```
IPixelStreaming2Module::FReadyEvent & UE::PixelStreaming2::FPixelStreaming2Module::OnReady()
```

Границы Ctags · строки 157–160

```
159 Возвращает ReadyEvent
```

<a id="sym-466216"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 162 · function

```
bool UE::PixelStreaming2::FPixelStreaming2Module::IsReady()
```

AST · строки 162–165

```
164 Возвращает bModuleReady
```

<a id="sym-466217"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 167 · function

```
bool UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming()
```

AST · строки 167–179

```
169 Объявляет — bool bStreamingStarted = false;
170 Вызывает Streamers.Apply([&bStreamingStarted](FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer) { if (TSharedPtr<IPixelStreaming2Streamer> PinnedStreamer = WeakStreamer.Pin()) { PinnedStreamer->StartStreaming(); bStreamingStarted = true; } })
178 Возвращает bStreamingStarted
```

<a id="sym-466218"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming::__anoncc2aa05e0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 170 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming::__anoncc2aa05e0502(FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer)
```

Лямбда AST · строки 170–176

```
170 Захват лямбды — [&bStreamingStarted]
171 Если (TSharedPtr<IPixelStreaming2Streamer> PinnedStreamer = WeakStreamer.Pin())
173   Вызывает PinnedStreamer->StartStreaming()
174   Записывает в bStreamingStarted значение true
```

<a id="sym-466219"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 181 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming()
```

AST · строки 181–189

```
183 Вызывает Streamers.Apply([](FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer) { if (TSharedPtr<IPixelStreaming2Streamer> PinnedStreamer = WeakStreamer.Pin()) { PinnedStreamer->StopStreaming(); } })
```

<a id="sym-466220"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming::__anoncc2aa05e0602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 183 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming::__anoncc2aa05e0602(FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer)
```

Лямбда AST · строки 183–188

```
183 Захват лямбды — []
184 Если (TSharedPtr<IPixelStreaming2Streamer> PinnedStreamer = WeakStreamer.Pin())
186   Вызывает PinnedStreamer->StopStreaming()
```

<a id="sym-466221"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 191 · function

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::CreateStreamer(const FString & StreamerId,TOptional<FString> Type)
```

AST · строки 191–211

```
193 Объявляет — TSharedPtr<IPixelStreaming2Streamer> ExistingStreamer = FindStreamer(StreamerId);
194 Если (ExistingStreamer)
196   Возвращает ExistingStreamer
199 Объявляет — IPixelStreaming2StreamerFactory* Factory = IPixelStreaming2StreamerFactory::Get(Type.Get(UPixelStreaming2PluginSettings::CVarDefaultStreamerType.GetValueOnAnyThread()));
200 Объявляет — TSharedPtr<IPixelStreaming2Streamer> NewStreamer = Factory->CreateNewStreamer(StreamerId);
201 Вызывает NewStreamer->Initialize()
203 Если (!UPixelStreaming2PluginSettings::CVarConnectionURL.GetValueOnAnyThread().IsEmpty())
205   Вызывает NewStreamer->SetConnectionURL(UPixelStreaming2PluginSettings::CVarConnectionURL.GetValueOnAnyThread())
208 Вызывает Streamers.Add(StreamerId, NewStreamer)
210 Возвращает NewStreamer
```

<a id="sym-466222"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 213 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::FPixelStreaming2Module::CreateVideoProducer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 213–216

```
215 Возвращает nullptr
```

<a id="sym-466223"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 218 · function

```
TSharedPtr<IPixelStreaming2AudioProducer> UE::PixelStreaming2::FPixelStreaming2Module::CreateAudioProducer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 218–221

```
220 Возвращает nullptr
```

<a id="sym-466224"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetStreamerIds

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 223 · function

```
TArray<FString> UE::PixelStreaming2::FPixelStreaming2Module::GetStreamerIds()
```

AST · строки 223–236

```
225 Объявляет — TSet<FString> KeySet;
227 Вызывает Streamers.GetKeys(KeySet)
230 Объявляет — TArray<FString> KeyArray;
231 Перебор — for (const FString& Key : KeySet)
233   Вызывает KeyArray.Add(Key)
235 Возвращает KeyArray
```

<a id="sym-466225"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::FindStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 238 · function

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::FindStreamer(const FString & StreamerId)
```

AST · строки 238–245

```
240 Если (Streamers.Contains(StreamerId))
242   Возвращает Streamers[StreamerId].Pin()
244 Возвращает nullptr
```

<a id="sym-466226"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 247 · function

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer(const FString & StreamerId)
```

AST · строки 247–256

```
249 Объявляет — TSharedPtr<IPixelStreaming2Streamer> ToBeDeleted;
250 Если (Streamers.Contains(StreamerId))
252   Записывает в ToBeDeleted значение Streamers[StreamerId].Pin()
253   Вызывает Streamers.Remove(StreamerId)
255 Возвращает ToBeDeleted
```

<a id="sym-466227"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 258 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer(TSharedPtr<IPixelStreaming2Streamer> ToBeDeleted)
```

AST · строки 258–273

```
260 Объявляет — FString StreamerIdToRemove;
261 Вызывает Streamers.ApplyUntil([&StreamerIdToRemove, &ToBeDeleted](FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer) { if (WeakStreamer.Pin() == ToBeDeleted) { StreamerIdToRemove = StreamerId; return true; } return false; })
269 Если (!StreamerIdToRemove.IsEmpty())
271   Вызывает Streamers.Remove(StreamerIdToRemove)
```

<a id="sym-466228"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer::__anoncc2aa05e0702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 261 · function

```
UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer::__anoncc2aa05e0702(FString StreamerId, TWeakPtr<IPixelStreaming2Streamer> WeakStreamer)
```

Лямбда AST · строки 261–268

```
261 Захват лямбды — [&StreamerIdToRemove, &ToBeDeleted]
262 Если (WeakStreamer.Pin() == ToBeDeleted)
264   Записывает в StreamerIdToRemove значение StreamerId
265   Возвращает true
267 Возвращает false
```

<a id="sym-466229"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 275 · function

```
FString UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultStreamerID()
```

Возвращает результат UPixelStreaming2PluginSettings::CVarDefaultStreamerID.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает UPixelStreaming2PluginSettings::CVarDefaultStreamerID.GetValueOnAnyThread()
```

<a id="sym-466230"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 280 · function

```
FString UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultConnectionURL()
```

Возвращает результат UPixelStreaming2PluginSettings::CVarConnectionURL.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает UPixelStreaming2PluginSettings::CVarConnectionURL.GetValueOnAnyThread()
```

<a id="sym-466231"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::ForEachStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 285 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreaming2Streamer>)> & Func)
```

AST · строки 285–297

```
287 Объявляет — TSet<FString> KeySet;
288 Вызывает Streamers.GetKeys(KeySet)
290 Перебор — for (auto&& StreamerId : KeySet)
292   Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = FindStreamer(StreamerId))
294     Вызывает Func(Streamer)
```

<a id="sym-466232"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetOrCreatePixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 299 · function

```
TSharedPtr<FPixelStreamingThread> UE::PixelStreaming2::FPixelStreaming2Module::GetOrCreatePixelStreamingThread()
```

AST · строки 299–307

```
301 Если (!PixelStreamingThread)
303   Записывает в PixelStreamingThread значение MakeShared<FPixelStreamingThread>()
306 Возвращает PixelStreamingThread
```

<a id="sym-466233"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::InitDefaultStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.cpp, строка 309 · function

```
void UE::PixelStreaming2::FPixelStreaming2Module::InitDefaultStreamer()
```

AST · строки 309–313

```
311 Вызывает UE_LOGFMT(LogPixelStreaming2, Log, "Initializing default streamer. ID: [{0}], Type: [{1}]", GetDefaultStreamerID(), UPixelStreaming2PluginSettings::CVarDefaultStreamerType.GetValueOnAnyThread())
312 Записывает в DefaultStreamer значение CreateStreamer(GetDefaultStreamerID(), UPixelStreaming2PluginSettings::CVarDefaultStreamerType.GetValueOnAnyThread())
```

<a id="sym-466234"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 18 · prototype

```
FPixelStreaming2Module * UE::PixelStreaming2::FPixelStreaming2Module::GetModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466208)

<a id="sym-466235"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::~FPixelStreaming2Module

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 20 · prototype

```
UE::PixelStreaming2::FPixelStreaming2Module::~FPixelStreaming2Module()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466236"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 22 · prototype

```
FReadyEvent & UE::PixelStreaming2::FPixelStreaming2Module::OnReady()
```

[Разбор связанной реализации](symbols-0467.md#sym-466215)

<a id="sym-466237"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 23 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2Module::IsReady()
```

[Разбор связанной реализации](symbols-0467.md#sym-466216)

<a id="sym-466238"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 24 · prototype

```
bool UE::PixelStreaming2::FPixelStreaming2Module::StartStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466217)

<a id="sym-466239"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 25 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::StopStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466219)

<a id="sym-466240"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 26 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::CreateStreamer(const FString & StreamerId,TOptional<FString> Type=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0467.md#sym-466221)

<a id="sym-466241"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 27 · prototype

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::FPixelStreaming2Module::CreateVideoProducer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466222)

<a id="sym-466242"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::CreateAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 28 · prototype

```
TSharedPtr<IPixelStreaming2AudioProducer> UE::PixelStreaming2::FPixelStreaming2Module::CreateAudioProducer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466223)

<a id="sym-466243"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetStreamerIds

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 29 · prototype

```
TArray<FString> UE::PixelStreaming2::FPixelStreaming2Module::GetStreamerIds()
```

[Разбор связанной реализации](symbols-0467.md#sym-466224)

<a id="sym-466244"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::FindStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 30 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::FindStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466225)

<a id="sym-466245"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 31 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466226)

<a id="sym-466246"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 32 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::DeleteStreamer(TSharedPtr<IPixelStreaming2Streamer> ToBeDeleted)
```

[Разбор связанной реализации](symbols-0467.md#sym-466227)

<a id="sym-466247"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 33 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultStreamerID()
```

[Разбор связанной реализации](symbols-0467.md#sym-466229)

<a id="sym-466248"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 34 · prototype

```
FString UE::PixelStreaming2::FPixelStreaming2Module::GetDefaultConnectionURL()
```

[Разбор связанной реализации](symbols-0467.md#sym-466230)

<a id="sym-466249"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::ForEachStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 35 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreaming2Streamer>)> & Func)
```

[Разбор связанной реализации](symbols-0467.md#sym-466231)

<a id="sym-466250"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::GetOrCreatePixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 37 · prototype

```
TSharedPtr<class FPixelStreamingThread> UE::PixelStreaming2::FPixelStreaming2Module::GetOrCreatePixelStreamingThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466232)

<a id="sym-466251"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 41 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::StartupModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466209)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-466252"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 42 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::ShutdownModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466214)

<a id="sym-466253"></a>

## UE::PixelStreaming2::FPixelStreaming2Module::InitDefaultStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Module.h, строка 46 · prototype

```
void UE::PixelStreaming2::FPixelStreaming2Module::InitDefaultStreamer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466233)

<a id="sym-466254"></a>

## UE::PixelStreaming2::ExtendJsonWithField

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Utils.cpp, строка 12 · function

```
void UE::PixelStreaming2::ExtendJsonWithField(const FString & Descriptor,FString FieldName,FString StringValue,FString & OutNewDescriptor,bool & OutSuccess)
```

AST · строки 12–31

```
14 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
16 Если (!Descriptor.IsEmpty())
18   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
19   Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
21     Записывает в OutSuccess значение false
22     Завершает вызов без значения
26 Объявляет — TSharedRef<FJsonValueString> JsonValueObject = MakeShareable(new FJsonValueString(StringValue));
27 Вызывает JsonObject->SetField(FieldName, JsonValueObject)
29 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&OutNewDescriptor);
30 Записывает в OutSuccess значение FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
```

<a id="sym-466255"></a>

## UE::PixelStreaming2::ExtractJsonFromDescriptor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2Utils.cpp, строка 33 · function

```
void UE::PixelStreaming2::ExtractJsonFromDescriptor(FString Descriptor,FString FieldName,FString & OutStringValue,bool & OutSuccess)
```

AST · строки 33–74

```
42 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
44 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Descriptor);
45 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
47   Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr = &JsonObject;
50   Объявляет — FString OriginalFieldName = FieldName;
51   Если (FieldName.Contains(TEXT(".")))
53     Объявляет — TArray<FString> FieldComponents;
54     Вызывает FieldName.ParseIntoArray(FieldComponents, TEXT("."))
55     Записывает в FieldName значение FieldComponents.Pop()
57     Перебор — for (const FString& FieldComponent : FieldComponents)
59       Если (!(*JsonObjectPtr)->TryGetObjectField(FieldComponent, JsonObjectPtr))
62         Записывает в OutSuccess значение (*JsonObjectPtr)->TryGetStringField(OriginalFieldName, OutStringValue)
63         Завершает вызов без значения
68   Записывает в OutSuccess значение (*JsonObjectPtr)->TryGetStringField(FieldName, OutStringValue)
70 Иначе
72   Записывает в OutSuccess значение false
```

<a id="sym-466256"></a>

## UE::PixelStreaming2::CreateVideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2VideoProducers.cpp, строка 11 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerBackBuffer()
```

Возвращает результат FVideoProducerBackBuffer::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FVideoProducerBackBuffer::Create()
```

<a id="sym-466257"></a>

## UE::PixelStreaming2::CreateVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2VideoProducers.cpp, строка 16 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerRenderTarget(UTextureRenderTarget2D * Target)
```

Возвращает результат FVideoProducerRenderTarget::Create с аргументами Target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FVideoProducerRenderTarget::Create(Target)
```

<a id="sym-466258"></a>

## UE::PixelStreaming2::CreateVideoProducerPIEViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreaming2VideoProducers.cpp, строка 21 · function

```
TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerPIEViewport()
```

Возвращает результат FVideoProducerPIEViewport::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FVideoProducerPIEViewport::Create()
```

<a id="sym-466259"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::IsSleeping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 26 · function

```
bool UE::PixelStreaming2::FPixelStreamingRunnable::IsSleeping()
```

AST · строки 26–29

```
28 Возвращает bIsSleeping
```

<a id="sym-466260"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 32 · function

```
bool UE::PixelStreaming2::FPixelStreamingRunnable::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-466261"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Run

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 37 · function

```
uint32 UE::PixelStreaming2::FPixelStreamingRunnable::Run()
```

AST · строки 37–51

```
39 Записывает в bIsRunning значение true
41 Цикл с условием — while (bIsRunning)
43   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::Run LoopStart", PixelStreaming2Channel)
44   Вызывает Tick()
47   Вызывает FPlatformProcess::Sleep(0.001f)
50 Возвращает 0
```

<a id="sym-466262"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 53 · function

```
void UE::PixelStreaming2::FPixelStreamingRunnable::Stop()
```

AST · строки 53–60

```
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::Stop", PixelStreaming2Channel)
56 Записывает в bIsRunning значение false
59 Вызывает TaskEvent.Notify()
```

<a id="sym-466263"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Exit

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 62 · function

```
void UE::PixelStreaming2::FPixelStreamingRunnable::Exit()
```

AST · строки 62–69

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::Exit", PixelStreaming2Channel)
65 Записывает в bIsRunning значение false
68 Вызывает TaskEvent.Notify()
```

<a id="sym-466264"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::GetSingleThreadInterface

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 71 · function

```
FSingleThreadRunnable * UE::PixelStreaming2::FPixelStreamingRunnable::GetSingleThreadInterface()
```

AST · строки 71–75

```
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::GetSingleThreadInterface", PixelStreaming2Channel)
74 Возвращает this
```

<a id="sym-466265"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 79 · function

```
void UE::PixelStreaming2::FPixelStreamingRunnable::Tick()
```

AST с фрагментами · строки 79–143

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::Tick", PixelStreaming2Channel)
83 Объявляет — const uint64 NowCycles = FPlatformTime::Cycles64();
84 Объявляет — const double DeltaMs = FPlatformTime::ToMilliseconds64(NowCycles - LastTickCycles);
86 Объявляет — bool bShouldSleep = false;
89 Объявляет — FEventCountToken Token = TaskEvent.PrepareWait();
92 Объявляет — FScopeLock TaskLock(&TasksMutex);
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::StartTicking", PixelStreaming2Channel)
95 Объявляет — FScopeLock NewTaskLock(&NewTasksMutex);
96 Перебор — for (auto& NewTask : NewTasks)
98   Вызывает Tasks.Add(NewTask)
101 Вызывает NewTasks.Empty()
103 Записывает в bIsTicking значение true
106 Перебор — for (auto& Task : Tasks)
109   Объявляет — TSharedPtr<FPixelStreamingTickableTask> PinnedTask = Task.Pin();
110   Если (PinnedTask)
112     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_ON_CHANNEL(*PinnedTask->GetName(), PixelStreaming2Channel)
113     Вызывает PinnedTask->Tick(DeltaMs)
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::FinishTicking", PixelStreaming2Channel)
119 Если (bNeedsCleanup)
121   Вызывает Tasks.RemoveAll([](const TWeakPtr<FPixelStreamingTickableTask> Entry) { return Entry == nullptr || !Entry.IsValid(); })
122   Записывает в bNeedsCleanup значение false
126 Записывает в bShouldSleep значение Tasks.Num() == 0
128 Записывает в bIsTicking значение false
133 Если (bShouldSleep)
135   Записывает в bIsSleeping значение true
138   Вызывает TaskEvent.Wait(Token)
139   Записывает в bIsSleeping значение false
142 Записывает в LastTickCycles значение NowCycles
```

<a id="sym-466266"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::Tick::__anonf93110be0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 121 · function

```
UE::PixelStreaming2::FPixelStreamingRunnable::Tick::__anonf93110be0102(const TWeakPtr<FPixelStreamingTickableTask> Entry)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает Entry == nullptr || !Entry.IsValid()
```

<a id="sym-466267"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::FPixelStreamingRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 146 · function

```
UE::PixelStreaming2::FPixelStreamingRunnable::FPixelStreamingRunnable()
```

AST · строки 146–153

```
147 Инициализирует — : bIsTicking(false) , bNeedsCleanup(false) , bIsRunning(false) , bIsSleeping(false) , LastTickCycles(FPlatformTime::Cycles64())
152 Пустое тело функции.
```

<a id="sym-466268"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::~FPixelStreamingRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 155 · prototype

```
UE::PixelStreaming2::FPixelStreamingRunnable::~FPixelStreamingRunnable()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466269"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::AddTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 158 · function

```
void UE::PixelStreaming2::FPixelStreamingRunnable::AddTask(TWeakPtr<FPixelStreamingTickableTask> Task)
```

AST · строки 158–164

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::AddTask", PixelStreaming2Channel)
161 Объявляет — FScopeLock NewTaskLock(&NewTasksMutex);
162 Вызывает NewTasks.Add(Task)
163 Вызывает TaskEvent.Notify()
```

<a id="sym-466270"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 166 · function

```
void UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask(FPixelStreamingTickableTask * Task)
```

AST · строки 166–206

```
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingRunnable::RemoveTask", PixelStreaming2Channel)
169 Если (Task == nullptr)
171   Завершает вызов без значения
176 Объявляет — FScopeLock TaskLock(&TasksMutex);
177 Объявляет — FScopeLock NewTaskLock(&NewTasksMutex);
180 Вызывает NewTasks.RemoveAll([Task](const TWeakPtr<FPixelStreamingTickableTask> Entry) { const TSharedPtr<FPixelStreamingTickableTask> Pin = Entry.Pin(); return Entry == nullptr || !Pin || Pin.Get() == Task; })
186 Если (bIsTicking)
188   Записывает в bNeedsCleanup значение true
189   Перебор — for (TWeakPtr<FPixelStreamingTickableTask>& LoopTask : Tasks)
191     Если (TSharedPtr<FPixelStreamingTickableTask> Pin = LoopTask.Pin(); Pin && Pin.Get() == Task)
193       Записывает в LoopTask значение nullptr
197 Иначе
199   Вызывает Tasks.RemoveAll([Task](const TWeakPtr<FPixelStreamingTickableTask> Entry) { TSharedPtr<FPixelStreamingTickableTask> Pin = Entry.Pin(); return Entry == nullptr || !Pin || Pin.Get() == Task; })
205 Вызывает TaskEvent.Notify()
```

<a id="sym-466271"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask::__anonf93110be0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 180 · function

```
UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask::__anonf93110be0202(const TWeakPtr<FPixelStreamingTickableTask> Entry)
```

Лямбда AST · строки 180–183

```
180 Захват лямбды — [Task]
181 Объявляет — const TSharedPtr<FPixelStreamingTickableTask> Pin = Entry.Pin();
182 Возвращает Entry == nullptr || !Pin || Pin.Get() == Task
```

<a id="sym-466272"></a>

## UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask::__anonf93110be0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 199 · function

```
UE::PixelStreaming2::FPixelStreamingRunnable::RemoveTask::__anonf93110be0302(const TWeakPtr<FPixelStreamingTickableTask> Entry)
```

Лямбда AST · строки 199–202

```
199 Захват лямбды — [Task]
200 Объявляет — TSharedPtr<FPixelStreamingTickableTask> Pin = Entry.Pin();
201 Возвращает Entry == nullptr || !Pin || Pin.Get() == Task
```

<a id="sym-466273"></a>

## UE::PixelStreaming2::FPixelStreamingThread::FPixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 237 · function

```
UE::PixelStreaming2::FPixelStreamingThread::FPixelStreamingThread()
```

AST с фрагментами · строки 237–243

```
239 Обновляет TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingThread Constructor", PixelStreaming2Channel) операцией Runnable = с MakeShared<FPixelStreamingRunnable>()
241 Записывает в PixelStreamingRunnable значение Runnable
242 Записывает в Thread значение TSharedPtr<FRunnableThread>(FRunnableThread::Create(Runnable.Get(), TEXT("Pixel Streaming PixelStreaming Thread")))
```

<a id="sym-466274"></a>

## UE::PixelStreaming2::FPixelStreamingThread::~FPixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 245 · function

```
UE::PixelStreaming2::FPixelStreamingThread::~FPixelStreamingThread()
```

AST · строки 245–259

```
247 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingThread Destructor", PixelStreaming2Channel)
248 Если (Thread)
250   Вызывает Thread->Kill()
251   Вызывает Thread.Reset()
254 Если (Runnable)
256   Вызывает Runnable->Stop()
257   Вызывает Runnable.Reset()
```

<a id="sym-466275"></a>

## UE::PixelStreaming2::FPixelStreamingThread::IsSleeping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 261 · function

```
bool UE::PixelStreaming2::FPixelStreamingThread::IsSleeping()
```

AST · строки 261–270

```
263 Если (Runnable)
265   Возвращает Runnable->IsSleeping()
268 Вызывает UE_LOGFMT(LogPixelStreaming2, Warning, "Tried to get IsSleeping but runnable is invalid!")
269 Возвращает true
```

<a id="sym-466276"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Register

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 276 · function

```
void UE::PixelStreaming2::FPixelStreamingTickableTask::Register()
```

AST · строки 276–284

```
278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingTickableTask::Register", PixelStreaming2Channel)
279 Объявляет — TSharedPtr<FPixelStreamingRunnable> Runnable = PixelStreamingRunnable.Pin();
280 Если (Runnable)
282   Вызывает Runnable->AddTask(AsWeak())
```

<a id="sym-466277"></a>

## UE::PixelStreaming2::FPixelStreamingTickableTask::Unregister

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.cpp, строка 286 · function

```
void UE::PixelStreaming2::FPixelStreamingTickableTask::Unregister()
```

AST · строки 286–294

```
288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FPixelStreamingTickableTask::Unregister", PixelStreaming2Channel)
289 Объявляет — TSharedPtr<FPixelStreamingRunnable> Runnable = PixelStreamingRunnable.Pin();
290 Если (Runnable)
292   Вызывает Runnable->RemoveTask(this)
```

<a id="sym-466278"></a>

## UE::PixelStreaming2::FPixelStreamingThread::FPixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.h, строка 15 · prototype

```
UE::PixelStreaming2::FPixelStreamingThread::FPixelStreamingThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466273)

<a id="sym-466279"></a>

## UE::PixelStreaming2::FPixelStreamingThread::~FPixelStreamingThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.h, строка 16 · prototype

```
UE::PixelStreaming2::FPixelStreamingThread::~FPixelStreamingThread()
```

[Разбор связанной реализации](symbols-0467.md#sym-466274)

<a id="sym-466280"></a>

## UE::PixelStreaming2::FPixelStreamingThread::IsSleeping

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/PixelStreamingThread.h, строка 18 · prototype

```
bool UE::PixelStreaming2::FPixelStreamingThread::IsSleeping()
```

[Разбор связанной реализации](symbols-0467.md#sym-466275)

<a id="sym-466281"></a>

## UE::PixelStreaming2::FSoundGenerator::FSoundGenerator

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 10 · function

```
UE::PixelStreaming2::FSoundGenerator::FSoundGenerator()
```

AST · строки 10–15

```
11 Инициализирует — : Params() , Buffer() , CriticalSection()
14 Пустое тело функции.
```

<a id="sym-466282"></a>

## UE::PixelStreaming2::FSoundGenerator::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 17 · function

```
void UE::PixelStreaming2::FSoundGenerator::Initialize(const FSoundGeneratorInitParams & InitParams)
```

AST · строки 17–21

```
19 Записывает в Params значение InitParams
20 Записывает в bInitialized значение true
```

<a id="sym-466283"></a>

## UE::PixelStreaming2::FSoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 23 · function

```
int32 UE::PixelStreaming2::FSoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

AST · строки 23–26

```
25 Возвращает Params.NumFramesPerCallback * Params.NumChannels
```

<a id="sym-466284"></a>

## UE::PixelStreaming2::FSoundGenerator::OnBeginGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 28 · function

```
void UE::PixelStreaming2::FSoundGenerator::OnBeginGenerate()
```

Выполняет присваивание bGeneratingAudio из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bGeneratingAudio значение true
```

<a id="sym-466285"></a>

## UE::PixelStreaming2::FSoundGenerator::OnEndGenerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 33 · function

```
void UE::PixelStreaming2::FSoundGenerator::OnEndGenerate()
```

Выполняет присваивание bGeneratingAudio из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в bGeneratingAudio значение false
```

<a id="sym-466286"></a>

## UE::PixelStreaming2::FSoundGenerator::IsFinished

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 38 · function

```
bool UE::PixelStreaming2::FSoundGenerator::IsFinished() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-466287"></a>

## UE::PixelStreaming2::FSoundGenerator::IsInitialized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 43 · function

```
bool UE::PixelStreaming2::FSoundGenerator::IsInitialized()
```

AST · строки 43–46

```
45 Возвращает bInitialized
```

<a id="sym-466288"></a>

## UE::PixelStreaming2::FSoundGenerator::EmptyBuffers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 48 · function

```
void UE::PixelStreaming2::FSoundGenerator::EmptyBuffers()
```

AST · строки 48–52

```
50 Объявляет — FScopeLock Lock(&CriticalSection);
51 Вызывает Buffer.Empty()
```

<a id="sym-466289"></a>

## UE::PixelStreaming2::FSoundGenerator::AddAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 54 · function

```
void UE::PixelStreaming2::FSoundGenerator::AddAudio(const int16 * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

AST · строки 54–87

```
56 Если (!bGeneratingAudio)
58   Завершает вызов без значения
61 Объявляет — TRawAudio<const int16> RawAudio = { .Data = AudioData, .NumSamples = static_cast<int32>(NumFrames * NumChannels), .SampleRate = SampleRate, .NumChannels = static_cast<int32>(NumChannels), };
68 Объявляет — Audio::FAlignedFloatBuffer ProcessedAudioData;
69 Объявляет — FProcessedAudio ProcessedAudio = { .Data = ProcessedAudioData, .NumSamples = 0, .SampleRate = static_cast<int32>(Params.SampleRate), .NumChannels = static_cast<int32>(Params.NumChannels), };
76 Если (!ProcessAudio(RawAudio, ProcessedAudio))
78   Вызывает UE_LOGFMT(LogPixelStreaming2, Warning, "FSoundGenerator::AddAudio: Failed to process audio data.")
79   Завершает вызов без значения
84 Объявляет — FScopeLock Lock(&CriticalSection);
85 Вызывает Buffer.Append(ProcessedAudioData.GetData(), ProcessedAudioData.Num())
```

<a id="sym-466290"></a>

## UE::PixelStreaming2::FSoundGenerator::OnGenerateAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/SoundGenerator.cpp, строка 90 · function

```
int32 UE::PixelStreaming2::FSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumRequestedSamples)
```

AST · строки 90–111

```
92 Объявляет — FScopeLock Lock(&CriticalSection);
94 Вызывает FMemory::Memzero(OutAudio, NumRequestedSamples * sizeof(float))
97 Если (!bShouldGenerateAudio || Buffer.Num() == 0)
99   Возвращает NumRequestedSamples
102 Объявляет — int32 NumSamplesToCopy = FGenericPlatformMath::Min(NumRequestedSamples, Buffer.Num());
105 Вызывает FMemory::Memcpy(OutAudio, Buffer.GetData(), NumSamplesToCopy * sizeof(float))
108 Вызывает Buffer.RemoveAt(0, NumSamplesToCopy, EAllowShrinking::No)
110 Возвращает NumSamplesToCopy
```

<a id="sym-466291"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Start

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/StreamerReconnectTimer.cpp, строка 10 · function

```
void UE::PixelStreaming2::FStreamerReconnectTimer::Start(TWeakPtr<IPixelStreaming2Streamer> InWeakStreamer)
```

AST · строки 10–14

```
12 Записывает в WeakStreamer значение InWeakStreamer
13 Записывает в bEnabled значение true
```

<a id="sym-466292"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/StreamerReconnectTimer.cpp, строка 16 · function

```
void UE::PixelStreaming2::FStreamerReconnectTimer::Stop()
```

Выполняет присваивание bEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в bEnabled значение false
```

<a id="sym-466293"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Reset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/StreamerReconnectTimer.cpp, строка 21 · function

```
void UE::PixelStreaming2::FStreamerReconnectTimer::Reset()
```

Выполняет присваивание NumReconnectAttempts из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в NumReconnectAttempts значение 0
```

<a id="sym-466294"></a>

## UE::PixelStreaming2::FStreamerReconnectTimer::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/StreamerReconnectTimer.cpp, строка 26 · function

```
void UE::PixelStreaming2::FStreamerReconnectTimer::Tick(float DeltaTime)
```

AST · строки 26–80

```
28 Если (IsEngineExitRequested())
30   Завершает вызов без значения
33 Если (!bEnabled)
35   Завершает вызов без значения
38 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = WeakStreamer.Pin();
40 Если (!Streamer)
42   Завершает вызов без значения
46 Если (Streamer->IsStreaming())
48   Завершает вызов без значения
51 Объявляет — float ReconnectInterval = UPixelStreaming2PluginSettings::CVarSignalingReconnectInterval.GetValueOnAnyThread();
53 Если (ReconnectInterval <= 0.0f)
55   Завершает вызов без значения
58 Объявляет — uint64 CyclesNow = FPlatformTime::Cycles64();
59 Объявляет — uint64 DeltaCycles = CyclesNow - LastReconnectCycles;
60 Объявляет — float DeltaSeconds = FPlatformTime::ToSeconds(DeltaCycles);
63 Если (DeltaSeconds >= ReconnectInterval)
66   Если (UPixelStreaming2PluginSettings::CVarSignalingMaxReconnectAttempts.GetValueOnAnyThread() >= 0 && (NumReconnectAttempts + 1) > UPixelStreaming2PluginSettings::CVarSignalingMaxReconnectAttempts.GetValueOnAnyThread())
69     Вызывает Stop()
70     Вызывает UE_LOGFMT(LogPixelStreaming2, Log, "Exceeded maximum reconnect attempts!", NumReconnectAttempts)
71     Вызывает OnExceededMaxReconnectAttempts.Broadcast()
72     Завершает вызов без значения
75   Операция — NumReconnectAttempts++
76   Вызывает UE_LOGFMT(LogPixelStreaming2, Log, "Streamer reconnecting... Attempt {0}", NumReconnectAttempts)
77   Вызывает Streamer->StartStreaming()
78   Записывает в LastReconnectCycles значение CyclesNow
```

<a id="sym-466295"></a>

## UE::PixelStreaming2::FTestTask::FTestTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 17 · function

```
UE::PixelStreaming2::FTestTask::FTestTask(int TaskIndex)
```

AST · строки 17–20

```
18 Инициализирует — : Name(FString::Printf(TEXT("Task_%d"), TaskIndex))
19 Пустое тело функции.
```

<a id="sym-466296"></a>

## UE::PixelStreaming2::FTestTask::~FTestTask

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 22 · prototype

```
UE::PixelStreaming2::FTestTask::~FTestTask()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466297"></a>

## UE::PixelStreaming2::FTestTask::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 25 · function

```
void UE::PixelStreaming2::FTestTask::Tick(float DeltaMs)
```

AST · строки 25–28

```
27 Операция — TickCount++
```

<a id="sym-466298"></a>

## UE::PixelStreaming2::FTestTask::GetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 30 · function

```
const FString & UE::PixelStreaming2::FTestTask::GetName() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Name
```

<a id="sym-466299"></a>

## UE::PixelStreaming2::FTestTask::GetTickCount

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 36 · function

```
uint32 UE::PixelStreaming2::FTestTask::GetTickCount()
```

AST · строки 36–39

```
38 Возвращает TickCount
```

<a id="sym-466300"></a>

## UE::PixelStreaming2::FTestThreadRunnable::FTestThreadRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 50 · function

```
UE::PixelStreaming2::FTestThreadRunnable::FTestThreadRunnable(TFunction<void ()> RunFunc)
```

AST · строки 50–53

```
51 Инициализирует — : RunFunc(RunFunc)
52 Пустое тело функции.
```

<a id="sym-466301"></a>

## UE::PixelStreaming2::FTestThreadRunnable::~FTestThreadRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 55 · prototype

```
UE::PixelStreaming2::FTestThreadRunnable::~FTestThreadRunnable()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466302"></a>

## UE::PixelStreaming2::FTestThreadRunnable::Run

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 57 · function

```
uint32 UE::PixelStreaming2::FTestThreadRunnable::Run()
```

AST · строки 57–62

```
59 Вызывает RunFunc()
61 Возвращает 0
```

<a id="sym-466303"></a>

## UE::PixelStreaming2::FPS2ThreadTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 69 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2ThreadTest,"System.Plugins.PixelStreaming2.FPS2ThreadTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2ThreadTest::RunTest(const FString & Parameters)
```

AST · строки 69–93

```
71 Объявляет — FPixelStreaming2Module* Module = FPixelStreaming2Module::GetModule();
72 Если (!Module)
74   Возвращает false
77 Объявляет — TSharedPtr<FPixelStreamingThread> Thread = Module->GetOrCreatePixelStreamingThread();
79 Вызывает TestTrue(TEXT("Thread should be sleeping with no tasks"), Thread->IsSleeping())
81 Объявляет — TSharedPtr<FTestTask> Task = FPixelStreamingTickableTask::Create<FTestTask>(0);
82 Вызывает FPlatformProcess::Sleep(0.1f)
84 Вызывает TestTrue(TEXT("Thread should not be sleeping"), !Thread->IsSleeping())
85 Вызывает TestTrue(TEXT("Task should have ticked at least once"), Task->GetTickCount() > 0)
87 Записывает в Task значение nullptr
88 Вызывает FPlatformProcess::Sleep(0.1f)
90 Вызывает TestTrue(TEXT("Thread should be sleeping with no tasks"), Thread->IsSleeping())
92 Возвращает true
```

<a id="sym-466304"></a>

## UE::PixelStreaming2::FPS2ThreadConcurrencyTest::RunTest

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 96 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPS2ThreadConcurrencyTest,"System.Plugins.PixelStreaming2.FPS2ThreadConcurrencyTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool UE::PixelStreaming2::FPS2ThreadConcurrencyTest::RunTest(const FString & Parameters)
```

AST · строки 96–187

```
98 Объявляет — FPixelStreaming2Module* Module = FPixelStreaming2Module::GetModule();
99 Если (!Module)
101   Возвращает false
104 Объявляет — TSharedPtr<FPixelStreamingThread> Thread = Module->GetOrCreatePixelStreamingThread();
106 Вызывает TestTrue(TEXT("Thread should be sleeping with no tasks"), Thread->IsSleeping())
108 Объявляет — constexpr int NumThreads = 4;
109 Объявляет — constexpr int NumIterations = 50;
111 Объявляет — TArray<FRunnableThread*> TestThreads;
112 Объявляет — TArray<TSharedPtr<FTestThreadRunnable>> TestRunnables;
114 Объявляет — FCriticalSection TasksMutex;
115 Объявляет — TArray<TSharedPtr<FTestTask>> TestTasks;
117 Объявляет — std::atomic<int> TaskIndex;
118 Объявляет — TFunction<void()> RunnableFunc = [NumIterations, &TaskIndex, &TasksMutex, &TestTasks]() { for (int32 i = 0; i < NumIterations; ++i) { // Random sleep to simulate unpredictable timing FPlatformProcess::Sleep(FMath::FRandRange(0.001f, 0.01f)); // Randomly decide to add or remove if (FMath::RandBool()) { // Add task auto NewTask = FPixelStreamingTickableTask::Create<FTestTask>(TaskIndex++); FScopeLock Lock(&TasksMutex); TestTasks.Add(NewTask); } else { // Remove a random task if any exist FScopeLock Lock(&TasksMutex); if (TestTasks.Num() > 0) { int32 Index = FMath::RandRange(0, TestTasks.Num() - 1); TSharedPtr<FTestTask> ToRemove = TestTasks[Index]; TestTasks.RemoveAt(Index); } } } };
147 Цикл — for (int ThreadIdx = 0; ThreadIdx < NumThreads; ThreadIdx++)
149   Объявляет — TSharedPtr<FTestThreadRunnable> TestRunnable = MakeShared<FTestThreadRunnable>(RunnableFunc);
150   Вызывает TestRunnables.Add(TestRunnable)
151   Вызывает TestThreads.Add(FRunnableThread::Create(TestRunnable.Get(), *FString::Printf(TEXT("TestThread_%d"), ThreadIdx)))
155 Перебор — for (FRunnableThread* T : TestThreads)
157   Вызывает T->WaitForCompletion()
158   Операция — delete T
162 Вызывает TestRunnables.Empty()
165 Вызывает FPlatformProcess::Sleep(0.2f)
168 Если (TestTasks.Num() > 0)
170   Вызывает TestTrue(TEXT("Thread should not be sleeping"), !Thread->IsSleeping())
174 Перебор — for (TSharedPtr<FTestTask>& Task : TestTasks)
176   Вызывает TestTrue(TEXT("Task should have ticked at least once"), Task->GetTickCount() > 0)
180 Вызывает TestTasks.Empty()
181 Вызывает FPlatformProcess::Sleep(0.1f)
184 Вызывает TestTrue(TEXT("Thread should be sleeping with no tasks!"), Thread->IsSleeping())
186 Возвращает true
```

<a id="sym-466305"></a>

## UE::PixelStreaming2::FPS2ThreadConcurrencyTest::RunTest::__anon9a30c9800102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/Tests/PixelStreamingThreadTest.cpp, строка 119 · function

```
UE::PixelStreaming2::FPS2ThreadConcurrencyTest::RunTest::__anon9a30c9800102()
```

Лямбда AST · строки 119–144

```
118 Захват лямбды — [NumIterations, &TaskIndex, &TasksMutex, &TestTasks]
120 Цикл — for (int32 i = 0; i < NumIterations; ++i)
123   Вызывает FPlatformProcess::Sleep(FMath::FRandRange(0.001f, 0.01f))
125   Если (FMath::RandBool())
128     Объявляет — auto NewTask = FPixelStreamingTickableTask::Create<FTestTask>(TaskIndex++);
129     Объявляет — FScopeLock Lock(&TasksMutex);
130     Вызывает TestTasks.Add(NewTask)
132   Иначе
135     Объявляет — FScopeLock Lock(&TasksMutex);
136     Если (TestTasks.Num() > 0)
138       Объявляет — int32 Index = FMath::RandRange(0, TestTasks.Num() - 1);
139       Объявляет — TSharedPtr<FTestTask> ToRemove = TestTasks[Index];
140       Вызывает TestTasks.RemoveAt(Index)
```

<a id="sym-466306"></a>

## UE::PixelStreaming2::FVideoCapturer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 21 · function

```
TSharedPtr<FVideoCapturer> UE::PixelStreaming2::FVideoCapturer::Create(bool bInIsSRGB)
```

AST · строки 21–26

```
23 Объявляет — TSharedPtr<FVideoCapturer> VideoCapturer = TSharedPtr<FVideoCapturer>(new FVideoCapturer(bInIsSRGB));
25 Возвращает VideoCapturer
```

<a id="sym-466307"></a>

## UE::PixelStreaming2::FVideoCapturer::FVideoCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 28 · function

```
UE::PixelStreaming2::FVideoCapturer::FVideoCapturer(bool bIsSRGB)
```

AST · строки 28–39

```
29 Инициализирует — : bIsSRGB(bIsSRGB)
31 Вызывает CreateFrameCapturer()
33 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
35   Записывает в SimulcastEnabledChangedHandle значение Delegates->OnSimulcastEnabledChanged.AddRaw(this, &FVideoCapturer::OnSimulcastEnabledChanged)
36   Записывает в CaptureUseFenceChangedHandle значение Delegates->OnCaptureUseFenceChanged.AddRaw(this, &FVideoCapturer::OnCaptureUseFenceChanged)
37   Записывает в UseMediaCaptureChangedHandle значение Delegates->OnUseMediaCaptureChanged.AddRaw(this, &FVideoCapturer::OnUseMediaCaptureChanged)
```

<a id="sym-466308"></a>

## UE::PixelStreaming2::FVideoCapturer::~FVideoCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 41 · function

```
UE::PixelStreaming2::FVideoCapturer::~FVideoCapturer()
```

AST · строки 41–54

```
43 Если (VideoProducer)
45   Вызывает VideoProducer->OnFramePushed.Remove(FramePushedHandle)
48 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
50   Вызывает Delegates->OnSimulcastEnabledChanged.Remove(SimulcastEnabledChangedHandle)
51   Вызывает Delegates->OnCaptureUseFenceChanged.Remove(CaptureUseFenceChangedHandle)
52   Вызывает Delegates->OnUseMediaCaptureChanged.Remove(UseMediaCaptureChangedHandle)
```

<a id="sym-466309"></a>

## UE::PixelStreaming2::FVideoCapturer::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 56 · function

```
void UE::PixelStreaming2::FVideoCapturer::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> InVideoProducer)
```

AST · строки 56–69

```
58 Если (VideoProducer)
60   Вызывает VideoProducer->OnFramePushed.Remove(FramePushedHandle)
63 Записывает в VideoProducer значение InVideoProducer
65 Если (VideoProducer)
67   Записывает в FramePushedHandle значение VideoProducer->OnFramePushed.AddSP(AsShared(), &FVideoCapturer::OnFrame)
```

<a id="sym-466310"></a>

## UE::PixelStreaming2::FVideoCapturer::OnFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 71 · function

```
void UE::PixelStreaming2::FVideoCapturer::OnFrame(const IPixelCaptureInputFrame & InputFrame)
```

AST · строки 71–102

```
73 Если (InputFrame.GetType() != PixelCaptureBufferFormat::FORMAT_RHI && InputFrame.GetType() != PixelCaptureBufferFormat::FORMAT_I420 && InputFrame.GetType() != PixelCaptureBufferFormat::FORMAT_NV12)
77   Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "Unsupported input format. Expected either a FPixelCaptureInputFrameRHI, FPixelCaptureInputFrameI420 or FPixelCaptureInputFrameNV12")
78   Завершает вызов без значения
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming2 Video Input Frame", PixelStreaming2Channel)
83 Если ((LastFrameWidth != -1 && LastFrameHeight != -1) || LastFrameType != InputFrame.GetType())
86   Если (InputFrame.GetWidth() != LastFrameWidth || InputFrame.GetHeight() != LastFrameHeight)
88     Вызывает CreateFrameCapturer()
90   Иначе
90     Если (InputFrame.GetType() != LastFrameType)
92       Вызывает CreateFrameCapturer()
96 Записывает в LastFrameWidth значение InputFrame.GetWidth()
97 Записывает в LastFrameHeight значение InputFrame.GetHeight()
98 Записывает в LastFrameType значение InputFrame.GetType()
99 Записывает в bReady значение true
101 Вызывает FrameCapturer->Capture(InputFrame)
```

<a id="sym-466311"></a>

## UE::PixelStreaming2::FVideoCapturer::WaitForFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 104 · function

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelStreaming2::FVideoCapturer::WaitForFormat(int32 Format,TOptional<FIntPoint> Resolution,uint32 MaxWaitTime)
```

AST · строки 104–115

```
106 Если (FrameCapturer != nullptr)
108   Если (!Resolution.IsSet())
110     Записывает в Resolution значение { LastFrameWidth, LastFrameHeight }
112   Возвращает FrameCapturer->WaitForFormat(Format, *Resolution, MaxWaitTime)
114 Возвращает nullptr
```

<a id="sym-466312"></a>

## UE::PixelStreaming2::FVideoCapturer::RequestFormat

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 117 · function

```
TSharedPtr<IPixelCaptureOutputFrame> UE::PixelStreaming2::FVideoCapturer::RequestFormat(int32 Format,TOptional<FIntPoint> Resolution)
```

AST · строки 117–128

```
119 Если (FrameCapturer != nullptr)
121   Если (!Resolution.IsSet())
123     Записывает в Resolution значение { LastFrameWidth, LastFrameHeight }
125   Возвращает FrameCapturer->RequestFormat(Format, *Resolution)
127 Возвращает nullptr
```

<a id="sym-466313"></a>

## UE::PixelStreaming2::FVideoCapturer::ResetFrameCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 130 · function

```
void UE::PixelStreaming2::FVideoCapturer::ResetFrameCapturer()
```

Передаёт управление CreateFrameCapturer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает CreateFrameCapturer()
```

<a id="sym-466314"></a>

## UE::PixelStreaming2::FVideoCapturer::OnSimulcastEnabledChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 135 · function

```
void UE::PixelStreaming2::FVideoCapturer::OnSimulcastEnabledChanged(IConsoleVariable * Var)
```

Передаёт управление CreateFrameCapturer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает CreateFrameCapturer()
```

<a id="sym-466315"></a>

## UE::PixelStreaming2::FVideoCapturer::OnCaptureUseFenceChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 140 · function

```
void UE::PixelStreaming2::FVideoCapturer::OnCaptureUseFenceChanged(IConsoleVariable * Var)
```

Передаёт управление CreateFrameCapturer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает CreateFrameCapturer()
```

<a id="sym-466316"></a>

## UE::PixelStreaming2::FVideoCapturer::OnUseMediaCaptureChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 145 · function

```
void UE::PixelStreaming2::FVideoCapturer::OnUseMediaCaptureChanged(IConsoleVariable * Var)
```

Передаёт управление CreateFrameCapturer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает CreateFrameCapturer()
```

<a id="sym-466317"></a>

## UE::PixelStreaming2::FVideoCapturer::CreateFrameCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 150 · function

```
void UE::PixelStreaming2::FVideoCapturer::CreateFrameCapturer()
```

AST · строки 150–161

```
152 Если (FrameCapturer != nullptr)
154   Вызывает FrameCapturer->OnDisconnected()
155   Вызывает FrameCapturer->OnComplete.Remove(CaptureCompleteHandle)
156   Записывает в FrameCapturer значение nullptr
159 Записывает в FrameCapturer значение FPixelCaptureCapturerMultiFormat::Create(this)
160 Записывает в CaptureCompleteHandle значение FrameCapturer->OnComplete.AddRaw(this, &FVideoCapturer::OnCaptureComplete)
```

<a id="sym-466318"></a>

## UE::PixelStreaming2::FVideoCapturer::OnCaptureComplete

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 163 · function

```
void UE::PixelStreaming2::FVideoCapturer::OnCaptureComplete()
```

Передаёт управление OnFrameCaptured.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OnFrameCaptured.Broadcast()
```

<a id="sym-466319"></a>

## UE::PixelStreaming2::FVideoCapturer::CreateCapturer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoCapturer.cpp, строка 168 · function

```
TSharedPtr<FPixelCaptureCapturer> UE::PixelStreaming2::FVideoCapturer::CreateCapturer(int32 FinalFormat,FIntPoint OutputResolution)
```

AST · строки 168–248

```
170 Вызывает OnFrameCapturerCreated.Broadcast()
172 Если (LastFrameType == PixelCaptureBufferFormat::FORMAT_RHI)
174   Выбор ветви — switch (FinalFormat)
176     Ветка PixelCaptureBufferFormat::FORMAT_RHI
178       Объявляет — bool bProducesPreprocessedFrames = VideoProducer ? EnumHasAnyFlags(VideoProducer->GetCapabilities(), EVideoProducerCapabilities::ProducesPreprocessedFrames) : false;
179       Если (bProducesPreprocessedFrames && OutputResolution.X == LastFrameWidth && OutputResolution.Y == LastFrameHeight)
183         Возвращает FPixelCaptureCapturerRHINoCopy::Create()
185       Иначе
187         Если (UPixelStreaming2PluginSettings::CVarUseMediaCapture.GetValueOnAnyThread())
189           Возвращает FPixelCaptureCapturerMediaCapture::Create({ .OutputResolution = OutputResolution, .bIsSRGB = bIsSRGB }, FinalFormat)
191         Иначе
193           Если (UPixelStreaming2PluginSettings::CVarCaptureUseFence.GetValueOnAnyThread())
195             Возвращает FPixelCaptureCapturerRHI::Create({ .OutputResolution = OutputResolution, .bIsSRGB = bIsSRGB })
197           Иначе
199             Возвращает FPixelCaptureCapturerRHIRDG::Create({ .OutputResolution = OutputResolution, .bIsSRGB = bIsSRGB })
204     Ветка PixelCaptureBufferFormat::FORMAT_I420
205       Если (UPixelStreaming2PluginSettings::CVarUseMediaCapture.GetValueOnAnyThread())
207         Возвращает FPixelCaptureCapturerMediaCapture::Create({ .OutputResolution = OutputResolution, .bIsSRGB = bIsSRGB }, FinalFormat)
209       Иначе
211         Возвращает FPixelCaptureCapturerRHIToI420CPU::Create({ .OutputResolution = OutputResolution, .bIsSRGB = bIsSRGB })
213     Ветка default
214       Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "Unsupported final format ({0}) for RHI input format", FinalFormat)
215       Возвращает nullptr
218 Иначе
218   Если (LastFrameType == PixelCaptureBufferFormat::FORMAT_I420)
220     Выбор ветви — switch (FinalFormat)
222       Ветка PixelCaptureBufferFormat::FORMAT_RHI
223         Возвращает FPixelCaptureCapturerI420ToRHI::Create({ .bIsSRGB = bIsSRGB })
224       Ветка PixelCaptureBufferFormat::FORMAT_I420
225         Возвращает FPixelCaptureCapturerI420::Create()
226       Ветка default
227         Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "Unsupported final format ({0}) for I420 input format", FinalFormat)
228         Возвращает nullptr
231   Иначе
231     Если (LastFrameType == PixelCaptureBufferFormat::FORMAT_NV12)
233       Выбор ветви — switch (FinalFormat)
235         Ветка PixelCaptureBufferFormat::FORMAT_RHI
236           Возвращает FPixelCaptureCapturerNV12ToRHI::Create()
237         Ветка default
238           Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "Unsupported final format ({0}) for NV12 input format", FinalFormat)
239           Возвращает nullptr
242     Иначе
245       Вызывает UE_LOGFMT(LogPixelStreaming2, Error, "Unsupported input format. Expected either a FPixelCaptureInputFrameRHI, FPixelCaptureInputFrameI420 or FPixelCaptureInputFrameNV12!")
246       Возвращает nullptr
```

<a id="sym-466320"></a>

## UE::PixelStreaming2::FVideoProducerBase::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducer.cpp, строка 16 · function

```
TSharedPtr<FVideoProducerBase> UE::PixelStreaming2::FVideoProducerBase::Create()
```

AST · строки 16–19

```
18 Возвращает TSharedPtr<FVideoProducerBase>(new FVideoProducerBase())
```

<a id="sym-466321"></a>

## UE::PixelStreaming2::FVideoProducerBase::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducer.cpp, строка 21 · function

```
FString UE::PixelStreaming2::FVideoProducerBase::ToString()
```

AST · строки 21–24

```
23 Возвращает VideoProducerIdentifiers::FVideoProducerBase
```

<a id="sym-466322"></a>

## UE::PixelStreaming2::FVideoProducerBase::GetTexCreateFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducer.cpp, строка 26 · function

```
ETextureCreateFlags UE::PixelStreaming2::FVideoProducerBase::GetTexCreateFlags()
```

AST · строки 26–40

```
28 Объявляет — ETextureCreateFlags Flags = TexCreate_RenderTargetable | TexCreate_UAV;
30 Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
32   Обновляет Flags операцией |= с TexCreate_External
34 Иначе
34   Если (RHIGetInterfaceType() == ERHIInterfaceType::D3D11 || RHIGetInterfaceType() == ERHIInterfaceType::D3D12)
36     Обновляет Flags операцией |= с TexCreate_Shared
39 Возвращает Flags
```

<a id="sym-466323"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 13 · function

```
TSharedPtr<FVideoProducerBackBuffer> UE::PixelStreaming2::FVideoProducerBackBuffer::Create()
```

AST · строки 13–34

```
16 Если (!FSlateApplication::IsInitialized())
18   Возвращает nullptr
21 Объявляет — TSharedPtr<FVideoProducerBackBuffer> NewInput = TSharedPtr<FVideoProducerBackBuffer>(new FVideoProducerBackBuffer());
22 Объявляет — TWeakPtr<FVideoProducerBackBuffer> WeakInput = NewInput;
25 Вызывает UE::PixelStreaming2::DoOnGameThread([WeakInput]() { if (TSharedPtr<FVideoProducerBackBuffer> Input = WeakInput.Pin()) { FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); Input->DelegateHandle = Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerBackBuffer::OnBackBufferReady); } })
33 Возвращает NewInput
```

<a id="sym-466324"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::Create::__anone3d7b0e00102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 25 · function

```
UE::PixelStreaming2::FVideoProducerBackBuffer::Create::__anone3d7b0e00102()
```

Лямбда AST · строки 25–31

```
25 Захват лямбды — [WeakInput]
26 Если (TSharedPtr<FVideoProducerBackBuffer> Input = WeakInput.Pin())
28   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
29   Записывает в Input->DelegateHandle значение Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerBackBuffer::OnBackBufferReady)
```

<a id="sym-466325"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 36 · function

```
UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer()
```

AST · строки 36–44

```
38 Если (!IsEngineExitRequested())
40   Вызывает UE::PixelStreaming2::DoOnGameThread([HandleCopy = DelegateHandle]() { FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(HandleCopy); })
```

<a id="sym-466326"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer::__anone3d7b0e00202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 40 · function

```
UE::PixelStreaming2::FVideoProducerBackBuffer::~FVideoProducerBackBuffer::__anone3d7b0e00202()
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — [HandleCopy = DelegateHandle]
41 Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(HandleCopy)
```

<a id="sym-466327"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::OnBackBufferReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 46 · function

```
void UE::PixelStreaming2::FVideoProducerBackBuffer::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 46–49

```
48 Вызывает PushFrame(FPixelCaptureInputFrameRHI(ViewportProvider.GetBackBufferResource()))
```

<a id="sym-466328"></a>

## UE::PixelStreaming2::FVideoProducerBackBuffer::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerBackBuffer.cpp, строка 51 · function

```
FString UE::PixelStreaming2::FVideoProducerBackBuffer::ToString()
```

AST · строки 51–54

```
53 Возвращает VideoProducerIdentifiers::FVideoProducerBackBuffer
```

<a id="sym-466329"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 12 · function

```
TSharedPtr<FVideoProducerMediaCapture> UE::PixelStreaming2::FVideoProducerMediaCapture::CreateActiveViewportCapture()
```

AST · строки 12–17

```
14 Объявляет — TSharedPtr<FVideoProducerMediaCapture> NewInput = TSharedPtr<FVideoProducerMediaCapture>(new FVideoProducerMediaCapture());
15 Вызывает NewInput->LateStartActiveViewportCapture()
16 Возвращает NewInput
```

<a id="sym-466330"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 19 · function

```
TSharedPtr<FVideoProducerMediaCapture> UE::PixelStreaming2::FVideoProducerMediaCapture::Create(TObjectPtr<UPixelStreaming2MediaIOCapture> MediaCapture)
```

AST · строки 19–24

```
21 Объявляет — TSharedPtr<FVideoProducerMediaCapture> VideoProducer = TSharedPtr<FVideoProducerMediaCapture>(new FVideoProducerMediaCapture(MediaCapture));
22 Вызывает MediaCapture->SetVideoProducer(VideoProducer)
23 Возвращает VideoProducer
```

<a id="sym-466331"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 26 · function

```
UE::PixelStreaming2::FVideoProducerMediaCapture::FVideoProducerMediaCapture(TObjectPtr<UPixelStreaming2MediaIOCapture> InMediaCapture)
```

AST · строки 26–29

```
27 Инициализирует — : MediaCapture(InMediaCapture)
28 Пустое тело функции.
```

<a id="sym-466332"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::~FVideoProducerMediaCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 31 · function

```
UE::PixelStreaming2::FVideoProducerMediaCapture::~FVideoProducerMediaCapture()
```

AST · строки 31–40

```
35 Если (!IsEngineExitRequested() && MediaCapture)
37   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
38   Вызывает MediaCapture->RemoveFromRoot()
```

<a id="sym-466333"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::StartActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 42 · function

```
void UE::PixelStreaming2::FVideoProducerMediaCapture::StartActiveViewportCapture()
```

AST · строки 42–77

```
45 Если (OnFrameEndDelegateHandle.IsSet())
47   Вызывает FCoreDelegates::OnEndFrame.Remove(OnFrameEndDelegateHandle.GetValue())
48   Вызывает OnFrameEndDelegateHandle.Reset()
51 Если (MediaCapture)
53   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
54   Вызывает MediaCapture->RemoveFromRoot()
57 Записывает в MediaCapture значение NewObject<UPixelStreaming2MediaIOCapture>()
58 Вызывает MediaCapture->AddToRoot()
59 Объявляет — UPixelStreaming2MediaIOOutput* MediaOutput = NewObject<UPixelStreaming2MediaIOOutput>();
65 Записывает в MediaOutput->NumberOfTextureBuffers значение 8
66 Вызывает MediaCapture->SetMediaOutput(MediaOutput)
67 Вызывает MediaCapture->SetVideoProducer(AsShared())
68 Вызывает MediaCapture->OnStateChangedNative.AddSP(this, &FVideoProducerMediaCapture::OnCaptureActiveViewportStateChanged)
70 Объявляет — FMediaCaptureOptions Options;
71 Записывает в Options.bSkipFrameWhenRunningExpensiveTasks значение false
72 Записывает в Options.OverrunAction значение EMediaCaptureOverrunAction::Skip
73 Записывает в Options.ResizeMethod значение EMediaCaptureResizeMethod::None
76 Вызывает MediaCapture->CaptureActiveSceneViewport(Options)
```

<a id="sym-466334"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::LateStartActiveViewportCapture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 79 · function

```
void UE::PixelStreaming2::FVideoProducerMediaCapture::LateStartActiveViewportCapture()
```

AST · строки 79–83

```
82 Записывает в OnFrameEndDelegateHandle значение FCoreDelegates::OnEndFrame.AddSP(this, &FVideoProducerMediaCapture::StartActiveViewportCapture)
```

<a id="sym-466335"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 85 · function

```
FString UE::PixelStreaming2::FVideoProducerMediaCapture::ToString()
```

AST · строки 85–88

```
87 Возвращает VideoProducerIdentifiers::FVideoProducerMediaCapture
```

<a id="sym-466336"></a>

## UE::PixelStreaming2::FVideoProducerMediaCapture::OnCaptureActiveViewportStateChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerMediaCapture.cpp, строка 90 · function

```
void UE::PixelStreaming2::FVideoProducerMediaCapture::OnCaptureActiveViewportStateChanged()
```

AST · строки 90–120

```
92 Если (!MediaCapture)
94   Завершает вызов без значения
97 Выбор ветви — switch (MediaCapture->GetState())
99   Ветка EMediaCaptureState::Capturing
100     Вызывает UE_LOGF(LogPixelStreaming2, Log, "Starting media capture for Pixel Streaming.")
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EMediaCaptureState::Stopped
103     Если (MediaCapture->WasViewportResized())
105       Вызывает UE_LOGF(LogPixelStreaming2, Log, "Pixel Streaming capture was stopped due to resize, going to restart capture.")
107       Вызывает StartActiveViewportCapture()
109     Иначе
111       Вызывает UE_LOGF(LogPixelStreaming2, Log, "Stopping media capture for Pixel Streaming.")
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EMediaCaptureState::Error
115     Вызывает UE_LOGF(LogPixelStreaming2, Log, "Pixel Streaming capture hit an error, capturing will stop.")
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-466337"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerPIEViewport.cpp, строка 19 · function

```
TSharedPtr<FVideoProducerPIEViewport> UE::PixelStreaming2::FVideoProducerPIEViewport::Create()
```

AST · строки 19–39

```
21 Объявляет — TSharedPtr<FVideoProducerPIEViewport> NewInput = TSharedPtr<FVideoProducerPIEViewport>(new FVideoProducerPIEViewport());
22 Объявляет — TWeakPtr<FVideoProducerPIEViewport> WeakInput = NewInput;
24 Вызывает UE::PixelStreaming2::DoOnGameThread([WeakInput]() { if (TSharedPtr<FVideoProducerPIEViewport> Input = WeakInput.Pin()) { FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); if(!Renderer) { return; } Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerPIEViewport::OnBackBufferReadyToPresent); FSlateApplication::Get().OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerPIEViewport::OnPreTick); } })
38 Возвращает NewInput
```

<a id="sym-466338"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::Create::__anon7b7ec8d30102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerPIEViewport.cpp, строка 24 · function

```
UE::PixelStreaming2::FVideoProducerPIEViewport::Create::__anon7b7ec8d30102()
```

Лямбда AST · строки 24–36

```
24 Захват лямбды — [WeakInput]
25 Если (TSharedPtr<FVideoProducerPIEViewport> Input = WeakInput.Pin())
27   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
28   Если (!Renderer)
30     Завершает вызов без значения
33   Вызывает Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerPIEViewport::OnBackBufferReadyToPresent)
34   Вызывает FSlateApplication::Get().OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerPIEViewport::OnPreTick)
```

<a id="sym-466339"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerPIEViewport.cpp, строка 41 · function

```
FString UE::PixelStreaming2::FVideoProducerPIEViewport::ToString()
```

AST · строки 41–44

```
43 Возвращает VideoProducerIdentifiers::FVideoProducerPIEViewport
```

<a id="sym-466340"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerPIEViewport.cpp, строка 46 · function

```
bool UE::PixelStreaming2::FVideoProducerPIEViewport::ShouldCaptureViewport()
```

AST · строки 46–53

```
48 Ветка препроцессора — #if WITH_EDITOR
49   Возвращает GEditor && GEditor->PlayWorld && GEditor->PlayWorld->WorldType == EWorldType::PIE
50   Ветка препроцессора — #else
51     Возвращает false
```

<a id="sym-466341"></a>

## UE::PixelStreaming2::FVideoProducerPIEViewport::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerPIEViewport.cpp, строка 55 · function

```
void UE::PixelStreaming2::FVideoProducerPIEViewport::OnPreTick(float DeltaTime)
```

AST · строки 55–71

```
57 Если (!ShouldCaptureViewport())
59   Завершает вызов без значения
62 Записывает в TargetViewport значение FSlateApplication::Get().GetGameViewport()
63 Если (TargetViewport.IsValid())
65   Записывает в TargetWindow значение FSlateApplication::Get().FindWidgetWindow(TargetViewport.Pin().ToSharedRef())
66   Если (TargetWindow.IsValid())
68     Вызывает CalculateCaptureRegion(TargetViewport.Pin().ToSharedRef(), TargetWindow.Pin().ToSharedRef())
```

<a id="sym-466342"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerRenderTarget.cpp, строка 13 · function

```
TSharedPtr<FVideoProducerRenderTarget> UE::PixelStreaming2::FVideoProducerRenderTarget::Create(UTextureRenderTarget2D * Target)
```

AST · строки 13–16

```
15 Возвращает TSharedPtr<FVideoProducerRenderTarget>(new FVideoProducerRenderTarget(Target))
```

<a id="sym-466343"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::~FVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerRenderTarget.cpp, строка 18 · function

```
UE::PixelStreaming2::FVideoProducerRenderTarget::~FVideoProducerRenderTarget()
```

Передаёт управление FCoreDelegates::OnEndFrameRT.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FCoreDelegates::OnEndFrameRT.Remove(DelegateHandle)
```

<a id="sym-466344"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::FVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerRenderTarget.cpp, строка 23 · function

```
UE::PixelStreaming2::FVideoProducerRenderTarget::FVideoProducerRenderTarget(UTextureRenderTarget2D * InTarget)
```

AST · строки 23–27

```
24 Инициализирует — : Target(InTarget) , DelegateHandle(FCoreDelegates::OnEndFrameRT.AddRaw(this, &FVideoProducerRenderTarget::OnEndFrameRenderThread))
26 Пустое тело функции.
```

<a id="sym-466345"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::OnEndFrameRenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerRenderTarget.cpp, строка 29 · function

```
void UE::PixelStreaming2::FVideoProducerRenderTarget::OnEndFrameRenderThread()
```

AST · строки 29–49

```
31 Если (!Target)
33   Завершает вызов без значения
36 Объявляет — FTextureResource* Resource = Target->GetResource();
37 Если (!Resource)
39   Завершает вызов без значения
42 Объявляет — FTextureRHIRef Texture = Resource->GetTexture2DRHI();
43 Если (!Texture)
45   Завершает вызов без значения
48 Вызывает PushFrame(FPixelCaptureInputFrameRHI(Texture))
```

<a id="sym-466346"></a>

## UE::PixelStreaming2::FVideoProducerRenderTarget::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerRenderTarget.cpp, строка 51 · function

```
FString UE::PixelStreaming2::FVideoProducerRenderTarget::ToString()
```

AST · строки 51–59

```
53 Если (Target)
55   Объявляет — FString TargetName = Target->GetName();
56   Возвращает VideoProducerIdentifiers::FVideoProducerRenderTarget + FString::Printf(TEXT(" (%s)"), *TargetName)
58 Возвращает VideoProducerIdentifiers::FVideoProducerRenderTarget
```

<a id="sym-466347"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerViewportBase.cpp, строка 20 · function

```
EVideoProducerCapabilities UE::PixelStreaming2::FVideoProducerViewportBase::GetCapabilities()
```

AST · строки 20–32

```
22 Ветка препроцессора — #if PLATFORM_APPLE
28   Возвращает EVideoProducerCapabilities::Default
29   Ветка препроцессора — #else
30     Возвращает EVideoProducerCapabilities::ProducesPreprocessedFrames
```

<a id="sym-466348"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerViewportBase.cpp, строка 34 · function

```
bool UE::PixelStreaming2::FVideoProducerViewportBase::ShouldCaptureViewport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-466349"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::CalculateCaptureRegion

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerViewportBase.cpp, строка 39 · function

```
void UE::PixelStreaming2::FVideoProducerViewportBase::CalculateCaptureRegion(TSharedRef<SViewport> Viewport,TSharedRef<SWindow> Window)
```

AST · строки 39–67

```
41 Вызывает check(IsInGameThread())
43 Объявляет — FScopeLock CSLock(&CaptureRectCS);
45 Записывает в CaptureRect значение FIntRect(0, 0, 0, 0)
47 Объявляет — FGeometry InnerWindowGeometry = Window->GetWindowGeometryInWindow();
50 Объявляет — FArrangedChildren JustWindow(EVisibility::Visible);
51 Вызывает JustWindow.AddWidget(FArrangedWidget(Window, InnerWindowGeometry))
53 Объявляет — FWidgetPath WidgetPath(Window, JustWindow);
54 Если (WidgetPath.ExtendPathTo(FWidgetMatcher(Viewport), EVisibility::Visible))
56   Объявляет — FArrangedWidget ArrangedWidget = WidgetPath.FindArrangedWidget(Viewport).Get(FArrangedWidget::GetNullWidget());
58   Объявляет — FVector2D Position = ArrangedWidget.Geometry.GetAbsolutePosition();
59   Объявляет — FVector2D Size = ArrangedWidget.Geometry.GetAbsoluteSize();
61   Записывает в CaptureRect значение FIntRect( Position.X, Position.Y, Position.X + Size.X, Position.Y + Size.Y)
```

<a id="sym-466350"></a>

## UE::PixelStreaming2::FVideoProducerViewportBase::OnBackBufferReadyToPresent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoProducerViewportBase.cpp, строка 69 · function

```
void UE::PixelStreaming2::FVideoProducerViewportBase::OnBackBufferReadyToPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

AST · строки 69–153

```
71 Если (!ShouldCaptureViewport())
73   Завершает вызов без значения
76 Если (!TargetWindow.IsValid() || !TargetWindow.HasSameObject(&Window))
78   Завершает вызов без значения
81 Объявляет — FScopeLock CSLock(&CaptureRectCS);
83 Если (CaptureRect.IsEmpty())
85   Завершает вызов без значения
88 Объявляет — FRHITexture* BackBuffer = ViewportProvider.GetBackBufferResource();
91 Объявляет — FIntPoint VirtualPos{ FMath::Min(FMath::Max(CaptureRect.Min.X, 0), BackBuffer->GetDesc().Extent.X), FMath::Min(FMath::Max(CaptureRect.Min.Y, 0), BackBuffer->GetDesc().Extent.Y) };
95 Объявляет — FIntPoint VirtualSize{ FMath::Min(CaptureRect.Width(), FMath::Max((BackBuffer->GetDesc().Extent.X - VirtualPos.X), 0)), FMath::Min(CaptureRect.Height(), FMath::Max((BackBuffer->GetDesc().Extent.Y - VirtualPos.Y), 0)) };
100 Если (VirtualSize.X == 0 || VirtualSize.Y == 0)
102   Завершает вызов без значения
105 Объявляет — TRefCountPtr<IPooledRenderTarget> OutTexture;
107 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
108 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(BackBuffer, TEXT("VideoProducerViewportBaseInput")));
110 Объявляет — FRDGTextureRef CroppedTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(VirtualSize, EPixelFormat::PF_B8G8R8A8, FClearValueBinding::None, GetTexCreateFlags()), TEXT("VideoProducerViewportBaseCropped"));
114 Объявляет — FScreenPassTextureViewport InputViewport(InputTexture, FIntRect(VirtualPos, VirtualPos + VirtualSize));
115 Объявляет — FScreenPassTextureViewport OutputViewport(CroppedTexture, FIntRect(FIntPoint(0, 0), VirtualSize));
118 Объявляет — const FIntRect ViewRect(VirtualPos, VirtualPos + VirtualSize);
121 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)).SetTime(FGameTime()));
122 Объявляет — FSceneViewInitOptions ViewInitOptions;
123 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
124 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
125 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
126 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
127 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
129 Вызывает GetRendererModule().CreateAndInitSingleView(GraphBuilder.RHICmdList, &ViewFamily, &ViewInitOptions)
130 Объявляет — const FSceneView &View = *ViewFamily.Views[0];
132 Объявляет — int32 ConversionOperation = 0;
133 Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
134 Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(ConversionOperation)
136 Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
137 Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters *PixelShaderParameters = GraphBuilder.AllocParameters<FModifyAlphaSwizzleRgbaPS::FParameters>();
138 Записывает в PixelShaderParameters->InputTexture значение InputTexture
139 Записывает в PixelShaderParameters->InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
140 Записывает в PixelShaderParameters->RenderTargets[0] значение FRenderTargetBinding{CroppedTexture, ERenderTargetLoadAction::ELoad}
142 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
144 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("VideoProducerViewportBaseCropped"), View, OutputViewport, InputViewport, VertexShader, PixelShader, PixelShaderParameters)
147 Вызывает GraphBuilder.QueueTextureExtraction(CroppedTexture, &OutTexture)
149 Вызывает GraphBuilder.Execute()
152 Вызывает PushFrame(FPixelCaptureInputFrameRHI(OutTexture->GetRHI()))
```

<a id="sym-466351"></a>

## UE::PixelStreaming2::FVideoSink::~FVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 15 · function

```
UE::PixelStreaming2::FVideoSink::~FVideoSink()
```

AST · строки 15–27

```
17 Объявляет — FScopeLock Lock(&VideoConsumersCS);
18 Цикл — for (auto Iter = VideoConsumers.CreateIterator(); Iter; ++Iter)
20   Объявляет — TWeakPtrVariant<IPixelStreaming2VideoConsumer> VideoConsumer = *Iter;
21   Вызывает Iter.RemoveCurrent()
22   Если (TStrongPtrVariant<IPixelStreaming2VideoConsumer> PinnedVideoConsumer = VideoConsumer.Pin(); PinnedVideoConsumer.IsValid())
24     Вызывает PinnedVideoConsumer.Get()->OnVideoConsumerRemoved()
```

<a id="sym-466352"></a>

## UE::PixelStreaming2::FVideoSink::AddVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 29 · function

```
void UE::PixelStreaming2::FVideoSink::AddVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

AST · строки 29–41

```
31 Объявляет — FScopeLock Lock(&VideoConsumersCS);
33 Если (!VideoConsumers.Contains(VideoConsumer))
35   Вызывает VideoConsumers.Add(VideoConsumer)
36   Если (TStrongPtrVariant<IPixelStreaming2VideoConsumer> PinnedVideoConsumer = VideoConsumer.Pin(); PinnedVideoConsumer.IsValid())
38     Вызывает PinnedVideoConsumer.Get()->OnVideoConsumerAdded()
```

<a id="sym-466353"></a>

## UE::PixelStreaming2::FVideoSink::RemoveVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 43 · function

```
void UE::PixelStreaming2::FVideoSink::RemoveVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

AST · строки 43–55

```
45 Объявляет — FScopeLock Lock(&VideoConsumersCS);
46 Если (VideoConsumers.Contains(VideoConsumer))
48   Вызывает VideoConsumers.Remove(VideoConsumer)
50   Если (TStrongPtrVariant<IPixelStreaming2VideoConsumer> PinnedVideoConsumer = VideoConsumer.Pin(); PinnedVideoConsumer.IsValid())
52     Вызывает PinnedVideoConsumer.Get()->OnVideoConsumerRemoved()
```

<a id="sym-466354"></a>

## UE::PixelStreaming2::FVideoSink::HasVideoConsumers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 57 · function

```
bool UE::PixelStreaming2::FVideoSink::HasVideoConsumers()
```

AST · строки 57–60

```
59 Возвращает VideoConsumers.Num() > 0
```

<a id="sym-466355"></a>

## UE::PixelStreaming2::FVideoSink::OnVideoData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 62 · function

```
void UE::PixelStreaming2::FVideoSink::OnVideoData(FTextureRHIRef Frame)
```

AST · строки 62–80

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("FVideoSink::OnData", PixelStreaming2Channel)
66 Если (!HasVideoConsumers() || bIsMuted || IsEngineExitRequested())
68   Завершает вызов без значения
72 Объявляет — FScopeLock Lock(&VideoConsumersCS);
73 Перебор — for (TWeakPtrVariant<IPixelStreaming2VideoConsumer> VideoConsumer : VideoConsumers)
75   Если (TStrongPtrVariant<IPixelStreaming2VideoConsumer> PinnedVideoConsumer = VideoConsumer.Pin(); PinnedVideoConsumer.IsValid())
77     Вызывает PinnedVideoConsumer.Get()->ConsumeFrame(Frame)
```

<a id="sym-466356"></a>

## UE::PixelStreaming2::FVideoSink::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSink.cpp, строка 82 · function

```
void UE::PixelStreaming2::FVideoSink::SetMuted(bool bInIsMuted)
```

Выполняет присваивание bIsMuted из bInIsMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bIsMuted значение bInIsMuted
```

<a id="sym-466357"></a>

## UE::PixelStreaming2::FVideoSource::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSource.cpp, строка 7 · function

```
void UE::PixelStreaming2::FVideoSource::PushFrame()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-466358"></a>

## UE::PixelStreaming2::FVideoSource::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSource.cpp, строка 11 · function

```
void UE::PixelStreaming2::FVideoSource::ForceKeyFrame()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-466359"></a>

## UE::PixelStreaming2::FVideoSource::SetMuted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSource.cpp, строка 15 · function

```
void UE::PixelStreaming2::FVideoSource::SetMuted(bool bInIsMuted)
```

Выполняет присваивание bIsMuted из bInIsMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bIsMuted значение bInIsMuted
```

<a id="sym-466360"></a>

## UE::PixelStreaming2::FFrameRunnable::FFrameRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 19 · function

```
UE::PixelStreaming2::FFrameRunnable::FFrameRunnable(TWeakPtr<FVideoSourceGroup> VideoSourceGroup,bool bEnabled)
```

AST · строки 19–23

```
20 Инициализирует — : bEnabled(bEnabled) , OuterVideoSourceGroup(VideoSourceGroup)
22 Пустое тело функции.
```

<a id="sym-466361"></a>

## UE::PixelStreaming2::FFrameRunnable::~FFrameRunnable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 25 · prototype

```
UE::PixelStreaming2::FFrameRunnable::~FFrameRunnable()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466362"></a>

## UE::PixelStreaming2::FFrameRunnable::SetEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 27 · function

```
void UE::PixelStreaming2::FFrameRunnable::SetEnabled(bool bInEnabled)
```

AST · строки 27–36

```
29 Записывает в bEnabled значение bInEnabled
31 Если (bEnabled)
34   Вызывает FrameEvent->Trigger()
```

<a id="sym-466363"></a>

## UE::PixelStreaming2::FFrameRunnable::Init

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 38 · function

```
bool UE::PixelStreaming2::FFrameRunnable::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-466364"></a>

## UE::PixelStreaming2::FFrameRunnable::Run

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 43 · function

```
uint32 UE::PixelStreaming2::FFrameRunnable::Run()
```

AST · строки 43–92

```
45 Записывает в bIsRunning значение true
47 Цикл с условием — while (bIsRunning)
49   Если (!bEnabled)
52     Вызывает FrameEvent->Wait()
56   Если (TSharedPtr<FVideoSourceGroup> VideoSourceGroup = OuterVideoSourceGroup.Pin(); bIsRunning && VideoSourceGroup)
58     Объявляет — const double TimeSinceLastSubmitMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - LastSubmitCycles);
61     Объявляет — const double PrecisionFactor = 0.1;
62     Объявляет — const double WaitFactor = UPixelStreaming2PluginSettings::CVarDecoupleWaitFactor.GetValueOnAnyThread();
65     Объявляет — const double TargetSubmitMs = 1000.0 / VideoSourceGroup->GetFPS();
66     Объявляет — const double TargetSubmitMsWithPadding = TargetSubmitMs * WaitFactor;
67     Объявляет — const double MinSubmitMs = TargetSubmitMs * (1.f / WaitFactor);
68     Объявляет — const double CloseEnoughMs = TargetSubmitMs * PrecisionFactor;
69     Объявляет — const bool bFrameOverdue = TimeSinceLastSubmitMs >= TargetSubmitMsWithPadding;
72     Если (!bFrameOverdue)
75       Объявляет — double WaitTimeRemainingMs = TargetSubmitMsWithPadding - TimeSinceLastSubmitMs;
76       Если (WaitTimeRemainingMs > CloseEnoughMs)
78         Объявляет — bool bGotNewFrame = FrameEvent->Wait(WaitTimeRemainingMs);
79         Если (!bGotNewFrame)
81           Вызывает UE_LOGF(LogPixelStreaming2, VeryVerbose, "Old frame submitted")
87     Вызывает PushFrame(VideoSourceGroup)
91 Возвращает 0
```

<a id="sym-466365"></a>

## UE::PixelStreaming2::FFrameRunnable::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 94 · function

```
void UE::PixelStreaming2::FFrameRunnable::Stop()
```

AST · строки 94–99

```
96 Записывает в bIsRunning значение false
98 Вызывает FrameEvent->Trigger()
```

<a id="sym-466366"></a>

## UE::PixelStreaming2::FFrameRunnable::Exit

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 101 · function

```
void UE::PixelStreaming2::FFrameRunnable::Exit()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Stop()
```

<a id="sym-466367"></a>

## UE::PixelStreaming2::FFrameRunnable::GetSingleThreadInterface

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 106 · function

```
FSingleThreadRunnable * UE::PixelStreaming2::FFrameRunnable::GetSingleThreadInterface()
```

AST · строки 106–110

```
108 Записывает в bIsRunning значение true
109 Возвращает this
```

<a id="sym-466368"></a>

## UE::PixelStreaming2::FFrameRunnable::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 116 · function

```
void UE::PixelStreaming2::FFrameRunnable::Tick()
```

AST · строки 116–128

```
118 Если (TSharedPtr<FVideoSourceGroup> VideoSourceGroup = OuterVideoSourceGroup.Pin())
120   Объявляет — const uint64 NowCycles = FPlatformTime::Cycles64();
121   Объявляет — const double DeltaMs = FPlatformTime::ToMilliseconds64(NowCycles - LastSubmitCycles);
122   Объявляет — const double TargetSubmitMs = 1000.0 / VideoSourceGroup->GetFPS();
123   Если (DeltaMs >= TargetSubmitMs)
125     Вызывает PushFrame(VideoSourceGroup)
```

<a id="sym-466369"></a>

## UE::PixelStreaming2::FFrameRunnable::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 130 · function

```
void UE::PixelStreaming2::FFrameRunnable::PushFrame(TSharedPtr<FVideoSourceGroup> VideoSourceGroup)
```

AST · строки 130–134

```
132 Вызывает VideoSourceGroup->PushFrame()
133 Записывает в LastSubmitCycles значение FPlatformTime::Cycles64()
```

<a id="sym-466370"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 145 · function

```
TSharedPtr<FVideoSourceGroup> UE::PixelStreaming2::FVideoSourceGroup::Create(TSharedPtr<FVideoCapturer> InVideoCapturer)
```

AST · строки 145–158

```
147 Объявляет — TSharedPtr<FVideoSourceGroup> VideoSourceGroup = TSharedPtr<FVideoSourceGroup>(new FVideoSourceGroup());
149 Записывает в VideoSourceGroup->FrameDelegateHandle значение InVideoCapturer->OnFrameCaptured.AddSP(VideoSourceGroup.ToSharedRef(), &FVideoSourceGroup::OnFrameCaptured)
151 Если (UPixelStreaming2PluginSettings::FDelegates* Delegates = UPixelStreaming2PluginSettings::Delegates())
153   Записывает в VideoSourceGroup->FpsDelegateHandle значение Delegates->OnWebRTCFpsChanged.AddSP(VideoSourceGroup.ToSharedRef(), &FVideoSourceGroup::OnWebRtcFpsChanged)
154   Записывает в VideoSourceGroup->DecoupleDelegateHandle значение Delegates->OnDecoupleFramerateChanged.AddSP(VideoSourceGroup.ToSharedRef(), &FVideoSourceGroup::OnDecoupleFramerateChanged)
157 Возвращает VideoSourceGroup
```

<a id="sym-466371"></a>

## UE::PixelStreaming2::FVideoSourceGroup::FVideoSourceGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 160 · function

```
UE::PixelStreaming2::FVideoSourceGroup::FVideoSourceGroup()
```

AST · строки 160–164

```
161 Инициализирует — : bDecoupleFramerate(UPixelStreaming2PluginSettings::CVarDecoupleFramerate.GetValueOnAnyThread()) , FramesPerSecond(UPixelStreaming2PluginSettings::CVarWebRTCFps.GetValueOnAnyThread())
163 Пустое тело функции.
```

<a id="sym-466372"></a>

## UE::PixelStreaming2::FVideoSourceGroup::~FVideoSourceGroup

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 166 · function

```
UE::PixelStreaming2::FVideoSourceGroup::~FVideoSourceGroup()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Stop()
```

<a id="sym-466373"></a>

## UE::PixelStreaming2::FVideoSourceGroup::SetFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 171 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::SetFPS(int32 InFramesPerSecond)
```

AST · строки 171–176

```
173 Записывает в bFPSOverride значение true
175 Записывает в FramesPerSecond значение InFramesPerSecond
```

<a id="sym-466374"></a>

## UE::PixelStreaming2::FVideoSourceGroup::GetFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 178 · function

```
int32 UE::PixelStreaming2::FVideoSourceGroup::GetFPS()
```

AST · строки 178–181

```
180 Возвращает FramesPerSecond
```

<a id="sym-466375"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnWebRtcFpsChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 183 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::OnWebRtcFpsChanged(IConsoleVariable * Var)
```

AST · строки 183–192

```
186 Если (bFPSOverride)
188   Завершает вызов без значения
191 Записывает в FramesPerSecond значение Var->GetInt()
```

<a id="sym-466376"></a>

## UE::PixelStreaming2::FVideoSourceGroup::SetDecoupleFramerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 194 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::SetDecoupleFramerate(bool bDecouple)
```

AST · строки 194–204

```
196 Записывает в bDecoupleOverride значение true
198 Записывает в bDecoupleFramerate значение bDecouple
200 Если (FrameRunnable)
202   Вызывает FrameRunnable->SetEnabled(bDecoupleFramerate)
```

<a id="sym-466377"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnDecoupleFramerateChanged

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 206 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::OnDecoupleFramerateChanged(IConsoleVariable * Var)
```

AST · строки 206–220

```
209 Если (bDecoupleOverride)
211   Завершает вызов без значения
214 Записывает в bDecoupleFramerate значение Var->GetBool()
216 Если (FrameRunnable)
218   Вызывает FrameRunnable->SetEnabled(bDecoupleFramerate)
```

<a id="sym-466378"></a>

## UE::PixelStreaming2::FVideoSourceGroup::AddVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 222 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::AddVideoSource(TSharedPtr<FVideoSource> VideoSource)
```

AST · строки 222–228

```
225 Объявляет — FScopeLock Lock(&CriticalSection);
226 Вызывает VideoSources.Add(VideoSource)
```

<a id="sym-466379"></a>

## UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 230 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource(const FVideoSource * ToRemove)
```

AST · строки 230–238

```
233 Объявляет — FScopeLock Lock(&CriticalSection);
234 Вызывает VideoSources.RemoveAll([ToRemove](const TSharedPtr<FVideoSource>& Target) { return Target.Get() == ToRemove; })
```

<a id="sym-466380"></a>

## UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource::__anon791ae5cf0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 234 · function

```
UE::PixelStreaming2::FVideoSourceGroup::RemoveVideoSource::__anon791ae5cf0102(const TSharedPtr<FVideoSource>& Target)
```

Лямбда AST · строки 234–236

```
234 Захват лямбды — [ToRemove]
235 Возвращает Target.Get() == ToRemove
```

<a id="sym-466381"></a>

## UE::PixelStreaming2::FVideoSourceGroup::RemoveAllVideoSources

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 240 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::RemoveAllVideoSources()
```

AST · строки 240–246

```
243 Объявляет — FScopeLock Lock(&CriticalSection);
244 Вызывает VideoSources.Empty()
```

<a id="sym-466382"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Start

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 248 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::Start()
```

AST · строки 248–252

```
250 Записывает в bRunning значение true
251 Вызывает StartThread()
```

<a id="sym-466383"></a>

## UE::PixelStreaming2::FVideoSourceGroup::Stop

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 254 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::Stop()
```

AST · строки 254–258

```
256 Записывает в bRunning значение false
257 Вызывает StopThread()
```

<a id="sym-466384"></a>

## UE::PixelStreaming2::FVideoSourceGroup::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 260 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::PushFrame()
```

AST · строки 260–279

```
263 Если (IsEngineExitRequested())
265   Завершает вызов без значения
268 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("PixelStreaming2 Video Source Group Tick", PixelStreaming2Channel)
269 Объявляет — FScopeLock Lock(&CriticalSection);
272 Перебор — for (auto& VideoSource : VideoSources)
274   Если (VideoSource)
276     Вызывает VideoSource->PushFrame()
```

<a id="sym-466385"></a>

## UE::PixelStreaming2::FVideoSourceGroup::OnFrameCaptured

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 281 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::OnFrameCaptured()
```

AST · строки 281–288

```
283 Если (!bDecoupleFramerate)
286   Вызывает PushFrame()
```

<a id="sym-466386"></a>

## UE::PixelStreaming2::FVideoSourceGroup::StartThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 290 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::StartThread()
```

AST · строки 290–302

```
292 Объявляет — FScopeLock Lock(&RunnableCriticalSection);
293 Если (!FrameRunnable)
295   Записывает в FrameRunnable значение MakeShared<FFrameRunnable>(AsWeak(), bDecoupleFramerate)
298 Если (!FrameThread)
300   Записывает в FrameThread значение TSharedPtr<FRunnableThread>(FRunnableThread::Create(FrameRunnable.Get(), TEXT("FVideoSourceGroup Thread"), 0, TPri_TimeCritical))
```

<a id="sym-466387"></a>

## UE::PixelStreaming2::FVideoSourceGroup::StopThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 304 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::StopThread()
```

AST · строки 304–323

```
306 Объявляет — FScopeLock Lock(&RunnableCriticalSection);
307 Если (FrameRunnable)
309   Вызывает FrameRunnable->Stop()
312 Если (FrameThread)
314   Вызывает FrameThread->Kill(true)
315   Вызывает FrameThread.Reset()
319 Если (FrameRunnable)
321   Вызывает FrameRunnable.Reset()
```

<a id="sym-466388"></a>

## UE::PixelStreaming2::FVideoSourceGroup::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Private/VideoSourceGroup.cpp, строка 325 · function

```
void UE::PixelStreaming2::FVideoSourceGroup::ForceKeyFrame()
```

AST · строки 325–342

```
327 Объявляет — TArray<TSharedPtr<FVideoSource>> VideoSourcesCopy;
331 Объявляет — FScopeLock Lock(&CriticalSection);
332 Записывает в VideoSourcesCopy значение VideoSources
335 Перебор — for (auto& VideoSource : VideoSourcesCopy)
337   Если (VideoSource)
339     Вызывает VideoSource->ForceKeyFrame()
```

<a id="sym-466389"></a>

## IPixelStreaming2Module::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 28 · function

```
IPixelStreaming2Module & IPixelStreaming2Module::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked<IPixelStreaming2Module>("PixelStreaming2")
```

<a id="sym-466390"></a>

## IPixelStreaming2Module::IsAvailable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 38 · function

```
bool IPixelStreaming2Module::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreaming2")
```

<a id="sym-466391"></a>

## IPixelStreaming2Module::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 46 · prototype

```
IPixelStreaming2Module::DECLARE_EVENT_OneParam(IPixelStreaming2Module,FReadyEvent,IPixelStreaming2Module &)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2Module,FReadyEvent,IPixelStreaming2Module &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-466392"></a>

## IPixelStreaming2Module::OnReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 52 · prototype

```
FReadyEvent & IPixelStreaming2Module::OnReady()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466393"></a>

## IPixelStreaming2Module::IsReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 58 · prototype

```
bool IPixelStreaming2Module::IsReady()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466394"></a>

## IPixelStreaming2Module::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 64 · prototype

```
bool IPixelStreaming2Module::StartStreaming()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466395"></a>

## IPixelStreaming2Module::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 69 · prototype

```
void IPixelStreaming2Module::StopStreaming()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466396"></a>

## IPixelStreaming2Module::CreateStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 76 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> IPixelStreaming2Module::CreateStreamer(const FString & StreamerId,TOptional<FString> Type=TOptional<FString> ())
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466397"></a>

## IPixelStreaming2Module::CreateVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 83 · prototype

```
TSharedPtr<IPixelStreaming2VideoProducer> IPixelStreaming2Module::CreateVideoProducer()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466398"></a>

## IPixelStreaming2Module::CreateAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 91 · prototype

```
TSharedPtr<IPixelStreaming2AudioProducer> IPixelStreaming2Module::CreateAudioProducer()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466399"></a>

## IPixelStreaming2Module::GetStreamerIds

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 97 · prototype

```
TArray<FString> IPixelStreaming2Module::GetStreamerIds()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466400"></a>

## IPixelStreaming2Module::FindStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 104 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> IPixelStreaming2Module::FindStreamer(const FString & StreamerId)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466401"></a>

## IPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 111 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> IPixelStreaming2Module::DeleteStreamer(const FString & StreamerId)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466402"></a>

## IPixelStreaming2Module::DeleteStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 117 · prototype

```
void IPixelStreaming2Module::DeleteStreamer(TSharedPtr<IPixelStreaming2Streamer> ToBeDeleted)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466403"></a>

## IPixelStreaming2Module::GetDefaultStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 123 · prototype

```
FString IPixelStreaming2Module::GetDefaultStreamerID()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466404"></a>

## IPixelStreaming2Module::GetDefaultConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 129 · prototype

```
FString IPixelStreaming2Module::GetDefaultConnectionURL()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466405"></a>

## IPixelStreaming2Module::GetDefaultSignallingURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 136 · function

```
FString IPixelStreaming2Module::GetDefaultSignallingURL()
```

Возвращает результат GetDefaultConnectionURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает GetDefaultConnectionURL()
```

<a id="sym-466406"></a>

## IPixelStreaming2Module::ForEachStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/IPixelStreaming2Module.h, строка 143 · prototype

```
void IPixelStreaming2Module::ForEachStreamer(const TFunction<void (TSharedPtr<IPixelStreaming2Streamer>)> & Func)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466407"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 24 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FConnectedToSignallingServer,FString,StreamerId)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FConnectedToSignallingServer,FString,StreamerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-466408"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 31 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FConnectedToSignallingServerNative,FString)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Delegate type for when a connection to the signalling server was made.
```

<a id="sym-466409"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 37 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FDisconnectedFromSignallingServer,FString,StreamerId)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FDisconnectedFromSignallingServer,FString,StreamerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-466410"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 44 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FDisconnectedFromSignallingServerNative,FString)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Delegate type for when a connection to the signalling server was lost.
```

<a id="sym-466411"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 50 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FNewConnection,FString,StreamerId,FString,PlayerId)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FNewConnection,FString,StreamerId,FString,PlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-466412"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 57 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FNewConnectionNative,FString,FString)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Delegate type for when a new connection has been made to the session.
```

<a id="sym-466413"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 63 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FClosedConnection,FString,StreamerId,FString,PlayerId)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FClosedConnection,FString,StreamerId,FString,PlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-466414"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 70 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FClosedConnectionNative,FString,FString)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Delegate type for when a connection to a player was lost.
```

<a id="sym-466415"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 76 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAllConnectionsClosed,FString,StreamerId)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FAllConnectionsClosed,FString,StreamerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-466416"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 83 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAllConnectionsClosedNative,FString)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Delegate type for when all connections have closed and nobody is viewing or interacting with the app. This is an opportunity to reset the app.
```

<a id="sym-466417"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 89 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FDataTrackOpen,FString,StreamerId,FString,PlayerId)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataTrackOpen,FString,StreamerId,FString,PlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-466418"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 96 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FDataTrackOpenNative,FString,FString)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Delegate type for when a new data track has been opened.
```

<a id="sym-466419"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 102 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FDataTrackClosed,FString,StreamerId,FString,PlayerId)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataTrackClosed,FString,StreamerId,FString,PlayerId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-466420"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 109 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FDataTrackClosedNative,FString,FString)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Delegate type for when an existing data track has been closed.
```

<a id="sym-466421"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 115 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FVideoTrackOpenNative,FString,FString,bool)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate type for when a new video track has been opened.
```

<a id="sym-466422"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 121 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FVideoTrackClosedNative,FString,FString,bool)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate type for when an existing video track has been closed.
```

<a id="sym-466423"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 127 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FAudioTrackOpenNative,FString,FString,bool)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate type for when a new audio track has been opened.
```

<a id="sym-466424"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 133 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FAudioTrackClosedNative,FString,FString,bool)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate type for when an existing audio track has been closed.
```

<a id="sym-466425"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 139 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FStatsChanged,FString,PlayerId,FName,StatName,float,StatValue)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FStatsChanged,FString,PlayerId,FName,StatName,float,StatValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-466426"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 146 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FStatChangedNative,FString,FName,float)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate type for when a pixel streaming stat has changed.
```

<a id="sym-466427"></a>

## UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 152 · prototype

```
UPixelStreaming2Delegates::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FFallbackToSoftwareEncoding)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FFallbackToSoftwareEncoding). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-466428"></a>

## UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 159 · prototype

```
UPixelStreaming2Delegates::DECLARE_TS_MULTICAST_DELEGATE(FFallbackToSoftwareEncodingNative)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Delegate type for when the GPU ran out of available hardware encoders and fell back to software encoders.
```

<a id="sym-466429"></a>

## UPixelStreaming2Delegates::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 168 · prototype

```
UE_API UPixelStreaming2Delegates * UPixelStreaming2Delegates::Get()
```

[Разбор связанной реализации](symbols-0467.md#sym-466194)

Комментарий исходника

```
@param Get the UPixelStreaming2Delegates singleton.
@return UPixelStreaming2Delegates pointer.
```

<a id="sym-466430"></a>

## UPixelStreaming2Delegates::~UPixelStreaming2Delegates

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Delegates.h, строка 170 · prototype

```
UE_API UPixelStreaming2Delegates::~UPixelStreaming2Delegates()
```

[Разбор связанной реализации](symbols-0467.md#sym-466195)

<a id="sym-466431"></a>

## UE::PixelStreaming2::ExtendJsonWithField

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Utils.h, строка 17 · prototype

```
void UE::PixelStreaming2::ExtendJsonWithField(const FString & Descriptor,FString FieldName,FString StringValue,FString & OutNewDescriptor,bool & OutSuccess)
```

[Разбор связанной реализации](symbols-0467.md#sym-466254)

Комментарий исходника

```
Extends an existing JSON string with a new name: value property.
@param Descriptor The JSON string.
@param FieldName The field name to add the json string.
@param StringValue The value to set in the new field.
@param OutNewDescriptor The new JSON string.
@param OutSuccess True if we were able to extend the JSON string.
```

<a id="sym-466432"></a>

## UE::PixelStreaming2::ExtractJsonFromDescriptor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2Utils.h, строка 26 · prototype

```
void UE::PixelStreaming2::ExtractJsonFromDescriptor(FString Descriptor,FString FieldName,FString & OutStringValue,bool & OutSuccess)
```

[Разбор связанной реализации](symbols-0467.md#sym-466255)

Комментарий исходника

```
Extract a field's value from a JSON string.
@param Descriptor The JSON string.
@param FieldName The field name to extract a value from.
@param OutStringValue The value from the extracted field.
@param OutSuccess True if we were able to extract the value.
```

<a id="sym-466433"></a>

## UE::PixelStreaming2::CreateVideoProducerBackBuffer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2VideoProducers.h, строка 13 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerBackBuffer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466256)

<a id="sym-466434"></a>

## UE::PixelStreaming2::CreateVideoProducerRenderTarget

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2VideoProducers.h, строка 14 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerRenderTarget(UTextureRenderTarget2D * Target)
```

[Разбор связанной реализации](symbols-0467.md#sym-466257)

<a id="sym-466435"></a>

## UE::PixelStreaming2::CreateVideoProducerPIEViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2/Public/PixelStreaming2VideoProducers.h, строка 15 · prototype

```
UE_API TSharedPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::CreateVideoProducerPIEViewport()
```

[Разбор связанной реализации](symbols-0467.md#sym-466258)

<a id="sym-466436"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2Core)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466437"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2Core,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466438"></a>

## UE::PixelStreaming2::FPixelStreaming2CoreModule::~FPixelStreaming2CoreModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/PixelStreaming2CoreModule.cpp, строка 11 · prototype

```
UE::PixelStreaming2::FPixelStreaming2CoreModule::~FPixelStreaming2CoreModule()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466439"></a>

## UE::PixelStreaming2::FDummyStreamer::FDummyStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 15 · prototype

```
UE::PixelStreaming2::FDummyStreamer::FDummyStreamer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466440"></a>

## UE::PixelStreaming2::FDummyStreamer::~FDummyStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 16 · prototype

```
UE::PixelStreaming2::FDummyStreamer::~FDummyStreamer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466441"></a>

## UE::PixelStreaming2::FDummyStreamer::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 18 · function

```
void UE::PixelStreaming2::FDummyStreamer::Initialize()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-466442"></a>

## UE::PixelStreaming2::FDummyStreamer::SetStreamFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 19 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetStreamFPS(int32 InFramesPerSecond)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-466443"></a>

## UE::PixelStreaming2::FDummyStreamer::GetStreamFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 20 · function

```
int32 UE::PixelStreaming2::FDummyStreamer::GetStreamFPS()
```

AST · строки 20–20

```
20 Возвращает 0
```

<a id="sym-466444"></a>

## UE::PixelStreaming2::FDummyStreamer::SetCoupleFramerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 21 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetCoupleFramerate(bool bCouple)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-466445"></a>

## UE::PixelStreaming2::FDummyStreamer::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 22 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> Input)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-466446"></a>

## UE::PixelStreaming2::FDummyStreamer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 23 · function

```
TWeakPtr<IPixelStreaming2VideoProducer> UE::PixelStreaming2::FDummyStreamer::GetVideoProducer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-466447"></a>

## UE::PixelStreaming2::FDummyStreamer::AddAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 24 · function

```
void UE::PixelStreaming2::FDummyStreamer::AddAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-466448"></a>

## UE::PixelStreaming2::FDummyStreamer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 25 · function

```
void UE::PixelStreaming2::FDummyStreamer::RemoveAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-466449"></a>

## UE::PixelStreaming2::FDummyStreamer::GetAudioProducers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 26 · function

```
TArray<TWeakPtr<IPixelStreaming2AudioProducer>> UE::PixelStreaming2::FDummyStreamer::GetAudioProducers()
```

AST · строки 26–26

```
26 Возвращает {}
```

<a id="sym-466450"></a>

## UE::PixelStreaming2::FDummyStreamer::SetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 27 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetConnectionURL(const FString & InSignallingServerURL)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-466451"></a>

## UE::PixelStreaming2::FDummyStreamer::GetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 28 · function

```
FString UE::PixelStreaming2::FDummyStreamer::GetConnectionURL()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FString()
```

<a id="sym-466452"></a>

## UE::PixelStreaming2::FDummyStreamer::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 29 · function

```
FString UE::PixelStreaming2::FDummyStreamer::GetId()
```

Возвращает результат TEXT с аргументами "DummyStreamer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("DummyStreamer")
```

<a id="sym-466453"></a>

## UE::PixelStreaming2::FDummyStreamer::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 30 · function

```
bool UE::PixelStreaming2::FDummyStreamer::IsConnected()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-466454"></a>

## UE::PixelStreaming2::FDummyStreamer::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 31 · function

```
void UE::PixelStreaming2::FDummyStreamer::StartStreaming()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-466455"></a>

## UE::PixelStreaming2::FDummyStreamer::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 32 · function

```
void UE::PixelStreaming2::FDummyStreamer::StopStreaming()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-466456"></a>

## UE::PixelStreaming2::FDummyStreamer::IsStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 33 · function

```
bool UE::PixelStreaming2::FDummyStreamer::IsStreaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-466457"></a>

## UE::PixelStreaming2::FDummyStreamer::OnPreConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 34 · function

```
FPreConnectionEvent & UE::PixelStreaming2::FDummyStreamer::OnPreConnection()
```

Границы Ctags · строки 34–34

```
34 Возвращает StreamingPreConnectionEvent
```

<a id="sym-466458"></a>

## UE::PixelStreaming2::FDummyStreamer::OnStreamingStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 35 · function

```
FStreamingStartedEvent & UE::PixelStreaming2::FDummyStreamer::OnStreamingStarted()
```

Границы Ctags · строки 35–35

```
35 Возвращает StreamingStartedEvent
```

<a id="sym-466459"></a>

## UE::PixelStreaming2::FDummyStreamer::OnStreamingStopped

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 36 · function

```
FStreamingStoppedEvent & UE::PixelStreaming2::FDummyStreamer::OnStreamingStopped()
```

Границы Ctags · строки 36–36

```
36 Возвращает StreamingStoppedEvent
```

<a id="sym-466460"></a>

## UE::PixelStreaming2::FDummyStreamer::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 37 · function

```
void UE::PixelStreaming2::FDummyStreamer::ForceKeyFrame()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-466461"></a>

## UE::PixelStreaming2::FDummyStreamer::FreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 38 · function

```
void UE::PixelStreaming2::FDummyStreamer::FreezeStream(UTexture2D * Texture)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-466462"></a>

## UE::PixelStreaming2::FDummyStreamer::UnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 39 · function

```
void UE::PixelStreaming2::FDummyStreamer::UnfreezeStream()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-466463"></a>

## UE::PixelStreaming2::FDummyStreamer::SendAllPlayersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 40 · function

```
void UE::PixelStreaming2::FDummyStreamer::SendAllPlayersMessage(FString MessageType,const FString & Descriptor)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-466464"></a>

## UE::PixelStreaming2::FDummyStreamer::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 41 · function

```
void UE::PixelStreaming2::FDummyStreamer::SendPlayerMessage(FString PlayerId,FString MessageType,const FString & Descriptor)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-466465"></a>

## UE::PixelStreaming2::FDummyStreamer::SendFileData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 42 · function

```
void UE::PixelStreaming2::FDummyStreamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-466466"></a>

## UE::PixelStreaming2::FDummyStreamer::KickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 43 · function

```
void UE::PixelStreaming2::FDummyStreamer::KickPlayer(FString PlayerId)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-466467"></a>

## UE::PixelStreaming2::FDummyStreamer::GetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 44 · function

```
TArray<FString> UE::PixelStreaming2::FDummyStreamer::GetConnectedPlayers()
```

AST · строки 44–44

```
44 Возвращает {}
```

<a id="sym-466468"></a>

## UE::PixelStreaming2::FDummyStreamer::GetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 45 · function

```
TWeakPtr<class IPixelStreaming2InputHandler> UE::PixelStreaming2::FDummyStreamer::GetInputHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–45

```
45 Возвращает nullptr
```

<a id="sym-466469"></a>

## UE::PixelStreaming2::FDummyStreamer::SetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 46 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetInputHandler(TSharedPtr<class IPixelStreaming2InputHandler> Handler)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-466470"></a>

## UE::PixelStreaming2::FDummyStreamer::GetPeerAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 47 · function

```
TWeakPtr<IPixelStreaming2AudioSink> UE::PixelStreaming2::FDummyStreamer::GetPeerAudioSink(FString PlayerId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-466471"></a>

## UE::PixelStreaming2::FDummyStreamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 48 · function

```
TWeakPtr<IPixelStreaming2AudioSink> UE::PixelStreaming2::FDummyStreamer::GetUnlistenedAudioSink()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-466472"></a>

## UE::PixelStreaming2::FDummyStreamer::GetPeerVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 49 · function

```
TWeakPtr<IPixelStreaming2VideoSink> UE::PixelStreaming2::FDummyStreamer::GetPeerVideoSink(FString PlayerId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-466473"></a>

## UE::PixelStreaming2::FDummyStreamer::GetUnwatchedVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 50 · function

```
TWeakPtr<IPixelStreaming2VideoSink> UE::PixelStreaming2::FDummyStreamer::GetUnwatchedVideoSink()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-466474"></a>

## UE::PixelStreaming2::FDummyStreamer::SetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 51 · function

```
void UE::PixelStreaming2::FDummyStreamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-466475"></a>

## UE::PixelStreaming2::FDummyStreamer::GetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 52 · function

```
bool UE::PixelStreaming2::FDummyStreamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-466476"></a>

## UE::PixelStreaming2::FDummyStreamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 53 · function

```
void UE::PixelStreaming2::FDummyStreamer::PlayerRequestsBitrate(FString PlayerId,int MinBitrate,int MaxBitrate)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-466477"></a>

## UE::PixelStreaming2::FDummyStreamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 54 · function

```
void UE::PixelStreaming2::FDummyStreamer::RefreshStreamBitrate()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-466478"></a>

## UE::PixelStreaming2::FDummyStreamerFactory::GetStreamType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 62 · function

```
FString UE::PixelStreaming2::FDummyStreamerFactory::GetStreamType()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FString()
```

<a id="sym-466479"></a>

## UE::PixelStreaming2::FDummyStreamerFactory::CreateNewStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 67 · function

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FDummyStreamerFactory::CreateNewStreamer(const FString & StreamerId)
```

AST · строки 67–70

```
69 Возвращает TSharedPtr<FDummyStreamer>(new FDummyStreamer())
```

<a id="sym-466480"></a>

## IPixelStreaming2StreamerFactory::IPixelStreaming2StreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 73 · function

```
IPixelStreaming2StreamerFactory::IPixelStreaming2StreamerFactory()
```

Передаёт управление IPixelStreaming2StreamerFactory::RegisterStreamerFactory с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает IPixelStreaming2StreamerFactory::RegisterStreamerFactory(this)
```

<a id="sym-466481"></a>

## IPixelStreaming2StreamerFactory::~IPixelStreaming2StreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 78 · function

```
IPixelStreaming2StreamerFactory::~IPixelStreaming2StreamerFactory()
```

Передаёт управление IPixelStreaming2StreamerFactory::UnregisterStreamerFactory с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает IPixelStreaming2StreamerFactory::UnregisterStreamerFactory(this)
```

<a id="sym-466482"></a>

## IPixelStreaming2StreamerFactory::RegisterStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 83 · function

```
void IPixelStreaming2StreamerFactory::RegisterStreamerFactory(IPixelStreaming2StreamerFactory * InFactory)
```

AST · строки 83–86

```
85 Вызывает IModularFeatures::Get().RegisterModularFeature(ModularFeatureName, InFactory)
```

<a id="sym-466483"></a>

## IPixelStreaming2StreamerFactory::UnregisterStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 88 · function

```
void IPixelStreaming2StreamerFactory::UnregisterStreamerFactory(IPixelStreaming2StreamerFactory * InFactory)
```

AST · строки 88–91

```
90 Вызывает IModularFeatures::Get().UnregisterModularFeature(ModularFeatureName, InFactory)
```

<a id="sym-466484"></a>

## IPixelStreaming2StreamerFactory::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 93 · function

```
IPixelStreaming2StreamerFactory * IPixelStreaming2StreamerFactory::Get(const FString & InType)
```

AST · строки 93–115

```
95 Если (InType == FString())
97   Возвращает nullptr
100 Вызывает IModularFeatures::Get().LockModularFeatureList()
101 Объявляет — TArray<IPixelStreaming2StreamerFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IPixelStreaming2StreamerFactory>(ModularFeatureName);
102 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
104 Перебор — for (IPixelStreaming2StreamerFactory* Factory : Factories)
106   Если (Factory && InType == Factory->GetStreamType())
108     Возвращает Factory
112 Вызывает UE_LOGFMT(LogPixelStreaming2Core, Warning, "No streamer factory implementation for {0} found. Streamers set to this type will not do anything.", *InType)
113 Объявляет — static UE::PixelStreaming2::FDummyStreamerFactory DummyFactory = UE::PixelStreaming2::FDummyStreamerFactory();
114 Возвращает &DummyFactory
```

<a id="sym-466485"></a>

## IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.cpp, строка 117 · function

```
TArray<FString> IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes()
```

AST · строки 117–131

```
119 Объявляет — TArray<FString> StreamProtocols;
121 Вызывает IModularFeatures::Get().LockModularFeatureList()
122 Объявляет — TArray<IPixelStreaming2StreamerFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IPixelStreaming2StreamerFactory>(ModularFeatureName);
123 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
125 Перебор — for (IPixelStreaming2StreamerFactory* Factory : Factories)
127   Вызывает StreamProtocols.AddUnique(Factory->GetStreamType())
130 Возвращает StreamProtocols
```

<a id="sym-466486"></a>

## UE::PixelStreaming2::FDummyStreamerFactory::GetStreamType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.h, строка 10 · prototype

```
FString UE::PixelStreaming2::FDummyStreamerFactory::GetStreamType()
```

[Разбор связанной реализации](symbols-0467.md#sym-466478)

<a id="sym-466487"></a>

## UE::PixelStreaming2::FDummyStreamerFactory::CreateNewStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Private/Streamer.h, строка 11 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> UE::PixelStreaming2::FDummyStreamerFactory::CreateNewStreamer(const FString & StreamerId)
```

[Разбор связанной реализации](symbols-0467.md#sym-466479)

<a id="sym-466488"></a>

## IPixelStreaming2AudioConsumer::ConsumeRawPCM

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioConsumer.h, строка 31 · prototype

```
void IPixelStreaming2AudioConsumer::ConsumeRawPCM(const int16_t * AudioData,int SampleRate,size_t NumChannels,size_t NumFrames)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466489"></a>

## IPixelStreaming2AudioConsumer::OnAudioConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioConsumer.h, строка 36 · prototype

```
void IPixelStreaming2AudioConsumer::OnAudioConsumerAdded()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466490"></a>

## IPixelStreaming2AudioConsumer::OnConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioConsumer.h, строка 39 · function

```
void IPixelStreaming2AudioConsumer::OnConsumerAdded()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-466491"></a>

## IPixelStreaming2AudioConsumer::OnAudioConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioConsumer.h, строка 44 · prototype

```
void IPixelStreaming2AudioConsumer::OnAudioConsumerRemoved()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466492"></a>

## IPixelStreaming2AudioConsumer::OnConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioConsumer.h, строка 47 · function

```
void IPixelStreaming2AudioConsumer::OnConsumerRemoved()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-466493"></a>

## IPixelStreaming2AudioProducer::PushAudio

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioProducer.h, строка 36 · function

```
void IPixelStreaming2AudioProducer::PushAudio(const float * InBuffer,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

Передаёт управление OnAudioPushed.Broadcast с аргументами InBuffer, NumSamples, NumChannels, SampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OnAudioPushed.Broadcast(InBuffer, NumSamples, NumChannels, SampleRate)
```

<a id="sym-466494"></a>

## IPixelStreaming2AudioProducer::DECLARE_EVENT_FourParams

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioProducer.h, строка 45 · prototype

```
IPixelStreaming2AudioProducer::DECLARE_EVENT_FourParams(IPixelStreaming2AudioProducer,FOnAudioPushed,const float *,int32,int32,int32)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2AudioProducer,FOnAudioPushed,const float *,int32,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-466495"></a>

## IPixelStreaming2AudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioSink.h, строка 31 · function

```
void IPixelStreaming2AudioSink::AddAudioConsumer(IPixelStreaming2AudioConsumer * AudioConsumer)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-466496"></a>

## IPixelStreaming2AudioSink::AddAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioSink.h, строка 33 · prototype

```
void IPixelStreaming2AudioSink::AddAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466497"></a>

## IPixelStreaming2AudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioSink.h, строка 40 · function

```
void IPixelStreaming2AudioSink::RemoveAudioConsumer(IPixelStreaming2AudioConsumer * AudioConsumer)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-466498"></a>

## IPixelStreaming2AudioSink::RemoveAudioConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2AudioSink.h, строка 42 · prototype

```
void IPixelStreaming2AudioSink::RemoveAudioConsumer(const TWeakPtrVariant<IPixelStreaming2AudioConsumer> & AudioConsumer)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466499"></a>

## IPixelStreaming2Streamer::~IPixelStreaming2Streamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 28 · prototype

```
IPixelStreaming2Streamer::~IPixelStreaming2Streamer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466500"></a>

## IPixelStreaming2Streamer::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 34 · prototype

```
void IPixelStreaming2Streamer::Initialize()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466501"></a>

## IPixelStreaming2Streamer::SetStreamFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 40 · prototype

```
void IPixelStreaming2Streamer::SetStreamFPS(int32 InFramesPerSecond)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466502"></a>

## IPixelStreaming2Streamer::GetStreamFPS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 46 · prototype

```
int32 IPixelStreaming2Streamer::GetStreamFPS()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466503"></a>

## IPixelStreaming2Streamer::SetCoupleFramerate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 54 · prototype

```
void IPixelStreaming2Streamer::SetCoupleFramerate(bool bCouple)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466504"></a>

## IPixelStreaming2Streamer::SetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 60 · prototype

```
void IPixelStreaming2Streamer::SetVideoProducer(TSharedPtr<IPixelStreaming2VideoProducer> Input)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466505"></a>

## IPixelStreaming2Streamer::GetVideoProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 66 · prototype

```
TWeakPtr<IPixelStreaming2VideoProducer> IPixelStreaming2Streamer::GetVideoProducer()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466506"></a>

## IPixelStreaming2Streamer::AddAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 72 · prototype

```
void IPixelStreaming2Streamer::AddAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466507"></a>

## IPixelStreaming2Streamer::RemoveAudioProducer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 78 · prototype

```
void IPixelStreaming2Streamer::RemoveAudioProducer(TSharedPtr<IPixelStreaming2AudioProducer> AudioProducer)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466508"></a>

## IPixelStreaming2Streamer::GetAudioProducers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 84 · prototype

```
TArray<TWeakPtr<IPixelStreaming2AudioProducer>> IPixelStreaming2Streamer::GetAudioProducers()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466509"></a>

## IPixelStreaming2Streamer::SetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 90 · prototype

```
void IPixelStreaming2Streamer::SetConnectionURL(const FString & InConnectionURL)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466510"></a>

## IPixelStreaming2Streamer::SetSignallingServerURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 97 · function

```
void IPixelStreaming2Streamer::SetSignallingServerURL(const FString & InSignallingServerURL)
```

Передаёт управление SetConnectionURL с аргументами InSignallingServerURL. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает SetConnectionURL(InSignallingServerURL)
```

<a id="sym-466511"></a>

## IPixelStreaming2Streamer::GetConnectionURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 103 · prototype

```
FString IPixelStreaming2Streamer::GetConnectionURL()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466512"></a>

## IPixelStreaming2Streamer::GetSignallingServerURL

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 110 · function

```
FString IPixelStreaming2Streamer::GetSignallingServerURL()
```

Возвращает результат GetConnectionURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает GetConnectionURL()
```

<a id="sym-466513"></a>

## IPixelStreaming2Streamer::GetId

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 116 · prototype

```
FString IPixelStreaming2Streamer::GetId()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466514"></a>

## IPixelStreaming2Streamer::IsConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 122 · prototype

```
bool IPixelStreaming2Streamer::IsConnected()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466515"></a>

## IPixelStreaming2Streamer::IsSignallingConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 129 · function

```
bool IPixelStreaming2Streamer::IsSignallingConnected()
```

Возвращает результат IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает IsConnected()
```

<a id="sym-466516"></a>

## IPixelStreaming2Streamer::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 134 · prototype

```
void IPixelStreaming2Streamer::StartStreaming()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466517"></a>

## IPixelStreaming2Streamer::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 139 · prototype

```
void IPixelStreaming2Streamer::StopStreaming()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466518"></a>

## IPixelStreaming2Streamer::IsStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 145 · prototype

```
bool IPixelStreaming2Streamer::IsStreaming() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466519"></a>

## IPixelStreaming2Streamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 150 · prototype

```
IPixelStreaming2Streamer::DECLARE_EVENT_OneParam(IPixelStreaming2Streamer,FPreConnectionEvent,IPixelStreaming2Streamer *)
```

Явное объявление · строки 150–150

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2Streamer,FPreConnectionEvent,IPixelStreaming2Streamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-466520"></a>

## IPixelStreaming2Streamer::OnPreConnection

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 156 · prototype

```
FPreConnectionEvent & IPixelStreaming2Streamer::OnPreConnection()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466521"></a>

## IPixelStreaming2Streamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 161 · prototype

```
IPixelStreaming2Streamer::DECLARE_EVENT_OneParam(IPixelStreaming2Streamer,FStreamingStartedEvent,IPixelStreaming2Streamer *)
```

Явное объявление · строки 161–161

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2Streamer,FStreamingStartedEvent,IPixelStreaming2Streamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-466522"></a>

## IPixelStreaming2Streamer::OnStreamingStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 167 · prototype

```
FStreamingStartedEvent & IPixelStreaming2Streamer::OnStreamingStarted()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466523"></a>

## IPixelStreaming2Streamer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 172 · prototype

```
IPixelStreaming2Streamer::DECLARE_EVENT_OneParam(IPixelStreaming2Streamer,FStreamingStoppedEvent,IPixelStreaming2Streamer *)
```

Явное объявление · строки 172–172

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2Streamer,FStreamingStoppedEvent,IPixelStreaming2Streamer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-466524"></a>

## IPixelStreaming2Streamer::OnStreamingStopped

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 178 · prototype

```
FStreamingStoppedEvent & IPixelStreaming2Streamer::OnStreamingStopped()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466525"></a>

## IPixelStreaming2Streamer::ForceKeyFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 183 · prototype

```
void IPixelStreaming2Streamer::ForceKeyFrame()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466526"></a>

## IPixelStreaming2Streamer::FreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 189 · prototype

```
void IPixelStreaming2Streamer::FreezeStream(UTexture2D * Texture)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466527"></a>

## IPixelStreaming2Streamer::UnfreezeStream

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 194 · prototype

```
void IPixelStreaming2Streamer::UnfreezeStream()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466528"></a>

## IPixelStreaming2Streamer::SendAllPlayersMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 201 · prototype

```
void IPixelStreaming2Streamer::SendAllPlayersMessage(FString MessageType,const FString & Descriptor)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466529"></a>

## IPixelStreaming2Streamer::SendPlayerMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 208 · prototype

```
void IPixelStreaming2Streamer::SendPlayerMessage(FString PlayerId,FString MessageType,const FString & Descriptor)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466530"></a>

## IPixelStreaming2Streamer::SendFileData

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 216 · prototype

```
void IPixelStreaming2Streamer::SendFileData(const TArray64<uint8> & ByteData,FString & MimeType,FString & FileExtension)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466531"></a>

## IPixelStreaming2Streamer::KickPlayer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 222 · prototype

```
void IPixelStreaming2Streamer::KickPlayer(FString PlayerId)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466532"></a>

## IPixelStreaming2Streamer::GetConnectedPlayers

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 228 · prototype

```
TArray<FString> IPixelStreaming2Streamer::GetConnectedPlayers()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466533"></a>

## IPixelStreaming2Streamer::GetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 234 · prototype

```
TWeakPtr<class IPixelStreaming2InputHandler> IPixelStreaming2Streamer::GetInputHandler()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466534"></a>

## IPixelStreaming2Streamer::SetInputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 240 · prototype

```
void IPixelStreaming2Streamer::SetInputHandler(TSharedPtr<class IPixelStreaming2InputHandler> Handler)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466535"></a>

## IPixelStreaming2Streamer::GetPeerAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 247 · prototype

```
TWeakPtr<IPixelStreaming2AudioSink> IPixelStreaming2Streamer::GetPeerAudioSink(FString PlayerId)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466536"></a>

## IPixelStreaming2Streamer::GetUnlistenedAudioSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 253 · prototype

```
TWeakPtr<IPixelStreaming2AudioSink> IPixelStreaming2Streamer::GetUnlistenedAudioSink()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466537"></a>

## IPixelStreaming2Streamer::GetPeerVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 259 · prototype

```
TWeakPtr<IPixelStreaming2VideoSink> IPixelStreaming2Streamer::GetPeerVideoSink(FString PlayerId)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466538"></a>

## IPixelStreaming2Streamer::GetUnwatchedVideoSink

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 265 · prototype

```
TWeakPtr<IPixelStreaming2VideoSink> IPixelStreaming2Streamer::GetUnwatchedVideoSink()
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466539"></a>

## IPixelStreaming2Streamer::SetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 272 · prototype

```
void IPixelStreaming2Streamer::SetConfigOption(const FName & OptionName,const FString & Value)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466540"></a>

## IPixelStreaming2Streamer::GetConfigOption

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 279 · prototype

```
bool IPixelStreaming2Streamer::GetConfigOption(const FName & OptionName,FString & OutValue)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466541"></a>

## IPixelStreaming2Streamer::PlayerRequestsBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 287 · prototype

```
void IPixelStreaming2Streamer::PlayerRequestsBitrate(FString PlayerId,int MinBitrate,int MaxBitrate)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466542"></a>

## IPixelStreaming2Streamer::RefreshStreamBitrate

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 292 · prototype

```
void IPixelStreaming2Streamer::RefreshStreamBitrate()
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466543"></a>

## IPixelStreaming2StreamerFactory::IPixelStreaming2StreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 302 · prototype

```
UE_API IPixelStreaming2StreamerFactory::IPixelStreaming2StreamerFactory()
```

[Разбор связанной реализации](symbols-0467.md#sym-466480)

<a id="sym-466544"></a>

## IPixelStreaming2StreamerFactory::~IPixelStreaming2StreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 303 · prototype

```
UE_API IPixelStreaming2StreamerFactory::~IPixelStreaming2StreamerFactory()
```

[Разбор связанной реализации](symbols-0467.md#sym-466481)

<a id="sym-466545"></a>

## IPixelStreaming2StreamerFactory::GetStreamType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 305 · prototype

```
FString IPixelStreaming2StreamerFactory::GetStreamType()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466546"></a>

## IPixelStreaming2StreamerFactory::RegisterStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 307 · prototype

```
UE_API void IPixelStreaming2StreamerFactory::RegisterStreamerFactory(IPixelStreaming2StreamerFactory * InFactory)
```

[Разбор связанной реализации](symbols-0467.md#sym-466482)

<a id="sym-466547"></a>

## IPixelStreaming2StreamerFactory::UnregisterStreamerFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 309 · prototype

```
UE_API void IPixelStreaming2StreamerFactory::UnregisterStreamerFactory(IPixelStreaming2StreamerFactory * InFactory)
```

[Разбор связанной реализации](symbols-0467.md#sym-466483)

<a id="sym-466548"></a>

## IPixelStreaming2StreamerFactory::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 311 · prototype

```
UE_API IPixelStreaming2StreamerFactory * IPixelStreaming2StreamerFactory::Get(const FString & InType)
```

[Разбор связанной реализации](symbols-0467.md#sym-466484)

<a id="sym-466549"></a>

## IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 313 · prototype

```
UE_API TArray<FString> IPixelStreaming2StreamerFactory::GetAvailableFactoryTypes()
```

[Разбор связанной реализации](symbols-0467.md#sym-466485)

<a id="sym-466550"></a>

## IPixelStreaming2StreamerFactory::CreateNewStreamer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2Streamer.h, строка 318 · prototype

```
TSharedPtr<IPixelStreaming2Streamer> IPixelStreaming2StreamerFactory::CreateNewStreamer(const FString & StreamerId)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466551"></a>

## IPixelStreaming2VideoConsumer::ConsumeFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoConsumer.h, строка 29 · prototype

```
void IPixelStreaming2VideoConsumer::ConsumeFrame(FTextureRHIRef Frame)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466552"></a>

## IPixelStreaming2VideoConsumer::OnVideoConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoConsumer.h, строка 34 · prototype

```
void IPixelStreaming2VideoConsumer::OnVideoConsumerAdded()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466553"></a>

## IPixelStreaming2VideoConsumer::OnConsumerAdded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoConsumer.h, строка 37 · function

```
void IPixelStreaming2VideoConsumer::OnConsumerAdded()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-466554"></a>

## IPixelStreaming2VideoConsumer::OnVideoConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoConsumer.h, строка 42 · prototype

```
void IPixelStreaming2VideoConsumer::OnVideoConsumerRemoved()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466555"></a>

## IPixelStreaming2VideoConsumer::OnConsumerRemoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoConsumer.h, строка 45 · function

```
void IPixelStreaming2VideoConsumer::OnConsumerRemoved()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-466556"></a>

## ENUM_CLASS_FLAGS

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoProducer.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EVideoProducerCapabilities)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-466557"></a>

## IPixelStreaming2VideoProducer::PushFrame

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoProducer.h, строка 42 · function

```
void IPixelStreaming2VideoProducer::PushFrame(const IPixelCaptureInputFrame & InputFrame)
```

Передаёт управление OnFramePushed.Broadcast с аргументами InputFrame. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает OnFramePushed.Broadcast(InputFrame)
```

<a id="sym-466558"></a>

## IPixelStreaming2VideoProducer::DECLARE_EVENT_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoProducer.h, строка 51 · prototype

```
IPixelStreaming2VideoProducer::DECLARE_EVENT_OneParam(IPixelStreaming2VideoProducer,FOnFramePushed,const IPixelCaptureInputFrame &)
```

Явное объявление · строки 51–51

```
Объявляет событие. Аргументы объявления — (IPixelStreaming2VideoProducer,FOnFramePushed,const IPixelCaptureInputFrame &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-466559"></a>

## IPixelStreaming2VideoProducer::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoProducer.h, строка 58 · prototype

```
EVideoProducerCapabilities IPixelStreaming2VideoProducer::GetCapabilities()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466560"></a>

## IPixelStreaming2VideoProducer::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoProducer.h, строка 64 · prototype

```
FString IPixelStreaming2VideoProducer::ToString()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466561"></a>

## IPixelStreaming2VideoSink::AddVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoSink.h, строка 32 · function

```
void IPixelStreaming2VideoSink::AddVideoConsumer(IPixelStreaming2VideoConsumer * VideoConsumer)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-466562"></a>

## IPixelStreaming2VideoSink::AddVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoSink.h, строка 38 · prototype

```
void IPixelStreaming2VideoSink::AddVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466563"></a>

## IPixelStreaming2VideoSink::RemoveVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoSink.h, строка 45 · function

```
void IPixelStreaming2VideoSink::RemoveVideoConsumer(IPixelStreaming2VideoConsumer * VideoConsumer)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-466564"></a>

## IPixelStreaming2VideoSink::RemoveVideoConsumer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Core/Public/IPixelStreaming2VideoSink.h, строка 51 · prototype

```
void IPixelStreaming2VideoSink::RemoveVideoConsumer(const TWeakPtrVariant<IPixelStreaming2VideoConsumer> & VideoConsumer)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466565"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 13 · prototype

```
UE_API void UE::EditorPixelStreaming2::FPixelStreaming2Style::Initialize()
```

[Разбор связанной реализации](symbols-0467.md#sym-466707)

<a id="sym-466566"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Shutdown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 14 · prototype

```
UE_API void UE::EditorPixelStreaming2::FPixelStreaming2Style::Shutdown()
```

[Разбор связанной реализации](symbols-0467.md#sym-466708)

<a id="sym-466567"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::ReloadTextures

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 16 · prototype

```
UE_API void UE::EditorPixelStreaming2::FPixelStreaming2Style::ReloadTextures()
```

[Разбор связанной реализации](symbols-0467.md#sym-466711)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-466568"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 18 · prototype

```
UE_API FSlateStyleSet & UE::EditorPixelStreaming2::FPixelStreaming2Style::Get()
```

[Разбор связанной реализации](symbols-0467.md#sym-466712)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-466569"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::GetStyleSetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 19 · prototype

```
UE_API FName UE::EditorPixelStreaming2::FPixelStreaming2Style::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0467.md#sym-466709)

<a id="sym-466570"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/PixelStreaming2Style.h, строка 22 · prototype

```
UE_API TSharedRef<class FSlateStyleSet> UE::EditorPixelStreaming2::FPixelStreaming2Style::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466710)

<a id="sym-466571"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 24 · prototype

```
UE_API TSharedPtr<FVideoProducerBackBufferComposited> UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466840)

<a id="sym-466572"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 25 · prototype

```
UE_API UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited()
```

[Разбор связанной реализации](symbols-0467.md#sym-466843)

<a id="sym-466573"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 27 · prototype

```
UE_API FString UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466851)

<a id="sym-466574"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 30 · function

```
EVideoProducerCapabilities UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::GetCapabilities()
```

AST · строки 30–30

```
30 Возвращает EVideoProducerCapabilities::Default
```

<a id="sym-466575"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::GetCapabilities

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 32 · function

```
EVideoProducerCapabilities UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::GetCapabilities()
```

AST · строки 32–32

```
32 Возвращает EVideoProducerCapabilities::ProducesPreprocessedFrames
```

<a id="sym-466576"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 35 · prototype

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFrameSizeChanged,TWeakPtr<FIntRect>)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameSizeChanged,TWeakPtr<FIntRect>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-466577"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::FTexturedWindow

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 44 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::FTexturedWindow(FVector2D InPositionInScreen,FVector2D InSizeInScreen,float InOpacity,EWindowType InType,SWindow * InOwningWindow)
```

AST · строки 44–47

```
45 Инициализирует — : PositionInScreen(InPositionInScreen), SizeInScreen(InSizeInScreen), Opacity(InOpacity), Type(InType), Texture(nullptr), OwningWindow(InOwningWindow)
46 Пустое тело функции.
```

<a id="sym-466578"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetPositionInScreen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 49 · function

```
FVector2D UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetPositionInScreen()
```

AST · строки 49–49

```
49 Возвращает PositionInScreen
```

<a id="sym-466579"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetSizeInScreen

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 50 · function

```
FVector2D UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetSizeInScreen()
```

AST · строки 50–50

```
50 Возвращает SizeInScreen
```

<a id="sym-466580"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetOpacity

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 51 · function

```
float UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetOpacity()
```

AST · строки 51–51

```
51 Возвращает Opacity
```

<a id="sym-466581"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 52 · function

```
EWindowType UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetType()
```

AST · строки 52–52

```
52 Возвращает Type
```

<a id="sym-466582"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetOwningWindow

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 53 · function

```
SWindow * UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetOwningWindow()
```

AST · строки 53–53

```
53 Возвращает OwningWindow
```

<a id="sym-466583"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetTexture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 54 · function

```
TRefCountPtr<IPooledRenderTarget> & UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::GetTexture()
```

Границы Ctags · строки 54–54

```
54 Возвращает Texture
```

<a id="sym-466584"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::SetTexture

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 55 · function

```
void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FTexturedWindow::SetTexture(TRefCountPtr<IPooledRenderTarget> InTexture)
```

Выполняет присваивание Texture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в Texture значение InTexture
```

<a id="sym-466585"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FVideoProducerBackBufferComposited

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 67 · prototype

```
UE_API UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FVideoProducerBackBufferComposited()
```

[Разбор связанной реализации](symbols-0467.md#sym-466842)

<a id="sym-466586"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::CompositeWindows

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 68 · prototype

```
UE_API void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::CompositeWindows(TSharedPtr<FVideoProducerUserData> UserData)
```

[Разбор связанной реализации](symbols-0467.md#sym-466850)

<a id="sym-466587"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 70 · prototype

```
UE_API void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0467.md#sym-466847)

<a id="sym-466588"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 71 · prototype

```
UE_API void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0467.md#sym-466845)

<a id="sym-466589"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::VectorMax

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 85 · function

```
T UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::VectorMax(const T A,const T B)
```

AST · строки 85–89

```
88 Возвращает T(FMath::Max(A.X, B.X), FMath::Max(A.Y, B.Y))
```

<a id="sym-466590"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::VectorMin

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerBackBufferComposited.h, строка 92 · function

```
T UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::VectorMin(const T A,const T B)
```

AST · строки 92–96

```
95 Возвращает T(FMath::Min(A.X, B.X), FMath::Min(A.Y, B.Y))
```

<a id="sym-466591"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 23 · prototype

```
UE_API TSharedPtr<FVideoProducerLevelEditor> UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create()
```

[Разбор связанной реализации](symbols-0467.md#sym-466852)

<a id="sym-466592"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::~FVideoProducerLevelEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 24 · prototype

```
UE::EditorPixelStreaming2::FVideoProducerLevelEditor::~FVideoProducerLevelEditor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466593"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 26 · prototype

```
UE_API FString UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ToString()
```

[Разбор связанной реализации](symbols-0467.md#sym-466854)

<a id="sym-466594"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 29 · prototype

```
UE_API bool UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ShouldCaptureViewport()
```

[Разбор связанной реализации](symbols-0467.md#sym-466855)

<a id="sym-466595"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::FVideoProducerLevelEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 32 · prototype

```
UE::EditorPixelStreaming2::FVideoProducerLevelEditor::FVideoProducerLevelEditor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-466596"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Internal/VideoProducerLevelEditor.h, строка 34 · prototype

```
UE_API void UE::EditorPixelStreaming2::FVideoProducerLevelEditor::OnPreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0467.md#sym-466856)

<a id="sym-466597"></a>

## UAssetDefinition_PixelStreaming2MediaTexture::GetAssetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_PixelStreaming2MediaTexture.h, строка 14 · function

```
FText UAssetDefinition_PixelStreaming2MediaTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_PixelStreaming2MediaTexture", "Pixel Streaming 2 Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_PixelStreaming2MediaTexture", "Pixel Streaming 2 Media Texture")
```

<a id="sym-466598"></a>

## UAssetDefinition_PixelStreaming2MediaTexture::GetAssetClass

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_PixelStreaming2MediaTexture.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PixelStreaming2MediaTexture::GetAssetClass() const
```

Возвращает результат UPixelStreaming2MediaTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UPixelStreaming2MediaTexture::StaticClass()
```

<a id="sym-466599"></a>

## UAssetDefinition_PixelStreaming2MediaTexture::GetAssetColor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_PixelStreaming2MediaTexture.h, строка 16 · function

```
FLinearColor UAssetDefinition_PixelStreaming2MediaTexture::GetAssetColor() const
```

Возвращает результат FColor с аргументами 192, 64, 64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(192, 64, 64)
```

<a id="sym-466600"></a>

## UAssetDefinition_PixelStreaming2MediaTexture::GetAssetCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_PixelStreaming2MediaTexture.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PixelStreaming2MediaTexture::GetAssetCategories() const
```

AST · строки 17–24

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "AssetDefinition_PixelStreaming2MediaTextureSubMenu", "Other"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-466601"></a>

## UAssetDefinition_VideoProducer::GetAssetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.cpp, строка 10 · function

```
FText UAssetDefinition_VideoProducer::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoProducer_AssetName", "Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("VideoProducer_AssetName", "Video Input")
```

<a id="sym-466602"></a>

## UAssetDefinition_VideoProducer::GetAssetClass

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VideoProducer::GetAssetClass() const
```

Возвращает результат UPixelStreaming2VideoProducerBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UPixelStreaming2VideoProducerBase::StaticClass()
```

<a id="sym-466603"></a>

## UAssetDefinition_VideoProducer::GetAssetColor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_VideoProducer::GetAssetColor() const
```

Возвращает результат FColor с аргументами 192,64,64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(192,64,64)
```

<a id="sym-466604"></a>

## UAssetDefinition_VideoProducer::GetAssetCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VideoProducer::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Misc, LOCTEXT("VideoProduce_CategorySection", "Pixel Streaming 2"), ECategoryMenuType::Section) };
28 Возвращает Categories
```

<a id="sym-466605"></a>

## UAssetDefinition_VideoProducer::GetAssetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.h, строка 16 · prototype

```
FText UAssetDefinition_VideoProducer::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466601)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-466606"></a>

## UAssetDefinition_VideoProducer::GetAssetClass

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_VideoProducer::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466602)

<a id="sym-466607"></a>

## UAssetDefinition_VideoProducer::GetAssetColor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_VideoProducer::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466603)

<a id="sym-466608"></a>

## UAssetDefinition_VideoProducer::GetAssetCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VideoProducer::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466604)

<a id="sym-466609"></a>

## UAssetDefinition_VideoProducer::BuildFilters

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/AssetDefinition_VideoProducer.h, строка 20 · function

```
void UAssetDefinition_VideoProducer::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-466610"></a>

## UPixelStreaming2MediaTextureFactory::UPixelStreaming2MediaTextureFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 18 · function

```
UPixelStreaming2MediaTextureFactory::UPixelStreaming2MediaTextureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
24 Записывает в SupportedClass значение UPixelStreaming2MediaTexture::StaticClass()
```

<a id="sym-466611"></a>

## UPixelStreaming2MediaTextureFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 27 · function

```
FText UPixelStreaming2MediaTextureFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaTextureFactoryDisplayName", "Pixel Streaming 2 Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("MediaTextureFactoryDisplayName", "Pixel Streaming 2 Media Texture")
```

<a id="sym-466612"></a>

## UPixelStreaming2MediaTextureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 32 · function

```
UObject * UPixelStreaming2MediaTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 32–41

```
34 Если (UPixelStreaming2MediaTexture* Resource = NewObject<UPixelStreaming2MediaTexture>(InParent, InName, Flags | RF_Transactional))
36   Вызывает Resource->UpdateResource()
37   Возвращает Resource
40 Возвращает nullptr
```

<a id="sym-466613"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::UPixelStreaming2VideoProducerBackBufferFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 46 · function

```
UPixelStreaming2VideoProducerBackBufferFactory::UPixelStreaming2VideoProducerBackBufferFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–52

```
47 Инициализирует — : Super(ObjectInitializer)
49 Записывает в bCreateNew значение true
50 Записывает в bEditAfterNew значение true
51 Записывает в SupportedClass значение UPixelStreaming2VideoProducerBackBuffer::StaticClass()
```

<a id="sym-466614"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 54 · function

```
FText UPixelStreaming2VideoProducerBackBufferFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoProducerBackBufferDisplayName", "Back Buffer Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LOCTEXT("VideoProducerBackBufferDisplayName", "Back Buffer Video Input")
```

<a id="sym-466615"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 59 · function

```
uint32 UPixelStreaming2VideoProducerBackBufferFactory::GetMenuCategories() const
```

AST · строки 59–62

```
61 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-466616"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 64 · function

```
UObject * UPixelStreaming2VideoProducerBackBufferFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 64–72

```
66 Если (UPixelStreaming2VideoProducerBackBuffer* Resource = NewObject<UPixelStreaming2VideoProducerBackBuffer>(InParent, InName, Flags | RF_Transactional))
68   Возвращает Resource
71 Возвращает nullptr
```

<a id="sym-466617"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::UPixelStreaming2VideoProducerMediaCaptureFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 77 · function

```
UPixelStreaming2VideoProducerMediaCaptureFactory::UPixelStreaming2VideoProducerMediaCaptureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–83

```
78 Инициализирует — : Super(ObjectInitializer)
80 Записывает в bCreateNew значение true
81 Записывает в bEditAfterNew значение true
82 Записывает в SupportedClass значение UPixelStreaming2VideoProducerMediaCapture::StaticClass()
```

<a id="sym-466618"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 85 · function

```
FText UPixelStreaming2VideoProducerMediaCaptureFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoProducerMediaCaptureDisplayName", "Media Capture Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("VideoProducerMediaCaptureDisplayName", "Media Capture Video Input")
```

<a id="sym-466619"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 90 · function

```
uint32 UPixelStreaming2VideoProducerMediaCaptureFactory::GetMenuCategories() const
```

AST · строки 90–93

```
92 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-466620"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 95 · function

```
UObject * UPixelStreaming2VideoProducerMediaCaptureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 95–103

```
97 Если (UPixelStreaming2VideoProducerMediaCapture* Resource = NewObject<UPixelStreaming2VideoProducerMediaCapture>(InParent, InName, Flags | RF_Transactional))
99   Возвращает Resource
102 Возвращает nullptr
```

<a id="sym-466621"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::UPixelStreaming2VideoProducerRenderTargetFactory

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 108 · function

```
UPixelStreaming2VideoProducerRenderTargetFactory::UPixelStreaming2VideoProducerRenderTargetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 108–115

```
109 Инициализирует — : Super(ObjectInitializer)
111 Записывает в bCreateNew значение true
112 Записывает в bEditAfterNew значение true
114 Записывает в SupportedClass значение UPixelStreaming2VideoProducerRenderTarget::StaticClass()
```

<a id="sym-466622"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 117 · function

```
FText UPixelStreaming2VideoProducerRenderTargetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VideoProducerRenderTargetDisplayName", "Render Target Video Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает LOCTEXT("VideoProducerRenderTargetDisplayName", "Render Target Video Input")
```

<a id="sym-466623"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 122 · function

```
uint32 UPixelStreaming2VideoProducerRenderTargetFactory::GetMenuCategories() const
```

AST · строки 122–125

```
124 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-466624"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.cpp, строка 127 · function

```
UObject * UPixelStreaming2VideoProducerRenderTargetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 127–135

```
129 Если (UPixelStreaming2VideoProducerRenderTarget* Resource = NewObject<UPixelStreaming2VideoProducerRenderTarget>(InParent, InName, Flags | RF_Transactional))
131   Возвращает Resource
134 Возвращает nullptr
```

<a id="sym-466625"></a>

## UPixelStreaming2MediaTextureFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 18 · prototype

```
FText UPixelStreaming2MediaTextureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466611)

<a id="sym-466626"></a>

## UPixelStreaming2MediaTextureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 19 · prototype

```
UObject * UPixelStreaming2MediaTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0467.md#sym-466612)

<a id="sym-466627"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 31 · prototype

```
FText UPixelStreaming2VideoProducerBackBufferFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466614)

<a id="sym-466628"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 32 · prototype

```
uint32 UPixelStreaming2VideoProducerBackBufferFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466615)

<a id="sym-466629"></a>

## UPixelStreaming2VideoProducerBackBufferFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 33 · prototype

```
UObject * UPixelStreaming2VideoProducerBackBufferFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0467.md#sym-466616)

<a id="sym-466630"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 45 · prototype

```
FText UPixelStreaming2VideoProducerMediaCaptureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466618)

<a id="sym-466631"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 46 · prototype

```
uint32 UPixelStreaming2VideoProducerMediaCaptureFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466619)

<a id="sym-466632"></a>

## UPixelStreaming2VideoProducerMediaCaptureFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 47 · prototype

```
UObject * UPixelStreaming2VideoProducerMediaCaptureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0467.md#sym-466620)

<a id="sym-466633"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::GetDisplayName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 59 · prototype

```
FText UPixelStreaming2VideoProducerRenderTargetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466622)

<a id="sym-466634"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::GetMenuCategories

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 60 · prototype

```
uint32 UPixelStreaming2VideoProducerRenderTargetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466623)

<a id="sym-466635"></a>

## UPixelStreaming2VideoProducerRenderTargetFactory::FactoryCreateNew

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Factories.h, строка 61 · prototype

```
UObject * UPixelStreaming2VideoProducerRenderTargetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0467.md#sym-466624)

<a id="sym-466636"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2Editor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466637"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2Editor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466638"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Commands::RegisterCommands

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Commands.cpp, строка 8 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Commands::RegisterCommands()
```

AST · строки 8–20

```
10 Вызывает UI_COMMAND(ExternalSignalling, "Use Remote Signalling Server", "Check this option if you wish to use a remote Signalling Server", EUserInterfaceActionType::RadioButton, FInputChord())
11 Вызывает UI_COMMAND(ServeHttps, "Serve over HTTPS", "Check this option to serve the frontend over HTTPS using the embedded Signalling Server", EUserInterfaceActionType::RadioButton, FInputChord())
12 Вызывает UI_COMMAND(StartSignalling, "Launch Signalling Server", "Launch a Signalling Server that will listen for connections on the ports specified above", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(StopSignalling, "Stop Signalling Server", "Stop Signalling Server", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(StreamLevelEditor, "Stream Level Editor", "Stream the Level Editor viewport", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(StreamEditor, "Stream Full Editor", "Stream the Full Editor", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(VP8, "VP8", "VP8", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND(VP9, "VP9", "VP9", EUserInterfaceActionType::RadioButton, FInputChord())
18 Вызывает UI_COMMAND(H264, "H264", "H264", EUserInterfaceActionType::RadioButton, FInputChord())
19 Вызывает UI_COMMAND(AV1, "AV1", "AV1 (Requires an Nvidia \"Ada Lovelace\" family GPU)", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-466639"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Commands::FPixelStreaming2Commands

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Commands.h, строка 16 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Commands::FPixelStreaming2Commands()
```

AST · строки 16–19

```
17 Инициализирует — : TCommands<FPixelStreaming2Commands>(TEXT("PixelStreaming2"), NSLOCTEXT("Contexts", "PixelStreaming2", "PixelStreaming2 Plugin"), NAME_None, FName(TEXT("PixelStreaming2Style")))
18 Пустое тело функции.
```

<a id="sym-466640"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Commands::RegisterCommands

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Commands.h, строка 21 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Commands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0467.md#sym-466638)

<a id="sym-466641"></a>

## __anonb7e4f0ec0111::ResizeEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 37 · function

```
void __anonb7e4f0ec0111::ResizeEditor(int Width,int Height)
```

AST · строки 37–46

```
39 Объявляет — TSharedPtr<SWindow> ParentWindow = IMainFrameModule::Get().GetParentWindow();
40 Вызывает ParentWindow->Resize(FVector2D(Width, Height))
41 Вызывает FSlateApplication::Get().OnSizeChanged(ParentWindow->GetNativeWindow().ToSharedRef(), Width, Height)
44 Вызывает FSystemResolution::RequestResolutionChange(Width, Height, GSystemResolution.WindowMode)
45 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-466642"></a>

## __anonb7e4f0ec0111::ResizeViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 47 · function

```
void __anonb7e4f0ec0111::ResizeViewport(int Width,int Height)
```

AST · строки 47–58

```
49 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
50 Объявляет — const TSharedPtr<SLevelViewport> Viewport = LevelEditorModule.GetFirstActiveLevelViewport();
51 Объявляет — const FLevelEditorViewportClient* ViewportClient = Viewport ? &Viewport->GetLevelViewportClient() : nullptr;
52 Объявляет — const TSharedPtr<SEditorViewport> ViewportWidget = ViewportClient ? ViewportClient->GetEditorViewportWidget() : nullptr;
53 Объявляет — const TSharedPtr<FSceneViewport> SceneViewport = ViewportClient ? ViewportWidget->GetSceneViewport() : nullptr;
54 Если (SceneViewport)
56   Вызывает SceneViewport->SetFixedViewportSize(Width, Height)
```

<a id="sym-466643"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 67 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule()
```

AST · строки 67–134

```
69 Если (!UE::PixelStreaming2::IsStreamingSupported())
71   Завершает вызов без значения
76 Вызывает FPixelStreaming2Style::Initialize()
77 Объявляет — FSlateStyleSet& StyleInstance = UE::EditorPixelStreaming2::FPixelStreaming2Style::Get();
79 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
80 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
82 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreaming2VideoProducerBackBuffer", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_64", Icon64x64))
83 Вызывает StyleInstance.Set("ClassIcon.PixelStreaming2VideoProducerBackBuffer", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_20", Icon20x20))
84 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreaming2VideoProducerRenderTarget", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_64", Icon64x64))
85 Вызывает StyleInstance.Set("ClassIcon.PixelStreaming2VideoProducerRenderTarget", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_20", Icon20x20))
86 Вызывает StyleInstance.Set("ClassThumbnail.PixelStreaming2VideoProducerMediaCapture", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_64", Icon64x64))
87 Вызывает StyleInstance.Set("ClassIcon.PixelStreaming2VideoProducerMediaCapture", new IMAGE_BRUSH_SVG(StyleInstance, "PixelStreaming2_20", Icon20x20))
89 Вызывает FPixelStreaming2Style::ReloadTextures()
91 Записывает в Toolbar значение MakeShared<FPixelStreaming2Toolbar>()
93 Если (UPixelStreaming2Delegates* Delegates = UPixelStreaming2Delegates::Get())
95   Вызывает Delegates->OnFallbackToSoftwareEncodingNative.AddLambda([]() { // Creates a new notification info, we pass in our text as the parameter. FNotificationInfo Info(LOCTEXT("PixelStreaming2EditorModule_Notification", "Pixel Streaming: Unable to create hardware encoder, falling back to VP8 software encoding.")); // Set a default expire duration Info.ExpireDuration = 5.0f; // And call Add Notification FSlateNotificationManager::Get().AddNotification(Info); })
106 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("Stat PixelStreaming2"), TEXT("Stats for the Pixel Streaming plugin and its peers."), FConsoleCommandDelegate::CreateLambda([]() { for (const FWorldContext& WorldContext : GEngine->GetWorldContexts()) { UWorld* World = WorldContext.World(); UGameViewportClient* ViewportClient = World->GetGameViewport(); GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming2"), true); } }), ECVF_Default)
119 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("Stat PixelStreaming2Graphs"), TEXT("Draws stats graphs for the Pixel Streaming plugin."), FConsoleCommandDelegate::CreateLambda([]() { for (const FWorldContext& WorldContext : GEngine->GetWorldContexts()) { UWorld* World = WorldContext.World(); UGameViewportClient* ViewportClient = World->GetGameViewport(); GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming2"), true); } }), ECVF_Default)
132 Объявляет — IPixelStreaming2RTCModule& Module = IPixelStreaming2RTCModule::Get();
133 Вызывает Module.OnReady().AddRaw(this, &FPixelStreaming2EditorModule::InitEditorStreaming)
```

<a id="sym-466644"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 95 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0202()
```

Лямбда AST · строки 95–102

```
95 Захват лямбды — []
97 Объявляет — FNotificationInfo Info(LOCTEXT("PixelStreaming2EditorModule_Notification", "Pixel Streaming: Unable to create hardware encoder, falling back to VP8 software encoding."));
99 Записывает в Info.ExpireDuration значение 5.0f
101 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-466645"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 109 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0302()
```

Лямбда AST · строки 109–116

```
109 Захват лямбды — []
110 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
112   Объявляет — UWorld* World = WorldContext.World();
113   Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
114   Вызывает GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming2"), true)
```

<a id="sym-466646"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 122 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule::__anonb7e4f0ec0402()
```

Лямбда AST · строки 122–129

```
122 Захват лямбды — []
123 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
125   Объявляет — UWorld* World = WorldContext.World();
126   Объявляет — UGameViewportClient* ViewportClient = World->GetGameViewport();
127   Вызывает GEngine->SetEngineStat(World, ViewportClient, TEXT("PixelStreaming2"), true)
```

<a id="sym-466647"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 136 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ShutdownModule()
```

AST · строки 136–145

```
138 Если (!UE::PixelStreaming2::IsStreamingSupported())
140   Завершает вызов без значения
143 Вызывает StopStreaming()
144 Вызывает StopSignalling(true)
```

<a id="sym-466648"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 147 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming(IPixelStreaming2RTCModule & Module)
```

AST · строки 147–216

```
149 Если (!FParse::Value(FCommandLine::Get(), TEXT("PixelStreamingID="), EditorStreamerID))
151   Записывает в EditorStreamerID значение "Editor"
154 Записывает в EditorStreamer значение IPixelStreaming2Module::Get().CreateStreamer(EditorStreamerID)
157 Вызывает EditorStreamer->OnStreamingStarted().AddLambda([this](IPixelStreaming2Streamer* Streamer) { DisableCPUThrottlingSetting(); })
160 Вызывает EditorStreamer->OnStreamingStopped().AddLambda([this](IPixelStreaming2Streamer* Streamer) { if (!IsEngineExitRequested()) { RestoreCPUThrottlingSetting(); } })
170 Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([this]() { RestoreCPUThrottlingSetting(true); })
175 Если (EditorStreamer->GetConnectionURL().IsEmpty())
178   Записывает в StreamerPort значение 8888
179   Записывает в SignallingDomain значение TEXT("ws://127.0.0.1")
181   Вызывает EditorStreamer->SetConnectionURL(FString::Printf(TEXT("%s:%d"), *SignallingDomain, StreamerPort))
183 Иначе
185   Объявляет — FString SpecifiedSignallingURL = EditorStreamer->GetConnectionURL();
186   Объявляет — TOptional<uint16> ExtractedStreamerPort = FGenericPlatformHttp::GetUrlPort(SpecifiedSignallingURL);
187   Записывает в StreamerPort значение (int32)ExtractedStreamerPort.Get(8888)
189   Объявляет — FString ExtractedSignallingDomain = FGenericPlatformHttp::GetUrlDomain(SpecifiedSignallingURL);
190   Если (FGenericPlatformHttp::IsSecureProtocol(SpecifiedSignallingURL).Get(false))
192     Записывает в SignallingDomain значение FString::Printf(TEXT("wss://%s"), *ExtractedSignallingDomain)
194   Иначе
196     Записывает в SignallingDomain значение FString::Printf(TEXT("ws://%s"), *ExtractedSignallingDomain)
200 Вызывает EditorStreamer->SetConfigOption(FName(*FString(TEXT("DefaultToHover"))), TEXT("true"))
202 Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().AddLambda([&](TSharedPtr<SWindow> RootWindow, bool bIsRunningStartupDialog) { MaybeResizeEditor(RootWindow); if (UPixelStreaming2PluginSettings::CVarEditorStartOnLaunch.GetValueOnAnyThread()) { EPixelStreaming2EditorStreamTypes Source = UE::PixelStreaming2::GetEnumFromCVar<EPixelStreaming2EditorStreamTypes>(UPixelStreaming2PluginSettings::CVarEditorSource); StartStreaming(Source); } })
212 Ветка препроцессора — #if WITH_EDITOR
213   Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FPixelStreaming2EditorModule::OnBeginPIE)
214   Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FPixelStreaming2EditorModule::OnEndPIE)
```

<a id="sym-466649"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 157 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0502(IPixelStreaming2Streamer* Streamer)
```

Лямбда AST · строки 157–159

```
157 Захват лямбды — [this]
158 Вызывает DisableCPUThrottlingSetting()
```

<a id="sym-466650"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 160 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0602(IPixelStreaming2Streamer* Streamer)
```

Лямбда AST · строки 160–165

```
160 Захват лямбды — [this]
161 Если (!IsEngineExitRequested())
163   Вызывает RestoreCPUThrottlingSetting()
```

<a id="sym-466651"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 170 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0702()
```

Лямбда AST · строки 170–172

```
170 Захват лямбды — [this]
171 Вызывает RestoreCPUThrottlingSetting(true)
```

<a id="sym-466652"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 202 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming::__anonb7e4f0ec0802(TSharedPtr<SWindow> RootWindow, bool bIsRunningStartupDialog)
```

Лямбда AST · строки 202–210

```
202 Захват лямбды — [&]
203 Вызывает MaybeResizeEditor(RootWindow)
205 Если (UPixelStreaming2PluginSettings::CVarEditorStartOnLaunch.GetValueOnAnyThread())
207   Объявляет — EPixelStreaming2EditorStreamTypes Source = UE::PixelStreaming2::GetEnumFromCVar<EPixelStreaming2EditorStreamTypes>(UPixelStreaming2PluginSettings::CVarEditorSource);
208   Вызывает StartStreaming(Source)
```

<a id="sym-466653"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 218 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming(EPixelStreaming2EditorStreamTypes InStreamType)
```

AST · строки 218–311

```
221 Если (!EditorStreamer.IsValid())
223   Завершает вызов без значения
226 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = EditorStreamer->GetInputHandler().Pin();
227 Если (!InputHandler.IsValid())
229   Завершает вызов без значения
234 Вызывает InputHandler->SetCommandHandler("Resolution.Width", [InStreamType](FString, FString Descriptor, FString WidthString) { bool bSuccess; FString HeightString; UE::PixelStreaming2::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess); int Width = FCString::Atoi(*WidthString); int Height = FCString::Atoi(*HeightString); if (Width < 1 || Height < 1) { return; } if (InStreamType == EPixelStreaming2EditorStreamTypes::LevelEditorViewport) { ResizeViewport(Width, Height); } else { ResizeEditor(Width, Height); } })
256 Выбор ветви — switch (InStreamType)
258   Ветка EPixelStreaming2EditorStreamTypes::LevelEditorViewport
260     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
261     Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
262     Если (!ActiveLevelViewport.IsValid())
264       Завершает вызов без значения
267     Объявляет — FLevelEditorViewportClient& LevelViewportClient = ActiveLevelViewport->GetLevelViewportClient();
268     Объявляет — FSceneViewport* SceneViewport = static_cast<FSceneViewport*>(LevelViewportClient.Viewport);
269     Вызывает InputHandler->SetTargetViewport(SceneViewport->GetViewportWidget())
270     Вызывает InputHandler->SetTargetWindow(SceneViewport->FindWindow())
271     Вызывает InputHandler->SetInputType(EPixelStreaming2InputType::RouteToWindow)
272     Вызывает EditorStreamer->SetVideoProducer(FVideoProducerLevelEditor::Create())
274     Выходит из ближайшего цикла или switch — break;
275   Ветка EPixelStreaming2EditorStreamTypes::Editor
277     Вызывает InputHandler->SetTargetViewport(nullptr)
278     Вызывает InputHandler->SetTargetWindow(nullptr)
279     Вызывает InputHandler->SetInputType(EPixelStreaming2InputType::RouteToWindow)
281     Объявляет — TSharedPtr<FVideoProducerBackBufferComposited> VideoProducer = FVideoProducerBackBufferComposited::Create();
282     Вызывает VideoProducer->OnFrameSizeChanged.AddSP(InputHandler.ToSharedRef(), &IPixelStreaming2InputHandler::SetTargetScreenRect)
283     Вызывает EditorStreamer->SetVideoProducer(VideoProducer)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
288     Вызывает UE_LOGF(LogPixelStreaming2Editor, Warning, "Specified Stream Type doesn't have an associated FPixelStreaming2VideoProducer")
291     Завершает вызов без значения
294 Если (!UPixelStreaming2PluginSettings::CVarEditorUseRemoteSignallingServer.GetValueOnAnyThread())
296   Вызывает EditorStreamer->SetConnectionURL(FString::Printf(TEXT("%s:%d"), *SignallingDomain, StreamerPort))
297   Вызывает StartSignalling()
301 Вызывает EditorStreamer->OnStreamingStopped().AddLambda([InStreamType](IPixelStreaming2Streamer*) { if (InStreamType == EPixelStreaming2EditorStreamTypes::LevelEditorViewport) { DoOnGameThread([]() { ResizeViewport(0, 0); }); } })
310 Вызывает EditorStreamer->StartStreaming()
```

<a id="sym-466654"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 235 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0902(FString, FString Descriptor, FString WidthString)
```

Лямбда AST · строки 235–254

```
235 Захват лямбды — [InStreamType]
236 Объявляет — bool bSuccess;
237 Объявляет — FString HeightString;
238 Вызывает UE::PixelStreaming2::ExtractJsonFromDescriptor(Descriptor, TEXT("Resolution.Height"), HeightString, bSuccess)
239 Объявляет — int Width = FCString::Atoi(*WidthString);
240 Объявляет — int Height = FCString::Atoi(*HeightString);
241 Если (Width < 1 || Height < 1)
243   Завершает вызов без значения
246 Если (InStreamType == EPixelStreaming2EditorStreamTypes::LevelEditorViewport)
248   Вызывает ResizeViewport(Width, Height)
250 Иначе
252   Вызывает ResizeEditor(Width, Height)
```

<a id="sym-466655"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 301 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0a02(IPixelStreaming2Streamer*)
```

Лямбда AST · строки 301–308

```
301 Захват лямбды — [InStreamType]
302 Если (InStreamType == EPixelStreaming2EditorStreamTypes::LevelEditorViewport)
304   Вызывает DoOnGameThread([]() { ResizeViewport(0, 0); })
```

<a id="sym-466656"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0a02::__anonb7e4f0ec0b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 304 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming::__anonb7e4f0ec0a02::__anonb7e4f0ec0b02()
```

Лямбда AST · строки 304–306

```
304 Захват лямбды — []
305 Вызывает ResizeViewport(0, 0)
```

<a id="sym-466657"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 313 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopStreaming()
```

AST · строки 313–321

```
315 Если (EditorStreamer)
317   Вызывает EditorStreamer->StopStreaming()
320 Вызывает StopSignalling(false)
```

<a id="sym-466658"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 323 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling()
```

AST · строки 323–366

```
325 Объявляет — bool bAlreadyLaunched = SignallingServer.IsValid() && SignallingServer->HasLaunched();
326 Если (bAlreadyLaunched)
328   Завершает вызов без значения
333 Если (!DownloadProcess.IsValid())
336   Записывает в DownloadProcess значение UE::PixelStreaming2Servers::DownloadPixelStreaming2Servers(false /* bSkipIfPresent */)
337   Если (DownloadProcess.IsValid())
339     Вызывает DownloadProcess->OnCompleted().BindLambda([this](int ExitCode) { StopSignalling(true); StartSignalling(); })
344     Завершает вызов без значения
349 Записывает в SignallingServer значение UE::PixelStreaming2Servers::MakeSignallingServer()
351 Объявляет — UE::PixelStreaming2Servers::FLaunchArgs LaunchArgs;
352 Записывает в LaunchArgs.bPollUntilReady значение false
353 Записывает в LaunchArgs.ReconnectionTimeoutSeconds значение 30.0f
354 Записывает в LaunchArgs.ReconnectionIntervalSeconds значение 2.0f
356 Объявляет — FString CertificateArgs = FString::Printf(TEXT("--CertificatePath=%s --PrivateKeyPath=%s"), *SSLCertificatePath, *SSLPrivateKeyPath);
357 Записывает в LaunchArgs.ProcessArgs значение FString::Printf(TEXT("--HttpPort=%d --StreamerPort=%d --ServeHttps=%s --EnableIPv6=true %s"), ViewerPort, StreamerPort, bServeHttps ? TEXT("true") : TEXT("false"), bServeHttps ? *CertificateArgs : TEXT(""))
359 Объявляет — FString AllowedOrigins = UPixelStreaming2PluginSettings::CVarAllowedOrigins.GetValueOnAnyThread();
360 Если (!AllowedOrigins.IsEmpty())
362   Обновляет LaunchArgs.ProcessArgs операцией += с FString::Printf(TEXT(" --AllowedOrigins=%s"), *AllowedOrigins)
365 Вызывает SignallingServer->Launch(LaunchArgs)
```

<a id="sym-466659"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling::__anonb7e4f0ec0c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 339 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling::__anonb7e4f0ec0c02(int ExitCode)
```

Лямбда AST · строки 339–342

```
339 Захват лямбды — [this]
340 Вызывает StopSignalling(true)
341 Вызывает StartSignalling()
```

<a id="sym-466660"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 368 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignalling(bool bForce)
```

AST · строки 368–385

```
370 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
372   Завершает вызов без значения
376 Если (bForce)
378   Вызывает SignallingServer->Stop()
379   Вызывает SignallingServer.Reset()
380   Завершает вызов без значения
384 Вызывает StopSignallingAfterFrames(2)
```

<a id="sym-466661"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 387 · function

```
TSharedPtr<UE::PixelStreaming2Servers::IServer> UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingServer()
```

AST · строки 387–394

```
389 Если (SignallingServer.IsValid())
391   Возвращает SignallingServer
393 Возвращает nullptr
```

<a id="sym-466662"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 396 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

Выполняет присваивание SignallingDomain из InSignallingDomain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–399

```
398 Записывает в SignallingDomain значение InSignallingDomain
```

<a id="sym-466663"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 401 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetStreamerPort(int32 InStreamerPort)
```

Выполняет присваивание StreamerPort из InStreamerPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–404

```
403 Записывает в StreamerPort значение InStreamerPort
```

<a id="sym-466664"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetViewerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 406 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetViewerPort(int32 InViewerPort)
```

Выполняет присваивание ViewerPort из InViewerPort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–409

```
408 Записывает в ViewerPort значение InViewerPort
```

<a id="sym-466665"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 411 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetServeHttps(bool bInServeHttps)
```

Выполняет присваивание bServeHttps из bInServeHttps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–414

```
413 Записывает в bServeHttps значение bInServeHttps
```

<a id="sym-466666"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 416 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLCertificatePath(const FString & Path)
```

Выполняет присваивание SSLCertificatePath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в SSLCertificatePath значение Path
```

<a id="sym-466667"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 421 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLPrivateKeyPath(const FString & Path)
```

Выполняет присваивание SSLPrivateKeyPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–424

```
423 Записывает в SSLPrivateKeyPath значение Path
```

<a id="sym-466668"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ParseResolution

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 426 · function

```
bool UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY)
```

AST · строки 426–463

```
428 Если (*InResolution)
430   Объявляет — FString CmdString(InResolution);
431   Записывает в CmdString значение CmdString.TrimStartAndEnd().ToLower()
434   Объявляет — const uint32 X = FMath::Max(FCString::Atof(*CmdString), 0.0f);
437   Объявляет — FString YString;
440   Объявляет — const TCHAR* YValue = nullptr;
441   Если (FCString::Strchr(*CmdString, 'x'))
443     Записывает в YValue значение FCString::Strchr(*CmdString, 'x') + 1
444     Записывает в YString значение YValue
446     Записывает в YString значение YString.TrimStartAndEnd()
450   Объявляет — uint32 Y = 0;
451   Если (YValue && YString.Len() > 0)
453     Если (YString.IsNumeric())
455       Записывает в Y значение FMath::Max(FCString::Atof(YValue), 0.0f)
456       Записывает в OutX значение X
457       Записывает в OutY значение Y
458       Возвращает true
462 Возвращает false
```

<a id="sym-466669"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::MaybeResizeEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 465 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::MaybeResizeEditor(TSharedPtr<SWindow> RootWindow)
```

AST · строки 465–501

```
467 Объявляет — uint32 ResolutionX, ResolutionY = 0;
468 Объявляет — FString ResolutionStr;
469 Объявляет — bool bSuccess = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingRes="), ResolutionStr);
470 Если (bSuccess)
472   Записывает в bSuccess значение ParseResolution(*ResolutionStr, ResolutionX, ResolutionY)
474 Иначе
476   Объявляет — bool UserSpecifiedWidth = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingResX="), ResolutionX);
477   Объявляет — bool UserSpecifiedHeight = FParse::Value(FCommandLine::Get(), TEXT("EditorPixelStreamingResY="), ResolutionY);
478   Записывает в bSuccess значение UserSpecifiedWidth || UserSpecifiedHeight
480   Объявляет — const float AspectRatio = 16.0f / 9.0f;
481   Если (UserSpecifiedWidth && !UserSpecifiedHeight)
483     Записывает в ResolutionY значение int32(ResolutionX / AspectRatio)
485   Иначе
485     Если (UserSpecifiedHeight && !UserSpecifiedWidth)
487       Записывает в ResolutionX значение int32(ResolutionY * AspectRatio)
491 Если (bSuccess)
494   Вызывает RootWindow->Resize(FVector2D(ResolutionX, ResolutionY))
495   Вызывает FSlateApplication::Get().OnSizeChanged(RootWindow->GetNativeWindow().ToSharedRef(), ResolutionX, ResolutionY)
498   Вызывает FSystemResolution::RequestResolutionChange(ResolutionX, ResolutionY, GSystemResolution.WindowMode)
499   Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-466670"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::RestoreCPUThrottlingSetting

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 503 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::RestoreCPUThrottlingSetting(bool bForce)
```

AST · строки 503–513

```
507 Если (CpuThrottlingSetCount && (bForce || (--CpuThrottlingSetCount == 0)))
509   Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
510   Записывает в Settings->bThrottleCPUWhenNotForeground значение bOldCPUThrottlingSetting
511   Вызывает Settings->PostEditChange()
```

<a id="sym-466671"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::DisableCPUThrottlingSetting

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 515 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::DisableCPUThrottlingSetting()
```

AST · строки 515–537

```
517 Если (++CpuThrottlingSetCount == 1)
520   Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
523   Записывает в bOldCPUThrottlingSetting значение Settings->bThrottleCPUWhenNotForeground
525   Если (Settings->bThrottleCPUWhenNotForeground)
527     Записывает в Settings->bThrottleCPUWhenNotForeground значение false
528     Вызывает Settings->PostEditChange()
532     Объявляет — FNotificationInfo* Info = new FNotificationInfo(LOCTEXT("PixelStreaming2EditorModule_CPUThrottlingNotification", "Pixel Streaming: Disabling setting \"Use less CPU in background\" for streaming performance."));
533     Записывает в Info->ExpireDuration значение 5.0f
534     Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
```

<a id="sym-466672"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 539 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames(uint8 FrameDelay)
```

AST · строки 539–567

```
543 Объявляет — TWeakPtr<UE::PixelStreaming2Servers::IServer> WeakServer = SignallingServer;
544 Объявляет — uint8 NumFramesToWait = FrameDelay;
545 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakServer, NumFramesToWait](float) mutable { NumFramesToWait--; if (NumFramesToWait > 0) { // If we still have frames to wait, return true to continue ticking return true; } if (WeakServer.IsValid()) { // A `this` capture is safe here because the lambda is called synchronously before the function returns this->SignallingServer->GetNumStreamers([this](uint16 NumStreamers) mutable { if (NumStreamers == 0) { this->SignallingServer->Stop(); this->SignallingServer.Reset(); } }); } return false; }))
```

<a id="sym-466673"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames::__anonb7e4f0ec0d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 545 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames::__anonb7e4f0ec0d02(float)
```

Лямбда AST · строки 545–566

```
545 Захват лямбды — [this, WeakServer, NumFramesToWait]
546 Операция — NumFramesToWait--
547 Если (NumFramesToWait > 0)
550   Возвращает true
553 Если (WeakServer.IsValid())
556   Вызывает this->SignallingServer->GetNumStreamers([this](uint16 NumStreamers) mutable { if (NumStreamers == 0) { this->SignallingServer->Stop(); this->SignallingServer.Reset(); } })
565 Возвращает false
```

<a id="sym-466674"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames::__anonb7e4f0ec0d02::__anonb7e4f0ec0e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 556 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames::__anonb7e4f0ec0d02::__anonb7e4f0ec0e02(uint16 NumStreamers)
```

Лямбда AST · строки 556–562

```
556 Захват лямбды — [this]
557 Если (NumStreamers == 0)
559   Вызывает this->SignallingServer->Stop()
560   Вызывает this->SignallingServer.Reset()
```

<a id="sym-466675"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 570 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE(bool bIsSimulating)
```

AST · строки 570–635

```
572 Если (!UPixelStreaming2PluginSettings::CVarAutoStreamPIE.GetValueOnAnyThread())
574   Завершает вызов без значения
577 Объявляет — IPixelStreaming2Module& Module = IPixelStreaming2Module::Get();
578 Записывает в PIEStreamer значение Module.CreateStreamer(Module.GetDefaultStreamerID())
580 Если (PIEStreamer->GetConnectionURL().IsEmpty())
583   Вызывает PIEStreamer->SetConnectionURL(FString::Printf(TEXT("%s:%d"), *SignallingDomain, StreamerPort))
586 Если (!UPixelStreaming2PluginSettings::CVarEditorUseRemoteSignallingServer.GetValueOnAnyThread())
588   Вызывает StartSignalling()
592 Вызывает PIEStreamer->OnStreamingStarted().AddLambda([this](IPixelStreaming2Streamer* Streamer) { DisableCPUThrottlingSetting(); })
595 Вызывает PIEStreamer->OnStreamingStopped().AddLambda([this](IPixelStreaming2Streamer* Streamer) { if (!IsEngineExitRequested()) { RestoreCPUThrottlingSetting(); } })
602 Вызывает PIEStreamer->SetVideoProducer(FVideoProducerPIEViewport::Create())
604 Объявляет — TSharedPtr<IPixelStreaming2InputHandler> InputHandler = PIEStreamer->GetInputHandler().Pin();
605 Если (!InputHandler.IsValid())
607   Завершает вызов без значения
610 Объявляет — UGameViewportClient* Viewport = nullptr;
612 Перебор — for (const FWorldContext& Context : GEditor->GetWorldContexts())
614   Если (Context.WorldType == EWorldType::PIE && Context.World())
616     Объявляет — ENetMode NetMode = Context.World()->GetNetMode();
617     Если (NetMode == NM_Client || NetMode == NM_Standalone)
619       Записывает в Viewport значение Context.GameViewport
620       Выходит из ближайшего цикла или switch — break;
625 Если (!Viewport)
627   Вызывает UE_LOGFMT(LogPixelStreaming2Editor, Warning, "Failed to get PIE viewport. PIE streamer will not stream!")
628   Завершает вызов без значения
631 Вызывает InputHandler->SetTargetViewport(Viewport->GetGameViewportWidget())
632 Вызывает InputHandler->SetTargetWindow(Viewport->GetWindow())
633 Вызывает InputHandler->SetInputType(EPixelStreaming2InputType::RouteToWindow)
634 Вызывает PIEStreamer->StartStreaming()
```

<a id="sym-466676"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE::__anonb7e4f0ec0f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 592 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE::__anonb7e4f0ec0f02(IPixelStreaming2Streamer* Streamer)
```

Лямбда AST · строки 592–594

```
592 Захват лямбды — [this]
593 Вызывает DisableCPUThrottlingSetting()
```

<a id="sym-466677"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE::__anonb7e4f0ec1002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 595 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE::__anonb7e4f0ec1002(IPixelStreaming2Streamer* Streamer)
```

Лямбда AST · строки 595–600

```
595 Захват лямбды — [this]
596 Если (!IsEngineExitRequested())
598   Вызывает RestoreCPUThrottlingSetting()
```

<a id="sym-466678"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnEndPIE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.cpp, строка 637 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnEndPIE(bool bIsSimulating)
```

AST · строки 637–648

```
639 Если (PIEStreamer)
641   Вызывает PIEStreamer->StopStreaming()
644   Вызывает IPixelStreaming2Module::Get().DeleteStreamer(PIEStreamer)
647 Вызывает StopSignalling(false)
```

<a id="sym-466679"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 18 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466643)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-466680"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 19 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466647)

<a id="sym-466681"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 21 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartStreaming(EPixelStreaming2EditorStreamTypes InStreamType)
```

[Разбор связанной реализации](symbols-0467.md#sym-466653)

<a id="sym-466682"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 22 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopStreaming()
```

[Разбор связанной реализации](symbols-0467.md#sym-466657)

<a id="sym-466683"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 24 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StartSignalling()
```

[Разбор связанной реализации](symbols-0467.md#sym-466658)

<a id="sym-466684"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 25 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignalling(bool bForce)
```

[Разбор связанной реализации](symbols-0467.md#sym-466660)

<a id="sym-466685"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 26 · prototype

```
TSharedPtr<UE::PixelStreaming2Servers::IServer> UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingServer()
```

[Разбор связанной реализации](symbols-0467.md#sym-466661)

<a id="sym-466686"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 28 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

[Разбор связанной реализации](symbols-0467.md#sym-466662)

<a id="sym-466687"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingDomain

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 29 · function

```
FString UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSignallingDomain()
```

AST · строки 29–29

```
29 Возвращает SignallingDomain
```

<a id="sym-466688"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 30 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetStreamerPort(int32 InStreamerPort)
```

[Разбор связанной реализации](symbols-0467.md#sym-466663)

<a id="sym-466689"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 31 · function

```
int32 UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetStreamerPort()
```

AST · строки 31–31

```
31 Возвращает StreamerPort
```

<a id="sym-466690"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetViewerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 32 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetViewerPort(int32 InViewerPort)
```

[Разбор связанной реализации](symbols-0467.md#sym-466664)

<a id="sym-466691"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetViewerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 33 · function

```
int32 UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetViewerPort()
```

AST · строки 33–33

```
33 Возвращает ViewerPort
```

<a id="sym-466692"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 34 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetServeHttps(bool bServeHttps)
```

[Разбор связанной реализации](symbols-0467.md#sym-466665)

<a id="sym-466693"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 35 · function

```
bool UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetServeHttps()
```

AST · строки 35–35

```
35 Возвращает bServeHttps
```

<a id="sym-466694"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 36 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLCertificatePath(const FString & Path)
```

[Разбор связанной реализации](symbols-0467.md#sym-466666)

<a id="sym-466695"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 37 · function

```
FString UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSSLCertificatePath()
```

AST · строки 37–37

```
37 Возвращает SSLCertificatePath
```

<a id="sym-466696"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 38 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::SetSSLPrivateKeyPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0467.md#sym-466667)

<a id="sym-466697"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 39 · function

```
FString UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetSSLPrivateKeyPath()
```

AST · строки 39–39

```
39 Возвращает SSLPrivateKeyPath
```

<a id="sym-466698"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetEditorStreamerID

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 42 · function

```
FString UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::GetEditorStreamerID() const
```

AST · строки 42–42

```
42 Возвращает EditorStreamerID
```

<a id="sym-466699"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 45 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::InitEditorStreaming(IPixelStreaming2RTCModule & Module)
```

[Разбор связанной реализации](symbols-0467.md#sym-466648)

<a id="sym-466700"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ParseResolution

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 46 · prototype

```
bool UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY)
```

[Разбор связанной реализации](symbols-0467.md#sym-466668)

<a id="sym-466701"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::MaybeResizeEditor

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 47 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::MaybeResizeEditor(TSharedPtr<SWindow> RootWindow)
```

[Разбор связанной реализации](symbols-0467.md#sym-466669)

<a id="sym-466702"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::DisableCPUThrottlingSetting

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 48 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::DisableCPUThrottlingSetting()
```

[Разбор связанной реализации](symbols-0467.md#sym-466671)

<a id="sym-466703"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::RestoreCPUThrottlingSetting

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 49 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::RestoreCPUThrottlingSetting(bool bForce=false)
```

[Разбор связанной реализации](symbols-0467.md#sym-466670)

<a id="sym-466704"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 50 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::StopSignallingAfterFrames(uint8 FrameDelay)
```

[Разбор связанной реализации](symbols-0467.md#sym-466672)

<a id="sym-466705"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 53 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0467.md#sym-466675)

<a id="sym-466706"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnEndPIE

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2EditorModule.h, строка 54 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2EditorModule::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0467.md#sym-466678)

<a id="sym-466707"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Initialize

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 14 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Style::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-466708"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Shutdown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 23 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Style::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-466709"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::GetStyleSetName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 30 · function

```
FName UE::EditorPixelStreaming2::FPixelStreaming2Style::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName StyleSetName(TEXT("PixelStreaming2Style"));
33 Возвращает StyleSetName
```

<a id="sym-466710"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 40 · function

```
TSharedRef<FSlateStyleSet> UE::EditorPixelStreaming2::FPixelStreaming2Style::Create()
```

AST · строки 40–46

```
42 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("PixelStreaming2Style"));
43 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("PixelStreaming2")->GetBaseDir() / TEXT("Resources"))
44 Вызывает Style->Set("PixelStreaming2.Icon", new IMAGE_BRUSH_SVG("PixelStreaming2_16", Icon16x16))
45 Возвращает Style
```

<a id="sym-466711"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::ReloadTextures

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 48 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Style::ReloadTextures()
```

AST · строки 48–54

```
50 Если (FSlateApplication::IsInitialized())
52   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-466712"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Style::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Style.cpp, строка 56 · function

```
FSlateStyleSet & UE::EditorPixelStreaming2::FPixelStreaming2Style::Get()
```

Границы Ctags · строки 56–59

```
58 Возвращает *StyleInstance
```

<a id="sym-466713"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2Toolbar,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466714"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2Toolbar)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466715"></a>

## SetCodec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 27 · function

```
void SetCodec(EVideoCodec Codec)
```

AST · строки 27–30

```
29 Вызывает UPixelStreaming2PluginSettings::CVarEncoderCodec.AsVariable()->SetWithCurrentPriority(*UE::PixelStreaming2::GetCVarStringFromEnum(Codec))
```

<a id="sym-466716"></a>

## GetCodec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 32 · function

```
EVideoCodec GetCodec()
```

AST · строки 32–35

```
34 Возвращает UE::PixelStreaming2::GetEnumFromCVar<EVideoCodec>(UPixelStreaming2PluginSettings::CVarEncoderCodec)
```

<a id="sym-466717"></a>

## SetUseRemoteSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 37 · function

```
void SetUseRemoteSignallingServer(bool UseRemoteSignallingServer)
```

AST · строки 37–40

```
39 Вызывает UPixelStreaming2PluginSettings::CVarEditorUseRemoteSignallingServer.AsVariable()->SetWithCurrentPriority(UseRemoteSignallingServer)
```

<a id="sym-466718"></a>

## GetUseRemoteSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 42 · function

```
bool GetUseRemoteSignallingServer()
```

Возвращает результат UPixelStreaming2PluginSettings::CVarEditorUseRemoteSignallingServer.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UPixelStreaming2PluginSettings::CVarEditorUseRemoteSignallingServer.GetValueOnAnyThread()
```

<a id="sym-466719"></a>

## SetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 47 · function

```
void SetServeHttps(bool bServeHttps)
```

AST · строки 47–50

```
49 Вызывает IPixelStreaming2EditorModule::Get().SetServeHttps(bServeHttps)
```

<a id="sym-466720"></a>

## GetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 52 · function

```
bool GetServeHttps()
```

AST · строки 52–55

```
54 Возвращает IPixelStreaming2EditorModule::Get().GetServeHttps()
```

<a id="sym-466721"></a>

## SetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 57 · function

```
void SetSSLCertificatePath(const FString & Path)
```

AST · строки 57–60

```
59 Вызывает IPixelStreaming2EditorModule::Get().SetSSLCertificatePath(Path)
```

<a id="sym-466722"></a>

## GetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 62 · function

```
FString GetSSLCertificatePath()
```

AST · строки 62–65

```
64 Возвращает IPixelStreaming2EditorModule::Get().GetSSLCertificatePath()
```

<a id="sym-466723"></a>

## SetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 67 · function

```
void SetSSLPrivateKeyPath(const FString & Path)
```

AST · строки 67–70

```
69 Вызывает IPixelStreaming2EditorModule::Get().SetSSLPrivateKeyPath(Path)
```

<a id="sym-466724"></a>

## GetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 72 · function

```
FString GetSSLPrivateKeyPath()
```

AST · строки 72–75

```
74 Возвращает IPixelStreaming2EditorModule::Get().GetSSLPrivateKeyPath()
```

<a id="sym-466725"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 79 · function

```
TSharedRef<SWidget> UE::EditorPixelStreaming2::CreateTextboxWithFileSelector(const FString & Label,float MaxWidth,TFunction<FString ()> GetTextLambda,TFunction<void (const FText &)> OnTextChangedLambda,TFunction<void (const FText &,const ETextCommit::Type)> OnTextCommittedLambda,TFunction<void ()> OnClickedLambda,TFunction<EVisibility ()> GetVisibilityLambda,TFunction<bool ()> IsEnabledLambda)
```

AST · строки 79–128

```
81 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .Visibility_Lambda([GetVisibilityLambda]() { return GetVisibilityLambda(); }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [SNew(STextBlock) .Text(FText::FromString(Label)) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f)))] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .MaxWidth(MaxWidth) [SNew(SEditableTextBox) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .Text_Lambda([GetTextLambda]() { return FText::FromString(GetTextLambda()); }) .OnTextChanged_Lambda([OnTextChangedLambda](const FText& Text) { OnTextChangedLambda(Text); }) .OnTextCommitted_Lambda([OnTextCommittedLambda](const FText& Text, const ETextCommit::Type CommitType) { OnTextCommittedLambda(Text, CommitType); }) .IsEnabled_Lambda([IsEnabledLambda]() { return IsEnabledLambda(); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [SNew(SButton) .OnClicked_Lambda([OnClickedLambda]() { OnClickedLambda(); return FReply::Handled(); }) .IsEnabled_Lambda([IsEnabledLambda]() { return IsEnabledLambda(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) .ColorAndOpacity(FSlateColor::UseForeground())]];
127 Возвращает Widget
```

<a id="sym-466726"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 82 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20102()
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [GetVisibilityLambda]
83 Возвращает GetVisibilityLambda()
```

<a id="sym-466727"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 98 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20202()
```

Лямбда AST · строки 98–100

```
98 Захват лямбды — [GetTextLambda]
99 Возвращает FText::FromString(GetTextLambda())
```

<a id="sym-466728"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 101 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20302(const FText& Text)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [OnTextChangedLambda]
102 Вызывает OnTextChangedLambda(Text)
```

<a id="sym-466729"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 104 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20402(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — [OnTextCommittedLambda]
105 Вызывает OnTextCommittedLambda(Text, CommitType)
```

<a id="sym-466730"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 107 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20502()
```

Лямбда AST · строки 107–109

```
107 Захват лямбды — [IsEnabledLambda]
108 Возвращает IsEnabledLambda()
```

<a id="sym-466731"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 115 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20602()
```

Лямбда AST · строки 115–118

```
115 Захват лямбды — [OnClickedLambda]
116 Вызывает OnClickedLambda()
117 Возвращает FReply::Handled()
```

<a id="sym-466732"></a>

## UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 119 · function

```
UE::EditorPixelStreaming2::CreateTextboxWithFileSelector::__anon674d15b20702()
```

Лямбда AST · строки 119–121

```
119 Захват лямбды — [IsEnabledLambda]
120 Возвращает IsEnabledLambda()
```

<a id="sym-466733"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 130 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar()
```

AST · строки 130–278

```
132 Вызывает FPixelStreaming2Commands::Register()
134 Записывает в PluginCommands значение MakeShared<FUICommandList>()
136 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().ExternalSignalling, FExecuteAction::CreateLambda([]() { SetUseRemoteSignallingServer(!GetUseRemoteSignallingServer()); IPixelStreaming2EditorModule::Get().StopSignalling(true); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); if (!SignallingServer.IsValid() || !SignallingServer->HasLaunched()) { return true; } return false; }), FIsActionChecked::CreateLambda([]() { return GetUseRemoteSignallingServer(); }))
154 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().ServeHttps, FExecuteAction::CreateLambda([]() { SetServeHttps(!GetServeHttps()); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); if (!SignallingServer.IsValid() || !SignallingServer->HasLaunched()) { return true; } return false; }), FIsActionChecked::CreateLambda([]() { return GetServeHttps(); }))
171 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().StreamLevelEditor, FExecuteAction::CreateLambda([]() { IPixelStreaming2EditorModule::Get().StartStreaming(EPixelStreaming2EditorStreamTypes::LevelEditorViewport); }), FCanExecuteAction::CreateLambda([] { FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get()); if (TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID())) { return !Streamer->IsStreaming(); } return false; }))
185 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().StreamEditor, FExecuteAction::CreateLambda([]() { IPixelStreaming2EditorModule::Get().StartStreaming(EPixelStreaming2EditorStreamTypes::Editor); }), FCanExecuteAction::CreateLambda([] { FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get()); if (TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID())) { return !Streamer->IsStreaming(); } return false; }))
199 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().StartSignalling, FExecuteAction::CreateLambda([]() { IPixelStreaming2EditorModule::Get().StartSignalling(); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); if (!SignallingServer.IsValid() || !SignallingServer->HasLaunched()) { return true; } return false; }))
213 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().StopSignalling, FExecuteAction::CreateLambda([]() { IPixelStreaming2EditorModule::Get().StopSignalling(true); }), FCanExecuteAction::CreateLambda([] { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); if (SignallingServer.IsValid() && SignallingServer->HasLaunched()) { return true; } return false; }))
227 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().VP8, FExecuteAction::CreateLambda([]() { SetCodec(EVideoCodec::VP8); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([]() { return GetCodec() == EVideoCodec::VP8; }))
239 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().VP9, FExecuteAction::CreateLambda([]() { SetCodec(EVideoCodec::VP9); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([]() { return GetCodec() == EVideoCodec::VP9; }))
251 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().H264, FExecuteAction::CreateLambda([]() { SetCodec(EVideoCodec::H264); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigH264>(); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return GetCodec() == EVideoCodec::H264; }))
264 Вызывает PluginCommands->MapAction( FPixelStreaming2Commands::Get().AV1, FExecuteAction::CreateLambda([]() { SetCodec(EVideoCodec::AV1); }), FCanExecuteAction::CreateLambda([] { bool bCanChangeCodec = UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigAV1>(); return bCanChangeCodec; }), FIsActionChecked::CreateLambda([]() { return GetCodec() == EVideoCodec::AV1; }))
277 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPixelStreaming2Toolbar::RegisterMenus))
```

<a id="sym-466734"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 138 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20802()
```

Лямбда AST · строки 138–141

```
138 Захват лямбды — []
139 Вызывает SetUseRemoteSignallingServer(!GetUseRemoteSignallingServer())
140 Вызывает IPixelStreaming2EditorModule::Get().StopSignalling(true)
```

<a id="sym-466735"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 142 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20902
```

Лямбда AST · строки 142–149

```
142 Захват лямбды — []
143 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
144 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
146   Возвращает true
148 Возвращает false
```

<a id="sym-466736"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 150 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20a02()
```

Лямбда AST · строки 150–152

```
150 Захват лямбды — []
151 Возвращает GetUseRemoteSignallingServer()
```

<a id="sym-466737"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 156 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20b02()
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — []
157 Вызывает SetServeHttps(!GetServeHttps())
```

<a id="sym-466738"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 159 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20c02
```

Лямбда AST · строки 159–166

```
159 Захват лямбды — []
160 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
161 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
163   Возвращает true
165 Возвращает false
```

<a id="sym-466739"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 167 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20d02()
```

Лямбда AST · строки 167–169

```
167 Захват лямбды — []
168 Возвращает GetServeHttps()
```

<a id="sym-466740"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 173 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20e02()
```

Лямбда AST · строки 173–175

```
173 Захват лямбды — []
174 Вызывает IPixelStreaming2EditorModule::Get().StartStreaming(EPixelStreaming2EditorStreamTypes::LevelEditorViewport)
```

<a id="sym-466741"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 176 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b20f02
```

Лямбда AST · строки 176–183

```
176 Захват лямбды — []
177 Объявляет — FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get());
178 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID()))
180   Возвращает !Streamer->IsStreaming()
182 Возвращает false
```

<a id="sym-466742"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 187 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21002()
```

Лямбда AST · строки 187–189

```
187 Захват лямбды — []
188 Вызывает IPixelStreaming2EditorModule::Get().StartStreaming(EPixelStreaming2EditorStreamTypes::Editor)
```

<a id="sym-466743"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 190 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21102
```

Лямбда AST · строки 190–197

```
190 Захват лямбды — []
191 Объявляет — FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get());
192 Если (TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID()))
194   Возвращает !Streamer->IsStreaming()
196 Возвращает false
```

<a id="sym-466744"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 201 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21202()
```

Лямбда AST · строки 201–203

```
201 Захват лямбды — []
202 Вызывает IPixelStreaming2EditorModule::Get().StartSignalling()
```

<a id="sym-466745"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 204 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21302
```

Лямбда AST · строки 204–211

```
204 Захват лямбды — []
205 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
206 Если (!SignallingServer.IsValid() || !SignallingServer->HasLaunched())
208   Возвращает true
210 Возвращает false
```

<a id="sym-466746"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 215 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21402()
```

Лямбда AST · строки 215–217

```
215 Захват лямбды — []
216 Вызывает IPixelStreaming2EditorModule::Get().StopSignalling(true)
```

<a id="sym-466747"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 218 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21502
```

Лямбда AST · строки 218–225

```
218 Захват лямбды — []
219 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
220 Если (SignallingServer.IsValid() && SignallingServer->HasLaunched())
222   Возвращает true
224 Возвращает false
```

<a id="sym-466748"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 229 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21602()
```

Лямбда AST · строки 229–231

```
229 Захват лямбды — []
230 Вызывает SetCodec(EVideoCodec::VP8)
```

<a id="sym-466749"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 232 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21702
```

Лямбда AST · строки 232–234

```
232 Захват лямбды — []
233 Возвращает true
```

<a id="sym-466750"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 235 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21802()
```

Лямбда AST · строки 235–237

```
235 Захват лямбды — []
236 Возвращает GetCodec() == EVideoCodec::VP8
```

<a id="sym-466751"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 241 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21902()
```

Лямбда AST · строки 241–243

```
241 Захват лямбды — []
242 Вызывает SetCodec(EVideoCodec::VP9)
```

<a id="sym-466752"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 244 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21a02
```

Лямбда AST · строки 244–246

```
244 Захват лямбды — []
245 Возвращает true
```

<a id="sym-466753"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 247 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21b02()
```

Лямбда AST · строки 247–249

```
247 Захват лямбды — []
248 Возвращает GetCodec() == EVideoCodec::VP9
```

<a id="sym-466754"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 253 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21c02()
```

Лямбда AST · строки 253–255

```
253 Захват лямбды — []
254 Вызывает SetCodec(EVideoCodec::H264)
```

<a id="sym-466755"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 256 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21d02
```

Лямбда AST · строки 256–259

```
256 Захват лямбды — []
257 Объявляет — bool bCanChangeCodec = UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigH264>();
258 Возвращает bCanChangeCodec
```

<a id="sym-466756"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 260 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21e02()
```

Лямбда AST · строки 260–262

```
260 Захват лямбды — []
261 Возвращает GetCodec() == EVideoCodec::H264
```

<a id="sym-466757"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 266 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b21f02()
```

Лямбда AST · строки 266–268

```
266 Захват лямбды — []
267 Вызывает SetCodec(EVideoCodec::AV1)
```

<a id="sym-466758"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b22002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 269 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b22002
```

Лямбда AST · строки 269–272

```
269 Захват лямбды — []
270 Объявляет — bool bCanChangeCodec = UE::PixelStreaming2::IsEncoderSupported<FVideoEncoderConfigAV1>();
271 Возвращает bCanChangeCodec
```

<a id="sym-466759"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b22102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 273 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar::__anon674d15b22102()
```

Лямбда AST · строки 273–275

```
273 Захват лямбды — []
274 Возвращает GetCodec() == EVideoCodec::AV1
```

<a id="sym-466760"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::~FPixelStreaming2Toolbar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 280 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::~FPixelStreaming2Toolbar()
```

Передаёт управление FPixelStreaming2Commands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает FPixelStreaming2Commands::Unregister()
```

<a id="sym-466761"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 285 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus()
```

AST · строки 285–340

```
287 Если (!GetDefault<UPixelStreaming2PluginSettings>()->EnablePixelStreamingToolbar)
289   Завершает вызов без значения
292 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
294 Объявляет — UToolMenu* CustomToolBar = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
296 Объявляет — FToolMenuSection& Section = CustomToolBar->AddSection("PixelStreaming2");
297 Вызывает Section.AddSeparator("PixelStreaming2Seperator")
300 Объявляет — FToolMenuEntry SettingsEntry = FToolMenuEntry::InitComboButton( "PixelStreaming2Menus", FUIAction(), FOnGetContent::CreateLambda( [&]() { FMenuBuilder MenuBuilder(false, PluginCommands, MakeShared<FExtender>(), false, &FCoreStyle::Get(), false); // Use external signalling server option MenuBuilder.BeginSection("Signalling Server Location", LOCTEXT("PixelStreaming2SSLocation", "Signalling Server Location")); MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().ExternalSignalling); MenuBuilder.EndSection(); // Embedded Signalling Server Config (streamer port & http port) RegisterEmbeddedSignallingServerConfig(MenuBuilder); // Signalling Server Viewer URLs RegisterSignallingServerURLs(MenuBuilder); // Remote Signalling Server Config (URL) RegisterRemoteSignallingServerConfig(MenuBuilder); // Pixel Streaming streamer controls RegisterStreamerControls(MenuBuilder); // Codec Config RegisterCodecConfig(MenuBuilder); return MenuBuilder.MakeWidget(); }), LOCTEXT("PixelStreaming2Menu", "Pixel Streaming 2"), LOCTEXT("PixelStreaming2MenuTooltip", "Configure Pixel Streaming"), FSlateIcon(FPixelStreaming2Style::GetStyleSetName(), "PixelStreaming2.Icon"), false, "PixelStreaming2Menu");
334 Записывает в SettingsEntry.StyleNameOverride значение "CalloutToolbar"
335 Вызывает SettingsEntry.SetCommandList(PluginCommands)
336 Вызывает Section.AddEntry(SettingsEntry)
```

<a id="sym-466762"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus::__anon674d15b22202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 304 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus::__anon674d15b22202()
```

Лямбда AST · строки 304–328

```
304 Захват лямбды — [&]
305 Объявляет — FMenuBuilder MenuBuilder(false, PluginCommands, MakeShared<FExtender>(), false, &FCoreStyle::Get(), false);
308 Вызывает MenuBuilder.BeginSection("Signalling Server Location", LOCTEXT("PixelStreaming2SSLocation", "Signalling Server Location"))
309 Вызывает MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().ExternalSignalling)
310 Вызывает MenuBuilder.EndSection()
313 Вызывает RegisterEmbeddedSignallingServerConfig(MenuBuilder)
316 Вызывает RegisterSignallingServerURLs(MenuBuilder)
319 Вызывает RegisterRemoteSignallingServerConfig(MenuBuilder)
322 Вызывает RegisterStreamerControls(MenuBuilder)
325 Вызывает RegisterCodecConfig(MenuBuilder)
327 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-466763"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 342 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 342–540

```
344 Вызывает MenuBuilder.BeginSection( "Signalling Server Options", LOCTEXT("PixelStreaming2EmbeddedSSOptions", "Embedded Signalling Server Options"), TAttribute<EVisibility>::Create([]() { return !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }))
353 Вызывает MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().ServeHttps, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([]() { // Visibility lambda TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }) )
368 Объявляет — TSharedRef<SWidget> SSLCertificateInputBlock = CreateTextboxWithFileSelector( TEXT("SSL Certificate: "), // Label 150, // MaxWidth []() { return GetSSLCertificatePath(); }, // GetTextLambda [](const FText& Text) { SetSSLCertificatePath(Text.ToString()); }, // OnTextChangedLambda [](const FText& Text, const ETextCommit::Type CommitType) { SetSSLCertificatePath(Text.ToString()); }, // OnTextCommittedLambda [this]() { OnOpenFileBrowserClicked(EFileType::Certificate); }, // OnClickedLambda []() { return !GetUseRemoteSignallingServer() &&GetServeHttps() ? EVisibility::Visible : EVisibility::Collapsed; }, // GetVisibilityLambda []() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !(SignallingServer.IsValid() && SignallingServer->HasLaunched()); } // IsEnabledLambda );
381 Вызывает MenuBuilder.AddWidget(SSLCertificateInputBlock, FText(), true)
383 Объявляет — TSharedRef<SWidget> SSLPrivateKeyInputBlock = CreateTextboxWithFileSelector( TEXT("SSL Private Key: "), // Label 150, // MaxWidth []() { return GetSSLPrivateKeyPath(); }, // GetTextLambda [](const FText& Text) { SetSSLPrivateKeyPath(Text.ToString()); }, // OnTextChangedLambda [](const FText& Text, const ETextCommit::Type CommitType) { SetSSLPrivateKeyPath(Text.ToString()); }, // OnTextCommittedLambda [this]() { OnOpenFileBrowserClicked(EFileType::PrivateKey); }, // OnClickedLambda []() { return !GetUseRemoteSignallingServer() && GetServeHttps() ? EVisibility::Visible : EVisibility::Collapsed; }, // GetVisibilityLambda []() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !(SignallingServer.IsValid() && SignallingServer->HasLaunched()); } // IsEnabledLambda );
396 Вызывает MenuBuilder.AddWidget(SSLPrivateKeyInputBlock, FText(), true)
398 Объявляет — TSharedRef<SWidget> StreamerPortInputBlock = SNew(SHorizontalBox) .Visibility_Lambda([]() { return !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Streamer Port: "))) .ToolTipText(LOCTEXT("PixelStreaming2StreamerPortTooltip", "The port the signalling server will listen for streamer connections on.")) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int32>) .MinValue(1) .Value_Lambda([]() { return IPixelStreaming2EditorModule::Get().GetStreamerPort(); }) .OnValueChanged_Lambda([](int32 InStreamerPort) { IPixelStreaming2EditorModule::Get().SetStreamerPort(InStreamerPort); }) .OnValueCommitted_Lambda([](int32 InStreamerPort, ETextCommit::Type InCommitType) { IPixelStreaming2EditorModule::Get().SetStreamerPort(InStreamerPort); }) .IsEnabled_Lambda([]() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !(SignallingServer.IsValid() && SignallingServer->HasLaunched()); }) ];
431 Вызывает MenuBuilder.AddWidget(StreamerPortInputBlock, FText(), true)
433 Объявляет — TSharedRef<SWidget> ViewerPortInputBlock = SNew(SHorizontalBox) .Visibility_Lambda([]() { return !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Viewer Port: "))) .ToolTipText(LOCTEXT("PixelStreaming2ViewerPortTooltip", "The port the signalling server will listen for viewer connections on.")) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int32>) .MinValue(1) .Value_Lambda([]() { return IPixelStreaming2EditorModule::Get().GetViewerPort(); }) .OnValueChanged_Lambda([](int32 InViewerPort) { IPixelStreaming2EditorModule::Get().SetViewerPort(InViewerPort); }) .OnValueCommitted_Lambda([](int32 InViewerPort, ETextCommit::Type InCommitType) { IPixelStreaming2EditorModule::Get().SetViewerPort(InViewerPort); }) .IsEnabled_Lambda([]() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !(SignallingServer.IsValid() && SignallingServer->HasLaunched()); }) ];
466 Вызывает MenuBuilder.AddWidget(ViewerPortInputBlock, FText(), true)
468 Объявляет — TSharedRef<SWidget> AllowedOriginsInputBlock = SNew(SHorizontalBox) .Visibility_Lambda([]() { return !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Allowed Origins: "))) .ToolTipText(LOCTEXT("PixelStreaming2AllowedOriginsTooltip", "Comma-separated list of allowed origins for WebSocket connection filtering. Supports wildcards (*). Use '*' to allow all origins.")) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .MaxWidth(200.0f) [ SNew(SEditableTextBox) .Text_Lambda([]() { return FText::FromString(UPixelStreaming2PluginSettings::CVarAllowedOrigins.GetValueOnAnyThread()); }) .OnTextChanged_Lambda([](const FText& InText) { UPixelStreaming2PluginSettings::CVarAllowedOrigins.AsVariable()->SetWithCurrentPriority(*InText.ToString()); }) .OnTextCommitted_Lambda([](const FText& InText, ETextCommit::Type InCommitType) { UPixelStreaming2PluginSettings::CVarAllowedOrigins.AsVariable()->SetWithCurrentPriority(*InText.ToString()); // Save to ini so it persists across sessions if (UPixelStreaming2PluginSettings* Settings = GetMutableDefault<UPixelStreaming2PluginSettings>()) { Settings->AllowedOrigins = InText.ToString(); Settings->SaveConfig(); } }) .IsEnabled_Lambda([]() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !(SignallingServer.IsValid() && SignallingServer->HasLaunched()); }) ];
507 Вызывает MenuBuilder.AddWidget(AllowedOriginsInputBlock, FText(), true)
509 Вызывает MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StartSignalling, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([]() { // Visibility lambda TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !GetUseRemoteSignallingServer() && !(SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed; }) )
524 Вызывает MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StopSignalling, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([]() { // Visibility lambda TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return !GetUseRemoteSignallingServer() &&(SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed; }) )
539 Вызывает MenuBuilder.EndSection()
```

<a id="sym-466764"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 347 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22302()
```

Лямбда AST · строки 347–351

```
347 Захват лямбды — []
348 Возвращает !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466765"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 360 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22402()
```

Лямбда AST · строки 360–365

```
360 Захват лямбды — []
361 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
362 Возвращает !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466766"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 371 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22502()
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — []
371 Возвращает GetSSLCertificatePath()
```

<a id="sym-466767"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 372 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22602(const FText& Text)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — []
372 Вызывает SetSSLCertificatePath(Text.ToString())
```

<a id="sym-466768"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 373 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22702(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — []
373 Вызывает SetSSLCertificatePath(Text.ToString())
```

<a id="sym-466769"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 374 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22802()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Вызывает OnOpenFileBrowserClicked(EFileType::Certificate)
```

<a id="sym-466770"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 375 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22902()
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — []
375 Возвращает !GetUseRemoteSignallingServer() &&GetServeHttps() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466771"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 376 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22a02()
```

Лямбда AST · строки 376–379

```
376 Захват лямбды — []
377 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
378 Возвращает !(SignallingServer.IsValid() && SignallingServer->HasLaunched())
```

<a id="sym-466772"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 386 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22b02()
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает GetSSLPrivateKeyPath()
```

<a id="sym-466773"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 387 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22c02(const FText& Text)
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — []
387 Вызывает SetSSLPrivateKeyPath(Text.ToString())
```

<a id="sym-466774"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 388 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22d02(const FText& Text, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Вызывает SetSSLPrivateKeyPath(Text.ToString())
```

<a id="sym-466775"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 389 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22e02()
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [this]
389 Вызывает OnOpenFileBrowserClicked(EFileType::PrivateKey)
```

<a id="sym-466776"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 390 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b22f02()
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — []
390 Возвращает !GetUseRemoteSignallingServer() && GetServeHttps() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466777"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 391 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23002()
```

Лямбда AST · строки 391–394

```
391 Захват лямбды — []
392 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
393 Возвращает !(SignallingServer.IsValid() && SignallingServer->HasLaunched())
```

<a id="sym-466778"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 399 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23102()
```

Лямбда AST · строки 399–401

```
399 Захват лямбды — []
400 Возвращает !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466779"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 417 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23202()
```

Лямбда AST · строки 417–419

```
417 Захват лямбды — []
418 Возвращает IPixelStreaming2EditorModule::Get().GetStreamerPort()
```

<a id="sym-466780"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 420 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23302(int32 InStreamerPort)
```

Лямбда AST · строки 420–422

```
420 Захват лямбды — []
421 Вызывает IPixelStreaming2EditorModule::Get().SetStreamerPort(InStreamerPort)
```

<a id="sym-466781"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 423 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23402(int32 InStreamerPort, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 423–425

```
423 Захват лямбды — []
424 Вызывает IPixelStreaming2EditorModule::Get().SetStreamerPort(InStreamerPort)
```

<a id="sym-466782"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 426 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23502()
```

Лямбда AST · строки 426–429

```
426 Захват лямбды — []
427 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
428 Возвращает !(SignallingServer.IsValid() && SignallingServer->HasLaunched())
```

<a id="sym-466783"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 434 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23602()
```

Лямбда AST · строки 434–436

```
434 Захват лямбды — []
435 Возвращает !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466784"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 452 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23702()
```

Лямбда AST · строки 452–454

```
452 Захват лямбды — []
453 Возвращает IPixelStreaming2EditorModule::Get().GetViewerPort()
```

<a id="sym-466785"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 455 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23802(int32 InViewerPort)
```

Лямбда AST · строки 455–457

```
455 Захват лямбды — []
456 Вызывает IPixelStreaming2EditorModule::Get().SetViewerPort(InViewerPort)
```

<a id="sym-466786"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 458 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23902(int32 InViewerPort, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 458–460

```
458 Захват лямбды — []
459 Вызывает IPixelStreaming2EditorModule::Get().SetViewerPort(InViewerPort)
```

<a id="sym-466787"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 461 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23a02()
```

Лямбда AST · строки 461–464

```
461 Захват лямбды — []
462 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
463 Возвращает !(SignallingServer.IsValid() && SignallingServer->HasLaunched())
```

<a id="sym-466788"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 469 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23b02()
```

Лямбда AST · строки 469–471

```
469 Захват лямбды — []
470 Возвращает !GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466789"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 487 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23c02()
```

Лямбда AST · строки 487–489

```
487 Захват лямбды — []
488 Возвращает FText::FromString(UPixelStreaming2PluginSettings::CVarAllowedOrigins.GetValueOnAnyThread())
```

<a id="sym-466790"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 490 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23d02(const FText& InText)
```

Лямбда AST · строки 490–492

```
490 Захват лямбды — []
491 Вызывает UPixelStreaming2PluginSettings::CVarAllowedOrigins.AsVariable()->SetWithCurrentPriority(*InText.ToString())
```

<a id="sym-466791"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 493 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23e02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 493–501

```
493 Захват лямбды — []
494 Вызывает UPixelStreaming2PluginSettings::CVarAllowedOrigins.AsVariable()->SetWithCurrentPriority(*InText.ToString())
496 Если (UPixelStreaming2PluginSettings* Settings = GetMutableDefault<UPixelStreaming2PluginSettings>())
498   Записывает в Settings->AllowedOrigins значение InText.ToString()
499   Вызывает Settings->SaveConfig()
```

<a id="sym-466792"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 502 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b23f02()
```

Лямбда AST · строки 502–505

```
502 Захват лямбды — []
503 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
504 Возвращает !(SignallingServer.IsValid() && SignallingServer->HasLaunched())
```

<a id="sym-466793"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b24002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 516 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b24002()
```

Лямбда AST · строки 516–521

```
516 Захват лямбды — []
517 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
518 Возвращает !GetUseRemoteSignallingServer() && !(SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466794"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b24102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 531 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig::__anon674d15b24102()
```

Лямбда AST · строки 531–536

```
531 Захват лямбды — []
532 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
533 Возвращает !GetUseRemoteSignallingServer() &&(SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466795"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 542 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 542–596

```
544 Вызывает MenuBuilder.BeginSection( "Remote Signalling Server Options", LOCTEXT("PixelStreaming2RemoteSSOptions", "Remote Signalling Server Options"), TAttribute<EVisibility>::Create([]() { return GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }))
554 Объявляет — TSharedRef<SWidget> URLInputBlock = SNew(SHorizontalBox) .Visibility_Lambda([]() { return GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(36.0f, 3.0f, 8.0f, 3.0f)) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Remote Signalling Server URL"))) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .Text_Lambda([]() { FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get()); TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID()); return FText::FromString(Streamer->GetConnectionURL()); }) .OnTextChanged_Lambda([](const FText& InText) { IPixelStreaming2Module::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->SetConnectionURL(InText.ToString()); }); }) .OnTextCommitted_Lambda([](const FText& InText, ETextCommit::Type InTextCommit) { IPixelStreaming2Module::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->SetConnectionURL(InText.ToString()); }); }) .IsEnabled_Lambda([]() { bool bCanChangeURL = true; IPixelStreaming2Module::Get().ForEachStreamer([&bCanChangeURL](TSharedPtr<IPixelStreaming2Streamer> Streamer) { bCanChangeURL &= !Streamer->IsStreaming(); }); return bCanChangeURL; })];
593 Вызывает MenuBuilder.AddWidget(URLInputBlock, FText(), true)
595 Вызывает MenuBuilder.EndSection()
```

<a id="sym-466796"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 547 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24202()
```

Лямбда AST · строки 547–551

```
547 Захват лямбды — []
548 Возвращает GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466797"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 555 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24302()
```

Лямбда AST · строки 555–557

```
555 Захват лямбды — []
556 Возвращает GetUseRemoteSignallingServer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466798"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 571 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24402()
```

Лямбда AST · строки 571–575

```
571 Захват лямбды — []
572 Объявляет — FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get());
573 Объявляет — TSharedPtr<IPixelStreaming2Streamer> Streamer = IPixelStreaming2Module::Get().FindStreamer(EditorModule.GetEditorStreamerID());
574 Возвращает FText::FromString(Streamer->GetConnectionURL())
```

<a id="sym-466799"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 576 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24502(const FText& InText)
```

Лямбда AST · строки 576–580

```
576 Захват лямбды — []
577 Вызывает IPixelStreaming2Module::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->SetConnectionURL(InText.ToString()); })
```

<a id="sym-466800"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24502::__anon674d15b24602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 577 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24502::__anon674d15b24602(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 577–579

```
577 Захват лямбды — [InText]
578 Вызывает Streamer->SetConnectionURL(InText.ToString())
```

<a id="sym-466801"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 581 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24702(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 581–585

```
581 Захват лямбды — []
582 Вызывает IPixelStreaming2Module::Get().ForEachStreamer([InText](TSharedPtr<IPixelStreaming2Streamer> Streamer) { Streamer->SetConnectionURL(InText.ToString()); })
```

<a id="sym-466802"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24702::__anon674d15b24802

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 582 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24702::__anon674d15b24802(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 582–584

```
582 Захват лямбды — [InText]
583 Вызывает Streamer->SetConnectionURL(InText.ToString())
```

<a id="sym-466803"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24902

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 586 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24902()
```

Лямбда AST · строки 586–592

```
586 Захват лямбды — []
587 Объявляет — bool bCanChangeURL = true;
588 Вызывает IPixelStreaming2Module::Get().ForEachStreamer([&bCanChangeURL](TSharedPtr<IPixelStreaming2Streamer> Streamer) { bCanChangeURL &= !Streamer->IsStreaming(); })
591 Возвращает bCanChangeURL
```

<a id="sym-466804"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24902::__anon674d15b24a02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 588 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig::__anon674d15b24902::__anon674d15b24a02(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 588–590

```
588 Захват лямбды — [&bCanChangeURL]
589 Обновляет bCanChangeURL операцией &= с !Streamer->IsStreaming()
```

<a id="sym-466805"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 598 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs(FMenuBuilder & MenuBuilder)
```

AST · строки 598–674

```
600 Объявляет — TSharedRef<SVerticalBox> AdapterBox = SNew(SVerticalBox);
602 Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
603 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(AdapterAddresses)
604 Перебор — for (TSharedPtr<FInternetAddr> AdapterAddress : AdapterAddresses)
606   Операция — AdapterBox->AddSlot() .AutoHeight() .Padding(FMargin(32.f, 3.f, 0.f, 3.f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([AdapterAddress]() { return FText::FromString(FString::Printf( TEXT("%s://%s:%d"), GetServeHttps() ? TEXT("https") : TEXT("http"), *AdapterAddress->ToString(false), IPixelStreaming2EditorModule::Get().GetViewerPort() )); }) ]
624 Вызывает MenuBuilder.BeginSection( "Signalling Server URLs", LOCTEXT("PixelStreaming2SignallingURLs", "Signalling Server URLs"), TAttribute<EVisibility>::Create([]() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return (SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed; }) )
635 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) .Visibility_Lambda([]() { TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer(); return (SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(16.0f, 3.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("SignallingTip", "The Signalling Server is running and may be accessed via the following URLs (network settings permitting):")) .WrapTextAt(400) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(32.0f, 3.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([]() { return FText::FromString( FString::Printf(TEXT("%s://127.0.0.1:%d"), GetServeHttps() ? TEXT("https") : TEXT("http"), IPixelStreaming2EditorModule::Get().GetViewerPort())); }) ] + SVerticalBox::Slot() .AutoHeight() [ AdapterBox ] , FText() // No label needed )
673 Вызывает MenuBuilder.EndSection()
```

<a id="sym-466806"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24b02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 612 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24b02()
```

Лямбда AST · строки 612–619

```
612 Захват лямбды — [AdapterAddress]
613 Возвращает FText::FromString(FString::Printf( TEXT("%s://%s:%d"), GetServeHttps() ? TEXT("https") : TEXT("http"), *AdapterAddress->ToString(false), IPixelStreaming2EditorModule::Get().GetViewerPort() ))
```

<a id="sym-466807"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24c02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 627 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24c02()
```

Лямбда AST · строки 627–632

```
627 Захват лямбды — []
628 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
629 Возвращает (SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466808"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24d02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 637 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24d02()
```

Лямбда AST · строки 637–642

```
637 Захват лямбды — []
638 Объявляет — TSharedPtr<UE::PixelStreaming2Servers::IServer> SignallingServer = IPixelStreaming2EditorModule::Get().GetSignallingServer();
639 Возвращает (SignallingServer.IsValid() && SignallingServer->HasLaunched()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466809"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24e02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 658 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs::__anon674d15b24e02()
```

Лямбда AST · строки 658–663

```
658 Захват лямбды — []
659 Возвращает FText::FromString( FString::Printf(TEXT("%s://127.0.0.1:%d"), GetServeHttps() ? TEXT("https") : TEXT("http"), IPixelStreaming2EditorModule::Get().GetViewerPort()))
```

<a id="sym-466810"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 676 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls(FMenuBuilder & MenuBuilder)
```

AST · строки 676–773

```
678 Вызывает IPixelStreaming2Module::Get().ForEachStreamer([&](TSharedPtr<IPixelStreaming2Streamer> Streamer) { FString StreamerId = Streamer->GetId(); MenuBuilder.BeginSection(FName(*StreamerId), FText::FromString(FString::Printf(TEXT("Streamer - %s"), *StreamerId))); { MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(FMargin(16.f, 3.f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([Streamer]() -> FText { if (Streamer->IsStreaming()) { FString VideoProducer = TEXT("nothing (no video input)"); if (TSharedPtr<IPixelStreaming2VideoProducer> Video = Streamer->GetVideoProducer().Pin()) { VideoProducer = Video->ToString(); } return FText::FromString(FString::Printf(TEXT("Streaming %s"), *VideoProducer)); } else { return FText::GetEmpty(); } }) .Visibility_Lambda([Streamer]() { return Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) .WrapTextAt(400) ] ] ], FText() ); FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get()); if (Streamer->GetId() == EditorModule.GetEditorStreamerID()) { MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StreamLevelEditor, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) ); MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StreamEditor, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) ); } else { MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming2_StartStreaming", "Start Streaming"), LOCTEXT("PixelStreaming2_StartStreamingToolTip", "Start this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StartStreaming(); }), NAME_None, EUserInterfaceActionType::Button, NAME_None, TAttribute<FText>(), TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) ); } MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming2_StopStreaming", "Stop Streaming"), LOCTEXT("PixelStreaming2_StopStreamingToolTip", "Stop this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StopStreaming(); }), NAME_None, EUserInterfaceActionType::Button, NAME_None, TAttribute<FText>(), TAttribute<EVisibility>::Create([Streamer]() { return Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) ); } MenuBuilder.EndSection(); })
```

<a id="sym-466811"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 678 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 678–772

```
678 Захват лямбды — [&]
679 Объявляет — FString StreamerId = Streamer->GetId();
680 Вызывает MenuBuilder.BeginSection(FName(*StreamerId), FText::FromString(FString::Printf(TEXT("Streamer - %s"), *StreamerId)))
682 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(FMargin(16.f, 3.f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([Streamer]() -> FText { if (Streamer->IsStreaming()) { FString VideoProducer = TEXT("nothing (no video input)"); if (TSharedPtr<IPixelStreaming2VideoProducer> Video = Streamer->GetVideoProducer().Pin()) { VideoProducer = Video->ToString(); } return FText::FromString(FString::Printf(TEXT("Streaming %s"), *VideoProducer)); } else { return FText::GetEmpty(); } }) .Visibility_Lambda([Streamer]() { return Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) .WrapTextAt(400) ] ] ], FText() )
721 Объявляет — FPixelStreaming2EditorModule& EditorModule = static_cast<FPixelStreaming2EditorModule&>(IPixelStreaming2EditorModule::Get());
722 Если (Streamer->GetId() == EditorModule.GetEditorStreamerID())
724   Вызывает MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StreamLevelEditor, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) )
734   Вызывает MenuBuilder.AddMenuEntry( FPixelStreaming2Commands::Get().StreamEditor, // Command NAME_None, // InExtensionHook TAttribute<FText>(), // Label override (leave empty to use default) TAttribute<FText>(), // Tooltip override (leave empty to use default) FSlateIcon(), // Icon override (leave default) NAME_None, // Tutorial highlight TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) )
744 Иначе
746   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming2_StartStreaming", "Start Streaming"), LOCTEXT("PixelStreaming2_StartStreamingToolTip", "Start this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StartStreaming(); }), NAME_None, EUserInterfaceActionType::Button, NAME_None, TAttribute<FText>(), TAttribute<EVisibility>::Create([Streamer]() { return !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) )
759 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PixelStreaming2_StopStreaming", "Stop Streaming"), LOCTEXT("PixelStreaming2_StopStreamingToolTip", "Stop this streamer"), FSlateIcon(), FExecuteAction::CreateLambda([Streamer]() { Streamer->StopStreaming(); }), NAME_None, EUserInterfaceActionType::Button, NAME_None, TAttribute<FText>(), TAttribute<EVisibility>::Create([Streamer]() { return Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed; }) )
771 Вызывает MenuBuilder.EndSection()
```

<a id="sym-466812"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25002

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 696 · function

```
FText UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25002()
```

Лямбда AST · строки 696–710

```
696 Захват лямбды — [Streamer]
697 Если (Streamer->IsStreaming())
699   Объявляет — FString VideoProducer = TEXT("nothing (no video input)");
700   Если (TSharedPtr<IPixelStreaming2VideoProducer> Video = Streamer->GetVideoProducer().Pin())
702     Записывает в VideoProducer значение Video->ToString()
704   Возвращает FText::FromString(FString::Printf(TEXT("Streaming %s"), *VideoProducer))
706 Иначе
708   Возвращает FText::GetEmpty()
```

<a id="sym-466813"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 711 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25102()
```

Лямбда AST · строки 711–713

```
711 Захват лямбды — [Streamer]
712 Возвращает Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466814"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 731 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25202()
```

Лямбда AST · строки 731–731

```
731 Захват лямбды — [Streamer]
731 Возвращает !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466815"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 741 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25302()
```

Лямбда AST · строки 741–741

```
741 Захват лямбды — [Streamer]
741 Возвращает !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466816"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 750 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25402()
```

Лямбда AST · строки 750–750

```
750 Захват лямбды — [Streamer]
750 Вызывает Streamer->StartStreaming()
```

<a id="sym-466817"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 755 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25502()
```

Лямбда AST · строки 755–755

```
755 Захват лямбды — [Streamer]
755 Возвращает !Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466818"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25602

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 763 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25602()
```

Лямбда AST · строки 763–763

```
763 Захват лямбды — [Streamer]
763 Вызывает Streamer->StopStreaming()
```

<a id="sym-466819"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25702

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 768 · function

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls::__anon674d15b24f02::__anon674d15b25702()
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [Streamer]
768 Возвращает Streamer->IsStreaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-466820"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterCodecConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 775 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterCodecConfig(FMenuBuilder & MenuBuilder)
```

AST · строки 775–785

```
777 Вызывает MenuBuilder.BeginSection("Codec", LOCTEXT("PixelStreaming2CodecSettings", "Codec"))
779 Вызывает MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().H264)
780 Вызывает MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().AV1)
781 Вызывает MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().VP8)
782 Вызывает MenuBuilder.AddMenuEntry(FPixelStreaming2Commands::Get().VP9)
784 Вызывает MenuBuilder.EndSection()
```

<a id="sym-466821"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::OnOpenFileBrowserClicked

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 787 · function

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::OnOpenFileBrowserClicked(EFileType FileType)
```

AST · строки 787–830

```
789 Объявляет — bool bFileSelected = false;
791 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
793   Объявляет — const FString Title = LOCTEXT("PixelStreaming2_FileBrowser", "Choose file").ToString();
795   Если (LastBrowsePath.IsEmpty())
797     Записывает в LastBrowsePath значение FPaths::ProjectPluginsDir()
800   Объявляет — FString Filter = TEXT("");
802   Объявляет — TArray<FString> OutFiles;
803   Записывает в bFileSelected значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, LastBrowsePath, LastBrowsePath, Filter, EFileDialogFlags::None, OutFiles)
812   Если (!OutFiles.IsEmpty())
814     Объявляет — FString OutFilename = OutFiles[0];
815     Выбор ветви — switch (FileType)
817       Ветка EFileType::Certificate
818         Вызывает UE_LOGFMT(LogPixelStreaming2Editor, Display, "Selecting certificate: {0}", OutFilename)
819         Вызывает SetSSLCertificatePath(OutFilename)
820         Выходит из ближайшего цикла или switch — break;
821       Ветка EFileType::PrivateKey
822         Вызывает UE_LOGFMT(LogPixelStreaming2Editor, Display, "Selecting private key: {0}", OutFilename)
823         Вызывает SetSSLPrivateKeyPath(OutFilename)
824         Выходит из ближайшего цикла или switch — break;
825       Ветка default
826         Вызывает checkNoEntry()
```

<a id="sym-466822"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GeneratePixelStreaming2MenuContent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.cpp, строка 832 · function

```
TSharedRef<SWidget> UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GeneratePixelStreaming2MenuContent(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 832–836

```
834 Объявляет — FToolMenuContext MenuContext(InCommandList);
835 Возвращает UToolMenus::Get()->GenerateWidget("LevelEditor.LevelEditorToolBar.AddQuickMenu", MenuContext)
```

<a id="sym-466823"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 13 · prototype

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::FPixelStreaming2Toolbar()
```

[Разбор связанной реализации](symbols-0467.md#sym-466733)

<a id="sym-466824"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::~FPixelStreaming2Toolbar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 14 · prototype

```
UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::~FPixelStreaming2Toolbar()
```

[Разбор связанной реализации](symbols-0467.md#sym-466760)

<a id="sym-466825"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 15 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::StartStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-466826"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 16 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::StopStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-466827"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GeneratePixelStreaming2MenuContent

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 17 · prototype

```
TSharedRef<SWidget> UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GeneratePixelStreaming2MenuContent(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0467.md#sym-466822)

<a id="sym-466828"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GetActiveViewportName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 18 · prototype

```
FText UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GetActiveViewportName()
```

Реализация для этой записи пока не установлена.

<a id="sym-466829"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GetActiveViewportIcon

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 19 · prototype

```
const FSlateBrush * UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::GetActiveViewportIcon()
```

Реализация для этой записи пока не установлена.

<a id="sym-466830"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 22 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterMenus()
```

[Разбор связанной реализации](symbols-0467.md#sym-466761)

<a id="sym-466831"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 23 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterEmbeddedSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0467.md#sym-466763)

<a id="sym-466832"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 24 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterRemoteSignallingServerConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0467.md#sym-466795)

<a id="sym-466833"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 25 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterSignallingServerURLs(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0467.md#sym-466805)

<a id="sym-466834"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 26 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterStreamerControls(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0467.md#sym-466810)

<a id="sym-466835"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterVCamControls

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 27 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterVCamControls(FMenuBuilder & MenuBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-466836"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterCodecConfig

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 28 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::RegisterCodecConfig(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0467.md#sym-466820)

<a id="sym-466837"></a>

## UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::OnOpenFileBrowserClicked

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/PixelStreaming2Toolbar.h, строка 36 · prototype

```
void UE::EditorPixelStreaming2::FPixelStreaming2Toolbar::OnOpenFileBrowserClicked(EFileType FileType)
```

[Разбор связанной реализации](symbols-0467.md#sym-466821)

<a id="sym-466838"></a>

## UE::EditorPixelStreaming2::DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 20 · prototype

```
UE::EditorPixelStreaming2::DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2BackBufferComposited,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466839"></a>

## UE::EditorPixelStreaming2::DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 21 · prototype

```
UE::EditorPixelStreaming2::DEFINE_LOG_CATEGORY(LogPixelStreaming2BackBufferComposited)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466840"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 23 · function

```
TSharedPtr<FVideoProducerBackBufferComposited> UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create()
```

AST · строки 23–37

```
25 Объявляет — TSharedPtr<FVideoProducerBackBufferComposited> NewInput = TSharedPtr<FVideoProducerBackBufferComposited>(new FVideoProducerBackBufferComposited());
26 Объявляет — TWeakPtr<FVideoProducerBackBufferComposited> WeakInput = NewInput;
28 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakInput]() { if (TSharedPtr<FVideoProducerBackBufferComposited> Input = WeakInput.Pin()) { FSlateApplication& SlateApplication = FSlateApplication::Get(); Input->OnBackBufferReadyToPresentHandle = SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerBackBufferComposited::OnBackBufferReady); Input->OnPreTickHandle = SlateApplication.OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerBackBufferComposited::OnPreTick); } })
36 Возвращает NewInput
```

<a id="sym-466841"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create::__anon61e65ade0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 28 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::Create::__anon61e65ade0102()
```

Лямбда AST · строки 28–34

```
28 Захват лямбды — [WeakInput]
29 Если (TSharedPtr<FVideoProducerBackBufferComposited> Input = WeakInput.Pin())
31   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
32   Записывает в Input->OnBackBufferReadyToPresentHandle значение SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerBackBufferComposited::OnBackBufferReady)
33   Записывает в Input->OnPreTickHandle значение SlateApplication.OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerBackBufferComposited::OnPreTick)
```

<a id="sym-466842"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FVideoProducerBackBufferComposited

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 39 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::FVideoProducerBackBufferComposited()
```

AST · строки 39–42

```
40 Инициализирует — : SharedFrameRect(MakeShared<FIntRect>())
41 Пустое тело функции.
```

<a id="sym-466843"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 44 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited()
```

AST · строки 44–54

```
46 Если (!IsEngineExitRequested())
48   Вызывает AsyncTask(ENamedThreads::GameThread, [OnBackBufferReadyToPresentCopy = OnBackBufferReadyToPresentHandle, OnPreTickCopy = OnPreTickHandle]() { FSlateApplication& SlateApplication = FSlateApplication::Get(); SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresentCopy); SlateApplication.OnPreTick().Remove(OnPreTickCopy); })
```

<a id="sym-466844"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited::__anon61e65ade0202

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 48 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::~FVideoProducerBackBufferComposited::__anon61e65ade0202()
```

Лямбда AST · строки 48–52

```
48 Захват лямбды — [OnBackBufferReadyToPresentCopy = OnBackBufferReadyToPresentHandle, OnPreTickCopy = OnPreTickHandle]
49 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
50 Вызывает SlateApplication.GetRenderer()->OnBackBufferReadyToPresent().Remove(OnBackBufferReadyToPresentCopy)
51 Вызывает SlateApplication.OnPreTick().Remove(OnPreTickCopy)
```

<a id="sym-466845"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 56 · function

```
void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick(float DeltaTime)
```

AST · строки 56–92

```
58 Объявляет — FScopeLock Lock(&TopLevelWindowsCriticalSection);
59 Объявляет — TArray<TSharedRef<SWindow>> TopLevelSlateWindows;
60 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(TopLevelSlateWindows)
64 Объявляет — TArray<FTexturedWindow> TempWindows = TopLevelWindows;
65 Вызывает TopLevelWindows.Empty()
67 Перебор — for (TSharedRef<SWindow> CurrentWindow : TopLevelSlateWindows)
69   Объявляет — FVector2D WindowExtent = CurrentWindow->GetPositionInScreen() - CurrentWindow->GetSizeInScreen();
72   Если (CurrentWindow->GetOpacity() == 0.f || CurrentWindow->GetSizeInScreen() == FVector2D(0, 0) || CurrentWindow->GetPositionInScreen().X > 16384 || CurrentWindow->GetPositionInScreen().X < -16384 || CurrentWindow->GetPositionInScreen().Y > 16384 || CurrentWindow->GetPositionInScreen().Y < -16384)
74     Переходит к следующей итерации — continue;
77   Вызывает TopLevelWindows.Add(FTexturedWindow(CurrentWindow->GetPositionInScreen(), CurrentWindow->GetSizeInScreen(), CurrentWindow->GetOpacity(), CurrentWindow->GetType(), &CurrentWindow.Get()))
82   Объявляет — int32 Index = TempWindows.IndexOfByPredicate([&CurrentWindow](FTexturedWindow Window) { return Window.GetOwningWindow() == &CurrentWindow.Get(); });
86   Если (Index != INDEX_NONE)
89     Вызывает TopLevelWindows[TopLevelWindows.Num() - 1].SetTexture(TempWindows[Index].GetTexture())
```

<a id="sym-466846"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick::__anon61e65ade0302

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 82 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnPreTick::__anon61e65ade0302(FTexturedWindow Window)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [&CurrentWindow]
83 Возвращает Window.GetOwningWindow() == &CurrentWindow.Get()
```

<a id="sym-466847"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 94 · function

```
void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 94–159

```
96 Объявляет — FRHITexture* FrameBuffer = ViewportProvider.GetBackBufferResource();
112 Объявляет — TSharedPtr<FVideoProducerUserData> UserData = MakeShared<FVideoProducerUserData>();
113 Записывает в UserData->ProducerName значение TEXT("FVideoProducerBackBufferComposited")
114 Записывает в UserData->ProductionBeginCycles значение FPlatformTime::Cycles64()
117 Объявляет — FScopeLock Lock(&TopLevelWindowsCriticalSection);
118 Если (TopLevelWindows.IsEmpty())
120   Завершает вызов без значения
124 Объявляет — int32 Index = TopLevelWindows.IndexOfByPredicate([&SlateWindow](FTexturedWindow Window) { return Window.GetOwningWindow() == &SlateWindow; });
126 Если (Index == INDEX_NONE)
129   Завершает вызов без значения
133 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
136 Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(FrameBuffer, TEXT("VideoProducerBackBufferCompositedInput")));
139 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(InputTexture->Desc.Extent, InputTexture->Desc.Format, FClearValueBinding::None, GetTexCreateFlags()), TEXT("VideoProducerBackBufferCompositedStaging"));
141 Вызывает TopLevelWindows[Index].SetTexture(GraphBuilder.ConvertToExternalTexture(OutputTexture))
143 Вызывает AddCopyTexturePass(GraphBuilder, InputTexture, OutputTexture)
145 Вызывает GraphBuilder.Execute()
150 Объявляет — bool bSkipComposite = TopLevelWindows.ContainsByPredicate([](FTexturedWindow Window) { return !Window.GetTexture(); });
152 Если (!bSkipComposite)
155   Вызывает CompositeWindows(UserData)
```

<a id="sym-466848"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady::__anon61e65ade0402

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 124 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady::__anon61e65ade0402(FTexturedWindow Window)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [&SlateWindow]
124 Возвращает Window.GetOwningWindow() == &SlateWindow
```

<a id="sym-466849"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady::__anon61e65ade0502

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 150 · function

```
UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::OnBackBufferReady::__anon61e65ade0502(FTexturedWindow Window)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает !Window.GetTexture()
```

<a id="sym-466850"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::CompositeWindows

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 161 · function

```
void UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::CompositeWindows(TSharedPtr<FVideoProducerUserData> UserData)
```

AST · строки 161–256

```
165 Объявляет — FIntPoint TopLeft = FIntPoint(MAX_int32, MAX_int32);
166 Объявляет — FIntPoint BottomRight = FIntPoint(MIN_int32, MIN_int32);
167 Перебор — for (FTexturedWindow& CurrentWindow : TopLevelWindows)
169   Объявляет — FIntPoint TextureExtent = VectorMin(CurrentWindow.GetTexture()->GetDesc().Extent, CurrentWindow.GetSizeInScreen().IntPoint());
170   Объявляет — FIntPoint WindowPosition = FIntPoint(CurrentWindow.GetPositionInScreen().X, CurrentWindow.GetPositionInScreen().Y);
172   Записывает в TopLeft значение VectorMin(TopLeft, WindowPosition)
174   Записывает в BottomRight значение VectorMax(BottomRight, (WindowPosition + TextureExtent))
178 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
179 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
182 Объявляет — int32 ConversionOperation = 0;
183 Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
184 Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(ConversionOperation)
186 Объявляет — TRefCountPtr<IPooledRenderTarget> OutTexture;
190 Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
194 Объявляет — FRDGTextureRef CompositedTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(VectorMin(BottomRight - TopLeft, FIntPoint(16384, 16384)), EPixelFormat::PF_B8G8R8A8, FClearValueBinding::None, GetTexCreateFlags()), TEXT("VideoProducerBackBufferCompositedCompositedTexture"));
196 Перебор — for (FTexturedWindow& CurrentWindow : TopLevelWindows)
198   Объявляет — FIntPoint WindowPosition = FIntPoint(CurrentWindow.GetPositionInScreen().X, CurrentWindow.GetPositionInScreen().Y) - TopLeft;
200   Объявляет — FRHITexture* CurrentTexture = CurrentWindow.GetTexture()->GetRHI();
202   Объявляет — FRDGTextureRef InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(CurrentTexture, TEXT("VideoProducerBackBufferCompositedStaging")));
206   Объявляет — FIntPoint Extent = VectorMin(CurrentTexture->GetDesc().Extent, CurrentWindow.GetSizeInScreen().IntPoint());
209   Если (Extent.X == 0 || Extent.Y == 0)
211     Переходит к следующей итерации — continue;
215   Объявляет — FScreenPassTextureViewport InputViewport(InputTexture, FIntRect(FIntPoint(0, 0), Extent));
216   Объявляет — FScreenPassTextureViewport OutputViewport(CompositedTexture, FIntRect(WindowPosition, WindowPosition + Extent));
219   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), Extent);
222   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
224   Объявляет — FSceneViewInitOptions ViewInitOptions;
225   Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
226   Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
227   Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
228   Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
229   Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
231   Вызывает GetRendererModule().CreateAndInitSingleView(GraphBuilder.RHICmdList, &ViewFamily, &ViewInitOptions)
232   Объявляет — const FSceneView& View = *ViewFamily.Views[0];
234   Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
235   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* PixelShaderParameters = GraphBuilder.AllocParameters<FModifyAlphaSwizzleRgbaPS::FParameters>();
236   Записывает в PixelShaderParameters->InputTexture значение InputTexture
237   Записывает в PixelShaderParameters->InputSampler значение TStaticSamplerState<SF_Point>::GetRHI()
238   Записывает в PixelShaderParameters->RenderTargets[0] значение FRenderTargetBinding{ CompositedTexture, ERenderTargetLoadAction::ELoad }
241   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("VideoProducerBackBufferCompositedSwizzle"), View, OutputViewport, InputViewport, VertexShader, PixelShader, PixelShaderParameters)
246 Вызывает GraphBuilder.QueueTextureExtraction(CompositedTexture, &OutTexture)
247 Вызывает GraphBuilder.Execute()
250 Записывает в UserData->ProductionEndCycles значение FPlatformTime::Cycles64()
251 Вызывает PushFrame(FPixelCaptureInputFrameRHI(OutTexture->GetRHI(), UserData))
254 Записывает в *SharedFrameRect.Get() значение FIntRect(TopLeft, BottomRight)
255 Вызывает OnFrameSizeChanged.Broadcast(SharedFrameRect)
```

<a id="sym-466851"></a>

## UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerBackBufferComposited.cpp, строка 258 · function

```
FString UE::EditorPixelStreaming2::FVideoProducerBackBufferComposited::ToString()
```

Возвращает результат TEXT с аргументами "the Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает TEXT("the Editor")
```

<a id="sym-466852"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerLevelEditor.cpp, строка 18 · function

```
TSharedPtr<FVideoProducerLevelEditor> UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create()
```

AST · строки 18–38

```
20 Объявляет — TSharedPtr<FVideoProducerLevelEditor> NewInput = TSharedPtr<FVideoProducerLevelEditor>(new FVideoProducerLevelEditor());
21 Объявляет — TWeakPtr<FVideoProducerLevelEditor> WeakInput = NewInput;
23 Вызывает UE::PixelStreaming2::DoOnGameThread([WeakInput]() { if (TSharedPtr<FVideoProducerLevelEditor> Input = WeakInput.Pin()) { FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer(); if(!Renderer) { return; } Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerLevelEditor::OnBackBufferReadyToPresent); FSlateApplication::Get().OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerLevelEditor::OnPreTick); } })
37 Возвращает NewInput
```

<a id="sym-466853"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create::__anon2f24873b0102

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerLevelEditor.cpp, строка 23 · function

```
UE::EditorPixelStreaming2::FVideoProducerLevelEditor::Create::__anon2f24873b0102()
```

Лямбда AST · строки 23–35

```
23 Захват лямбды — [WeakInput]
24 Если (TSharedPtr<FVideoProducerLevelEditor> Input = WeakInput.Pin())
26   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
27   Если (!Renderer)
29     Завершает вызов без значения
32   Вызывает Renderer->OnBackBufferReadyToPresent().AddSP(Input.ToSharedRef(), &FVideoProducerLevelEditor::OnBackBufferReadyToPresent)
33   Вызывает FSlateApplication::Get().OnPreTick().AddSP(Input.ToSharedRef(), &FVideoProducerLevelEditor::OnPreTick)
```

<a id="sym-466854"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ToString

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerLevelEditor.cpp, строка 40 · function

```
FString UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ToString()
```

Возвращает результат TEXT с аргументами "the Target Viewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("the Target Viewport")
```

<a id="sym-466855"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ShouldCaptureViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerLevelEditor.cpp, строка 45 · function

```
bool UE::EditorPixelStreaming2::FVideoProducerLevelEditor::ShouldCaptureViewport()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-466856"></a>

## UE::EditorPixelStreaming2::FVideoProducerLevelEditor::OnPreTick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Private/VideoProducerLevelEditor.cpp, строка 50 · function

```
void UE::EditorPixelStreaming2::FVideoProducerLevelEditor::OnPreTick(float DeltaTime)
```

AST · строки 50–73

```
52 Если (!ShouldCaptureViewport())
54   Завершает вызов без значения
57 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
58 Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
59 Если (!ActiveLevelViewport.IsValid())
61   Завершает вызов без значения
64 Записывает в TargetViewport значение ActiveLevelViewport->GetViewportWidget()
65 Если (TargetViewport.IsValid())
67   Записывает в TargetWindow значение FSlateApplication::Get().FindWidgetWindow(TargetViewport.Pin().ToSharedRef())
68   Если (TargetWindow.IsValid())
70     Вызывает CalculateCaptureRegion(TargetViewport.Pin().ToSharedRef(), TargetWindow.Pin().ToSharedRef())
```

<a id="sym-466857"></a>

## IPixelStreaming2EditorModule::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 24 · function

```
IPixelStreaming2EditorModule & IPixelStreaming2EditorModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IPixelStreaming2EditorModule>("PixelStreaming2Editor")
```

<a id="sym-466858"></a>

## IPixelStreaming2EditorModule::IsAvailable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 34 · function

```
bool IPixelStreaming2EditorModule::IsAvailable()
```

AST · строки 34–34

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreaming2Editor")
```

<a id="sym-466859"></a>

## IPixelStreaming2EditorModule::StartStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 41 · prototype

```
void IPixelStreaming2EditorModule::StartStreaming(EPixelStreaming2EditorStreamTypes InStreamType)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466860"></a>

## IPixelStreaming2EditorModule::StopStreaming

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 47 · prototype

```
void IPixelStreaming2EditorModule::StopStreaming()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466861"></a>

## IPixelStreaming2EditorModule::StartSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 53 · prototype

```
void IPixelStreaming2EditorModule::StartSignalling()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466862"></a>

## IPixelStreaming2EditorModule::StopSignalling

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 60 · prototype

```
void IPixelStreaming2EditorModule::StopSignalling(bool bForce=true)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466863"></a>

## IPixelStreaming2EditorModule::GetSignallingServer

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 67 · prototype

```
TSharedPtr<UE::PixelStreaming2Servers::IServer> IPixelStreaming2EditorModule::GetSignallingServer()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466864"></a>

## IPixelStreaming2EditorModule::SetSignallingDomain

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 74 · prototype

```
void IPixelStreaming2EditorModule::SetSignallingDomain(const FString & InSignallingDomain)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466865"></a>

## IPixelStreaming2EditorModule::GetSignallingDomain

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 81 · prototype

```
FString IPixelStreaming2EditorModule::GetSignallingDomain()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466866"></a>

## IPixelStreaming2EditorModule::SetStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 88 · prototype

```
void IPixelStreaming2EditorModule::SetStreamerPort(int32 InStreamerPort)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466867"></a>

## IPixelStreaming2EditorModule::GetStreamerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 95 · prototype

```
int32 IPixelStreaming2EditorModule::GetStreamerPort()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466868"></a>

## IPixelStreaming2EditorModule::SetViewerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 102 · prototype

```
void IPixelStreaming2EditorModule::SetViewerPort(int32 InViewerPort)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466869"></a>

## IPixelStreaming2EditorModule::GetViewerPort

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 109 · prototype

```
int32 IPixelStreaming2EditorModule::GetViewerPort()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466870"></a>

## IPixelStreaming2EditorModule::SetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 116 · prototype

```
void IPixelStreaming2EditorModule::SetServeHttps(bool bServeHttps)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466871"></a>

## IPixelStreaming2EditorModule::GetServeHttps

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 123 · prototype

```
bool IPixelStreaming2EditorModule::GetServeHttps()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466872"></a>

## IPixelStreaming2EditorModule::SetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 130 · prototype

```
void IPixelStreaming2EditorModule::SetSSLCertificatePath(const FString & Path)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466873"></a>

## IPixelStreaming2EditorModule::GetSSLCertificatePath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 137 · prototype

```
FString IPixelStreaming2EditorModule::GetSSLCertificatePath()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466874"></a>

## IPixelStreaming2EditorModule::SetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 144 · prototype

```
void IPixelStreaming2EditorModule::SetSSLPrivateKeyPath(const FString & Path)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466875"></a>

## IPixelStreaming2EditorModule::GetSSLPrivateKeyPath

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Editor/Public/IPixelStreaming2EditorModule.h, строка 151 · prototype

```
FString IPixelStreaming2EditorModule::GetSSLPrivateKeyPath()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466876"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPixelStreaming2HMD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-466877"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/Logging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPixelStreaming2HMD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-466878"></a>

## FPixelStreaming2HMD::FPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 12 · function

```
FPixelStreaming2HMD::FPixelStreaming2HMD(const FAutoRegister & AutoRegister)
```

AST · строки 12–20

```
13 Инициализирует — : FHeadMountedDisplayBase(nullptr) , FHMDSceneViewExtension(AutoRegister) , CurHmdTransform(FTransform::Identity) , WorldToMeters(100.0f) , InterpupillaryDistance(0.0f) , bStereoEnabled(true)
19 Пустое тело функции.
```

<a id="sym-466879"></a>

## FPixelStreaming2HMD::~FPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 22 · function

```
FPixelStreaming2HMD::~FPixelStreaming2HMD()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-466880"></a>

## FPixelStreaming2HMD::SetEyeViews

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 26 · function

```
void FPixelStreaming2HMD::SetEyeViews(FTransform Left,FMatrix LeftProj,FTransform Right,FMatrix RightProj,FTransform HMD)
```

AST · строки 26–108

```
29 Если (BasePosition == FVector::ZeroVector)
31   Вызывает SetBasePosition(HMD.GetLocation())
35 Вызывает SetTransform(HMD)
38 Объявляет — FTransform HMDInv = HMD.Inverse();
39 Объявляет — FTransform LeftRelative = Left * HMDInv;
40 Объявляет — FTransform RightRelative = Right * HMDInv;
43 Записывает в LeftEyePosOffset значение LeftRelative.GetLocation()
44 Записывает в RightEyePosOffset значение RightRelative.GetLocation()
46 Объявляет — float IPD = FVector::Dist(RightEyePosOffset, LeftEyePosOffset);
48 Вызывает SetInterpupillaryDistance(IPD / 100.0f)
51 Записывает в LeftEyeRotOffset значение LeftRelative.GetRotation()
52 Записывает в RightEyeRotOffset значение RightRelative.GetRotation()
55 Записывает в HFoVRads значение 2.0f * FMath::Atan(1.0f / LeftProj.M[0][0])
56 Записывает в VFoVRads значение 2.0f * FMath::Atan(1.0f / LeftProj.M[1][1])
59 Записывает в CurLeftEyeProjOffsetX значение -LeftProj.M[0][2]
60 Записывает в CurLeftEyeProjOffsetY значение -LeftProj.M[1][2]
61 Записывает в CurRightEyeProjOffsetX значение -RightProj.M[0][2]
62 Записывает в CurRightEyeProjOffsetY значение -RightProj.M[1][2]
65 Записывает в NearClip значение LeftProj.M[3][2] / (LeftProj.M[2][2] - 1)
66 Записывает в FarClip значение LeftProj.M[3][2] / (LeftProj.M[2][2] + 1)
67 Вызывает SetClippingPlanes(NearClip, FarClip)
70 Записывает в TargetAspectRatio значение tan(HFoVRads * 0.5f) / tan(VFoVRads * 0.5f)
72 Объявляет — TSharedPtr<SWindow> TargetWindow = GEngine->GameViewport->GetWindow();
73 Объявляет — FVector2f SizeInScreen = TargetWindow->GetSizeInScreen();
74 Объявляет — const float InWidth = SizeInScreen.X / 2.f;
75 Объявляет — const float InHeight = SizeInScreen.Y;
76 Объявляет — const float AspectRatio = InWidth / InHeight;
79 Если (UPixelStreaming2PluginSettings::CVarHMDMatchAspectRatio.GetValueOnAnyThread() && FMath::Abs(AspectRatio - TargetAspectRatio) > 0.01 && !bReceivedTransforms)
81   Объявляет — int TargetHeight = InHeight;
82   Объявляет — int TargetWidth = InHeight * TargetAspectRatio * 2.0f;
83   Вызывает UE_LOGF(LogPixelStreaming2HMD, Warning, "XR Pixel Streaming streaming resolution not matching remote device aspect ratio. Changing resolution to %dx%d", TargetWidth, TargetHeight)
84   Объявляет — FString ChangeResCommand = FString::Printf(TEXT("r.SetRes %dx%d"), TargetWidth, TargetHeight);
85   Вызывает GEngine->Exec(GEngine->GetWorld(), *ChangeResCommand)
89 Если (!bReceivedTransforms)
92   Вызывает UPixelStreaming2PluginSettings::CVarDecoupleFramerate->Set(false)
95   Вызывает UPixelStreaming2PluginSettings::CVarWebRTCFps->Set(90)
98   Вызывает UPixelStreaming2PluginSettings::CVarEncoderMaxQuality->Set(70)
101   Вызывает UPixelStreaming2PluginSettings::CVarCaptureUseFence->Set(false)
104   Вызывает UPixelStreaming2PluginSettings::CVarEncoderKeyframeInterval->Set(-1)
107 Записывает в bReceivedTransforms значение true
```

<a id="sym-466881"></a>

## FPixelStreaming2HMD::GetWorldToMetersScale

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 110 · function

```
float FPixelStreaming2HMD::GetWorldToMetersScale() const
```

AST · строки 110–113

```
112 Возвращает WorldToMeters
```

<a id="sym-466882"></a>

## FPixelStreaming2HMD::IsHMDEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 115 · function

```
bool FPixelStreaming2HMD::IsHMDEnabled() const
```

Возвращает результат UPixelStreaming2PluginSettings::CVarHMDEnable.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает UPixelStreaming2PluginSettings::CVarHMDEnable.GetValueOnAnyThread()
```

<a id="sym-466883"></a>

## FPixelStreaming2HMD::EnableHMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 120 · function

```
void FPixelStreaming2HMD::EnableHMD(bool enable)
```

Передаёт управление UPixelStreaming2PluginSettings::CVarHMDEnable->Set с аргументами enable, ECVF_SetByCode. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает UPixelStreaming2PluginSettings::CVarHMDEnable->Set(enable, ECVF_SetByCode)
```

<a id="sym-466884"></a>

## FPixelStreaming2HMD::GetHMDMonitorInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 125 · function

```
bool FPixelStreaming2HMD::GetHMDMonitorInfo(MonitorInfo & MonitorDesc)
```

AST · строки 125–131

```
127 Записывает в MonitorDesc.MonitorName значение "PixelStreaming2HMD"
128 Записывает в MonitorDesc.MonitorId значение 0
129 Записывает в MonitorDesc.DesktopX значение MonitorDesc.DesktopY = MonitorDesc.ResolutionX = MonitorDesc.ResolutionY = 0
130 Возвращает false
```

<a id="sym-466885"></a>

## FPixelStreaming2HMD::GetFieldOfView

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 133 · function

```
void FPixelStreaming2HMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

AST · строки 133–137

```
135 Записывает в OutHFOVInDegrees значение FMath::RadiansToDegrees(HFoVRads)
136 Записывает в OutVFOVInDegrees значение FMath::RadiansToDegrees(VFoVRads)
```

<a id="sym-466886"></a>

## FPixelStreaming2HMD::GetRelativeEyePose

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 139 · function

```
bool FPixelStreaming2HMD::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 139–159

```
141 Если (DeviceId != IXRTrackingSystem::HMDDeviceId)
143   Возвращает false
146 Если (UPixelStreaming2PluginSettings::CVarHMDApplyEyePosition.GetValueOnAnyThread())
149   Записывает в OutPosition значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyePosOffset : RightEyePosOffset
153 Если (UPixelStreaming2PluginSettings::CVarHMDApplyEyeRotation.GetValueOnAnyThread())
155   Записывает в OutOrientation значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyeRotOffset : RightEyeRotOffset
158 Возвращает false
```

<a id="sym-466887"></a>

## FPixelStreaming2HMD::EnumerateTrackedDevices

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 161 · function

```
bool FPixelStreaming2HMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 161–169

```
163 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
165   Вызывает OutDevices.Add(IXRTrackingSystem::HMDDeviceId)
166   Возвращает true
168 Возвращает false
```

<a id="sym-466888"></a>

## FPixelStreaming2HMD::SetInterpupillaryDistance

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 171 · function

```
void FPixelStreaming2HMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

Выполняет присваивание InterpupillaryDistance из NewInterpupillaryDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в InterpupillaryDistance значение NewInterpupillaryDistance
```

<a id="sym-466889"></a>

## FPixelStreaming2HMD::GetInterpupillaryDistance

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 176 · function

```
float FPixelStreaming2HMD::GetInterpupillaryDistance() const
```

AST · строки 176–179

```
178 Возвращает InterpupillaryDistance
```

<a id="sym-466890"></a>

## FPixelStreaming2HMD::GetCurrentPose

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 181 · function

```
bool FPixelStreaming2HMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

AST · строки 181–190

```
183 Если (DeviceId != IXRTrackingSystem::HMDDeviceId)
185   Возвращает false
187 Записывает в CurrentOrientation значение CurHmdTransform.GetRotation()
188 Записывает в CurrentPosition значение CurHmdTransform.GetTranslation()
189 Возвращает true
```

<a id="sym-466891"></a>

## FPixelStreaming2HMD::IsChromaAbCorrectionEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 192 · function

```
bool FPixelStreaming2HMD::IsChromaAbCorrectionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–195

```
194 Возвращает false
```

<a id="sym-466892"></a>

## FPixelStreaming2HMD::ResetOrientationAndPosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 197 · function

```
void FPixelStreaming2HMD::ResetOrientationAndPosition(float yaw)
```

AST · строки 197–201

```
199 Вызывает ResetOrientation(yaw)
200 Вызывает ResetPosition()
```

<a id="sym-466893"></a>

## FPixelStreaming2HMD::DrawDistortionMesh_RenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 203 · function

```
void FPixelStreaming2HMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

AST · строки 203–206

```
204 Пустое тело функции.
```

<a id="sym-466894"></a>

## FPixelStreaming2HMD::IsStereoEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 208 · function

```
bool FPixelStreaming2HMD::IsStereoEnabled() const
```

AST · строки 208–211

```
210 Возвращает bStereoEnabled
```

<a id="sym-466895"></a>

## FPixelStreaming2HMD::EnableStereo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 213 · function

```
bool FPixelStreaming2HMD::EnableStereo(bool stereo)
```

AST · строки 213–217

```
215 Записывает в bStereoEnabled значение stereo
216 Возвращает bStereoEnabled
```

<a id="sym-466896"></a>

## FPixelStreaming2HMD::AdjustViewRect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 219 · function

```
void FPixelStreaming2HMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

AST · строки 219–223

```
221 Записывает в SizeX значение SizeX / 2
222 Обновляет X операцией += с SizeX * ViewIndex
```

<a id="sym-466897"></a>

## FPixelStreaming2HMD::CalculateStereoViewOffset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 225 · function

```
void FPixelStreaming2HMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

AST · строки 225–261

```
227 Если (ViewIndex == INDEX_NONE)
229   Завершает вызов без значения
232 Объявляет — float OverrideIPD = UPixelStreaming2PluginSettings::CVarHMDIPD.GetValueOnAnyThread();
235 Если (!bReceivedTransforms)
237   Объявляет — float IPDCentimeters = OverrideIPD > 0.0f ? OverrideIPD : InterpupillaryDistance * 100.0f;
238   Объявляет — const float PassOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? -IPDCentimeters * 0.5f : IPDCentimeters * 0.5f;
239   Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(0, PassOffset, 0))
241 Иначе
243   Если (OverrideIPD > 0.0f)
246     Объявляет — const float EyeTranslationOffset = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? -OverrideIPD * 0.5f : OverrideIPD * 0.5f;
247     Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(0, EyeTranslationOffset, 0))
249   Иначе
249     Если (UPixelStreaming2PluginSettings::CVarHMDApplyEyePosition.GetValueOnAnyThread())
252       Обновляет ViewLocation операцией += с (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? ViewRotation.Quaternion().RotateVector(LeftEyePosOffset) : ViewRotation.Quaternion().RotateVector(RightEyePosOffset)
256   Если (UPixelStreaming2PluginSettings::CVarHMDApplyEyeRotation.GetValueOnAnyThread())
258     Обновляет ViewRotation операцией += с (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? LeftEyeRotOffset.Rotator() : RightEyeRotOffset.Rotator()
```

<a id="sym-466898"></a>

## FPixelStreaming2HMD::GetStereoProjectionMatrix

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 263 · function

```
FMatrix FPixelStreaming2HMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

AST · строки 263–308

```
266 Объявляет — float ProjOffsetX = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? CurLeftEyeProjOffsetX : CurRightEyeProjOffsetX;
267 Объявляет — float ProjOffsetY = (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? CurLeftEyeProjOffsetY : CurRightEyeProjOffsetY;
271 Объявляет — float OverrideProjectionOffsetX = UPixelStreaming2PluginSettings::CVarHMDProjectionOffsetX.GetValueOnAnyThread();
272 Объявляет — float OverrideProjectionOffsetY = UPixelStreaming2PluginSettings::CVarHMDProjectionOffsetY.GetValueOnAnyThread();
274 Если (OverrideProjectionOffsetX >= 0.0f)
276   Записывает в ProjOffsetX значение (ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE) ? OverrideProjectionOffsetX : -OverrideProjectionOffsetX
278 Если (OverrideProjectionOffsetY >= 0.0f)
280   Записывает в ProjOffsetY значение OverrideProjectionOffsetY
284 Объявляет — const float HFoVOverride = UPixelStreaming2PluginSettings::CVarHMDHFOV.GetValueOnAnyThread();
285 Объявляет — const float VFoVOverride = UPixelStreaming2PluginSettings::CVarHMDVFOV.GetValueOnAnyThread();
287 Объявляет — const float HalfVFov = VFoVOverride > 0.0f ? FMath::DegreesToRadians(VFoVOverride) * 0.5f : VFoVRads * 0.5f;
288 Объявляет — const float HalfHFov = HFoVOverride > 0.0f ? FMath::DegreesToRadians(HFoVOverride) * 0.5f : HFoVRads * 0.5f;
290 Объявляет — const float InNearZ = GNearClippingPlane;
291 Объявляет — const float TanHalfHFov = tan(HalfHFov);
292 Объявляет — const float TanHalfVFov = tan(HalfVFov);
293 Объявляет — const float XS = 1.0f / TanHalfHFov;
294 Объявляет — const float YS = 1.0f / TanHalfVFov;
297 Объявляет — const FTranslationMatrix OffCenterProjection = FTranslationMatrix(FVector(ProjOffsetX, ProjOffsetY, 0));
298 Объявляет — const float ZNear = GNearClippingPlane_RenderThread;
300 Объявляет — FMatrix ProjMatrix = FMatrix( FPlane(XS, 0.0f, 0.0f, 0.0f), FPlane(0.0f, YS, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0f), FPlane(0.0f, 0.0, ZNear, 0.0f));
306 Объявляет — const FMatrix OutMatrix = ProjMatrix * OffCenterProjection;
307 Возвращает OutMatrix
```

<a id="sym-466899"></a>

## FPixelStreaming2HMD::GetEyeRenderParams_RenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 310 · function

```
void FPixelStreaming2HMD::GetEyeRenderParams_RenderThread(const FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

AST · строки 310–314

```
312 Записывает в EyeToSrcUVOffsetValue значение FVector2D::ZeroVector
313 Записывает в EyeToSrcUVScaleValue значение FVector2D(1.0f, 1.0f)
```

<a id="sym-466900"></a>

## FPixelStreaming2HMD::SetupViewFamily

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.cpp, строка 316 · function

```
void FPixelStreaming2HMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 316–327

```
318 Записывает в InViewFamily.EngineShowFlags.MotionBlur значение 0
320 Записывает в InViewFamily.EngineShowFlags.HMDDistortion значение false
321 Записывает в InViewFamily.EngineShowFlags.StereoRendering значение IsStereoEnabled()
323 Если (UWorld* World = GWorld)
325   Записывает в WorldToMeters значение World->GetWorldSettings()->WorldToMeters
```

<a id="sym-466901"></a>

## FPixelStreaming2HMD::GetSystemName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 23 · function

```
FName FPixelStreaming2HMD::GetSystemName() const
```

AST · строки 23–27

```
25 Объявляет — static FName DefaultName(TEXT("PixelStreaming2HMD"));
26 Возвращает DefaultName
```

<a id="sym-466902"></a>

## FPixelStreaming2HMD::GetXRSystemFlags

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 29 · function

```
int32 FPixelStreaming2HMD::GetXRSystemFlags() const
```

AST · строки 29–29

```
29 Возвращает EXRSystemFlags::IsHeadMounted
```

<a id="sym-466903"></a>

## FPixelStreaming2HMD::GetRelativeEyePose

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 30 · prototype

```
UE_API bool FPixelStreaming2HMD::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0467.md#sym-466886)

<a id="sym-466904"></a>

## FPixelStreaming2HMD::SetBasePosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 31 · function

```
void FPixelStreaming2HMD::SetBasePosition(const FVector & InBasePosition)
```

Выполняет присваивание BasePosition из InBasePosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в BasePosition значение InBasePosition
```

<a id="sym-466905"></a>

## FPixelStreaming2HMD::GetBasePosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 32 · function

```
FVector FPixelStreaming2HMD::GetBasePosition() const
```

AST · строки 32–32

```
32 Возвращает BasePosition
```

<a id="sym-466906"></a>

## FPixelStreaming2HMD::EnumerateTrackedDevices

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 34 · prototype

```
UE_API bool FPixelStreaming2HMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0467.md#sym-466887)

<a id="sym-466907"></a>

## FPixelStreaming2HMD::SetInterpupillaryDistance

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 36 · prototype

```
UE_API void FPixelStreaming2HMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

[Разбор связанной реализации](symbols-0467.md#sym-466888)

<a id="sym-466908"></a>

## FPixelStreaming2HMD::GetInterpupillaryDistance

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 37 · prototype

```
UE_API float FPixelStreaming2HMD::GetInterpupillaryDistance() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466889)

<a id="sym-466909"></a>

## FPixelStreaming2HMD::ResetOrientationAndPosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 39 · prototype

```
UE_API void FPixelStreaming2HMD::ResetOrientationAndPosition(float yaw=0.f)
```

[Разбор связанной реализации](symbols-0467.md#sym-466892)

<a id="sym-466910"></a>

## FPixelStreaming2HMD::ResetOrientation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 40 · function

```
void FPixelStreaming2HMD::ResetOrientation(float Yaw=0.f)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-466911"></a>

## FPixelStreaming2HMD::ResetPosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 41 · function

```
void FPixelStreaming2HMD::ResetPosition()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-466912"></a>

## FPixelStreaming2HMD::GetCurrentPose

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 43 · prototype

```
UE_API bool FPixelStreaming2HMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

[Разбор связанной реализации](symbols-0467.md#sym-466890)

<a id="sym-466913"></a>

## FPixelStreaming2HMD::SetBaseRotation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 44 · function

```
void FPixelStreaming2HMD::SetBaseRotation(const FRotator & BaseRot)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-466914"></a>

## FPixelStreaming2HMD::GetBaseRotation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 45 · function

```
FRotator FPixelStreaming2HMD::GetBaseRotation() const
```

AST · строки 45–45

```
45 Возвращает FRotator::ZeroRotator
```

<a id="sym-466915"></a>

## FPixelStreaming2HMD::SetBaseOrientation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 47 · function

```
void FPixelStreaming2HMD::SetBaseOrientation(const FQuat & BaseOrient)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-466916"></a>

## FPixelStreaming2HMD::GetBaseOrientation

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 48 · function

```
FQuat FPixelStreaming2HMD::GetBaseOrientation() const
```

AST · строки 48–48

```
48 Возвращает FQuat::Identity
```

<a id="sym-466917"></a>

## FPixelStreaming2HMD::GetHMDDevice

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 50 · function

```
class:IHeadMountedDisplay * FPixelStreaming2HMD::GetHMDDevice()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 50–50

```
50 Возвращает this
```

<a id="sym-466918"></a>

## FPixelStreaming2HMD::GetStereoRenderingDevice

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 52 · function

```
class:TSharedPtr FPixelStreaming2HMD::GetStereoRenderingDevice()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает SharedThis(this)
```

<a id="sym-466919"></a>

## FPixelStreaming2HMD::GetWorldToMetersScale

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 60 · prototype

```
UE_API float FPixelStreaming2HMD::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466881)

Комментарий исходника

```
Begin FXRTrackingSystemBase
```

<a id="sym-466920"></a>

## FPixelStreaming2HMD::IsHMDConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 65 · function

```
bool FPixelStreaming2HMD::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-466921"></a>

## FPixelStreaming2HMD::IsHMDEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 66 · prototype

```
UE_API bool FPixelStreaming2HMD::IsHMDEnabled() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466882)

<a id="sym-466922"></a>

## FPixelStreaming2HMD::EnableHMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 67 · prototype

```
UE_API void FPixelStreaming2HMD::EnableHMD(bool allow=true)
```

[Разбор связанной реализации](symbols-0467.md#sym-466883)

<a id="sym-466923"></a>

## FPixelStreaming2HMD::GetHMDMonitorInfo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 68 · prototype

```
UE_API bool FPixelStreaming2HMD::GetHMDMonitorInfo(MonitorInfo &)
```

[Разбор связанной реализации](symbols-0467.md#sym-466884)

<a id="sym-466924"></a>

## FPixelStreaming2HMD::GetFieldOfView

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 69 · prototype

```
UE_API void FPixelStreaming2HMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

[Разбор связанной реализации](symbols-0467.md#sym-466885)

<a id="sym-466925"></a>

## FPixelStreaming2HMD::IsChromaAbCorrectionEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 70 · prototype

```
UE_API bool FPixelStreaming2HMD::IsChromaAbCorrectionEnabled() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466891)

<a id="sym-466926"></a>

## FPixelStreaming2HMD::GetHMDDistortionEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 71 · function

```
bool FPixelStreaming2HMD::GetHMDDistortionEnabled(EShadingPath ShadingPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-466927"></a>

## FPixelStreaming2HMD::DrawDistortionMesh_RenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 72 · prototype

```
UE_API void FPixelStreaming2HMD::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

[Разбор связанной реализации](symbols-0467.md#sym-466893)

<a id="sym-466928"></a>

## FPixelStreaming2HMD::IsStereoEnabled

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 76 · prototype

```
UE_API bool FPixelStreaming2HMD::IsStereoEnabled() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466894)

Комментарий исходника

```
Begin IStereoRendering
```

<a id="sym-466929"></a>

## FPixelStreaming2HMD::EnableStereo

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 77 · prototype

```
UE_API bool FPixelStreaming2HMD::EnableStereo(bool stereo=true)
```

[Разбор связанной реализации](symbols-0467.md#sym-466895)

<a id="sym-466930"></a>

## FPixelStreaming2HMD::AdjustViewRect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 78 · prototype

```
UE_API void FPixelStreaming2HMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

[Разбор связанной реализации](symbols-0467.md#sym-466896)

<a id="sym-466931"></a>

## FPixelStreaming2HMD::CalculateStereoViewOffset

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 79 · prototype

```
UE_API void FPixelStreaming2HMD::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float InWorldToMeters,FVector & ViewLocation)
```

[Разбор связанной реализации](symbols-0467.md#sym-466897)

<a id="sym-466932"></a>

## FPixelStreaming2HMD::GetStereoProjectionMatrix

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 80 · prototype

```
UE_API FMatrix FPixelStreaming2HMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0467.md#sym-466898)

<a id="sym-466933"></a>

## FPixelStreaming2HMD::GetEyeRenderParams_RenderThread

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 81 · prototype

```
UE_API void FPixelStreaming2HMD::GetEyeRenderParams_RenderThread(const struct FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

[Разбор связанной реализации](symbols-0467.md#sym-466899)

<a id="sym-466934"></a>

## FPixelStreaming2HMD::SetupViewFamily

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 85 · prototype

```
UE_API void FPixelStreaming2HMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0467.md#sym-466900)

Комментарий исходника

```
Begin ISceneViewExtension
```

<a id="sym-466935"></a>

## FPixelStreaming2HMD::FPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 88 · prototype

```
UE_API FPixelStreaming2HMD::FPixelStreaming2HMD(const FAutoRegister &)
```

[Разбор связанной реализации](symbols-0467.md#sym-466878)

<a id="sym-466936"></a>

## FPixelStreaming2HMD::~FPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 90 · prototype

```
UE_API FPixelStreaming2HMD::~FPixelStreaming2HMD()
```

[Разбор связанной реализации](symbols-0467.md#sym-466879)

<a id="sym-466937"></a>

## FPixelStreaming2HMD::IsInitialized

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 95 · function

```
bool FPixelStreaming2HMD::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-466938"></a>

## FPixelStreaming2HMD::SetTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 97 · function

```
void FPixelStreaming2HMD::SetTransform(FTransform Transform)
```

Выполняет присваивание CurHmdTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в CurHmdTransform значение Transform
```

<a id="sym-466939"></a>

## FPixelStreaming2HMD::SetEyeViews

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMD.h, строка 98 · prototype

```
UE_API void FPixelStreaming2HMD::SetEyeViews(FTransform Left,FMatrix LeftProj,FTransform Right,FMatrix RightProj,FTransform HMD)
```

[Разбор связанной реализации](symbols-0467.md#sym-466880)

<a id="sym-466940"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.cpp, строка 14 · function

```
void UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::StartupModule()
```

AST · строки 14–18

```
16 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
17 Записывает в ActiveXRSystem значение EPixelStreaming2XRSystem::Unknown
```

<a id="sym-466941"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.cpp, строка 20 · function

```
void UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::ShutdownModule()
```

AST · строки 20–25

```
24 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-466942"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::CreateTrackingSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.cpp, строка 33 · function

```
TSharedPtr<IXRTrackingSystem,ESPMode::ThreadSafe> UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::CreateTrackingSystem()
```

AST · строки 33–47

```
35 Если (!UPixelStreaming2PluginSettings::CVarHMDEnable.GetValueOnAnyThread())
37   Возвращает nullptr
40 Объявляет — TSharedRef<FPixelStreaming2HMD> PixelStreaming2HMD = FSceneViewExtensions::NewExtension<FPixelStreaming2HMD>();
41 Если (PixelStreaming2HMD->IsInitialized())
43   Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), TEXT("XR PixelStreaming2"))
44   Возвращает PixelStreaming2HMD
46 Возвращает nullptr
```

<a id="sym-466943"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.cpp, строка 49 · function

```
FPixelStreaming2HMD * UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetPixelStreaming2HMD() const
```

AST · строки 49–58

```
51 Объявляет — static FName SystemName(TEXT("PixelStreaming2HMD"));
52 Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == SystemName))
54   Возвращает static_cast<FPixelStreaming2HMD*>(GEngine->XRSystem.Get())
57 Возвращает nullptr
```

<a id="sym-466944"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 18 · prototype

```
FPixelStreaming2HMD * UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetPixelStreaming2HMD() const
```

[Разбор связанной реализации](symbols-0467.md#sym-466943)

<a id="sym-466945"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetActiveXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 19 · function

```
EPixelStreaming2XRSystem UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetActiveXRSystem()
```

AST · строки 19–19

```
19 Возвращает ActiveXRSystem
```

<a id="sym-466946"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::SetActiveXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 20 · function

```
void UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::SetActiveXRSystem(EPixelStreaming2XRSystem System)
```

Выполняет присваивание ActiveXRSystem из System. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в ActiveXRSystem значение System
```

<a id="sym-466947"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::StartupModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 24 · prototype

```
void UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::StartupModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466940)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-466948"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::ShutdownModule

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 25 · prototype

```
void UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0467.md#sym-466941)

<a id="sym-466949"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::CreateTrackingSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 29 · prototype

```
TSharedPtr<IXRTrackingSystem,ESPMode::ThreadSafe> UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::CreateTrackingSystem()
```

[Разбор связанной реализации](symbols-0467.md#sym-466942)

Комментарий исходника

```
Begin IHeadMountedDisplayModule
```

<a id="sym-466950"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetModuleKeyName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 30 · function

```
FString UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::GetModuleKeyName() const
```

AST · строки 30–30

```
30 Возвращает FString(TEXT("PixelStreaming2HMD"))
```

<a id="sym-466951"></a>

## UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::IsHMDConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Private/PixelStreaming2HMDModule.h, строка 31 · function

```
bool UE::PixelStreaming2HMD::FPixelStreaming2HMDModule::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-466952"></a>

## IPixelStreaming2HMD::SetTransform

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMD.h, строка 18 · prototype

```
void IPixelStreaming2HMD::SetTransform(FTransform Transform)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466953"></a>

## IPixelStreaming2HMD::SetEyeViews

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMD.h, строка 28 · prototype

```
void IPixelStreaming2HMD::SetEyeViews(FTransform Left,FMatrix LeftProj,FTransform Right,FMatrix RightProj,FTransform HMD)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466954"></a>

## IPixelStreaming2HMDModule::Get

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMDModule.h, строка 22 · function

```
IPixelStreaming2HMDModule & IPixelStreaming2HMDModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IPixelStreaming2HMDModule>("PixelStreaming2HMD")
```

<a id="sym-466955"></a>

## IPixelStreaming2HMDModule::IsAvailable

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMDModule.h, строка 31 · function

```
bool IPixelStreaming2HMDModule::IsAvailable()
```

AST · строки 31–31

```
31 Возвращает FModuleManager::Get().IsModuleLoaded("PixelStreaming2HMD")
```

<a id="sym-466956"></a>

## IPixelStreaming2HMDModule::GetPixelStreaming2HMD

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMDModule.h, строка 37 · prototype

```
IPixelStreaming2HMD * IPixelStreaming2HMDModule::GetPixelStreaming2HMD() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466957"></a>

## IPixelStreaming2HMDModule::GetActiveXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMDModule.h, строка 43 · prototype

```
EPixelStreaming2XRSystem IPixelStreaming2HMDModule::GetActiveXRSystem()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466958"></a>

## IPixelStreaming2HMDModule::SetActiveXRSystem

Plugins/Media/PixelStreaming2/Source/PixelStreaming2HMD/Public/IPixelStreaming2HMDModule.h, строка 49 · prototype

```
void IPixelStreaming2HMDModule::SetActiveXRSystem(EPixelStreaming2XRSystem System)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-466959"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::FPixelStreaming2InputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 17 · prototype

```
UE_API UE::PixelStreaming2Input::FPixelStreaming2InputHandler::FPixelStreaming2InputHandler()
```

[Разбор связанной реализации](symbols-0468.md#sym-467149)

<a id="sym-466960"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::~FPixelStreaming2InputHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 18 · prototype

```
UE_API UE::PixelStreaming2Input::FPixelStreaming2InputHandler::~FPixelStreaming2InputHandler()
```

[Разбор связанной реализации](symbols-0468.md#sym-467150)

<a id="sym-466961"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::Tick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 20 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0468.md#sym-467159)

<a id="sym-466962"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SendControllerEvents

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 23 · function

```
void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SendControllerEvents()
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-466963"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetMessageHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 26 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0468.md#sym-467167)

Комментарий исходника

```
Set which MessageHandler will route input
```

<a id="sym-466964"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetCommandHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 29 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetCommandHandler(const FString & CommandName,const CommandHandlerFn & Handler)
```

[Разбор связанной реализации](symbols-0468.md#sym-467198)

Комментарий исходника

```
Register a custom function to execute when command JSON is received.
```

<a id="sym-466965"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetElevatedCheck

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 31 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetElevatedCheck(const TFunction<bool (FString)> & CheckFn)
```

[Разбор связанной реализации](symbols-0468.md#sym-467199)

<a id="sym-466966"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::IsElevated

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 32 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::IsElevated(const FString & Id)
```

[Разбор связанной реализации](symbols-0468.md#sym-467200)

<a id="sym-466967"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetToStreamerProtocol

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 34 · prototype

```
UE_API TSharedPtr<IPixelStreaming2DataProtocol> UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetToStreamerProtocol()
```

[Разбор связанной реализации](symbols-0468.md#sym-467151)

<a id="sym-466968"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetFromStreamerProtocol

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 35 · prototype

```
UE_API TSharedPtr<IPixelStreaming2DataProtocol> UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetFromStreamerProtocol()
```

[Разбор связанной реализации](symbols-0468.md#sym-467152)

<a id="sym-466969"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::Exec

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 38 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0468.md#sym-467168)

Комментарий исходника

```
Exec handler to allow console commands to be passed through for debugging
```

<a id="sym-466970"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetChannelValue

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 43 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0468.md#sym-467169)

Комментарий исходника

```
IInputInterface pass through functions
```

<a id="sym-466971"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetChannelValues

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 44 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0468.md#sym-467170)

<a id="sym-466972"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMessage

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 45 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMessage(FString SourceId,TArray<uint8> Buffer)
```

[Разбор связанной реализации](symbols-0468.md#sym-467160)

<a id="sym-466973"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetWindow

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 46 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetWindow(TWeakPtr<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-0468.md#sym-467161)

<a id="sym-466974"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetWindow

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 47 · prototype

```
UE_API TWeakPtr<SWindow> UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetWindow()
```

[Разбор связанной реализации](symbols-0468.md#sym-467162)

<a id="sym-466975"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 48 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetViewport(TWeakPtr<SViewport> InViewport)
```

[Разбор связанной реализации](symbols-0468.md#sym-467165)

<a id="sym-466976"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetViewport

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 49 · prototype

```
UE_API TWeakPtr<SViewport> UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetViewport()
```

[Разбор связанной реализации](symbols-0468.md#sym-467166)

<a id="sym-466977"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetScreenRect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 50 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetTargetScreenRect(TWeakPtr<FIntRect> InScreenRect)
```

[Разбор связанной реализации](symbols-0468.md#sym-467163)

<a id="sym-466978"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetScreenRect

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 51 · prototype

```
UE_API TWeakPtr<FIntRect> UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetTargetScreenRect()
```

[Разбор связанной реализации](symbols-0468.md#sym-467164)

<a id="sym-466979"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::IsFakingTouchEvents

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 52 · function

```
bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::IsFakingTouchEvents() const
```

AST · строки 52–52

```
52 Возвращает bFakingTouchEvents
```

<a id="sym-466980"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::RegisterMessageHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 53 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::RegisterMessageHandler(const FString & MessageType,const MessageHandlerFn & Handler)
```

[Разбор связанной реализации](symbols-0468.md#sym-467153)

<a id="sym-466981"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::FindMessageHandler

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 54 · prototype

```
UE_API MessageHandlerFn UE::PixelStreaming2Input::FPixelStreaming2InputHandler::FindMessageHandler(const FString & MessageType)
```

[Разбор связанной реализации](symbols-0468.md#sym-467154)

<a id="sym-466982"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetInputType

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 55 · function

```
void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::SetInputType(EPixelStreaming2InputType InInputType)
```

Выполняет присваивание InputType из InInputType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в InputType значение InInputType
```

<a id="sym-466983"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetMotionControllerDeviceTypeName

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 57 · prototype

```
UE_API FName UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0468.md#sym-467155)

Комментарий исходника

```
IMotionController Interface
```

<a id="sym-466984"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetControllerOrientationAndPosition

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 58 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467156)

<a id="sym-466985"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetControllerTrackingStatus

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 59 · prototype

```
UE_API ETrackingStatus UE::PixelStreaming2Input::FPixelStreaming2InputHandler::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467157)

<a id="sym-466986"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::EnumerateSources

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 60 · prototype

```
UE_API void UE::PixelStreaming2Input::FPixelStreaming2InputHandler::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0468.md#sym-467158)

<a id="sym-466987"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyChar

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 63 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyChar(TCHAR Character)
```

[Разбор связанной реализации](symbols-0468.md#sym-467171)

<a id="sym-466988"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 64 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyDown(FKey Key,bool bIsRepeat)
```

[Разбор связанной реализации](symbols-0468.md#sym-467172)

<a id="sym-466989"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 65 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnKeyUp(FKey Key)
```

[Разбор связанной реализации](symbols-0468.md#sym-467173)

<a id="sym-466990"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseEnter

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 67 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseEnter()
```

[Разбор связанной реализации](symbols-0468.md#sym-467182)

<a id="sym-466991"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseLeave

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 68 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseLeave()
```

[Разбор связанной реализации](symbols-0468.md#sym-467183)

<a id="sym-466992"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseDown

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 69 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseDown(EMouseButtons::Type Button,FIntPoint ScreenPosition)
```

[Разбор связанной реализации](symbols-0468.md#sym-467185)

<a id="sym-466993"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseUp

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 70 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseUp(EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0468.md#sym-467184)

<a id="sym-466994"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseMove

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 71 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseMove(FIntPoint ScreenLocation,FIntPoint Delta)
```

[Разбор связанной реализации](symbols-0468.md#sym-467186)

<a id="sym-466995"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseWheel

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 72 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseWheel(FIntPoint ScreenLocation,float MouseWheelDelta)
```

[Разбор связанной реализации](symbols-0468.md#sym-467187)

<a id="sym-466996"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseDoubleClick

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 73 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnMouseDoubleClick(EMouseButtons::Type Button,FIntPoint ScreenPosition)
```

[Разбор связанной реализации](symbols-0468.md#sym-467188)

<a id="sym-466997"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchStarted

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 75 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchStarted(FIntPoint TouchLocation,int32 TouchIndex,float Force)
```

[Разбор связанной реализации](symbols-0468.md#sym-467174)

<a id="sym-466998"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchMoved

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 76 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchMoved(FIntPoint TouchLocation,int32 TouchIndex,float Force)
```

[Разбор связанной реализации](symbols-0468.md#sym-467175)

<a id="sym-466999"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchEnded

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 77 · prototype

```
UE_API bool UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnTouchEnded(FIntPoint TouchLocation,int32 TouchIndex)
```

[Разбор связанной реализации](symbols-0468.md#sym-467176)

<a id="sym-467000"></a>

## UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnControllerConnected

Plugins/Media/PixelStreaming2/Source/PixelStreaming2Input/Internal/InputHandler.h, строка 79 · prototype

```
UE_API uint8 UE::PixelStreaming2Input::FPixelStreaming2InputHandler::OnControllerConnected()
```

[Разбор связанной реализации](symbols-0468.md#sym-467177)

