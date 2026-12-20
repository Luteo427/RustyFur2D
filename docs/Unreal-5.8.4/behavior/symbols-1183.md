# Записи 1182001–1183000

[По модулям](README.md) · [Предыдущий том](symbols-1182.md) · [Следующий том](symbols-1184.md)

<a id="sym-1182001"></a>

## Audio::FMixerSubmix::MixInChildSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 386 · prototype

```
void Audio::FMixerSubmix::MixInChildSubmix(FChildSubmixInfo & Child,ISoundfieldAudioPacket & PacketToSumTo)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180883)

Комментарий исходника

```
Calls ProcessAudio on the child submix, performs all necessary conversions and mixes in it's resulting audio.
```

<a id="sym-1182002"></a>

## Audio::FMixerSubmix::GetSoundfieldFormat

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 388 · prototype

```
FName Audio::FMixerSubmix::GetSoundfieldFormat() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180889)

<a id="sym-1182003"></a>

## Audio::FMixerSubmix::GetTranscoderForChildSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 390 · prototype

```
TUniquePtr<ISoundfieldTranscodeStream> Audio::FMixerSubmix::GetTranscoderForChildSubmix(const TSharedPtr<Audio::FMixerSubmix,ESPMode::ThreadSafe> & InChildSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180893)

<a id="sym-1182004"></a>

## Audio::FMixerSubmix::PumpCommandQueue

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 400 · prototype

```
void Audio::FMixerSubmix::PumpCommandQueue()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180894)

Комментарий исходника

```
Pump command queue
```

<a id="sym-1182005"></a>

## Audio::FMixerSubmix::SubmixCommand

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 403 · prototype

```
void Audio::FMixerSubmix::SubmixCommand(TFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180895)

Комментарий исходника

```
Add command to the command queue
```

<a id="sym-1182006"></a>

## Audio::FMixerSubmix::GenerateEffectChainAudio

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 406 · prototype

```
bool Audio::FMixerSubmix::GenerateEffectChainAudio(FSoundEffectSubmixInputData & InputData,const FAlignedFloatBuffer & InAudioBuffer,TArray<FSoundEffectSubmixPtr> & InEffectChain,FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180909)

Комментарий исходника

```
Generates audio from the given effect chain into the given buffer
```

<a id="sym-1182007"></a>

## Audio::FMixerSubmix::TraceSubmixEnvelopeValues

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 409 · prototype

```
void Audio::FMixerSubmix::TraceSubmixEnvelopeValues(int32 InNumChannels,float InOutputVolume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180950)

<a id="sym-1182008"></a>

## Audio::FMixerSubmix::FSoundfieldEffectProcessorData::FSoundfieldEffectProcessorData

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 471 · function

```
Audio::FMixerSubmix::FSoundfieldEffectProcessorData::FSoundfieldEffectProcessorData(ISoundfieldFactory * InFactory,ISoundfieldEncodingSettingsProxy & InSettings,USoundfieldEffectBase * InProcessorBase)
```

AST · строки 471–488

```
473 Вызывает check(InFactory)
476 Вызывает check(InProcessorBase->SupportsFormat(InFactory->GetSoundfieldFormatName()))
478 Записывает в Processor значение InProcessorBase->PrivateGetNewProcessor(InSettings)
481 Объявляет — const USoundfieldEffectSettingsBase* ProcessorSettings = InProcessorBase->Settings;
482 Если (!ProcessorSettings)
484   Записывает в ProcessorSettings значение InProcessorBase->PrivateGetDefaultSettings()
487 Записывает в Settings значение ProcessorSettings->PrivateGetProxy()
```

<a id="sym-1182009"></a>

## Audio::FMixerSubmix::FSoundfieldStreams::FSoundfieldStreams

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 521 · function

```
Audio::FMixerSubmix::FSoundfieldStreams::FSoundfieldStreams()
```

AST · строки 521–523

```
522 Инициализирует — : Factory(nullptr)
523 Пустое тело функции.
```

<a id="sym-1182010"></a>

## Audio::FMixerSubmix::FSoundfieldStreams::Reset

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 525 · function

```
void Audio::FMixerSubmix::FSoundfieldStreams::Reset()
```

AST · строки 525–531

```
527 Записывает в Factory значение nullptr
528 Вызывает ParentDecoder.Reset()
529 Вызывает Mixer.Reset()
530 Вызывает Settings.Reset()
```

<a id="sym-1182011"></a>

## Audio::FMixerSubmix::FEndpointData::FEndpointData

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 562 · function

```
Audio::FMixerSubmix::FEndpointData::FEndpointData()
```

AST · строки 562–566

```
563 Инициализирует — : NumChannels(0) , SampleRate(0.0f) , bShouldResample(false)
566 Пустое тело функции.
```

<a id="sym-1182012"></a>

## Audio::FMixerSubmix::FEndpointData::Reset

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 568 · function

```
void Audio::FMixerSubmix::FEndpointData::Reset()
```

AST · строки 568–576

```
570 Вызывает AudioBuffer.Reset()
571 Вызывает ResampledAudioBuffer.Reset()
572 Вызывает DownmixedResampledAudioBuffer.Reset()
573 Вызывает DownmixChannelMap.Reset()
574 Вызывает NonSoundfieldEndpoint.Reset()
575 Вызывает SoundfieldEndpoint.Reset()
```

<a id="sym-1182013"></a>

## Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::FSpectrumAnalysisDelegateInfo

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 686 · function

```
Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::FSpectrumAnalysisDelegateInfo()
```

AST · строки 686–688

```
687 Пустое тело функции.
```

<a id="sym-1182014"></a>

## Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::FSpectrumAnalysisDelegateInfo

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 690 · function

```
Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::FSpectrumAnalysisDelegateInfo(FSpectrumAnalysisDelegateInfo && Other)
```

AST · строки 690–696

```
692 Записывает в OnSubmixSpectralAnalysis значение Other.OnSubmixSpectralAnalysis
693 Вызывает SpectrumBandExtractor.Reset(Other.SpectrumBandExtractor.Release())
694 Записывает в DelegateSettings значение Other.DelegateSettings
695 Записывает в SpectralBands значение Other.SpectralBands
```

<a id="sym-1182015"></a>

## Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::~FSpectrumAnalysisDelegateInfo

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 698 · prototype

```
Audio::FMixerSubmix::FSpectrumAnalysisDelegateInfo::~FSpectrumAnalysisDelegateInfo()
```

Явное объявление · строки 698–698

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182016"></a>

## Audio::FMixerSubmix::SendAudioToRegisteredAudioBuses

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 722 · prototype

```
void Audio::FMixerSubmix::SendAudioToRegisteredAudioBuses(FAlignedFloatBuffer & OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180904)

<a id="sym-1182017"></a>

## Audio::FMixerSubmix::UnregisterBufferListenerInternal

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 724 · prototype

```
void Audio::FMixerSubmix::UnregisterBufferListenerInternal(UPTRINT ListenerBufferPtr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180905)

<a id="sym-1182018"></a>

## Audio::FMixerSubmix::PruneSubmixBufferListeners

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 726 · prototype

```
void Audio::FMixerSubmix::PruneSubmixBufferListeners()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180907)

<a id="sym-1182019"></a>

## IAudioRenderSchedulerTester::Create

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 14 · prototype

```
TUniquePtr<IAudioRenderSchedulerTester> IAudioRenderSchedulerTester::Create()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181008)

<a id="sym-1182020"></a>

## IAudioRenderSchedulerTester::~IAudioRenderSchedulerTester

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 16 · prototype

```
IAudioRenderSchedulerTester::~IAudioRenderSchedulerTester()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182021"></a>

## IAudioRenderSchedulerTester::AddStep

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 19 · prototype

```
void IAudioRenderSchedulerTester::AddStep(int Step)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182022"></a>

## IAudioRenderSchedulerTester::AddDependency

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 22 · prototype

```
void IAudioRenderSchedulerTester::AddDependency(int FirstStep,int SecondStep)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182023"></a>

## IAudioRenderSchedulerTester::RemoveDependency

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 24 · prototype

```
void IAudioRenderSchedulerTester::RemoveDependency(int FirstStep,int SecondStep)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182024"></a>

## IAudioRenderSchedulerTester::Run

Source/Runtime/AudioMixer/Public/AudioRenderSchedulerTester.h, строка 27 · prototype

```
TArray<int> IAudioRenderSchedulerTester::Run()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182025"></a>

## IAudioBufferListener::OnGeneratedBuffer

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 28 · prototype

```
void IAudioBufferListener::OnGeneratedBuffer(const float * AudioBuffer,const int32 NumSamples,const int32 NumChannels)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182026"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSynthEnvelopeValue,const float,EnvelopeValue)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSynthEnvelopeValue,const float,EnvelopeValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1182027"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 41 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSynthEnvelopeValueNative,const class UAudioComponent *,const float)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSynthEnvelopeValueNative,const class UAudioComponent *,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1182028"></a>

## USynthSound::Init

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 49 · prototype

```
void USynthSound::Init(USynthComponent * InSynthComponent,const int32 InNumChannels,const int32 SampleRate,const int32 InCallbackSize)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181010)

<a id="sym-1182029"></a>

## USynthSound::StartOnAudioDevice

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 50 · prototype

```
void USynthSound::StartOnAudioDevice(FAudioDevice * InAudioDevice)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181011)

<a id="sym-1182030"></a>

## USynthSound::OnBeginGenerate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 53 · prototype

```
void USynthSound::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181012)

Комментарий исходника

```
Begin USoundWave
```

<a id="sym-1182031"></a>

## USynthSound::OnGeneratePCMAudio

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 54 · prototype

```
int32 USynthSound::OnGeneratePCMAudio(TArray<uint8> & OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181013)

<a id="sym-1182032"></a>

## USynthSound::OnEndGenerate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 55 · prototype

```
void USynthSound::OnEndGenerate()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181014)

<a id="sym-1182033"></a>

## USynthSound::GetGeneratedPCMDataFormat

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 56 · prototype

```
Audio::EAudioMixerStreamDataFormat::Type USynthSound::GetGeneratedPCMDataFormat() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181016)

<a id="sym-1182034"></a>

## USynthSound::CreateSoundGenerator

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 57 · prototype

```
ISoundGeneratorPtr USynthSound::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181015)

<a id="sym-1182035"></a>

## USynthSound::GetOwningSynthComponent

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 67 · function

```
USynthComponent * USynthSound::GetOwningSynthComponent()
```

Возвращает результат OwningSynthComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает OwningSynthComponent.Get()
```

<a id="sym-1182036"></a>

## USynthSound::GetOwningSynthComponentPtr

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 72 · function

```
TWeakObjectPtr<USynthComponent> & USynthSound::GetOwningSynthComponentPtr()
```

Границы Ctags · строки 72–75

```
74 Возвращает OwningSynthComponent
```

<a id="sym-1182037"></a>

## USynthComponent::USynthComponent

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 84 · prototype

```
USynthComponent::USynthComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181017)

<a id="sym-1182038"></a>

## USynthComponent::Activate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 87 · prototype

```
void USynthComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181020)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-1182039"></a>

## USynthComponent::Deactivate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 88 · prototype

```
void USynthComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181021)

<a id="sym-1182040"></a>

## USynthComponent::OnRegister

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 92 · prototype

```
void USynthComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181025)

Комментарий исходника

```
~ Begin ActorComponent Interface.
```

<a id="sym-1182041"></a>

## USynthComponent::OnUnregister

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 93 · prototype

```
void USynthComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181026)

<a id="sym-1182042"></a>

## USynthComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 94 · prototype

```
bool USynthComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181029)

<a id="sym-1182043"></a>

## USynthComponent::EndPlay

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 95 · prototype

```
void USynthComponent::EndPlay(const EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181027)

<a id="sym-1182044"></a>

## USynthComponent::PostEditChangeProperty

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 100 · prototype

```
void USynthComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181030)

<a id="sym-1182045"></a>

## USynthComponent::PostLoad

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 104 · prototype

```
void USynthComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181031)

<a id="sym-1182046"></a>

## USynthComponent::Serialize

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 107 · prototype

```
void USynthComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181032)

<a id="sym-1182047"></a>

## USynthComponent::Start

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 112 · prototype

```
void USynthComponent::Start()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181036)

Комментарий исходника

```
Starts the synth generating audio.
```

<a id="sym-1182048"></a>

## USynthComponent::Stop

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 116 · prototype

```
void USynthComponent::Stop()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181037)

Комментарий исходника

```
Stops the synth generating audio.
```

<a id="sym-1182049"></a>

## USynthComponent::IsPlaying

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 120 · prototype

```
bool USynthComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181038)

Комментарий исходника

```
Returns true if this component is currently playing.
```

<a id="sym-1182050"></a>

## USynthComponent::SetVolumeMultiplier

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 124 · prototype

```
void USynthComponent::SetVolumeMultiplier(float VolumeMultiplier)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181039)

Комментарий исходника

```
Set a new volume multiplier
```

<a id="sym-1182051"></a>

## USynthComponent::SetSubmixSend

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 128 · prototype

```
void USynthComponent::SetSubmixSend(USoundSubmixBase * Submix,float SendLevel)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181040)

Комментарий исходника

```
Sets how much audio the sound should send to the given submix.
```

<a id="sym-1182052"></a>

## USynthComponent::SetSourceBusSendPreEffect

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 132 · prototype

```
void USynthComponent::SetSourceBusSendPreEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181041)

Комментарий исходника

```
Sets how much audio the sound should send to the given SourceBus (pre effect).
```

<a id="sym-1182053"></a>

## USynthComponent::SetSourceBusSendPostEffect

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 136 · prototype

```
void USynthComponent::SetSourceBusSendPostEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181042)

Комментарий исходника

```
Sets how much audio the sound should send to the given SourceBus (post effect).
```

<a id="sym-1182054"></a>

## USynthComponent::SetAudioBusSendPreEffect

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 140 · prototype

```
void USynthComponent::SetAudioBusSendPreEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181043)

Комментарий исходника

```
Sets how much audio the sound should send to the given AudioBus (pre effect).
```

<a id="sym-1182055"></a>

## USynthComponent::SetAudioBusSendPostEffect

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 144 · prototype

```
void USynthComponent::SetAudioBusSendPostEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181044)

Комментарий исходника

```
Sets how much audio the sound should send to the given AudioBus (post effect).
```

<a id="sym-1182056"></a>

## USynthComponent::SetLowPassFilterEnabled

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 148 · prototype

```
void USynthComponent::SetLowPassFilterEnabled(bool InLowPassFilterEnabled)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181045)

Комментарий исходника

```
Sets whether or not the low pass filter is enabled on the audio component.
```

<a id="sym-1182057"></a>

## USynthComponent::SetLowPassFilterFrequency

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 152 · prototype

```
void USynthComponent::SetLowPassFilterFrequency(float InLowPassFilterFrequency)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181046)

Комментарий исходника

```
Sets lowpass filter frequency of the audio component.
```

<a id="sym-1182058"></a>

## USynthComponent::SetOutputToBusOnly

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 156 · prototype

```
void USynthComponent::SetOutputToBusOnly(bool bInOutputToBusOnly)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181047)

Комментарий исходника

```
Sets whether or not the synth component outputs its audio to any source or audio buses.
```

<a id="sym-1182059"></a>

## USynthComponent::FadeIn

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 167 · prototype

```
void USynthComponent::FadeIn(float FadeInDuration,float FadeVolumeLevel=1.0f,float StartTime=0.0f,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181048)

Комментарий исходника

```
This function allows designers to call Play on an Audio Component instance while applying a volume curve over time. 
Parameters allow designers to indicate the duration of the fade, the curve shape, and the start time if seeking into the sound.

@param FadeInDuration How long it should take to reach the FadeVolumeLevel
@param FadeVolumeLevel The percentage of the AudioComponents's calculated volume to fade to
@param FadeCurve The curve to use when interpolating between the old and new volume
```

<a id="sym-1182060"></a>

## USynthComponent::FadeOut

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 178 · prototype

```
void USynthComponent::FadeOut(float FadeOutDuration,float FadeVolumeLevel,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181049)

Комментарий исходника

```
This function allows designers to call a delayed Stop on an Audio Component instance while applying a
volume curve over time. Parameters allow designers to indicate the duration of the fade and the curve shape.

@param FadeOutDuration how long it should take to reach the FadeVolumeLevel
@param FadeVolumeLevel the percentage of the AudioComponents's calculated volume in which to fade to
@param FadeCurve The curve to use when interpolating between the old and new volume
```

<a id="sym-1182061"></a>

## USynthComponent::AdjustVolume

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 186 · prototype

```
void USynthComponent::AdjustVolume(float AdjustVolumeDuration,float AdjustVolumeLevel,const EAudioFaderCurve FadeCurve=EAudioFaderCurve::Linear) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181050)

Комментарий исходника

```
This function allows designers to trigger an adjustment to the sound instance’s playback Volume with options for smoothly applying a curve over time.
@param AdjustVolumeDuration The length of time in which to interpolate between the initial volume and the new volume.
@param AdjustVolumeLevel The new volume to set the Audio Component to.
@param FadeCurve The curve used when interpolating between the old and new volume.
```

<a id="sym-1182062"></a>

## USynthComponent::SetModulationRouting

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 195 · prototype

```
void USynthComponent::SetModulationRouting(const TSet<USoundModulatorBase * > & Modulators,const EModulationDestination Destination,const EModulationRouting RoutingMethod=EModulationRouting::Inherit)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181051)

Комментарий исходника

```
Sets the routing for one of the given Synth component's Modulation Destinations.
@param Modulators The set of modulators to apply to the given destination on the component.
@param Destination The destination to assign the modulators to.
@param RoutingMethod The routing method to use for the given modulator.
```

<a id="sym-1182063"></a>

## USynthComponent::GetModulators

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 203 · prototype

```
TSet<USoundModulatorBase * > USynthComponent::GetModulators(const EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181052)

Комментарий исходника

```
Gets the set of currently active modulators for a given Modulation Destination.
@param Destination The Destination to retrieve the Modulators from.
@return The set of of Modulators applied to this component for the given Destination.
```

<a id="sym-1182064"></a>

## USynthComponent::Initialize

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 296 · prototype

```
void USynthComponent::Initialize(int32 SampleRateOverride=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181022)

Комментарий исходника

```
Call if creating this synth component not via an actor component in BP, but in code or some other location. 
 Optionally override the sample rate of the sound wave, otherwise it uses the audio device's sample rate.
```

<a id="sym-1182065"></a>

## USynthComponent::CreateAudioComponent

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 301 · prototype

```
void USynthComponent::CreateAudioComponent()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181024)

Комментарий исходника

```
Creates the audio component if it hasn't already been created yet. This should only be used when trying to
 assign explicit settings to the AudioComponent before calling Start().
```

<a id="sym-1182066"></a>

## USynthComponent::GetAudioComponent

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 304 · prototype

```
UAudioComponent * USynthComponent::GetAudioComponent()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181023)

Комментарий исходника

```
Retrieves this synth component's audio component.
```

<a id="sym-1182067"></a>

## USynthComponent::OnAudioComponentEnvelopeValue

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 324 · prototype

```
void USynthComponent::OnAudioComponentEnvelopeValue(const UAudioComponent * AudioComponent,const USoundWave * SoundWave,const float EnvelopeValue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181018)

<a id="sym-1182068"></a>

## USynthComponent::AddAudioBufferListener

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 327 · prototype

```
void USynthComponent::AddAudioBufferListener(IAudioBufferListener * InAudioBufferListener)
```

Комментарий исходника

```
Adds and removes audio buffer listener
```

<a id="sym-1182069"></a>

## USynthComponent::RemoveAudioBufferListener

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 328 · prototype

```
void USynthComponent::RemoveAudioBufferListener(IAudioBufferListener * InAudioBufferListener)
```

Реализация для этой записи пока не установлена.

<a id="sym-1182070"></a>

## USynthComponent::GetSoundClass

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 330 · prototype

```
USoundClass * USynthComponent::GetSoundClass()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181028)

<a id="sym-1182071"></a>

## USynthComponent::BeginDestroy

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 332 · prototype

```
void USynthComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181019)

<a id="sym-1182072"></a>

## USynthComponent::SynthCommand

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 337 · prototype

```
void USynthComponent::SynthCommand(TFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181053)

Комментарий исходника

```
Method to execute parameter changes on game thread in audio render thread
```

<a id="sym-1182073"></a>

## USynthComponent::Init

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 340 · function

```
bool USynthComponent::Init(int32 & SampleRate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–340

```
340 Возвращает true
```

<a id="sym-1182074"></a>

## USynthComponent::OnBeginGenerate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 343 · function

```
void USynthComponent::OnBeginGenerate()
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-1182075"></a>

## USynthComponent::OnEndGenerate

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 346 · function

```
void USynthComponent::OnEndGenerate()
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1182076"></a>

## USynthComponent::OnGenerateAudio

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 350 · function

```
int32 USynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 350–350

```
350 Возвращает 0
```

<a id="sym-1182077"></a>

## USynthComponent::CreateSoundGenerator

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 354 · function

```
ISoundGeneratorPtr USynthComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 354–354

```
354 Возвращает nullptr
```

<a id="sym-1182078"></a>

## USynthComponent::OnGeneratePCMAudio

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 358 · prototype

```
int32 USynthComponent::OnGeneratePCMAudio(float * GeneratedPCMData,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181035)

Комментарий исходника

```
Called by procedural sound wave
Returns the number of samples actually generated
```

<a id="sym-1182079"></a>

## USynthComponent::GetAudioDevice

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 361 · prototype

```
FAudioDevice * USynthComponent::GetAudioDevice() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181034)

Комментарий исходника

```
Gets the audio device associated with this synth component
```

<a id="sym-1182080"></a>

## USynthComponent::CreateSoundGeneratorInternal

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 371 · prototype

```
ISoundGeneratorPtr USynthComponent::CreateSoundGeneratorInternal(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181054)

Комментарий исходника

```
Creates the synth component's sound generator, calls into overridden client code to create the instance.
```

<a id="sym-1182081"></a>

## USynthComponent::PumpPendingMessages

Source/Runtime/AudioMixer/Public/Components/SynthComponent.h, строка 379 · prototype

```
void USynthComponent::PumpPendingMessages()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181033)

<a id="sym-1182082"></a>

## FAudioFileReader::FAudioFileReader

Source/Runtime/AudioMixer/Public/FileDecoder.h, строка 19 · prototype

```
FAudioFileReader::FAudioFileReader(const FString & InPath)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181101)

Комментарий исходника

```
Constructor. Takes a file path and immediately loads info.
Optionally, CallbackSize can be used to indicate the size of chunks
that will be popped off of this instance.
When set to 0, the entire file is decompressed into memory.
```

<a id="sym-1182083"></a>

## FAudioFileReader::GetFileInfo

Source/Runtime/AudioMixer/Public/FileDecoder.h, строка 22 · prototype

```
void FAudioFileReader::GetFileInfo(FSoundQualityInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181102)

Комментарий исходника

```
Returns file information.
```

<a id="sym-1182084"></a>

## FAudioFileReader::PopAudio

Source/Runtime/AudioMixer/Public/FileDecoder.h, строка 24 · prototype

```
bool FAudioFileReader::PopAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181103)

<a id="sym-1182085"></a>

## FAudioFileReader::FAudioFileReader

Source/Runtime/AudioMixer/Public/FileDecoder.h, строка 27 · prototype

```
FAudioFileReader::FAudioFileReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1182086"></a>

## FAudioFileReader::GetNewDecompressorForFile

Source/Runtime/AudioMixer/Public/FileDecoder.h, строка 40 · prototype

```
ICompressedAudioInfo * FAudioFileReader::GetNewDecompressorForFile(const FString & InPath)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181104)

<a id="sym-1182087"></a>

## Audio::IAudioMixerGeneratorSource::~IAudioMixerGeneratorSource

Source/Runtime/AudioMixer/Public/IAudioMixerGeneratorSource.h, строка 13 · prototype

```
Audio::IAudioMixerGeneratorSource::~IAudioMixerGeneratorSource()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182088"></a>

## Audio::IAudioMixerGeneratorSource::Play

Source/Runtime/AudioMixer/Public/IAudioMixerGeneratorSource.h, строка 15 · prototype

```
void Audio::IAudioMixerGeneratorSource::Play()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182089"></a>

## Audio::IAudioMixerGeneratorSource::Stop

Source/Runtime/AudioMixer/Public/IAudioMixerGeneratorSource.h, строка 16 · prototype

```
void Audio::IAudioMixerGeneratorSource::Stop()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182090"></a>

## Audio::IAudioMixerGeneratorSource::IsDone

Source/Runtime/AudioMixer/Public/IAudioMixerGeneratorSource.h, строка 18 · prototype

```
bool Audio::IAudioMixerGeneratorSource::IsDone()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182091"></a>

## Audio::FQuartzClockProxy::FQuartzClockProxy

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 53 · function

```
Audio::FQuartzClockProxy::FQuartzClockProxy()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1182092"></a>

## Audio::FQuartzClockProxy::FQuartzClockProxy

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 54 · function

```
Audio::FQuartzClockProxy::FQuartzClockProxy(const FName & Name)
```

AST · строки 54–54

```
54 Инициализирует — : ClockId(Name)
54 Пустое тело функции.
```

<a id="sym-1182093"></a>

## Audio::FQuartzClockProxy::FQuartzClockProxy

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 55 · prototype

```
UE_API Audio::FQuartzClockProxy::FQuartzClockProxy(TSharedPtr<FQuartzClock,ESPMode::ThreadSafe> InClock)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181146)

<a id="sym-1182094"></a>

## Audio::FQuartzClockProxy::GetClockName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 57 · function

```
FName Audio::FQuartzClockProxy::GetClockName() const
```

AST · строки 57–57

```
57 Возвращает ClockId
```

<a id="sym-1182095"></a>

## Audio::FQuartzClockProxy::IsValid

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 59 · prototype

```
UE_API bool Audio::FQuartzClockProxy::IsValid() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181147)

<a id="sym-1182096"></a>

## Audio::FQuartzClockProxy::operator bool

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 60 · function

```
Audio::FQuartzClockProxy::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–60

```
60 Возвращает IsValid()
```

<a id="sym-1182097"></a>

## Audio::FQuartzClockProxy::operator ==

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 62 · function

```
bool Audio::FQuartzClockProxy::operator ==(const FName & Name) const
```

Результат определяет оператор == для левого операнда ClockId и правого операнда Name.

AST · строки 62–62

```
62 Возвращает ClockId == Name
```

<a id="sym-1182098"></a>

## Audio::FQuartzClockProxy::DoesClockExist

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 64 · prototype

```
UE_API bool Audio::FQuartzClockProxy::DoesClockExist() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181148)

<a id="sym-1182099"></a>

## Audio::FQuartzClockProxy::IsClockRunning

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 66 · prototype

```
UE_API bool Audio::FQuartzClockProxy::IsClockRunning() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181149)

<a id="sym-1182100"></a>

## Audio::FQuartzClockProxy::GetTickRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 68 · prototype

```
UE_API Audio::FQuartzClockTickRate Audio::FQuartzClockProxy::GetTickRate() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181152)

<a id="sym-1182101"></a>

## Audio::FQuartzClockProxy::GetEstimatedClockRunTimeSeconds

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 70 · prototype

```
UE_API float Audio::FQuartzClockProxy::GetEstimatedClockRunTimeSeconds() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181154)

<a id="sym-1182102"></a>

## Audio::FQuartzClockProxy::GetCurrentClockTimestamp

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 72 · prototype

```
UE_API FQuartzTransportTimeStamp Audio::FQuartzClockProxy::GetCurrentClockTimestamp() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181153)

<a id="sym-1182103"></a>

## Audio::FQuartzClockProxy::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 74 · prototype

```
UE_API float Audio::FQuartzClockProxy::GetDurationOfQuantizationTypeInSeconds(const EQuartzCommandQuantization & QuantizationType,float Multiplier) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181150)

<a id="sym-1182104"></a>

## Audio::FQuartzClockProxy::GetBeatProgressPercent

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 76 · prototype

```
UE_API float Audio::FQuartzClockProxy::GetBeatProgressPercent(const EQuartzCommandQuantization & QuantizationType) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181151)

<a id="sym-1182105"></a>

## Audio::FQuartzClockProxy::SendCommandToClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 79 · prototype

```
UE_API bool Audio::FQuartzClockProxy::SendCommandToClock(TFunction<void (FQuartzClock *)> InCommand)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181155)

Комментарий исходника

```
returns false if the clock is not valid or has shut down
```

<a id="sym-1182106"></a>

## Audio::FQuartzClockProxy::operator const FName&

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 82 · function

```
Audio::FQuartzClockProxy::operator const FName&() const
```

Границы Ctags · строки 82–82

```
82 Возвращает ClockId
```

<a id="sym-1182107"></a>

## Audio::FQuartzClock::FQuartzClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 115 · prototype

```
UE_API Audio::FQuartzClock::FQuartzClock(const FName & InName,const FQuartzClockSettings & InClockSettings,FQuartzClockManager * InOwningClockManagerPtr=nullptr)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181157)

Комментарий исходника

```
ctor
```

<a id="sym-1182108"></a>

## Audio::FQuartzClock::~FQuartzClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 118 · prototype

```
UE_API Audio::FQuartzClock::~FQuartzClock()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181158)

Комментарий исходника

```
dtor
```

<a id="sym-1182109"></a>

## Audio::FQuartzClock::ChangeTickRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 122 · prototype

```
UE_API void Audio::FQuartzClock::ChangeTickRate(FQuartzClockTickRate InNewTickRate,int32 NumFramesLeft=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181159)

Комментарий исходника

```
Transport Control:
alter the tick rate (take by-value to make sample-rate adjustments in-place)
```

<a id="sym-1182110"></a>

## Audio::FQuartzClock::ChangeTimeSignature

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 124 · prototype

```
UE_API void Audio::FQuartzClock::ChangeTimeSignature(const FQuartzTimeSignature & InNewTimeSignature)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181160)

<a id="sym-1182111"></a>

## Audio::FQuartzClock::Resume

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 126 · prototype

```
UE_API void Audio::FQuartzClock::Resume()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181161)

<a id="sym-1182112"></a>

## Audio::FQuartzClock::Pause

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 128 · prototype

```
UE_API void Audio::FQuartzClock::Pause()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181163)

<a id="sym-1182113"></a>

## Audio::FQuartzClock::Restart

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 130 · prototype

```
UE_API void Audio::FQuartzClock::Restart(bool bPause=true)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181164)

<a id="sym-1182114"></a>

## Audio::FQuartzClock::Stop

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 132 · prototype

```
UE_API void Audio::FQuartzClock::Stop(bool CancelPendingEvents)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181162)

<a id="sym-1182115"></a>

## Audio::FQuartzClock::SetSampleRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 134 · prototype

```
UE_API void Audio::FQuartzClock::SetSampleRate(float InNewSampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181171)

<a id="sym-1182116"></a>

## Audio::FQuartzClock::ResetTransport

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 136 · prototype

```
UE_API void Audio::FQuartzClock::ResetTransport(const int32 NumFramesToTickBeforeReset=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181194)

<a id="sym-1182117"></a>

## Audio::FQuartzClock::AddToTickDelay

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 139 · prototype

```
UE_API void Audio::FQuartzClock::AddToTickDelay(int32 NumFramesOfDelayToAdd)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181195)

Комментарий исходника

```
(used for StartOtherClock command to handle the sub-tick as the target clock)
```

<a id="sym-1182118"></a>

## Audio::FQuartzClock::SetTickDelay

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 142 · prototype

```
UE_API void Audio::FQuartzClock::SetTickDelay(int32 NumFramesOfDelay)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181196)

Комментарий исходника

```
(used for StartOtherClock command to handle the sub-tick as the target clock)
```

<a id="sym-1182119"></a>

## Audio::FQuartzClock::Shutdown

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 144 · prototype

```
UE_API void Audio::FQuartzClock::Shutdown()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181165)

<a id="sym-1182120"></a>

## Audio::FQuartzClock::GetTickRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 147 · prototype

```
UE_API FQuartzClockTickRate Audio::FQuartzClock::GetTickRate()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181191)

Комментарий исходника

```
Getters:
```

<a id="sym-1182121"></a>

## Audio::FQuartzClock::GetName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 149 · prototype

```
UE_API FName Audio::FQuartzClock::GetName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181192)

<a id="sym-1182122"></a>

## Audio::FQuartzClock::IgnoresFlush

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 151 · prototype

```
UE_API bool Audio::FQuartzClock::IgnoresFlush() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181172)

<a id="sym-1182123"></a>

## Audio::FQuartzClock::DoesMatchSettings

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 153 · prototype

```
UE_API bool Audio::FQuartzClock::DoesMatchSettings(const FQuartzClockSettings & InClockSettings) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181173)

<a id="sym-1182124"></a>

## Audio::FQuartzClock::HasPendingEvents

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 155 · prototype

```
UE_API bool Audio::FQuartzClock::HasPendingEvents() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181180)

<a id="sym-1182125"></a>

## Audio::FQuartzClock::NumPendingEvents

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 157 · prototype

```
UE_API int32 Audio::FQuartzClock::NumPendingEvents() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181181)

<a id="sym-1182126"></a>

## Audio::FQuartzClock::IsRunning

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 159 · prototype

```
UE_API bool Audio::FQuartzClock::IsRunning() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181182)

<a id="sym-1182127"></a>

## Audio::FQuartzClock::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 161 · prototype

```
UE_API float Audio::FQuartzClock::GetDurationOfQuantizationTypeInSeconds(const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181183)

<a id="sym-1182128"></a>

## Audio::FQuartzClock::GetBeatProgressPercent

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 163 · prototype

```
UE_API float Audio::FQuartzClock::GetBeatProgressPercent(const EQuartzCommandQuantization & QuantizationType) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181184)

<a id="sym-1182129"></a>

## Audio::FQuartzClock::GetCurrentTimestamp

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 165 · prototype

```
UE_API FQuartzTransportTimeStamp Audio::FQuartzClock::GetCurrentTimestamp()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181185)

<a id="sym-1182130"></a>

## Audio::FQuartzClock::GetEstimatedRunTime

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 167 · prototype

```
UE_API float Audio::FQuartzClock::GetEstimatedRunTime()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181186)

<a id="sym-1182131"></a>

## Audio::FQuartzClock::GetMixerDevice

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 169 · prototype

```
UE_API FMixerDevice * Audio::FQuartzClock::GetMixerDevice()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181187)

<a id="sym-1182132"></a>

## Audio::FQuartzClock::GetSourceManager

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 171 · prototype

```
UE_API FMixerSourceManager * Audio::FQuartzClock::GetSourceManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181190)

<a id="sym-1182133"></a>

## Audio::FQuartzClock::GetClockManager

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 173 · prototype

```
UE_API FQuartzClockManager * Audio::FQuartzClock::GetClockManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181193)

<a id="sym-1182134"></a>

## Audio::FQuartzClock::GetCommandQueue

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 175 · prototype

```
UE_API FQuartzClockCommandQueueWeakPtr Audio::FQuartzClock::GetCommandQueue() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181168)

<a id="sym-1182135"></a>

## Audio::FQuartzClock::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 178 · prototype

```
UE_API void Audio::FQuartzClock::SubscribeToTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181174)

Комментарий исходника

```
Metronome Event Subscription:
```

<a id="sym-1182136"></a>

## Audio::FQuartzClock::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 180 · prototype

```
UE_API void Audio::FQuartzClock::SubscribeToAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181175)

<a id="sym-1182137"></a>

## Audio::FQuartzClock::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 182 · prototype

```
UE_API void Audio::FQuartzClock::UnsubscribeFromTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181176)

<a id="sym-1182138"></a>

## Audio::FQuartzClock::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 184 · prototype

```
UE_API void Audio::FQuartzClock::UnsubscribeFromAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181177)

<a id="sym-1182139"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 187 · prototype

```
UE_API void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizedRequestData & InQuantizedRequestData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181188)

Комментарий исходника

```
Quantized Command Management:
```

<a id="sym-1182140"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 188 · prototype

```
UE_API void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizedCommandInitInfo & InQuantizationCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181189)

<a id="sym-1182141"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 190 · prototype

```
UE_API void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizationBoundary InQuantizationBoundary,TSharedPtr<IQuartzQuantizedCommand> InNewEvent)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181178)

<a id="sym-1182142"></a>

## Audio::FQuartzClock::CancelQuantizedCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 192 · prototype

```
UE_API bool Audio::FQuartzClock::CancelQuantizedCommand(TSharedPtr<IQuartzQuantizedCommand> InCommandPtr)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181179)

<a id="sym-1182143"></a>

## Audio::FQuartzClock::LowResolutionTick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 196 · prototype

```
UE_API void Audio::FQuartzClock::LowResolutionTick(float InDeltaTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181166)

Комментарий исходника

```
low-resolution clock update
(not sample-accurate!, useful when running without an Audio Device)
```

<a id="sym-1182144"></a>

## Audio::FQuartzClock::Tick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 199 · prototype

```
UE_API void Audio::FQuartzClock::Tick(int32 InNumFramesUntilNextTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181167)

Комментарий исходника

```
sample accurate clock update
```

<a id="sym-1182145"></a>

## Audio::FQuartzClock::PendingCommand::PendingCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 206 · function

```
Audio::FQuartzClock::PendingCommand::PendingCommand(TSharedPtr<IQuartzQuantizedCommand> InCommand,int32 InNumFramesUntilExec)
```

AST · строки 206–210

```
207 Инициализирует — : Command(InCommand) , NumFramesUntilExec(InNumFramesUntilExec)
209 Пустое тело функции.
```

<a id="sym-1182146"></a>

## Audio::FQuartzClock::UpdateCachedState

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 221 · prototype

```
void Audio::FQuartzClock::UpdateCachedState()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181170)

<a id="sym-1182147"></a>

## Audio::FQuartzClock::TickInternal

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 236 · prototype

```
void Audio::FQuartzClock::TickInternal(int32 InNumFramesUntilNextTick,TArray<PendingCommand> & CommandsToTick,int32 FramesOfLatency=0,int32 FramesOfDelay=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181169)

<a id="sym-1182148"></a>

## Audio::FQuartzClock::CancelQuantizedCommandInternal

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 238 · prototype

```
bool Audio::FQuartzClock::CancelQuantizedCommandInternal(TSharedPtr<IQuartzQuantizedCommand> InCommandPtr,TArray<PendingCommand> & CommandsToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181197)

<a id="sym-1182149"></a>

## Audio::FQuartzClock::FQuartzClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClock.h, строка 242 · prototype

```
Audio::FQuartzClock::FQuartzClock()
```

Явное объявление · строки 242–242

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1182150"></a>

## UQuartzClockHandle::UQuartzClockHandle

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 33 · prototype

```
UQuartzClockHandle::UQuartzClockHandle()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181198)

Комментарий исходника

```
ctor
```

<a id="sym-1182151"></a>

## UQuartzClockHandle::~UQuartzClockHandle

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 36 · prototype

```
UQuartzClockHandle::~UQuartzClockHandle()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181199)

Комментарий исходника

```
dtor
```

<a id="sym-1182152"></a>

## UQuartzClockHandle::BeginDestroy

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 39 · prototype

```
void UQuartzClockHandle::BeginDestroy()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181200)

Комментарий исходника

```
begin UObject interface
```

<a id="sym-1182153"></a>

## UQuartzClockHandle::ShouldUnsubscribe

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 44 · prototype

```
bool UQuartzClockHandle::ShouldUnsubscribe()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181202)

Комментарий исходника

```
begin FQuartzTickableObject interface
```

<a id="sym-1182154"></a>

## UQuartzClockHandle::StartClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 53 · prototype

```
void UQuartzClockHandle::StartClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181203)

Комментарий исходника

```
Clock manipulation
```

<a id="sym-1182155"></a>

## UQuartzClockHandle::StopClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 56 · prototype

```
void UQuartzClockHandle::StopClock(const UObject * WorldContextObject,bool CancelPendingEvents,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181204)

<a id="sym-1182156"></a>

## UQuartzClockHandle::PauseClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 59 · prototype

```
void UQuartzClockHandle::PauseClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181206)

<a id="sym-1182157"></a>

## UQuartzClockHandle::ResumeClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 62 · prototype

```
void UQuartzClockHandle::ResumeClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181208)

<a id="sym-1182158"></a>

## UQuartzClockHandle::ResetTransport

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 65 · prototype

```
void UQuartzClockHandle::ResetTransport(const UObject * WorldContextObject,const FOnQuartzCommandEventBP & InDelegate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181212)

<a id="sym-1182159"></a>

## UQuartzClockHandle::ResetTransportQuantized

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 68 · prototype

```
void UQuartzClockHandle::ResetTransportQuantized(const UObject * WorldContextObject,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181214)

<a id="sym-1182160"></a>

## UQuartzClockHandle::IsClockRunning

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 71 · prototype

```
bool UQuartzClockHandle::IsClockRunning(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181216)

<a id="sym-1182161"></a>

## UQuartzClockHandle::NotifyOnQuantizationBoundary

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 74 · prototype

```
void UQuartzClockHandle::NotifyOnQuantizationBoundary(const UObject * WorldContextObject,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,float InMsOffset=0.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181217)

<a id="sym-1182162"></a>

## UQuartzClockHandle::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 83 · prototype

```
float UQuartzClockHandle::GetDurationOfQuantizationTypeInSeconds(const UObject * WorldContextObject,const EQuartzCommandQuantization & QuantizationType,float Multiplier=1.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181219)

Комментарий исходника

```
Returns the duration in seconds of the given Quantization Type

@param The Quantization type to measure
@param The quantity of the Quantization Type to calculate the time of
@return The duration, in seconds, of a multiplier amount of the Quantization Type, or -1 in the case the clock is invalid
```

<a id="sym-1182163"></a>

## UQuartzClockHandle::GetCurrentTimestamp

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 87 · prototype

```
FQuartzTransportTimeStamp UQuartzClockHandle::GetCurrentTimestamp(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181220)

Комментарий исходника

```
Retrieves a timestamp for the clock
```

<a id="sym-1182164"></a>

## UQuartzClockHandle::GetEstimatedRunTime

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 91 · prototype

```
float UQuartzClockHandle::GetEstimatedRunTime(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181221)

Комментарий исходника

```
Returns the amount of time, in seconds, the clock has been running. Caution: due to latency, this will not be perfectly accurate
```

<a id="sym-1182165"></a>

## UQuartzClockHandle::StartOtherClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 95 · prototype

```
void UQuartzClockHandle::StartOtherClock(const UObject * WorldContextObject,FName OtherClockName,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181222)

Комментарий исходника

```
"other" clock manipulation
```

<a id="sym-1182166"></a>

## UQuartzClockHandle::SubscribeToQuantizationEvent

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 99 · prototype

```
void UQuartzClockHandle::SubscribeToQuantizationEvent(const UObject * WorldContextObject,EQuartzCommandQuantization InQuantizationBoundary,const FOnQuartzMetronomeEventBP & OnQuantizationEvent,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181224)

Комментарий исходника

```
Metronome subscription
```

<a id="sym-1182167"></a>

## UQuartzClockHandle::SubscribeToAllQuantizationEvents

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 102 · prototype

```
void UQuartzClockHandle::SubscribeToAllQuantizationEvents(const UObject * WorldContextObject,const FOnQuartzMetronomeEventBP & OnQuantizationEvent,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181226)

<a id="sym-1182168"></a>

## UQuartzClockHandle::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 105 · prototype

```
void UQuartzClockHandle::UnsubscribeFromTimeDivision(const UObject * WorldContextObject,EQuartzCommandQuantization InQuantizationBoundary,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181228)

<a id="sym-1182169"></a>

## UQuartzClockHandle::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 108 · prototype

```
void UQuartzClockHandle::UnsubscribeFromAllTimeDivisions(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181230)

<a id="sym-1182170"></a>

## UQuartzClockHandle::SetMillisecondsPerTick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 112 · prototype

```
void UQuartzClockHandle::SetMillisecondsPerTick(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & QuantizationBoundary,const FOnQuartzCommandEventBP & Delegate,UQuartzClockHandle * & ClockHandle,float MillisecondsPerTick=100.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181232)

Комментарий исходника

```
Metronome Alteration (setters)
```

<a id="sym-1182171"></a>

## UQuartzClockHandle::SetTicksPerSecond

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 115 · prototype

```
void UQuartzClockHandle::SetTicksPerSecond(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & QuantizationBoundary,const FOnQuartzCommandEventBP & Delegate,UQuartzClockHandle * & ClockHandle,float TicksPerSecond=10.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181233)

<a id="sym-1182172"></a>

## UQuartzClockHandle::SetSecondsPerTick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 118 · prototype

```
void UQuartzClockHandle::SetSecondsPerTick(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & QuantizationBoundary,const FOnQuartzCommandEventBP & Delegate,UQuartzClockHandle * & ClockHandle,float SecondsPerTick=0.25f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181234)

<a id="sym-1182173"></a>

## UQuartzClockHandle::SetThirtySecondNotesPerMinute

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 121 · prototype

```
void UQuartzClockHandle::SetThirtySecondNotesPerMinute(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & QuantizationBoundary,const FOnQuartzCommandEventBP & Delegate,UQuartzClockHandle * & ClockHandle,float ThirtySecondsNotesPerMinute=960.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181235)

<a id="sym-1182174"></a>

## UQuartzClockHandle::SetBeatsPerMinute

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 124 · prototype

```
void UQuartzClockHandle::SetBeatsPerMinute(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & QuantizationBoundary,const FOnQuartzCommandEventBP & Delegate,UQuartzClockHandle * & ClockHandle,float BeatsPerMinute=60.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181236)

<a id="sym-1182175"></a>

## UQuartzClockHandle::GetMillisecondsPerTick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 128 · prototype

```
float UQuartzClockHandle::GetMillisecondsPerTick(const UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181239)

Комментарий исходника

```
Metronome getters
```

<a id="sym-1182176"></a>

## UQuartzClockHandle::GetTicksPerSecond

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 131 · prototype

```
float UQuartzClockHandle::GetTicksPerSecond(const UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181240)

<a id="sym-1182177"></a>

## UQuartzClockHandle::GetSecondsPerTick

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 134 · prototype

```
float UQuartzClockHandle::GetSecondsPerTick(const UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181241)

<a id="sym-1182178"></a>

## UQuartzClockHandle::GetThirtySecondNotesPerMinute

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 137 · prototype

```
float UQuartzClockHandle::GetThirtySecondNotesPerMinute(const UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181242)

<a id="sym-1182179"></a>

## UQuartzClockHandle::GetBeatsPerMinute

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 140 · prototype

```
float UQuartzClockHandle::GetBeatsPerMinute(const UObject * WorldContextObject) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181243)

<a id="sym-1182180"></a>

## UQuartzClockHandle::GetBeatProgressPercent

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 148 · prototype

```
float UQuartzClockHandle::GetBeatProgressPercent(EQuartzCommandQuantization QuantizationBoundary=EQuartzCommandQuantization::Beat,float PhaseOffset=0.f,float MsOffset=0.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181244)

Комментарий исходника

```
Returns the current progress until the next occurrence of the provided musical duration as a float value from 0 (previous beat) to 1 (next beat).
This is useful for indexing into curves to animate parameters to musical time.
Ms and Phase offsets are combined internally.
```

<a id="sym-1182181"></a>

## UQuartzClockHandle::QueueQuantizedSound

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 160 · prototype

```
void UQuartzClockHandle::QueueQuantizedSound(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle,const FAudioComponentCommandInfo & AudioComponentData,const FOnQuartzCommandEventBP & InDelegate,const FQuartzQuantizationBoundary & InTargetBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181210)

Комментарий исходника

```
End Blueprint Interface
```

<a id="sym-1182182"></a>

## UQuartzClockHandle::SubscribeToClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 162 · prototype

```
UQuartzClockHandle * UQuartzClockHandle::SubscribeToClock(const UObject * WorldContextObject,FName ClockName,Audio::FQuartzClockProxy const * InHandlePtr=nullptr)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181245)

<a id="sym-1182183"></a>

## UQuartzClockHandle::GetClockName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 164 · function

```
FName UQuartzClockHandle::GetClockName() const
```

AST · строки 164–164

```
164 Возвращает CurrentClockId
```

<a id="sym-1182184"></a>

## UQuartzClockHandle::DoesClockExist

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 166 · function

```
bool UQuartzClockHandle::DoesClockExist(const UObject * WorldContextObject) const
```

Возвращает результат RawHandle.DoesClockExist без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает RawHandle.DoesClockExist()
```

<a id="sym-1182185"></a>

## UQuartzClockHandle::GetCurrentTickRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 171 · prototype

```
bool UQuartzClockHandle::GetCurrentTickRate(const UObject * WorldContextObject,Audio::FQuartzClockTickRate & OutTickRate) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181246)

<a id="sym-1182186"></a>

## UQuartzClockHandle::SetTickRateInternal

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockHandle.h, строка 174 · prototype

```
void UQuartzClockHandle::SetTickRateInternal(const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,const Audio::FQuartzClockTickRate & NewTickRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181237)

<a id="sym-1182187"></a>

## Audio::FQuartzClockManager::FQuartzClockManager

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 21 · prototype

```
Audio::FQuartzClockManager::FQuartzClockManager(Audio::FMixerDevice * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181247)

Комментарий исходника

```
ctor
```

<a id="sym-1182188"></a>

## Audio::FQuartzClockManager::~FQuartzClockManager

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 24 · prototype

```
Audio::FQuartzClockManager::~FQuartzClockManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181248)

Комментарий исходника

```
dtor
```

<a id="sym-1182189"></a>

## Audio::FQuartzClockManager::GetNumClocks

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 26 · function

```
int32 Audio::FQuartzClockManager::GetNumClocks() const
```

Возвращает результат ActiveClocks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает ActiveClocks.Num()
```

<a id="sym-1182190"></a>

## Audio::FQuartzClockManager::Update

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 29 · prototype

```
void Audio::FQuartzClockManager::Update(int32 NumFramesUntilNextUpdate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181249)

Комментарий исходника

```
Called on AudioRenderThread
```

<a id="sym-1182191"></a>

## Audio::FQuartzClockManager::UpdateClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 30 · prototype

```
void Audio::FQuartzClockManager::UpdateClock(FName InClockToAdvance,int32 NumFramesToAdvance)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181251)

<a id="sym-1182192"></a>

## Audio::FQuartzClockManager::LowResoultionUpdate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 35 · prototype

```
void Audio::FQuartzClockManager::LowResoultionUpdate(float DeltaTimeSeconds)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181250)

Комментарий исходника

```
can be called from any thread for low-resolution clock updates
(i.e. used when running without an audio device)
not sample-accurate!
```

<a id="sym-1182193"></a>

## Audio::FQuartzClockManager::GetOrCreateClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 39 · prototype

```
FQuartzClockProxy Audio::FQuartzClockManager::GetOrCreateClock(const FName & InClockName,const FQuartzClockSettings & InClockSettings,bool bOverrideTickRateIfClockExists=false)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181252)

Комментарий исходника

```
add (and take ownership of) a new clock
safe to call from AudioThread (uses critical section)
```

<a id="sym-1182194"></a>

## Audio::FQuartzClockManager::GetClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 40 · prototype

```
FQuartzClockProxy Audio::FQuartzClockManager::GetClock(const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181253)

<a id="sym-1182195"></a>

## Audio::FQuartzClockManager::DoesClockExist

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 43 · prototype

```
bool Audio::FQuartzClockManager::DoesClockExist(const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181254)

Комментарий исходника

```
returns true if a clock with the given name already exists.
```

<a id="sym-1182196"></a>

## Audio::FQuartzClockManager::IsClockRunning

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 46 · prototype

```
bool Audio::FQuartzClockManager::IsClockRunning(const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181255)

Комментарий исходника

```
returns true if the name is running
```

<a id="sym-1182197"></a>

## Audio::FQuartzClockManager::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 49 · prototype

```
float Audio::FQuartzClockManager::GetDurationOfQuantizationTypeInSeconds(const FName & InClockName,const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181256)

Комментарий исходника

```
Returns the duration in seconds of the given Quantization Type, or -1 if the Clock is invalid or nonexistent
```

<a id="sym-1182198"></a>

## Audio::FQuartzClockManager::GetCurrentTimestamp

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 52 · prototype

```
FQuartzTransportTimeStamp Audio::FQuartzClockManager::GetCurrentTimestamp(const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181257)

Комментарий исходника

```
Returns the current location of the clock in the transport
```

<a id="sym-1182199"></a>

## Audio::FQuartzClockManager::GetEstimatedRunTime

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 55 · prototype

```
float Audio::FQuartzClockManager::GetEstimatedRunTime(const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181258)

Комментарий исходника

```
Returns the amount of time, in seconds, the clock has been running. Caution: due to latency, this will not be perfectly accurate
```

<a id="sym-1182200"></a>

## Audio::FQuartzClockManager::RemoveClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 59 · prototype

```
void Audio::FQuartzClockManager::RemoveClock(const FName & InName,bool bForceSynchronous=false)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181259)

Комментарий исходника

```
remove existing clock
safe to call from AudioThread (uses Audio Render Thread Command)
```

<a id="sym-1182201"></a>

## Audio::FQuartzClockManager::GetTickRateForClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 63 · prototype

```
FQuartzClockTickRate Audio::FQuartzClockManager::GetTickRateForClock(const FName & InName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181261)

Комментарий исходника

```
get Tick rate for clock
safe to call from AudioThread (uses critical section)
```

<a id="sym-1182202"></a>

## Audio::FQuartzClockManager::SetTickRateForClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 65 · prototype

```
void Audio::FQuartzClockManager::SetTickRateForClock(const FQuartzClockTickRate & InNewTickRate,const FName & InName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181262)

<a id="sym-1182203"></a>

## Audio::FQuartzClockManager::ResumeClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 69 · prototype

```
void Audio::FQuartzClockManager::ResumeClock(const FName & InName,int32 NumFramesToDelayStart=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181264)

Комментарий исходника

```
start the given clock
safe to call from AudioThread (uses Audio Render Thread command)
```

<a id="sym-1182204"></a>

## Audio::FQuartzClockManager::StopClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 73 · prototype

```
void Audio::FQuartzClockManager::StopClock(const FName & InName,bool CancelPendingEvents)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181266)

Комментарий исходника

```
stop the given clock
safe to call from AudioThread (uses Audio Render Thread command)
```

<a id="sym-1182205"></a>

## Audio::FQuartzClockManager::PauseClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 77 · prototype

```
void Audio::FQuartzClockManager::PauseClock(const FName & InName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181268)

Комментарий исходника

```
stop the given clock
safe to call from AudioThread (uses Audio Render Thread command)
```

<a id="sym-1182206"></a>

## Audio::FQuartzClockManager::Flush

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 80 · prototype

```
void Audio::FQuartzClockManager::Flush()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181270)

Комментарий исходника

```
shutdown all clocks that don't ignore Flush() (i.e. level change)
```

<a id="sym-1182207"></a>

## Audio::FQuartzClockManager::Shutdown

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 83 · prototype

```
void Audio::FQuartzClockManager::Shutdown()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181271)

Комментарий исходника

```
stop all clocks and cancel all pending events
```

<a id="sym-1182208"></a>

## Audio::FQuartzClockManager::AddCommandToClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 87 · prototype

```
FQuartzQuantizedCommandHandle Audio::FQuartzClockManager::AddCommandToClock(FQuartzQuantizedCommandInitInfo & InQuantizationCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181272)

Комментарий исходника

```
add a new command to a given clock
safe to call from AudioThread (uses Audio Render Thread command)
```

<a id="sym-1182209"></a>

## Audio::FQuartzClockManager::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 92 · prototype

```
void Audio::FQuartzClockManager::SubscribeToTimeDivision(FName InClockName,MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181273)

Комментарий исходника

```
subscribe to a specific time division on a clock
TODO: update the metronome subscription functions to take an FQuartzGameThreadSubscriber instead of the Command queue ptr
(to support metronome event offset)
```

<a id="sym-1182210"></a>

## Audio::FQuartzClockManager::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 95 · prototype

```
void Audio::FQuartzClockManager::SubscribeToAllTimeDivisions(FName InClockName,MetronomeCommandQueuePtr InListenerQueue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181275)

Комментарий исходника

```
subscribe to all time divisions on a clock
```

<a id="sym-1182211"></a>

## Audio::FQuartzClockManager::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 98 · prototype

```
void Audio::FQuartzClockManager::UnsubscribeFromTimeDivision(FName InClockName,MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181277)

Комментарий исходника

```
un-subscribe from a specific time division on a clock
```

<a id="sym-1182212"></a>

## Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 101 · prototype

```
void Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions(FName InClockName,MetronomeCommandQueuePtr InListenerQueue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181279)

Комментарий исходника

```
un-subscribe from all time divisions on a specific clock
```

<a id="sym-1182213"></a>

## Audio::FQuartzClockManager::CancelCommandOnClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 104 · prototype

```
bool Audio::FQuartzClockManager::CancelCommandOnClock(FName InOwningClockName,TSharedPtr<IQuartzQuantizedCommand> InCommandPtr)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181281)

Комментарий исходника

```
cancel a queued command on a clock (i.e. cancel a PlayQuantized command if the sound is stopped before it is played)
```

<a id="sym-1182214"></a>

## Audio::FQuartzClockManager::HasClockBeenTickedThisUpdate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 106 · prototype

```
bool Audio::FQuartzClockManager::HasClockBeenTickedThisUpdate(FName InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181282)

<a id="sym-1182215"></a>

## Audio::FQuartzClockManager::GetLastUpdateSizeInFrames

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 108 · function

```
int32 Audio::FQuartzClockManager::GetLastUpdateSizeInFrames() const
```

AST · строки 108–108

```
108 Возвращает LastUpdateSizeInFrames
```

<a id="sym-1182216"></a>

## Audio::FQuartzClockManager::GetMixerDevice

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 111 · prototype

```
FMixerDevice * Audio::FQuartzClockManager::GetMixerDevice() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181283)

Комментарий исходника

```
get access to the owning FMixerDevice
```

<a id="sym-1182217"></a>

## Audio::FQuartzClockManager::TickClocks

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 115 · prototype

```
void Audio::FQuartzClockManager::TickClocks(int32 NumFramesToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181284)

Комментарий исходника

```
updates all active clocks
```

<a id="sym-1182218"></a>

## Audio::FQuartzClockManager::FindClock

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerClockManager.h, строка 118 · prototype

```
TSharedPtr<FQuartzClock> Audio::FQuartzClockManager::FindClock(const FName & InName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181285)

Комментарий исходника

```
find clock with a given key
```

<a id="sym-1182219"></a>

## Audio::FQuantizedPlayCommand::FQuantizedPlayCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 13 · prototype

```
Audio::FQuantizedPlayCommand::FQuantizedPlayCommand()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181286)

Комментарий исходника

```
ctor
```

<a id="sym-1182220"></a>

## Audio::FQuantizedPlayCommand::~FQuantizedPlayCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 16 · prototype

```
Audio::FQuantizedPlayCommand::~FQuantizedPlayCommand()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182221"></a>

## Audio::FQuantizedPlayCommand::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 18 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedPlayCommand::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181287)

<a id="sym-1182222"></a>

## Audio::FQuantizedPlayCommand::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 20 · prototype

```
void Audio::FQuantizedPlayCommand::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181288)

<a id="sym-1182223"></a>

## Audio::FQuantizedPlayCommand::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 22 · prototype

```
void Audio::FQuantizedPlayCommand::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181289)

<a id="sym-1182224"></a>

## Audio::FQuantizedPlayCommand::CancelCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 24 · prototype

```
void Audio::FQuantizedPlayCommand::CancelCustom()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181290)

<a id="sym-1182225"></a>

## Audio::FQuantizedPlayCommand::RequiresAudioDevice

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 26 · function

```
bool Audio::FQuantizedPlayCommand::RequiresAudioDevice() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1182226"></a>

## Audio::FQuantizedPlayCommand::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 28 · prototype

```
FName Audio::FQuantizedPlayCommand::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181291)

<a id="sym-1182227"></a>

## Audio::FQuantizedPlayCommand::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 31 · function

```
EQuartzCommandType Audio::FQuantizedPlayCommand::GetCommandType() const
```

AST · строки 31–31

```
31 Возвращает EQuartzCommandType::PlaySound
```

<a id="sym-1182228"></a>

## Audio::FQuantizedPlayCommand::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 33 · prototype

```
int32 Audio::FQuantizedPlayCommand::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181292)

<a id="sym-1182229"></a>

## Audio::FQuantizedQueueCommand::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 48 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedQueueCommand::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181294)

<a id="sym-1182230"></a>

## Audio::FQuantizedQueueCommand::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 50 · prototype

```
void Audio::FQuantizedQueueCommand::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181295)

<a id="sym-1182231"></a>

## Audio::FQuantizedQueueCommand::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 52 · prototype

```
int32 Audio::FQuantizedQueueCommand::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181296)

<a id="sym-1182232"></a>

## Audio::FQuantizedQueueCommand::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 54 · prototype

```
void Audio::FQuantizedQueueCommand::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181297)

<a id="sym-1182233"></a>

## Audio::FQuantizedQueueCommand::RequiresAudioDevice

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 56 · function

```
bool Audio::FQuantizedQueueCommand::RequiresAudioDevice() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1182234"></a>

## Audio::FQuantizedQueueCommand::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 58 · prototype

```
FName Audio::FQuantizedQueueCommand::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181298)

<a id="sym-1182235"></a>

## Audio::FQuantizedQueueCommand::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 59 · function

```
EQuartzCommandType Audio::FQuantizedQueueCommand::GetCommandType() const
```

AST · строки 59–59

```
59 Возвращает EQuartzCommandType::QueueSoundToPlay
```

<a id="sym-1182236"></a>

## Audio::FQuantizedQueueCommand::SetQueueCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 61 · prototype

```
void Audio::FQuantizedQueueCommand::SetQueueCommand(const FAudioComponentCommandInfo & InAudioCommandData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181293)

<a id="sym-1182237"></a>

## Audio::FQuantizedQueueCommand::FQuantizedQueueCommand

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 63 · function

```
Audio::FQuantizedQueueCommand::FQuantizedQueueCommand()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1182238"></a>

## Audio::FQuantizedTickRateChange::SetTickRate

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 76 · function

```
void Audio::FQuantizedTickRateChange::SetTickRate(const FQuartzClockTickRate & InTickRate)
```

Выполняет присваивание TickRate из InTickRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в TickRate значение InTickRate
```

<a id="sym-1182239"></a>

## Audio::FQuantizedTickRateChange::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 81 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedTickRateChange::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181299)

<a id="sym-1182240"></a>

## Audio::FQuantizedTickRateChange::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 83 · prototype

```
void Audio::FQuantizedTickRateChange::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181300)

<a id="sym-1182241"></a>

## Audio::FQuantizedTickRateChange::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 85 · prototype

```
void Audio::FQuantizedTickRateChange::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181301)

<a id="sym-1182242"></a>

## Audio::FQuantizedTickRateChange::IsClockAltering

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 87 · function

```
bool Audio::FQuantizedTickRateChange::IsClockAltering()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1182243"></a>

## Audio::FQuantizedTickRateChange::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 89 · prototype

```
FName Audio::FQuantizedTickRateChange::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181302)

<a id="sym-1182244"></a>

## Audio::FQuantizedTickRateChange::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 90 · function

```
EQuartzCommandType Audio::FQuantizedTickRateChange::GetCommandType() const
```

AST · строки 90–90

```
90 Возвращает EQuartzCommandType::TickRateChange
```

<a id="sym-1182245"></a>

## Audio::FQuantizedTransportReset::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 103 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedTransportReset::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181303)

<a id="sym-1182246"></a>

## Audio::FQuantizedTransportReset::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 105 · prototype

```
void Audio::FQuantizedTransportReset::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181304)

<a id="sym-1182247"></a>

## Audio::FQuantizedTransportReset::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 107 · prototype

```
void Audio::FQuantizedTransportReset::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181305)

<a id="sym-1182248"></a>

## Audio::FQuantizedTransportReset::IsClockAltering

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 109 · function

```
bool Audio::FQuantizedTransportReset::IsClockAltering()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1182249"></a>

## Audio::FQuantizedTransportReset::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 111 · prototype

```
FName Audio::FQuantizedTransportReset::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181306)

<a id="sym-1182250"></a>

## Audio::FQuantizedTransportReset::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 112 · function

```
EQuartzCommandType Audio::FQuantizedTransportReset::GetCommandType() const
```

AST · строки 112–112

```
112 Возвращает EQuartzCommandType::TransportReset
```

<a id="sym-1182251"></a>

## Audio::FQuantizedOtherClockStart::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 124 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedOtherClockStart::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181307)

<a id="sym-1182252"></a>

## Audio::FQuantizedOtherClockStart::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 126 · prototype

```
void Audio::FQuantizedOtherClockStart::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181308)

<a id="sym-1182253"></a>

## Audio::FQuantizedOtherClockStart::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 128 · prototype

```
void Audio::FQuantizedOtherClockStart::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181309)

<a id="sym-1182254"></a>

## Audio::FQuantizedOtherClockStart::IsClockAltering

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 130 · function

```
bool Audio::FQuantizedOtherClockStart::IsClockAltering()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-1182255"></a>

## Audio::FQuantizedOtherClockStart::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 132 · prototype

```
FName Audio::FQuantizedOtherClockStart::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181310)

<a id="sym-1182256"></a>

## Audio::FQuantizedOtherClockStart::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 133 · function

```
EQuartzCommandType Audio::FQuantizedOtherClockStart::GetCommandType() const
```

AST · строки 133–133

```
133 Возвращает EQuartzCommandType::StartOtherClock
```

<a id="sym-1182257"></a>

## Audio::FQuantizedNotify::FQuantizedNotify

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 147 · prototype

```
Audio::FQuantizedNotify::FQuantizedNotify(float InMsOffset=0.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181311)

Комментарий исходника

```
ctor
```

<a id="sym-1182258"></a>

## Audio::FQuantizedNotify::~FQuantizedNotify

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 150 · prototype

```
Audio::FQuantizedNotify::~FQuantizedNotify()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182259"></a>

## Audio::FQuantizedNotify::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 152 · prototype

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedNotify::GetDeepCopyOfDerivedObject() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181314)

<a id="sym-1182260"></a>

## Audio::FQuantizedNotify::RequiresAudioDevice

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 154 · function

```
bool Audio::FQuantizedNotify::RequiresAudioDevice() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-1182261"></a>

## Audio::FQuantizedNotify::GetCommandName

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 156 · prototype

```
FName Audio::FQuantizedNotify::GetCommandName() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181315)

<a id="sym-1182262"></a>

## Audio::FQuantizedNotify::GetCommandType

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 158 · function

```
EQuartzCommandType Audio::FQuantizedNotify::GetCommandType() const
```

AST · строки 158–158

```
158 Возвращает EQuartzCommandType::Notify
```

<a id="sym-1182263"></a>

## Audio::FQuantizedNotify::OnQueuedCustom

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 160 · prototype

```
void Audio::FQuantizedNotify::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181313)

<a id="sym-1182264"></a>

## Audio::FQuantizedNotify::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Public/Quartz/AudioMixerQuantizedCommands.h, строка 162 · prototype

```
int32 Audio::FQuantizedNotify::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181312)

<a id="sym-1182265"></a>

## Audio::FQuartzMetronome::FQuartzMetronome

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 22 · prototype

```
Audio::FQuartzMetronome::FQuartzMetronome(FName InClockName={})
```

[Разбор связанной реализации](symbols-1182.md#sym-1181316)

Комментарий исходника

```
ctor
```

<a id="sym-1182266"></a>

## Audio::FQuartzMetronome::FQuartzMetronome

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 23 · prototype

```
Audio::FQuartzMetronome::FQuartzMetronome(const FQuartzTimeSignature & InTimeSignature,FName InClockName={})
```

[Разбор связанной реализации](symbols-1182.md#sym-1181317)

<a id="sym-1182267"></a>

## Audio::FQuartzMetronome::~FQuartzMetronome

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 26 · prototype

```
Audio::FQuartzMetronome::~FQuartzMetronome()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181318)

Комментарий исходника

```
dtor
```

<a id="sym-1182268"></a>

## Audio::FQuartzMetronome::Tick

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 29 · prototype

```
void Audio::FQuartzMetronome::Tick(int32 InNumSamples,int32 FramesOfLatency=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181319)

Комментарий исходника

```
Transport Control:
```

<a id="sym-1182269"></a>

## Audio::FQuartzMetronome::SetTickRate

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 31 · prototype

```
void Audio::FQuartzMetronome::SetTickRate(FQuartzClockTickRate InNewTickRate,int32 NumFramesLeft=0)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181320)

<a id="sym-1182270"></a>

## Audio::FQuartzMetronome::SetSampleRate

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 33 · prototype

```
void Audio::FQuartzMetronome::SetSampleRate(float InNewSampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181321)

<a id="sym-1182271"></a>

## Audio::FQuartzMetronome::SetTimeSignature

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 35 · prototype

```
void Audio::FQuartzMetronome::SetTimeSignature(const FQuartzTimeSignature & InNewTimeSignature)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181322)

<a id="sym-1182272"></a>

## Audio::FQuartzMetronome::ResetTransport

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 37 · prototype

```
void Audio::FQuartzMetronome::ResetTransport()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181341)

<a id="sym-1182273"></a>

## Audio::FQuartzMetronome::GetTickRate

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 40 · function

```
const FQuartzClockTickRate & Audio::FQuartzMetronome::GetTickRate() const
```

Границы Ctags · строки 40–40

```
40 Возвращает CurrentTickRate
```

<a id="sym-1182274"></a>

## Audio::FQuartzMetronome::GetFramesUntilBoundary

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 42 · prototype

```
double Audio::FQuartzMetronome::GetFramesUntilBoundary(FQuartzQuantizationBoundary InQuantizationBoundary) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181323)

<a id="sym-1182275"></a>

## Audio::FQuartzMetronome::GetTimeSignature

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 44 · function

```
const FQuartzTimeSignature & Audio::FQuartzMetronome::GetTimeSignature() const
```

Границы Ctags · строки 44–44

```
44 Возвращает CurrentTimeSignature
```

<a id="sym-1182276"></a>

## Audio::FQuartzMetronome::GetTimeStamp

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 46 · function

```
FQuartzTransportTimeStamp Audio::FQuartzMetronome::GetTimeStamp() const
```

AST · строки 46–46

```
46 Возвращает CurrentTimeStamp
```

<a id="sym-1182277"></a>

## Audio::FQuartzMetronome::GetTimeSinceStart

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 48 · function

```
double Audio::FQuartzMetronome::GetTimeSinceStart() const
```

AST · строки 48–48

```
48 Возвращает TimeSinceStart
```

<a id="sym-1182278"></a>

## Audio::FQuartzMetronome::GetLastTickCpuCycles64

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 50 · function

```
uint64 Audio::FQuartzMetronome::GetLastTickCpuCycles64() const
```

AST · строки 50–50

```
50 Возвращает LastTickCpuCycles64
```

<a id="sym-1182279"></a>

## Audio::FQuartzMetronome::CalculateDurationPhases

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 52 · prototype

```
void Audio::FQuartzMetronome::CalculateDurationPhases(float (& OutPhases)[static_cast<int32> (EQuartzCommandQuantization::Count)]) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181336)

<a id="sym-1182280"></a>

## Audio::FQuartzMetronome::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 55 · prototype

```
void Audio::FQuartzMetronome::SubscribeToTimeDivision(MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181337)

Комментарий исходника

```
Event Subscription
```

<a id="sym-1182281"></a>

## Audio::FQuartzMetronome::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 57 · prototype

```
void Audio::FQuartzMetronome::SubscribeToAllTimeDivisions(MetronomeCommandQueuePtr InListenerQueue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181338)

<a id="sym-1182282"></a>

## Audio::FQuartzMetronome::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 59 · prototype

```
void Audio::FQuartzMetronome::UnsubscribeFromTimeDivision(MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181339)

<a id="sym-1182283"></a>

## Audio::FQuartzMetronome::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 61 · prototype

```
void Audio::FQuartzMetronome::UnsubscribeFromAllTimeDivisions(MetronomeCommandQueuePtr InListenerQueue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181340)

<a id="sym-1182284"></a>

## Audio::FQuartzMetronome::RecalculateDurations

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 67 · prototype

```
void Audio::FQuartzMetronome::RecalculateDurations()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181342)

Комментарий исходника

```
Helpers:
```

<a id="sym-1182285"></a>

## Audio::FQuartzMetronome::FireEvents

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 69 · prototype

```
void Audio::FQuartzMetronome::FireEvents()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181343)

<a id="sym-1182286"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsPerBar

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 71 · prototype

```
float Audio::FQuartzMetronome::CountNumSubdivisionsPerBar(EQuartzCommandQuantization InSubdivision) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181324)

<a id="sym-1182287"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsSinceBarStart

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 73 · prototype

```
float Audio::FQuartzMetronome::CountNumSubdivisionsSinceBarStart(EQuartzCommandQuantization InSubdivision) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181325)

<a id="sym-1182288"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsSinceStart

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 75 · prototype

```
float Audio::FQuartzMetronome::CountNumSubdivisionsSinceStart(EQuartzCommandQuantization InSubdivision) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181326)

<a id="sym-1182289"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::Reset

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 92 · prototype

```
void Audio::FQuartzMetronome::FFramesInTimeValue::Reset()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181327)

<a id="sym-1182290"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 94 · prototype

```
double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](EQuartzCommandQuantization InTimeValue)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181328)

<a id="sym-1182291"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 95 · prototype

```
const double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](EQuartzCommandQuantization InTimeValue) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181329)

<a id="sym-1182292"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 96 · prototype

```
double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](int32 Index)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181330)

<a id="sym-1182293"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 97 · prototype

```
const double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181331)

<a id="sym-1182294"></a>

## Audio::FQuartzMetronome::FMetronomeEventEntry::Reset

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 105 · prototype

```
void Audio::FQuartzMetronome::FMetronomeEventEntry::Reset()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181332)

<a id="sym-1182295"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::Add

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 110 · prototype

```
void Audio::FQuartzMetronome::FPendingMetronomeEvents::Add(const EQuartzCommandQuantization InDuration,const int32 InFrame)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181335)

<a id="sym-1182296"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::Reset

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 111 · prototype

```
void Audio::FQuartzMetronome::FPendingMetronomeEvents::Reset()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181333)

<a id="sym-1182297"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::HasPendingEvent

Source/Runtime/AudioMixer/Public/Quartz/QuartzMetronome.h, строка 112 · prototype

```
bool Audio::FQuartzMetronome::FPendingMetronomeEvents::HasPendingEvent(const EQuartzCommandQuantization InDuration) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181334)

<a id="sym-1182298"></a>

## FQuartzTickableObjectsManager::Tick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 31 · prototype

```
void FQuartzTickableObjectsManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181350)

<a id="sym-1182299"></a>

## FQuartzTickableObjectsManager::IsTickable

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 32 · prototype

```
bool FQuartzTickableObjectsManager::IsTickable() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181351)

<a id="sym-1182300"></a>

## FQuartzTickableObjectsManager::SubscribeToQuartzTick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 33 · prototype

```
void FQuartzTickableObjectsManager::SubscribeToQuartzTick(FQuartzTickableObject * InObjectToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181352)

<a id="sym-1182301"></a>

## FQuartzTickableObjectsManager::UnsubscribeFromQuartzTick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 34 · prototype

```
void FQuartzTickableObjectsManager::UnsubscribeFromQuartzTick(FQuartzTickableObject * InObjectToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181353)

<a id="sym-1182302"></a>

## UQuartzSubsystem::UQuartzSubsystem

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 52 · prototype

```
UQuartzSubsystem::UQuartzSubsystem()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182303"></a>

## UQuartzSubsystem::~UQuartzSubsystem

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 53 · prototype

```
UQuartzSubsystem::~UQuartzSubsystem()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182304"></a>

## UQuartzSubsystem::Initialize

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 56 · prototype

```
void UQuartzSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181347)

Комментарий исходника

```
~ Begin UWorldSubsystem Interface
```

<a id="sym-1182305"></a>

## UQuartzSubsystem::Deinitialize

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 57 · prototype

```
void UQuartzSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181348)

<a id="sym-1182306"></a>

## UQuartzSubsystem::DoesSupportWorldType

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 58 · prototype

```
bool UQuartzSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181354)

<a id="sym-1182307"></a>

## UQuartzSubsystem::BeginDestroy

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 59 · prototype

```
void UQuartzSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181349)

<a id="sym-1182308"></a>

## UQuartzSubsystem::Tick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 63 · prototype

```
void UQuartzSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181355)

Комментарий исходника

```
~ Begin FTickableGameObject Interface
```

<a id="sym-1182309"></a>

## UQuartzSubsystem::IsTickableWhenPaused

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 64 · prototype

```
bool UQuartzSubsystem::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181356)

<a id="sym-1182310"></a>

## UQuartzSubsystem::IsTickable

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 65 · prototype

```
bool UQuartzSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181357)

<a id="sym-1182311"></a>

## UQuartzSubsystem::GetStatId

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 66 · prototype

```
TStatId UQuartzSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181358)

<a id="sym-1182312"></a>

## UQuartzSubsystem::SubscribeToQuartzTick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 70 · prototype

```
void UQuartzSubsystem::SubscribeToQuartzTick(FQuartzTickableObject * InObjectToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181359)

Комментарий исходника

```
these calls are forwarded to the internal FQuartzTickableObjectsManager
```

<a id="sym-1182313"></a>

## UQuartzSubsystem::UnsubscribeFromQuartzTick

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 71 · prototype

```
void UQuartzSubsystem::UnsubscribeFromQuartzTick(FQuartzTickableObject * InObjectToTick)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181360)

<a id="sym-1182314"></a>

## UQuartzSubsystem::GetProxyForClock

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 74 · prototype

```
Audio::FQuartzClockProxy UQuartzSubsystem::GetProxyForClock(FName ClockName) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181373)

Комментарий исходника

```
get C++ handle (proxy) to a clock if it exists
```

<a id="sym-1182315"></a>

## UQuartzSubsystem::AddProxyForExternalClock

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 77 · prototype

```
void UQuartzSubsystem::AddProxyForExternalClock(const Audio::FQuartzClockProxy & InProxy)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181374)

Комментарий исходника

```
allow an external clock (not ticked by the Audio Mixer or QuartzSubsystem) to be accessible via this subsystem
```

<a id="sym-1182316"></a>

## UQuartzSubsystem::Get

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 80 · prototype

```
UQuartzSubsystem * UQuartzSubsystem::Get(const UWorld * const World)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181361)

Комментарий исходника

```
static methods
```

<a id="sym-1182317"></a>

## UQuartzSubsystem::CreateRequestDataForTickRateChange

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 83 · prototype

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForTickRateChange(UQuartzClockHandle * InClockHandle,const FOnQuartzCommandEventBP & InDelegate,const Audio::FQuartzClockTickRate & InNewTickRate,const FQuartzQuantizationBoundary & InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181364)

Комментарий исходника

```
Helper functions for initializing quantized command initialization struct (to consolidate eyesore)
```

<a id="sym-1182318"></a>

## UQuartzSubsystem::CreateRequestDataForTransportReset

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 84 · prototype

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForTransportReset(UQuartzClockHandle * InClockHandle,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181365)

<a id="sym-1182319"></a>

## UQuartzSubsystem::CreateRequestDataForStartOtherClock

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 85 · prototype

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForStartOtherClock(UQuartzClockHandle * InClockHandle,FName InClockToStart,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181366)

<a id="sym-1182320"></a>

## UQuartzSubsystem::CreateRequestDataForSchedulePlaySound

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 86 · prototype

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForSchedulePlaySound(UQuartzClockHandle * InClockHandle,const FOnQuartzCommandEventBP & InDelegate,const FQuartzQuantizationBoundary & InQuantizationBoundary)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181362)

<a id="sym-1182321"></a>

## UQuartzSubsystem::CreateRequestDataForQuantizedNotify

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 87 · prototype

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForQuantizedNotify(UQuartzClockHandle * InClockHandle,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,float InMsOffset=0.f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181367)

<a id="sym-1182322"></a>

## UQuartzSubsystem::IsQuartzEnabled

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 90 · prototype

```
bool UQuartzSubsystem::IsQuartzEnabled()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181363)

<a id="sym-1182323"></a>

## UQuartzSubsystem::CreateNewClock

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 95 · prototype

```
UQuartzClockHandle * UQuartzSubsystem::CreateNewClock(const UObject * WorldContextObject,FName ClockName,FQuartzClockSettings InSettings,bool bOverrideSettingsIfClockExists=false,bool bUseAudioEngineClockManager=true)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181369)

Комментарий исходника

```
Clock Creation
create a new clock (or return handle if clock already exists)
```

<a id="sym-1182324"></a>

## UQuartzSubsystem::DeleteClockByName

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 99 · prototype

```
void UQuartzSubsystem::DeleteClockByName(const UObject * WorldContextObject,FName ClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181370)

Комментарий исходника

```
delete an existing clock given its name
```

<a id="sym-1182325"></a>

## UQuartzSubsystem::DeleteClockByHandle

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 103 · prototype

```
void UQuartzSubsystem::DeleteClockByHandle(const UObject * WorldContextObject,UQuartzClockHandle * & InClockHandle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181371)

Комментарий исходника

```
delete an existing clock given its clock handle
```

<a id="sym-1182326"></a>

## UQuartzSubsystem::GetHandleForClock

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 107 · prototype

```
UQuartzClockHandle * UQuartzSubsystem::GetHandleForClock(const UObject * WorldContextObject,FName ClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181372)

Комментарий исходника

```
get handle for existing clock
```

<a id="sym-1182327"></a>

## UQuartzSubsystem::DoesClockExist

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 111 · prototype

```
bool UQuartzSubsystem::DoesClockExist(const UObject * WorldContextObject,FName ClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181375)

Комментарий исходника

```
returns true if the clock exists
```

<a id="sym-1182328"></a>

## UQuartzSubsystem::IsClockRunning

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 115 · prototype

```
bool UQuartzSubsystem::IsClockRunning(const UObject * WorldContextObject,FName ClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181376)

Комментарий исходника

```
returns true if the clock is running
```

<a id="sym-1182329"></a>

## UQuartzSubsystem::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 119 · prototype

```
float UQuartzSubsystem::GetDurationOfQuantizationTypeInSeconds(const UObject * WorldContextObject,FName ClockName,const EQuartzCommandQuantization & QuantizationType,float Multiplier=1.0f)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181377)

Комментарий исходника

```
Returns the duration in seconds of the given Quantization Type
```

<a id="sym-1182330"></a>

## UQuartzSubsystem::GetCurrentClockTimestamp

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 123 · prototype

```
FQuartzTransportTimeStamp UQuartzSubsystem::GetCurrentClockTimestamp(const UObject * WorldContextObject,const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181378)

Комментарий исходника

```
Retrieves a timestamp for the clock
```

<a id="sym-1182331"></a>

## UQuartzSubsystem::GetEstimatedClockRunTime

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 127 · prototype

```
float UQuartzSubsystem::GetEstimatedClockRunTime(const UObject * WorldContextObject,const FName & InClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181379)

Комментарий исходника

```
Returns the amount of time, in seconds, the clock has been running. Caution: due to latency, this will not be perfectly accurate
```

<a id="sym-1182332"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadAverageLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 131 · prototype

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadAverageLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181380)

Комментарий исходника

```
latency data (Game thread -> Audio Render Thread)
```

<a id="sym-1182333"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadMinLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 134 · prototype

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadMinLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181381)

<a id="sym-1182334"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadMaxLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 137 · prototype

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadMaxLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181382)

<a id="sym-1182335"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadAverageLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 141 · prototype

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadAverageLatency()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181383)

Комментарий исходника

```
latency data (Audio Render Thread -> Game thread)
```

<a id="sym-1182336"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadMinLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 144 · prototype

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadMinLatency()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181384)

<a id="sym-1182337"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadMaxLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 147 · prototype

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadMaxLatency()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181385)

<a id="sym-1182338"></a>

## UQuartzSubsystem::GetRoundTripAverageLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 151 · prototype

```
float UQuartzSubsystem::GetRoundTripAverageLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181386)

Комментарий исходника

```
latency data (Round trip)
```

<a id="sym-1182339"></a>

## UQuartzSubsystem::GetRoundTripMinLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 154 · prototype

```
float UQuartzSubsystem::GetRoundTripMinLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181387)

<a id="sym-1182340"></a>

## UQuartzSubsystem::GetRoundTripMaxLatency

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 157 · prototype

```
float UQuartzSubsystem::GetRoundTripMaxLatency(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181388)

<a id="sym-1182341"></a>

## UQuartzSubsystem::SetQuartzSubsystemTickableWhenPaused

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 160 · prototype

```
void UQuartzSubsystem::SetQuartzSubsystemTickableWhenPaused(const bool bInTickableWhenPaused)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181389)

<a id="sym-1182342"></a>

## UQuartzSubsystem::GetTickableObjectManager

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 163 · prototype

```
TWeakPtr<FQuartzTickableObjectsManager> UQuartzSubsystem::GetTickableObjectManager() const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181390)

Комментарий исходника

```
sharable to allow non-UObjects to un-subscribe if the Subsystem is going to outlive them
```

<a id="sym-1182343"></a>

## UQuartzSubsystem::PruneStaleProxies

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 167 · prototype

```
void UQuartzSubsystem::PruneStaleProxies()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181391)

Комментарий исходника

```
deletes proxies to clocks that no longer exists
```

<a id="sym-1182344"></a>

## UQuartzSubsystem::PruneStaleProxiesInternal

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 168 · prototype

```
void UQuartzSubsystem::PruneStaleProxiesInternal(TArray<Audio::FQuartzClockProxy> & ContainerToPrune)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181392)

<a id="sym-1182345"></a>

## UQuartzSubsystem::FindProxyByName

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 179 · prototype

```
Audio::FQuartzClockProxy * UQuartzSubsystem::FindProxyByName(const FName & ClockName)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181393)

Комментарий исходника

```
helpers
```

<a id="sym-1182346"></a>

## UQuartzSubsystem::FindProxyByName

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 180 · prototype

```
Audio::FQuartzClockProxy const * UQuartzSubsystem::FindProxyByName(const FName & ClockName) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181394)

<a id="sym-1182347"></a>

## UQuartzSubsystem::GetClockManager

Source/Runtime/AudioMixer/Public/Quartz/QuartzSubsystem.h, строка 181 · prototype

```
Audio::FQuartzClockManager * UQuartzSubsystem::GetClockManager(const UObject * WorldContextObject,bool bUseAudioEngineClockManager=true)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181368)

<a id="sym-1182348"></a>

## Audio::SoundFileUtils::InitSoundFileIOManager

Source/Runtime/AudioMixer/Public/SoundFileIO/SoundFileIO.h, строка 10 · prototype

```
bool Audio::SoundFileUtils::InitSoundFileIOManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181439)

<a id="sym-1182349"></a>

## Audio::SoundFileUtils::ShutdownSoundFileIOManager

Source/Runtime/AudioMixer/Public/SoundFileIO/SoundFileIO.h, строка 11 · prototype

```
bool Audio::SoundFileUtils::ShutdownSoundFileIOManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181440)

<a id="sym-1182350"></a>

## Audio::SoundFileUtils::GetNumSamples

Source/Runtime/AudioMixer/Public/SoundFileIO/SoundFileIO.h, строка 12 · prototype

```
uint32 Audio::SoundFileUtils::GetNumSamples(const TArray<uint8> & InAudioData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181441)

<a id="sym-1182351"></a>

## Audio::SoundFileUtils::ConvertAudioToWav

Source/Runtime/AudioMixer/Public/SoundFileIO/SoundFileIO.h, строка 13 · prototype

```
bool Audio::SoundFileUtils::ConvertAudioToWav(const TArray<uint8> & InAudioData,TArray<uint8> & OutWaveData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181442)

<a id="sym-1182352"></a>

## Audio::SoundFileUtils::CreateCueAndSampleChunks

Source/Runtime/AudioMixer/Public/SoundFileIO/SoundFileIO.h, строка 14 · prototype

```
bool Audio::SoundFileUtils::CreateCueAndSampleChunks(const TArray<uint8> & InAudioData,TArray<uint8> & OutWaveData,const TArray<FWaveCue> & InWaveCues,const TArray<FWaveSampleLoop> & InSampleLoops)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181445)

<a id="sym-1182353"></a>

## Audio::FDecodingSoundSourceHandle::FDecodingSoundSourceHandle

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 25 · function

```
Audio::FDecodingSoundSourceHandle::FDecodingSoundSourceHandle()
```

AST · строки 25–27

```
26 Инициализирует — : Id(INDEX_NONE)
27 Пустое тело функции.
```

<a id="sym-1182354"></a>

## Audio::FSourceDecodeInit::FSourceDecodeInit

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 35 · function

```
Audio::FSourceDecodeInit::FSourceDecodeInit()
```

AST · строки 35–41

```
36 Инициализирует — : SoundWave(nullptr) , SeekTime(0.0f) , PitchScale(1.0f) , VolumeScale(1.0f) , bForceSyncDecode(false)
41 Пустое тело функции.
```

<a id="sym-1182355"></a>

## Audio::FDecodingSoundSource::FDecodingSoundSource

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 54 · prototype

```
Audio::FDecodingSoundSource::FDecodingSoundSource(FAudioDevice * AudioDevice,const FSourceDecodeInit & InitData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181572)

<a id="sym-1182356"></a>

## Audio::FDecodingSoundSource::~FDecodingSoundSource

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 55 · prototype

```
Audio::FDecodingSoundSource::~FDecodingSoundSource()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181573)

<a id="sym-1182357"></a>

## Audio::FDecodingSoundSource::PreInit

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 58 · prototype

```
bool Audio::FDecodingSoundSource::PreInit(int32 OutputSampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181574)

Комментарий исходника

```
Called before we initialize
```

<a id="sym-1182358"></a>

## Audio::FDecodingSoundSource::IsReadyToInit

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 61 · prototype

```
bool Audio::FDecodingSoundSource::IsReadyToInit()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181575)

Комментарий исходника

```
Queries if we're ready to initialize
```

<a id="sym-1182359"></a>

## Audio::FDecodingSoundSource::Init

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 64 · prototype

```
void Audio::FDecodingSoundSource::Init()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181576)

Комментарий исходника

```
Initializes the decoding source
```

<a id="sym-1182360"></a>

## Audio::FDecodingSoundSource::IsInitialized

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 67 · function

```
bool Audio::FDecodingSoundSource::IsInitialized() const
```

AST · строки 67–67

```
67 Возвращает bInitialized
```

<a id="sym-1182361"></a>

## Audio::FDecodingSoundSource::IsFinished

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 70 · function

```
bool Audio::FDecodingSoundSource::IsFinished() const
```

AST · строки 70–70

```
70 Возвращает !bInitialized || SourceInfo.bIsLastBuffer
```

<a id="sym-1182362"></a>

## Audio::FDecodingSoundSource::SetPitchScale

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 73 · prototype

```
void Audio::FDecodingSoundSource::SetPitchScale(float InPitchScale,uint32 NumFrames=512)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181577)

Комментарий исходника

```
Sets the pitch scale
```

<a id="sym-1182363"></a>

## Audio::FDecodingSoundSource::SetVolumeScale

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 76 · prototype

```
void Audio::FDecodingSoundSource::SetVolumeScale(float InVolumeScale,uint32 NumFrames=512)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181578)

Комментарий исходника

```
Sets the volume scale
```

<a id="sym-1182364"></a>

## Audio::FDecodingSoundSource::SetForceSyncDecode

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 79 · prototype

```
void Audio::FDecodingSoundSource::SetForceSyncDecode(bool bShouldForceSyncDecode)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181579)

Комментарий исходника

```
Sets the ForceSyncDecode flag. (Decodes for this soundwave will not happen in an async task if true)
```

<a id="sym-1182365"></a>

## Audio::FDecodingSoundSource::GetAudioBuffer

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 82 · prototype

```
bool Audio::FDecodingSoundSource::GetAudioBuffer(const int32 InNumFrames,const int32 InNumChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181582)

Комментарий исходника

```
Get audio buffer
```

<a id="sym-1182366"></a>

## Audio::FDecodingSoundSource::GetSoundWave

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 85 · function

```
USoundWave * Audio::FDecodingSoundSource::GetSoundWave()
```

AST · строки 85–85

```
85 Возвращает SoundWave
```

<a id="sym-1182367"></a>

## Audio::FDecodingSoundSource::GetSoundWavePtr

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 87 · function

```
TObjectPtr<USoundWave> & Audio::FDecodingSoundSource::GetSoundWavePtr()
```

Границы Ctags · строки 87–87

```
87 Возвращает SoundWave
```

<a id="sym-1182368"></a>

## Audio::FDecodingSoundSource::ReadFrame

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 91 · prototype

```
void Audio::FDecodingSoundSource::ReadFrame()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181580)

<a id="sym-1182369"></a>

## Audio::FDecodingSoundSource::GetAudioBufferInternal

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 92 · prototype

```
void Audio::FDecodingSoundSource::GetAudioBufferInternal(const int32 InNumFrames,const int32 InNumChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181581)

<a id="sym-1182370"></a>

## Audio::FDecodingSoundSource::FSourceInfo::FSourceInfo

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 184 · function

```
Audio::FDecodingSoundSource::FSourceInfo::FSourceInfo()
```

AST · строки 184–199

```
185 Инициализирует — : NumSourceChannels(0) , TotalNumFrames(0) , NumFramesRead(0) , NumFramesGenerated(0) , CurrentFrameAlpha(0.0f) , CurrentFrameIndex(0) , CurrentAudioChunkNumFrames(0) , BasePitchScale(1.0f) , PitchScale(1.0f) , PitchResetFrame(0) , VolumeResetFrame(0) , bIsDone(false) , bHasStarted(false) , bIsLastBuffer(false)
199 Пустое тело функции.
```

<a id="sym-1182371"></a>

## Audio::FSoundSourceDecoder::FSoundSourceDecoder

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 216 · prototype

```
Audio::FSoundSourceDecoder::FSoundSourceDecoder()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181583)

<a id="sym-1182372"></a>

## Audio::FSoundSourceDecoder::~FSoundSourceDecoder

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 217 · prototype

```
Audio::FSoundSourceDecoder::~FSoundSourceDecoder()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181584)

<a id="sym-1182373"></a>

## Audio::FSoundSourceDecoder::AddReferencedObjects

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 220 · prototype

```
void Audio::FSoundSourceDecoder::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181585)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-1182374"></a>

## Audio::FSoundSourceDecoder::GetReferencerName

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 221 · function

```
FString Audio::FSoundSourceDecoder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "Audio::FSoundSourceDecoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает TEXT("Audio::FSoundSourceDecoder")
```

<a id="sym-1182375"></a>

## Audio::FSoundSourceDecoder::Init

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 229 · prototype

```
void Audio::FSoundSourceDecoder::Init(FAudioDevice * InAudioDevice,int32 SampleRate)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181586)

Комментарий исходника

```
Initialize the source decoder at the given output sample rate
Sources will automatically sample rate convert to match this output
```

<a id="sym-1182376"></a>

## Audio::FSoundSourceDecoder::CreateSourceHandle

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 232 · prototype

```
FDecodingSoundSourceHandle Audio::FSoundSourceDecoder::CreateSourceHandle(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181587)

Комментарий исходника

```
Creates a new decoding sound source handle
```

<a id="sym-1182377"></a>

## Audio::FSoundSourceDecoder::Update

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 235 · prototype

```
void Audio::FSoundSourceDecoder::Update()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181597)

Комментарий исходника

```
Called from the audio thread
```

<a id="sym-1182378"></a>

## Audio::FSoundSourceDecoder::UpdateRenderThread

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 238 · prototype

```
void Audio::FSoundSourceDecoder::UpdateRenderThread()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181598)

Комментарий исходника

```
Called from the audio render thread
```

<a id="sym-1182379"></a>

## Audio::FSoundSourceDecoder::InitDecodingSource

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 241 · prototype

```
bool Audio::FSoundSourceDecoder::InitDecodingSource(const FSourceDecodeInit & InitData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181592)

Комментарий исходника

```
Initialize a decoding instance of this sound wave object. Call only from game thread.
```

<a id="sym-1182380"></a>

## Audio::FSoundSourceDecoder::RemoveDecodingSource

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 244 · prototype

```
void Audio::FSoundSourceDecoder::RemoveDecodingSource(const FDecodingSoundSourceHandle & Handle)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181593)

Комментарий исходника

```
Removes the decoding source from the decoder
```

<a id="sym-1182381"></a>

## Audio::FSoundSourceDecoder::Reset

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 247 · prototype

```
void Audio::FSoundSourceDecoder::Reset()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181594)

Комментарий исходника

```
Resets internal state of decoder
```

<a id="sym-1182382"></a>

## Audio::FSoundSourceDecoder::SetSourcePitchScale

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 250 · prototype

```
void Audio::FSoundSourceDecoder::SetSourcePitchScale(const FDecodingSoundSourceHandle & Handle,float InPitchScale)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181595)

Комментарий исходника

```
Sets the source pitch scale
```

<a id="sym-1182383"></a>

## Audio::FSoundSourceDecoder::SetSourceVolumeScale

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 253 · prototype

```
void Audio::FSoundSourceDecoder::SetSourceVolumeScale(const FDecodingSoundSourceHandle & Handle,float InVolumeScale)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181596)

Комментарий исходника

```
Sets the source volume scale
```

<a id="sym-1182384"></a>

## Audio::FSoundSourceDecoder::GetSourceBuffer

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 256 · prototype

```
bool Audio::FSoundSourceDecoder::GetSourceBuffer(const FDecodingSoundSourceHandle & InHandle,const int32 NumOutFrames,const int32 NumOutChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181601)

Комментарий исходника

```
Get a decoded buffer for the given decoding sound wave handle. Call only from audio render thread or audio render thread task.
```

<a id="sym-1182385"></a>

## Audio::FSoundSourceDecoder::IsFinished

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 259 · prototype

```
bool Audio::FSoundSourceDecoder::IsFinished(const FDecodingSoundSourceHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181599)

Комментарий исходника

```
Queries if the decoding source is finished
```

<a id="sym-1182386"></a>

## Audio::FSoundSourceDecoder::IsInitialized

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 261 · prototype

```
bool Audio::FSoundSourceDecoder::IsInitialized(const FDecodingSoundSourceHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1182.md#sym-1181600)

<a id="sym-1182387"></a>

## Audio::FSoundSourceDecoder::EnqueueDecoderCommand

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 265 · prototype

```
void Audio::FSoundSourceDecoder::EnqueueDecoderCommand(TFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181588)

Комментарий исходника

```
Sends a command to the audio render thread from audio thread
```

<a id="sym-1182388"></a>

## Audio::FSoundSourceDecoder::PumpDecoderCommandQueue

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 266 · prototype

```
void Audio::FSoundSourceDecoder::PumpDecoderCommandQueue()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181589)

<a id="sym-1182389"></a>

## Audio::FSoundSourceDecoder::InitDecodingSourceInternal

Source/Runtime/AudioMixer/Public/SoundWaveDecoder.h, строка 267 · prototype

```
bool Audio::FSoundSourceDecoder::InitDecodingSourceInternal(const FSourceDecodeInit & InitData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181590)

<a id="sym-1182390"></a>

## DEFINE_STAT

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 180 · prototype

```
DEFINE_STAT(STAT_AudioMixerRenderAudio)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Stat definitions for profiling audio mixer
```

<a id="sym-1182391"></a>

## Audio::FAudioRenderTimeAnalysis::FAudioRenderTimeAnalysis

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 188 · function

```
Audio::FAudioRenderTimeAnalysis::FAudioRenderTimeAnalysis()
```

AST · строки 188–195

```
189 Инициализирует — : AvgRenderTime(0.0) , MaxRenderTime(0.0) , TotalRenderTime(0.0) , StartTime(0.0) , RenderTimeCount(0) , RenderInstanceId(sRenderInstanceIds++)
195 Пустое тело функции.
```

<a id="sym-1182392"></a>

## Audio::FAudioRenderTimeAnalysis::Start

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 197 · function

```
void Audio::FAudioRenderTimeAnalysis::Start()
```

AST · строки 197–200

```
199 Записывает в StartTime значение FPlatformTime::Cycles()
```

<a id="sym-1182393"></a>

## Audio::FAudioRenderTimeAnalysis::End

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 202 · function

```
void Audio::FAudioRenderTimeAnalysis::End()
```

AST · строки 202–238

```
204 Объявляет — uint32 DeltaCycles = FPlatformTime::Cycles() - StartTime;
205 Объявляет — double DeltaTime = DeltaCycles * FPlatformTime::GetSecondsPerCycle();
207 Обновляет TotalRenderTime операцией += с DeltaTime
208 Обновляет RenderTimeSinceLastLog операцией += с DeltaTime
209 Операция — ++RenderTimeCount
210 Записывает в AvgRenderTime значение TotalRenderTime / RenderTimeCount
212 Если (DeltaTime > MaxRenderTime)
214   Записывает в MaxRenderTime значение DeltaTime
217 Если (DeltaTime > MaxSinceTick)
219   Записывает в MaxSinceTick значение DeltaTime
222 Если (LogRenderTimesCVar == 1)
224   Если (RenderTimeCount % 32 == 0)
226     Обновляет RenderTimeSinceLastLog операцией /= с 32.0f
227     Вызывает UE_LOGF(LogAudioMixerDebug, Display, "Render Time [id:%d] - Max: %.2f ms, MaxDelta: %.2f ms, Delta Avg: %.2f ms, Global Avg: %.2f ms", RenderInstanceId, (float)MaxRenderTime * 1000.0f, (float)MaxSinceTick * 1000.0f, RenderTimeSinceLastLog * 1000.0f, (float)AvgRenderTime * 1000.0f)
234     Записывает в RenderTimeSinceLastLog значение 0.0f
235     Записывает в MaxSinceTick значение 0.0f
```

<a id="sym-1182394"></a>

## Audio::FOutputBuffer::Init

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 241 · function

```
void Audio::FOutputBuffer::Init(IAudioMixer * InAudioMixer,const int32 InNumSamples,const int32 InNumBuffers,const EAudioMixerStreamDataFormat::Type InDataFormat)
```

AST · строки 241–262

```
243 Вызывает SCOPED_NAMED_EVENT(FOutputBuffer_Init, FColor::Blue)
245 Вызывает RenderBuffer.Reset()
246 Вызывает RenderBuffer.AddUninitialized(InNumSamples)
248 Записывает в DataFormat значение InDataFormat
250 Вызывает check(InAudioMixer != nullptr)
251 Записывает в AudioMixer значение InAudioMixer
253 Вызывает CircularBuffer.SetCapacity(InNumSamples * InNumBuffers * GetSizeForDataFormat(DataFormat))
255 Вызывает PopBuffer.Reset()
256 Вызывает PopBuffer.AddUninitialized(InNumSamples * GetSizeForDataFormat(DataFormat))
258 Если (DataFormat != EAudioMixerStreamDataFormat::Float)
260   Вызывает FormattedBuffer.SetNumZeroed(InNumSamples * GetSizeForDataFormat(DataFormat))
```

<a id="sym-1182395"></a>

## Audio::FOutputBuffer::MixNextBuffer

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 264 · function

```
bool Audio::FOutputBuffer::MixNextBuffer()
```

AST · строки 264–331

```
267 Объявляет — const int32 SpaceLeftInBufferInSamples = CircularBuffer.Remainder() / GetSizeForDataFormat(DataFormat);
268 Если (SpaceLeftInBufferInSamples < RenderBuffer.Num())
270   Возвращает false
273 Вызывает CSV_SCOPED_TIMING_STAT(Audio, RenderAudio)
274 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerRenderAudio)
277 Вызывает FPlatformMemory::Memzero(RenderBuffer.GetData(), RenderBuffer.Num() * sizeof(float))
278 Если (AudioMixer != nullptr)
280   Вызывает AudioMixer->OnProcessAudioStream(RenderBuffer)
283 Выбор ветви — switch (DataFormat)
285   Ветка EAudioMixerStreamDataFormat::Float
287     Если (!FMath::IsNearlyEqual(LinearGainScalarForFinalOututCVar, 1.0f))
289       Вызывает ArrayMultiplyByConstantInPlace(RenderBuffer, LinearGainScalarForFinalOututCVar)
291     Вызывает ArrayRangeClamp(RenderBuffer, -1.0f, 1.0f)
294     Вызывает CircularBuffer.Push(reinterpret_cast<const uint8*>(RenderBuffer.GetData()), RenderBuffer.Num() * sizeof(float))
296     Выходит из ближайшего цикла или switch — break;
298   Ветка EAudioMixerStreamDataFormat::Int16
300     Объявляет — int16* BufferInt16 = (int16*)FormattedBuffer.GetData();
301     Объявляет — const int32 NumSamples = RenderBuffer.Num();
302     Вызывает check(FormattedBuffer.Num() / GetSizeForDataFormat(DataFormat) == RenderBuffer.Num())
304     Объявляет — const float ConversionScalar = LinearGainScalarForFinalOututCVar * 32767.0f;
305     Вызывает ArrayMultiplyByConstantInPlace(RenderBuffer, ConversionScalar)
306     Вызывает ArrayRangeClamp(RenderBuffer, -32767.0f, 32767.0f)
308     Цикл — for (int32 i = 0; i < NumSamples; ++i)
310       Записывает в BufferInt16[i] значение (int16)RenderBuffer[i]
313     Вызывает CircularBuffer.Push(reinterpret_cast<const uint8*>(FormattedBuffer.GetData()), FormattedBuffer.Num())
315     Выходит из ближайшего цикла или switch — break;
317   Ветка default
319     Вызывает check(false)
320     Выходит из ближайшего цикла или switch — break;
323 Объявляет — static const int32 HeartBeatRate = 500;
324 Если ((ExtraAudioMixerDeviceLoggingCVar > 0) && (++CallCounterMixNextBuffer > HeartBeatRate))
326   Вызывает UE_LOGF(LogAudioMixer, Display, "FOutputBuffer::MixNextBuffer() called %i times", HeartBeatRate)
327   Записывает в CallCounterMixNextBuffer значение 0
330 Возвращает true
```

<a id="sym-1182396"></a>

## Audio::FOutputBuffer::PopBufferData

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 333 · function

```
TArrayView<const uint8> Audio::FOutputBuffer::PopBufferData(int32 & OutNumBytesPopped) const
```

AST · строки 333–339

```
335 Вызывает FMemory::Memzero(reinterpret_cast<uint8*>(PopBuffer.GetData()), PopBuffer.Num())
336 Записывает в OutNumBytesPopped значение CircularBuffer.Pop(PopBuffer.GetData(), PopBuffer.Num())
338 Возвращает TArrayView<const uint8>(PopBuffer)
```

<a id="sym-1182397"></a>

## Audio::FOutputBuffer::GetNumSamples

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 341 · function

```
int32 Audio::FOutputBuffer::GetNumSamples() const
```

Возвращает результат RenderBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает RenderBuffer.Num()
```

<a id="sym-1182398"></a>

## Audio::FOutputBuffer::GetSizeForDataFormat

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 346 · function

```
size_t Audio::FOutputBuffer::GetSizeForDataFormat(EAudioMixerStreamDataFormat::Type InDataFormat)
```

AST · строки 346–360

```
348 Выбор ветви — switch (InDataFormat)
350   Ветка EAudioMixerStreamDataFormat::Float
351     Возвращает sizeof(float)
353   Ветка EAudioMixerStreamDataFormat::Int16
354     Возвращает sizeof(int16)
356   Ветка default
357     Вызывает checkNoEntry()
358     Возвращает 0
```

<a id="sym-1182399"></a>

## Audio::IAudioMixerPlatformInterface::IAudioMixerPlatformInterface

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 369 · function

```
Audio::IAudioMixerPlatformInterface::IAudioMixerPlatformInterface()
```

AST · строки 369–385

```
370 Инициализирует — : bWarnedBufferUnderrun(false) , AudioRenderEvent(nullptr) , AudioFadeEvent(nullptr) , NumOutputBuffers(0) , FadeVolume(0.0f) , LastError(TEXT("None")) , bPerformingFade(true) , bFadedOut(false) , bIsDeviceInitialized(false) , bIsUsingNullDevice(false) , bIsGeneratingAudio(false) , InstanceID(NextInstanceID.Increment()) , NullDeviceCallback(nullptr)
384 Вызывает FadeParam.SetValue(0.0f)
```

<a id="sym-1182400"></a>

## Audio::IAudioMixerPlatformInterface::~IAudioMixerPlatformInterface

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 387 · function

```
Audio::IAudioMixerPlatformInterface::~IAudioMixerPlatformInterface()
```

Передаёт управление check с аргументами AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
```

<a id="sym-1182401"></a>

## Audio::IAudioMixerPlatformInterface::FadeIn

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 392 · function

```
void Audio::IAudioMixerPlatformInterface::FadeIn()
```

AST · строки 392–402

```
394 Если (IsNonRealtime())
396   Вызывает FadeParam.SetValue(1.0f)
399 Записывает в bPerformingFade значение true
400 Записывает в bFadedOut значение false
401 Записывает в FadeVolume значение 1.0f
```

<a id="sym-1182402"></a>

## Audio::IAudioMixerPlatformInterface::FadeOut

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 404 · function

```
void Audio::IAudioMixerPlatformInterface::FadeOut()
```

AST · строки 404–430

```
408 Если (!FPlatformProcess::SupportsMultithreading() || IsNonRealtime())
410   Записывает в bFadedOut значение true
411   Записывает в FadeVolume значение 0.f
412   Завершает вызов без значения
415 Если (bFadedOut || FadeVolume == 0.0f)
417   Завершает вызов без значения
420 Записывает в bPerformingFade значение true
421 Если (AudioFadeEvent != nullptr)
423   Если (!AudioFadeEvent->Wait(FadeoutTimeoutCVar))
425     Вызывает UE_LOGF(LogAudioMixer, Warning, "FadeOutEvent timed out")
429 Записывает в FadeVolume значение 0.0f
```

<a id="sym-1182403"></a>

## Audio::IAudioMixerPlatformInterface::PostInitializeHardware

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 432 · function

```
void Audio::IAudioMixerPlatformInterface::PostInitializeHardware()
```

Выполняет присваивание bIsDeviceInitialized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 432–435

```
434 Записывает в bIsDeviceInitialized значение true
```

<a id="sym-1182404"></a>

## Audio::IAudioMixerPlatformInterface::GetIndexForDevice

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 437 · function

```
int32 Audio::IAudioMixerPlatformInterface::GetIndexForDevice(const FString & InDeviceName)
```

AST · строки 437–462

```
439 Объявляет — uint32 TotalNumDevices = 0;
441 Если (!GetNumOutputDevices(TotalNumDevices))
443   Возвращает INDEX_NONE
447 Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < TotalNumDevices; DeviceIndex++)
449   Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
450   Если (GetOutputDeviceInfo(DeviceIndex, DeviceInfo))
453     Если (DeviceInfo.Name.Contains(InDeviceName))
455       Возвращает DeviceIndex
461 Возвращает INDEX_NONE
```

<a id="sym-1182405"></a>

## Audio::IAudioMixerPlatformInterface::ApplyAttenuationInternal

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 465 · function

```
void Audio::IAudioMixerPlatformInterface::ApplyAttenuationInternal(TArrayView<BufferType> & InOutBuffer)
```

AST · строки 465–508

```
467 Объявляет — static const int32 HeartBeatRate = 500;
468 Объявляет — const bool bLog = (ExtraAudioMixerDeviceLoggingCVar > 0) && (++CallCounterApplyAttenuationInternal > HeartBeatRate);
469 Если (bLog)
471   Вызывает UE_LOGF(LogAudioMixer, Display, "IAudioMixerPlatformInterface::ApplyAttenuationInternal() called %i times", HeartBeatRate)
472   Записывает в CallCounterApplyAttenuationInternal значение 0
476 Если (bPerformingFade)
478   Вызывает FadeParam.SetValue(FadeVolume, InOutBuffer.Num())
480   Цикл — for (int32 i = 0; i < InOutBuffer.Num(); ++i)
482     Записывает в InOutBuffer[i] значение (BufferType)(InOutBuffer[i] * FadeParam.Update())
485   Записывает в bFadedOut значение (FadeVolume == 0.0f)
486   Записывает в bPerformingFade значение false
487   Если (AudioFadeEvent)
489     Вызывает AudioFadeEvent->Trigger()
491   Если (bLog)
493     Вызывает UE_LOGF(LogAudioMixer, Display, "IAudioMixerPlatformInterface::ApplyAttenuationInternal() Faded from %f to %f", FadeVolume, FadeParam.GetValue())
496 Иначе
496   Если (bFadedOut)
499     Вызывает FPlatformMemory::Memzero((void*)InOutBuffer.GetData(), sizeof(BufferType)* InOutBuffer.Num())
501     Если (bLog)
503       Вызывает UE_LOGF(LogAudioMixer, Display, "IAudioMixerPlatformInterface::ApplyAttenuationInternal() Zero'd out buffer")
507 Вызывает FadeParam.Reset()
```

<a id="sym-1182406"></a>

## Audio::IAudioMixerPlatformInterface::StartRunningNullDevice

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 510 · function

```
void Audio::IAudioMixerPlatformInterface::StartRunningNullDevice()
```

AST · строки 510–537

```
512 Вызывает UE_LOGF(LogAudioMixer, Display, "StartRunningNullDevice() called, InstanceID=%d", InstanceID)
513 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_StartRunningNullDevice, FColor::Blue)
515 Объявляет — auto ThrowAwayBuffer = [this]() { this->ReadNextBuffer(); };
516 Объявляет — float SafeSampleRate = OpenStreamParams.SampleRate > 0.f ? OpenStreamParams.SampleRate : 48000.f;
517 Объявляет — float BufferDuration = ((float)OpenStreamParams.NumFrames) / SafeSampleRate;
519 Если (AudioRenderEvent)
521   Вызывает AudioRenderEvent->Trigger()
524 Если (!NullDeviceCallback.IsValid())
527   Вызывает CreateNullDeviceThread(ThrowAwayBuffer, BufferDuration, false)
528   Вызывает check(NullDeviceCallback.IsValid())
530 Иначе
533   Вызывает NullDeviceCallback->Resume(ThrowAwayBuffer, BufferDuration)
536 Записывает в bIsUsingNullDevice значение true
```

<a id="sym-1182407"></a>

## Audio::IAudioMixerPlatformInterface::StartRunningNullDevice::__anon4a61ac790102

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 515 · function

```
Audio::IAudioMixerPlatformInterface::StartRunningNullDevice::__anon4a61ac790102()
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — [this]
515 Вызывает this->ReadNextBuffer()
```

<a id="sym-1182408"></a>

## Audio::IAudioMixerPlatformInterface::StopRunningNullDevice

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 539 · function

```
void Audio::IAudioMixerPlatformInterface::StopRunningNullDevice()
```

AST · строки 539–556

```
541 Вызывает UE_LOGF(LogAudioMixer, Display, "StopRunningNullDevice() called, InstanceID=%d", InstanceID)
542 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_StopRunningNullDevice, FColor::Blue)
544 Если (NullDeviceCallback.IsValid())
546   Если (IAudioMixer::ShouldRecycleThreads())
548     Вызывает NullDeviceCallback->Pause()
550   Иначе
552     Вызывает NullDeviceCallback.Reset()
554   Записывает в bIsUsingNullDevice значение false
```

<a id="sym-1182409"></a>

## Audio::IAudioMixerPlatformInterface::CreateNullDeviceThread

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 558 · function

```
void Audio::IAudioMixerPlatformInterface::CreateNullDeviceThread(const TFunction<void ()> InCallback,float InBufferDuration,bool bShouldPauseOnStart)
```

AST · строки 558–561

```
560 Вызывает NullDeviceCallback.Reset(new FMixerNullCallback(InBufferDuration, InCallback, TPri_TimeCritical, bShouldPauseOnStart))
```

<a id="sym-1182410"></a>

## Audio::IAudioMixerPlatformInterface::ApplyPrimaryAttenuation

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 563 · function

```
void Audio::IAudioMixerPlatformInterface::ApplyPrimaryAttenuation(TArrayView<const uint8> & OutPoppedAudio)
```

AST · строки 563–581

```
565 Объявляет — EAudioMixerStreamDataFormat::Type Format = OutputBuffer.GetFormat();
567 Если (Format == EAudioMixerStreamDataFormat::Float)
569   Объявляет — TArrayView<float> OutFloatBuffer = TArrayView<float>(const_cast<float*>(reinterpret_cast<const float*>(OutPoppedAudio.GetData())), OutPoppedAudio.Num() / sizeof(float));
570   Вызывает ApplyAttenuationInternal(OutFloatBuffer)
572 Иначе
572   Если (Format == EAudioMixerStreamDataFormat::Int16)
574     Объявляет — TArrayView<int16> OutIntBuffer = TArrayView<int16>(const_cast<int16*>(reinterpret_cast<const int16*>(OutPoppedAudio.GetData())), OutPoppedAudio.Num() / sizeof(int16));
575     Вызывает ApplyAttenuationInternal(OutIntBuffer)
577   Иначе
579     Вызывает checkNoEntry()
```

<a id="sym-1182411"></a>

## Audio::IAudioMixerPlatformInterface::ReadNextBuffer

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 583 · function

```
void Audio::IAudioMixerPlatformInterface::ReadNextBuffer()
```

AST · строки 583–661

```
585 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
587 Ветка препроцессора — #if !UE_BUILD_SHIPPING
589   Если (AudioMixerDebugForceDroppedHardwareCallbackCVar != 0)
592     Если (AudioMixerDebugForceDroppedHardwareCallbackCVar > 0)
594       Операция — AudioMixerDebugForceDroppedHardwareCallbackCVar--
596     Завершает вызов без значения
602 Если (!DeviceSwapCriticalSection.TryLock())
604   Завершает вызов без значения
608 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Running)
610   Вызывает DeviceSwapCriticalSection.Unlock()
611   Завершает вызов без значения
615 Объявляет — int32 NumSamplesPopped = 0;
616 Объявляет — TArrayView<const uint8> PoppedAudio = OutputBuffer.PopBufferData(NumSamplesPopped);
618 Объявляет — bool bDidOutputUnderrun = NumSamplesPopped != PoppedAudio.Num();
620 Если (bDidOutputUnderrun)
622   Операция — UnderrunCount++
623   Операция — CurrentUnderrunCount++
625   Если (!bWarnedBufferUnderrun)
627     Объявляет — float ElapsedTimeInMs = static_cast<float>(FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - TimeLastWarningCycles));
628     Если ( ElapsedTimeInMs > MinTimeBetweenUnderrunWarningsMs )
633       Вызывает UE_LOGF(LogAudioMixer, Display, "Audio Buffer Underrun (starvation) detected. InstanceID=%d", InstanceID)
634       Записывает в bWarnedBufferUnderrun значение true
635       Записывает в TimeLastWarningCycles значение FPlatformTime::Cycles64()
639 Иначе
642   Если (bWarnedBufferUnderrun)
644     Вызывает UE_LOGF(LogAudioMixerDebug, Log, "Audio had %d underruns [Total: %d], InstanceID=%d", CurrentUnderrunCount, UnderrunCount, InstanceID)
647   Записывает в CurrentUnderrunCount значение 0
648   Записывает в bWarnedBufferUnderrun значение false
651 Вызывает ApplyPrimaryAttenuation(PoppedAudio)
652 Вызывает SubmitBuffer(PoppedAudio.GetData())
654 Вызывает DeviceSwapCriticalSection.Unlock()
657 Если (AudioRenderEvent)
659   Вызывает AudioRenderEvent->Trigger()
```

<a id="sym-1182412"></a>

## Audio::IAudioMixerPlatformInterface::BeginGeneratingAudio

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 663 · function

```
void Audio::IAudioMixerPlatformInterface::BeginGeneratingAudio()
```

AST · строки 663–697

```
665 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_BeginGeneratingAudio, FColor::Blue)
667 Вызывает checkf(!bIsGeneratingAudio, TEXT("BeginGeneratingAudio() is being run with StreamState = %i and bIsGeneratingAudio = %i"), AudioStreamInfo.StreamState.load(), !!bIsGeneratingAudio)
669 Записывает в bIsGeneratingAudio значение true
672 Объявляет — const int32 NumOutputFrames = OpenStreamParams.NumFrames;
673 Объявляет — const int32 NumOutputChannels = AudioStreamInfo.DeviceInfo.NumChannels;
674 Объявляет — const int32 NumOutputSamples = NumOutputFrames * NumOutputChannels;
677 Записывает в NumOutputBuffers значение FMath::Max(OpenStreamParams.NumBuffers, 2)
678 Вызывает UE_LOGF(LogAudioMixer, Display, "Output buffers initialized: Frames=%i, Channels=%i, Samples=%i, InstanceID=%d", NumOutputFrames, NumOutputChannels, NumOutputSamples, InstanceID)
681 Вызывает OutputBuffer.Init(AudioStreamInfo.AudioMixer, NumOutputSamples, NumOutputBuffers, AudioStreamInfo.DeviceInfo.Format)
683 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Running
685 Вызывает check(AudioRenderEvent == nullptr)
686 Записывает в AudioRenderEvent значение FPlatformProcess::GetSynchEventFromPool()
687 Вызывает check(AudioRenderEvent != nullptr)
689 Вызывает check(AudioFadeEvent == nullptr)
690 Записывает в AudioFadeEvent значение FPlatformProcess::GetSynchEventFromPool()
691 Вызывает check(AudioFadeEvent != nullptr)
693 Вызывает check(!AudioRenderThread.IsValid())
694 Объявляет — uint64 RenderThreadAffinityCVar = SetRenderThreadAffinityCVar > 0 ? uint64(SetRenderThreadAffinityCVar) : FPlatformAffinity::GetAudioRenderThreadMask();
695 Вызывает AudioRenderThread.Reset(FRunnableThread::Create(this, *FString::Printf(TEXT("AudioMixerRenderThread(%d)"), AudioMixerTaskCounter.Increment()), 0, (EThreadPriority)SetRenderThreadPriorityCVar, RenderThreadAffinityCVar))
696 Вызывает check(AudioRenderThread.IsValid())
```

<a id="sym-1182413"></a>

## Audio::IAudioMixerPlatformInterface::StopGeneratingAudio

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 699 · function

```
void Audio::IAudioMixerPlatformInterface::StopGeneratingAudio()
```

AST · строки 699–747

```
701 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_StopGeneratingAudio, FColor::Blue)
705 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped)
707   Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Stopping
710 Если (AudioRenderEvent != nullptr)
713   Вызывает AudioRenderEvent->Trigger()
716 Если (AudioRenderThread.IsValid())
719   Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_StopGeneratingAudio_KillRenderThread, FColor::Blue)
720   Вызывает AudioRenderThread->Kill()
724   Если (FPlatformProcess::SupportsMultithreading())
726     Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
729   Вызывает AudioRenderThread.Reset()
732 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Stopped
734 Если (AudioRenderEvent != nullptr)
736   Вызывает FPlatformProcess::ReturnSynchEventToPool(AudioRenderEvent)
737   Записывает в AudioRenderEvent значение nullptr
740 Если (AudioFadeEvent != nullptr)
742   Вызывает FPlatformProcess::ReturnSynchEventToPool(AudioFadeEvent)
743   Записывает в AudioFadeEvent значение nullptr
746 Записывает в bIsGeneratingAudio значение false
```

<a id="sym-1182414"></a>

## Audio::IAudioMixerPlatformInterface::SignalStopGeneratingAudio

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 749 · function

```
void Audio::IAudioMixerPlatformInterface::SignalStopGeneratingAudio()
```

AST · строки 749–772

```
751 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_SignalStopGeneratingAudio, FColor::Blue)
753 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped)
758   Записывает в AudioStreamInfo.StreamState значение bIsGeneratingAudio ? EAudioOutputStreamState::Stopping : EAudioOutputStreamState::Stopped
763 Если (AudioRenderEvent != nullptr)
766   Вызывает AudioRenderEvent->Trigger()
769 Записывает в StopGeneratingAudioSignalTime значение FPlatformTime::Seconds()
771 Вызывает UE_LOGF(LogAudioMixer, Display, "SignalStopGeneratingAudio() called, InstanceID=%d", InstanceID)
```

<a id="sym-1182415"></a>

## Audio::IAudioMixerPlatformInterface::TryFinishStopGeneratingAudio

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 774 · function

```
bool Audio::IAudioMixerPlatformInterface::TryFinishStopGeneratingAudio()
```

AST · строки 774–845

```
776 Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_TryFinishStopGeneratingAudio, FColor::Blue)
780 Объявляет — const bool bRenderThreadStopped = (AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped);
782 Если (!bRenderThreadStopped)
787   Объявляет — const double TimeoutSeconds = static_cast<double>(FMath::Clamp<int32>(OverrunTimeoutCVar, 500, 5000)) / 1000.0;
788   Объявляет — const double ElapsedSeconds = FPlatformTime::Seconds() - StopGeneratingAudioSignalTime;
789   Если (ElapsedSeconds < TimeoutSeconds)
791     Возвращает false
794   Вызывает UE_LOGF(LogAudioMixer, Error, "TryFinishStopGeneratingAudio() timed out after %.2fs waiting for render thread to stop. " "Abandoning render thread to avoid deadlock. The thread may still be blocked in Task.Wait(). InstanceID=%d", ElapsedSeconds, InstanceID)
799 Если (AudioRenderThread.IsValid())
801   Если (bRenderThreadStopped)
804     Вызывает SCOPED_NAMED_EVENT(IAudioMixerPlatformInterface_TryFinishStopGeneratingAudio_KillRenderThread, FColor::Blue)
805     Вызывает AudioRenderThread->Kill(true)
807   Иначе
813     Операция — (void)AudioRenderThread.Release()
814     Вызывает UE_LOGF(LogAudioMixer, Warning, "TryFinishStopGeneratingAudio() leaked render thread handle to avoid deadlock. InstanceID=%d", InstanceID)
817   Вызывает AudioRenderThread.Reset()
820 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Stopped
822 Если (AudioRenderEvent != nullptr)
824   Если (bRenderThreadStopped)
826     Вызывает FPlatformProcess::ReturnSynchEventToPool(AudioRenderEvent)
830   Записывает в AudioRenderEvent значение nullptr
833 Если (AudioFadeEvent != nullptr)
835   Если (bRenderThreadStopped)
837     Вызывает FPlatformProcess::ReturnSynchEventToPool(AudioFadeEvent)
840   Записывает в AudioFadeEvent значение nullptr
843 Записывает в bIsGeneratingAudio значение false
844 Возвращает true
```

<a id="sym-1182416"></a>

## Audio::IAudioMixerPlatformInterface::Tick

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 847 · function

```
void Audio::IAudioMixerPlatformInterface::Tick()
```

AST · строки 847–860

```
849 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
853 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running && bIsDeviceInitialized)
856   Цикл с условием — while (OutputBuffer.MixNextBuffer())
```

<a id="sym-1182417"></a>

## Audio::IAudioMixerPlatformInterface::MainAudioDeviceRun

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 862 · function

```
uint32 Audio::IAudioMixerPlatformInterface::MainAudioDeviceRun()
```

Возвращает результат RunInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает RunInternal()
```

<a id="sym-1182418"></a>

## Audio::IAudioMixerPlatformInterface::RunInternal

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 867 · function

```
uint32 Audio::IAudioMixerPlatformInterface::RunInternal()
```

AST · строки 867–924

```
869 Вызывает UE_LOGF(LogAudioMixer, Display, "Starting AudioMixerPlatformInterface::RunInternal(), InstanceID=%d", InstanceID)
872 Объявляет — int32 NumSamplesPopped;
873 Объявляет — TArrayView<const uint8> AudioToSubmit = OutputBuffer.PopBufferData(NumSamplesPopped);
875 Вызывает SubmitBuffer(AudioToSubmit.GetData())
877 Вызывает OutputBuffer.MixNextBuffer()
879 Цикл с условием — while (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopping)
882   Цикл с условием — while (bIsDeviceInitialized && OutputBuffer.MixNextBuffer())
887   Объявляет — const uint32 CurrentWaitTimeout = FPlatformMisc::IsDebuggerPresent() ? MAX_uint32 : FMath::Clamp<uint32>(OverrunTimeoutCVar, 500, 5000);
890   Объявляет — const double WaitStartTime = FPlatformTime::Seconds();
891   Если (AudioRenderEvent && !AudioRenderEvent->Wait(CurrentWaitTimeout))
893     Объявляет — const float TimeWaited = FPlatformTime::Seconds() - WaitStartTime;
905     Объявляет — const EAudioOutputStreamState::Type StreamState = AudioStreamInfo.StreamState;
906     Если (StreamState == EAudioOutputStreamState::Running)
910       Вызывает RequestDeviceSwap(TEXT(""), /* force */true, TEXT("AudioMixerPlatformInterface. Timeout waiting for h/w."))
911       Вызывает UE_LOGF(LogAudioMixer, Warning, "AudioMixerPlatformInterface Timeout [%2.f Seconds] waiting for h/w. InstanceID=%d", TimeWaited, InstanceID)
913     Иначе
915       Вызывает UE_LOGF(LogAudioMixer, Display, "AudioMixerPlatformInterface Timeout [%2.f Seconds] waiting for h/w while StreamState=%d; skipping recovery swap (orchestrator owns teardown/swap). InstanceID=%d", TimeWaited, (int32)StreamState, InstanceID)
920 Вызывает OpenStreamParams.AudioMixer->OnAudioStreamShutdown()
922 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Stopped
923 Возвращает 0
```

<a id="sym-1182419"></a>

## Audio::IAudioMixerPlatformInterface::Run

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 926 · function

```
uint32 Audio::IAudioMixerPlatformInterface::Run()
```

AST · строки 926–947

```
928 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
930 Объявляет — FScopedFTZFloatMode FTZ;
932 Объявляет — uint32 ReturnVal = 0;
933 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
936 Если (AudioStreamInfo.AudioMixer->IsMainAudioMixer())
938   Записывает в ReturnVal значение MainAudioDeviceRun()
940 Иначе
942   Записывает в ReturnVal значение RunInternal()
945 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
946 Возвращает ReturnVal
```

<a id="sym-1182420"></a>

## Audio::IAudioMixerPlatformInterface::GetChannelTypeAtIndex

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 949 · function

```
bool Audio::IAudioMixerPlatformInterface::GetChannelTypeAtIndex(const int32 Index,EAudioMixerChannel::Type & OutType)
```

Возвращает результат ChannelUtils::GetChannelTypeAtIndex с аргументами Index, OutType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает ChannelUtils::GetChannelTypeAtIndex(Index, OutType)
```

<a id="sym-1182421"></a>

## Audio::IAudioMixer::ShouldUseThreadedDeviceSwap

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 954 · function

```
bool Audio::IAudioMixer::ShouldUseThreadedDeviceSwap()
```

AST · строки 954–961

```
956 Ветка препроцессора — #if PLATFORM_WINDOWS
957   Возвращает bUseThreadedDeviceSwapCVar != 0
958   Ветка препроцессора — #else //PLATFORM_WINDOWS
959     Возвращает false
```

<a id="sym-1182422"></a>

## Audio::IAudioMixer::ShouldUseDeviceInfoCache

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 963 · function

```
bool Audio::IAudioMixer::ShouldUseDeviceInfoCache()
```

AST · строки 963–970

```
965 Ветка препроцессора — #if PLATFORM_WINDOWS
966   Возвращает bUseAudioDeviceInfoCacheCVar != 0
967   Ветка препроцессора — #else //PLATFORM_WINDOWS
968     Возвращает false
```

<a id="sym-1182423"></a>

## Audio::IAudioMixer::ShouldRecycleThreads

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 972 · function

```
bool Audio::IAudioMixer::ShouldRecycleThreads()
```

Результат определяет оператор != для левого операнда bRecycleThreadsCVar и правого операнда 0.

AST · строки 972–975

```
974 Возвращает bRecycleThreadsCVar != 0
```

<a id="sym-1182424"></a>

## Audio::FAudioMixerPlatformSwappable::FAudioMixerPlatformSwappable

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 977 · function

```
Audio::FAudioMixerPlatformSwappable::FAudioMixerPlatformSwappable()
```

AST · строки 977–979

```
978 Пустое тело функции.
```

<a id="sym-1182425"></a>

## Audio::FAudioMixerPlatformSwappable::RequestDeviceSwap

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 981 · function

```
bool Audio::FAudioMixerPlatformSwappable::RequestDeviceSwap(const FString & DeviceID,const bool bInForce,const TCHAR * InReason)
```

AST · строки 981–1033

```
984 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
989 Если (bWaitingForRenderThreadStop)
991   Если (bInForce)
993     Записывает в DeferredDeviceSwapId значение DeviceID
994     Записывает в DeferredDeviceSwapReason значение InReason ? InReason : TEXT("None specified")
995     Вызывает UE_LOGF(LogAudioMixer, Display, "Deferring force device swap request to '%ls' (reason: '%ls') until render thread stops.", !DeviceID.IsEmpty() ? *DeviceID : TEXT("[System Default]"), *DeferredDeviceSwapReason )
1000   Иначе
1002     Вызывает UE_LOGF(LogAudioMixer, Display, "Ignoring non-force device swap request, waiting for render thread to stop from previous swap.")
1004   Возвращает false
1007 Если (AllowDeviceSwap(bInForce))
1009   Вызывает UE_LOGF(LogAudioMixer, Display, "Attempt to swap audio render device to new device: '%ls', because: '%ls', force=%d", !DeviceID.IsEmpty() ? *DeviceID : TEXT("[System Default]"), InReason ? InReason : TEXT("None specified"), (int32)bInForce )
1016   Если (InitializeDeviceSwapContext(DeviceID, InReason))
1019     Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::SwappingDevice
1020     Возвращает true
1023 Иначе
1025   Вызывает UE_LOGF(LogAudioMixer, Display, "NOT-ALLOWING attempt to swap audio render device to new device: '%ls', because: '%ls', force=%d [normal if occurring while suspended on consoles or if force=false and another swap is in-flight]", !DeviceID.IsEmpty() ? *DeviceID : TEXT("[System Default]"), InReason ? InReason : TEXT("None specified"), (int32)bInForce )
1032 Возвращает false
```

<a id="sym-1182426"></a>

## Audio::FAudioMixerPlatformSwappable::CheckAudioDeviceChange

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1035 · function

```
bool Audio::FAudioMixerPlatformSwappable::CheckAudioDeviceChange()
```

AST · строки 1035–1051

```
1037 Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_CheckAudioDeviceChange, FColor::Blue)
1040 Если (IAudioMixer::ShouldUseThreadedDeviceSwap() && ShouldUseDeviceInfoCache())
1042   Возвращает CheckThreadedDeviceSwap()
1045 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
1047   Возвращает MoveAudioStreamToNewAudioDevice()
1050 Возвращает false
```

<a id="sym-1182427"></a>

## Audio::FAudioMixerPlatformSwappable::AllowDeviceSwap

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1053 · function

```
bool Audio::FAudioMixerPlatformSwappable::AllowDeviceSwap(const bool bInForceSwap)
```

AST · строки 1053–1092

```
1055 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1056 Объявляет — const double TimeDelta = CurrentTime - LastDeviceSwapTime;
1058 Записывает в LastDeviceSwapTime значение CurrentTime
1060 Если (!IsInitialized())
1062   Вызывает UE_LOGF(LogAudioMixer, Display, "Unable to device swap until backend is initialized.")
1063   Возвращает false
1068 Если (ActiveDeviceSwap.IsValid() && !bInForceSwap)
1070   Вызывает UE_LOGF(LogAudioMixer, Display, "Ignoring device swap request, swap already requested. bInForceSwap: %d", bInForceSwap)
1071   Возвращает false
1075 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Running && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::SwappingDevice)
1079   Вызывает UE_LOGF(LogAudioMixer, Display, "Ignoring device swap request, AudioStreamInfo.StreamState: %d", AudioStreamInfo.StreamState.load())
1080   Возвращает false
1084 Объявляет — static constexpr double MinSwapTimeSeconds = 10.0 / 1000.0;
1085 Если (TimeDelta <= MinSwapTimeSeconds && !bInForceSwap)
1087   Вызывает UE_LOGF(LogAudioMixer, Display, "IAudioMixerPlatformInterface::AllowDeviceSwap ignoring device swap due to rate-limit; LastDeviceSwapTime: %f CurrentTime: %f", LastDeviceSwapTime, CurrentTime)
1088   Возвращает false
1091 Возвращает true
```

<a id="sym-1182428"></a>

## Audio::FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1094 · function

```
bool Audio::FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap()
```

AST · строки 1094–1183

```
1096 Объявляет — bool bDidStopGeneratingAudio = false;
1097 Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_CheckThreadedDeviceSwap, FColor::Blue)
1101 Если (bWaitingForRenderThreadStop)
1103   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1105   Если (!TryFinishStopGeneratingAudio())
1107     Возвращает false
1111   Записывает в bWaitingForRenderThreadStop значение false
1112   Записывает в bDidStopGeneratingAudio значение true
1114   Если (!PostDeviceSwap())
1116     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap PostDeviceSwap() failed")
1121   Если (DeferredDeviceSwapId.IsSet())
1123     Объявляет — FString ReplayDeviceId = MoveTemp(DeferredDeviceSwapId.GetValue());
1124     Объявляет — FString ReplayReason = MoveTemp(DeferredDeviceSwapReason);
1125     Вызывает DeferredDeviceSwapId.Reset()
1127     Вызывает UE_LOGF(LogAudioMixer, Display, "Replaying deferred device swap to '%ls' (reason: '%ls')", !ReplayDeviceId.IsEmpty() ? *ReplayDeviceId : TEXT("[System Default]"), *ReplayReason)
1133     Вызывает RequestDeviceSwap(ReplayDeviceId, /*bInForce*/ true, *ReplayReason)
1136   Возвращает bDidStopGeneratingAudio
1142 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice || ActiveDeviceSwap.IsValid())
1145   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1148   Объявляет — EAudioOutputStreamState::Type StreamState = AudioStreamInfo.StreamState;
1151   Если (StreamState == EAudioOutputStreamState::SwappingDevice && !ActiveDeviceSwap.IsValid())
1153     Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_CheckThreadedDeviceSwap_StartAsyncSwap, FColor::Blue)
1155     Если (!PreDeviceSwap())
1157       Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap PreDeviceSwap() failed")
1158       Возвращает bDidStopGeneratingAudio
1161     Вызывает EnqueueAsyncDeviceSwap()
1163   Иначе
1163     Если (ActiveDeviceSwap.IsReady())
1170       Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_CheckThreadedDeviceSwap_SignalStop, FColor::Blue)
1172       Если (bIsUsingNullDevice)
1174         Вызывает StopRunningNullDevice()
1177       Вызывает SignalStopGeneratingAudio()
1178       Записывает в bWaitingForRenderThreadStop значение true
1182 Возвращает bDidStopGeneratingAudio
```

<a id="sym-1182429"></a>

## Audio::FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1185 · function

```
bool Audio::FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice()
```

AST · строки 1185–1222

```
1187 Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_MoveAudioStreamToNewAudioDevice, FColor::Blue)
1189 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1190 Объявляет — bool bDidStopGeneratingAudio = false;
1192 Если (!PreDeviceSwap())
1194   Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice PreDeviceSwap() failed")
1195   Возвращает bDidStopGeneratingAudio
1199 Вызывает SynchronousDeviceSwap()
1201 Объявляет — const FDeviceSwapResult* DeviceSwapResult = GetDeviceSwapResult();
1204 Если (bIsUsingNullDevice)
1206   Вызывает StopRunningNullDevice()
1212 Вызывает StopGeneratingAudio()
1213 Записывает в bDidStopGeneratingAudio значение true
1215 Если (!PostDeviceSwap())
1217   Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice CompleteDeviceSwap() failed")
1218   Возвращает bDidStopGeneratingAudio
1221 Возвращает bDidStopGeneratingAudio
```

<a id="sym-1182430"></a>

## Audio::FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1224 · function

```
void Audio::FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice()
```

AST · строки 1224–1237

```
1226 Вызывает SCOPED_NAMED_EVENT(FAudioMixerPlatformSwappable_ResumePlaybackOnNewDevice, FColor::Blue)
1227 Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice - resuming audio on new device: '%ls'", *AudioStreamInfo.DeviceInfo.Name)
1229 Объявляет — int32 NumSamplesPopped = 0;
1230 Объявляет — TArrayView<const uint8> PoppedAudio = OutputBuffer.PopBufferData(NumSamplesPopped);
1231 Вызывает SubmitBuffer(PoppedAudio.GetData())
1233 Вызывает check(OpenStreamParams.NumFrames * AudioStreamInfo.DeviceInfo.NumChannels == OutputBuffer.GetNumSamples())
1235 Вызывает StartAudioStream()
1236 Вызывает AudioRenderEvent->Trigger()
```

<a id="sym-1182431"></a>

## FAudioPlatformSettings::GetPlatformSettings

Source/Runtime/AudioMixerCore/Private/AudioMixer.cpp, строка 1241 · function

```
FAudioPlatformSettings FAudioPlatformSettings::GetPlatformSettings(const TCHAR * PlatformSettingsConfigFile)
```

AST · строки 1241–1273

```
1243 Объявляет — FAudioPlatformSettings Settings;
1245 Объявляет — FString TempString;
1247 Если (GConfig->GetString(PlatformSettingsConfigFile, TEXT("AudioSampleRate"), TempString, GEngineIni))
1249   Записывает в Settings.SampleRate значение FMath::Max(FCString::Atoi(*TempString), 8000)
1252 Если (GConfig->GetString(PlatformSettingsConfigFile, TEXT("AudioCallbackBufferFrameSize"), TempString, GEngineIni))
1254   Записывает в Settings.CallbackBufferFrameSize значение FMath::Max(FCString::Atoi(*TempString), 240)
1257 Если (GConfig->GetString(PlatformSettingsConfigFile, TEXT("AudioNumBuffersToEnqueue"), TempString, GEngineIni))
1259   Записывает в Settings.NumBuffers значение FMath::Max(FCString::Atoi(*TempString), 1)
1262 Если (GConfig->GetString(PlatformSettingsConfigFile, TEXT("AudioMaxChannels"), TempString, GEngineIni))
1264   Записывает в Settings.MaxChannels значение FMath::Max(FCString::Atoi(*TempString), 0)
1267 Если (GConfig->GetString(PlatformSettingsConfigFile, TEXT("AudioNumSourceWorkers"), TempString, GEngineIni))
1269   Записывает в Settings.NumSourceWorkers значение FMath::Max(FCString::Atoi(*TempString), 0)
1272 Возвращает Settings
```

<a id="sym-1182432"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioMixerCore/Private/AudioMixerCoreModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1182433"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioMixerCore/Private/AudioMixerCoreModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1182434"></a>

## FAudioMixerCoreModule::StartupModule

Source/Runtime/AudioMixerCore/Private/AudioMixerCoreModule.cpp, строка 14 · function

```
void FAudioMixerCoreModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("SignalProcessing"))
```

<a id="sym-1182435"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioMixerCore/Private/AudioMixerCoreModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FAudioMixerCoreModule,AudioMixerCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1182436"></a>

## Audio::FMixerNullCallback::Run

Source/Runtime/AudioMixerCore/Private/AudioMixerNullDevice.cpp, строка 13 · function

```
uint32 Audio::FMixerNullCallback::Run()
```

AST · строки 13–79

```
22 Объявляет — double AudioClock = FPlatformTime::Seconds();
24 Вызывает check(SleepEvent)
26 Объявляет — float SleepTime = CallbackTime;
28 Цикл с условием — while (!bShouldShutdown)
31   Если (WakeupEvent)
33     Вызывает WakeupEvent->Wait(MAX_uint32)
34     Вызывает WakeupEvent->Reset()
36     Вызывает UE_CLOGF(!bShouldShutdown && !bShouldRecyle, LogAudioMixer, Display, "FMixerNullCallback: Simulating a h/w device callback at [%dms], ThreadID=%u", (int32)(CallbackTime * 1000.f), CallbackThread->GetThreadID() )
39     Записывает в AudioClock значение FPlatformTime::Seconds()
40     Записывает в SleepTime значение CallbackTime
44   Цикл с условием — while (!bShouldRecyle && !bShouldShutdown)
46     Вызывает SCOPED_NAMED_EVENT(FMixerNullCallback_Run_Working, FColor::Blue)
48     Вызывает Callback()
51     Объявляет — float SleepTimeClampedMs = FMath::Clamp<float>(SleepTime * 1000.f, 0.f, 200.f);
54     Объявляет — bool bTriggered = SleepEvent->Wait((int32)SleepTimeClampedMs);
55     Вызывает SleepEvent->Reset()
57     Обновляет AudioClock операцией += с CallbackTime
58     Объявляет — double RealClock = FPlatformTime::Seconds();
59     Объявляет — double AudioVsReal = RealClock - AudioClock;
63     Записывает в SleepTime значение CallbackTime - AudioVsReal
65     Ветка препроцессора — #if !NO_LOGGING
67       Если (RealClock - LastLog > 30.f)
69         Если (FMath::Abs(SleepTime) > 0.2f)
71           Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerNullCallback: Large time delta between simulated audio clock and realtime [%dms], ThreadID=%u", (int32)(SleepTime * 1000.f), CallbackThread->GetThreadID())
72           Записывает в LastLog значение RealClock
78 Возвращает 0
```

<a id="sym-1182437"></a>

## Audio::FMixerNullCallback::FMixerNullCallback

Source/Runtime/AudioMixerCore/Private/AudioMixerNullDevice.cpp, строка 81 · function

```
Audio::FMixerNullCallback::FMixerNullCallback(float InBufferDuration,TFunction<void ()> InCallback,EThreadPriority ThreadPriority,bool bStartPaused)
```

AST · строки 81–105

```
82 Инициализирует — : Callback(InCallback) , CallbackTime(InBufferDuration) , bShouldShutdown(false) , SleepEvent(FPlatformProcess::GetSynchEventFromPool(true)) , WakeupEvent(FPlatformProcess::GetSynchEventFromPool(true))
88 Вызывает check(SleepEvent)
89 Вызывает check(WakeupEvent)
92 Вызывает SleepEvent->Reset()
94 Вызывает CallbackThread.Reset(FRunnableThread::Create(this, TEXT("AudioMixerNullCallbackThread"), 0, ThreadPriority, FPlatformAffinity::GetAudioRenderThreadMask()))
97 Если (bStartPaused)
99   Вызывает WakeupEvent->Reset()
101 Иначе
103   Вызывает WakeupEvent->Trigger()
```

<a id="sym-1182438"></a>

## Audio::FMixerNullCallback::Stop

Source/Runtime/AudioMixerCore/Private/AudioMixerNullDevice.cpp, строка 107 · function

```
void Audio::FMixerNullCallback::Stop()
```

AST · строки 107–140

```
109 Вызывает SCOPED_NAMED_EVENT(FMixerNullCallback_Stop, FColor::Blue)
112 Записывает в bShouldShutdown значение true
115 Если (WakeupEvent)
117   Вызывает WakeupEvent->Trigger()
120 Если (SleepEvent)
123   Вызывает SleepEvent->Trigger()
125   Если (CallbackThread.IsValid())
128     Вызывает CallbackThread->WaitForCompletion()
131   Вызывает FPlatformProcess::ReturnSynchEventToPool(SleepEvent)
132   Записывает в SleepEvent значение nullptr
135 Если (WakeupEvent)
137   Вызывает FPlatformProcess::ReturnSynchEventToPool(WakeupEvent)
138   Записывает в WakeupEvent значение nullptr
```

<a id="sym-1182439"></a>

## Audio::FMixerNullCallback::Resume

Source/Runtime/AudioMixerCore/Private/AudioMixerNullDevice.cpp, строка 142 · function

```
void Audio::FMixerNullCallback::Resume(const TFunction<void ()> & InCallback,float InBufferDuration)
```

AST · строки 142–154

```
144 Если (WakeupEvent)
148   Записывает в Callback значение InCallback
149   Записывает в CallbackTime значение InBufferDuration
150   Записывает в bShouldRecyle значение false
151   Вызывает FPlatformMisc::MemoryBarrier()
152   Вызывает WakeupEvent->Trigger()
```

<a id="sym-1182440"></a>

## Audio::FMixerNullCallback::Pause

Source/Runtime/AudioMixerCore/Private/AudioMixerNullDevice.cpp, строка 156 · function

```
void Audio::FMixerNullCallback::Pause()
```

AST · строки 156–165

```
159 Записывает в bShouldRecyle значение true
160 Если (SleepEvent)
163   Вызывает SleepEvent->Trigger()
```

<a id="sym-1182441"></a>

## Audio::FAudioPlatformDeviceInfo::FAudioPlatformDeviceInfo

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 119 · function

```
Audio::FAudioPlatformDeviceInfo::FAudioPlatformDeviceInfo()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Reset()
```

<a id="sym-1182442"></a>

## Audio::FAudioPlatformDeviceInfo::Reset

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 124 · function

```
void Audio::FAudioPlatformDeviceInfo::Reset()
```

AST · строки 124–134

```
126 Записывает в Name значение TEXT("Unknown")
127 Записывает в DeviceId значение TEXT("Unknown")
128 Записывает в NumChannels значение 0
129 Записывает в NumDirectOutChannels значение 0
130 Записывает в SampleRate значение 0
131 Записывает в Format значение EAudioMixerStreamDataFormat::Unknown
132 Вызывает OutputChannelArray.Reset()
133 Записывает в bIsSystemDefault значение false
```

<a id="sym-1182443"></a>

## Audio::IAudioMixer::OnProcessAudioStream

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 143 · prototype

```
bool Audio::IAudioMixer::OnProcessAudioStream(FAlignedFloatBuffer & OutputBuffer)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182444"></a>

## Audio::IAudioMixer::OnAudioStreamShutdown

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 146 · prototype

```
void Audio::IAudioMixer::OnAudioStreamShutdown()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182445"></a>

## Audio::IAudioMixer::IsMainAudioMixer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 148 · function

```
bool Audio::IAudioMixer::IsMainAudioMixer() const
```

AST · строки 148–148

```
148 Возвращает bIsMainAudioMixer
```

<a id="sym-1182446"></a>

## Audio::IAudioMixer::ShouldUseThreadedDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 151 · prototype

```
bool Audio::IAudioMixer::ShouldUseThreadedDeviceSwap()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182421)

Комментарий исходника

```
Called by AudioMixer to see if we should do a multithreaded device swap
```

<a id="sym-1182447"></a>

## Audio::IAudioMixer::ShouldRecycleThreads

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 154 · prototype

```
bool Audio::IAudioMixer::ShouldRecycleThreads()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182423)

Комментарий исходника

```
Called by AudioMixer to see if it should reycle the threads:
```

<a id="sym-1182448"></a>

## Audio::IAudioMixer::ShouldUseDeviceInfoCache

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 158 · prototype

```
bool Audio::IAudioMixer::ShouldUseDeviceInfoCache()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182422)

Комментарий исходника

```
Called by AudioMixer if it should use Cache for DeviceInfo Enumeration
```

<a id="sym-1182449"></a>

## Audio::IAudioMixer::IAudioMixer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 163 · function

```
Audio::IAudioMixer::IAudioMixer()
```

AST · строки 163–165

```
164 Инициализирует — : bIsMainAudioMixer(false)
165 Пустое тело функции.
```

<a id="sym-1182450"></a>

## Audio::IAudioPlatformDeviceInfoCache::~IAudioPlatformDeviceInfoCache

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 196 · prototype

```
Audio::IAudioPlatformDeviceInfoCache::~IAudioPlatformDeviceInfoCache()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182451"></a>

## Audio::IAudioPlatformDeviceInfoCache::GetDefaultOutputDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 198 · prototype

```
FName Audio::IAudioPlatformDeviceInfoCache::GetDefaultOutputDevice(EAudioDeviceRole InRole) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182452"></a>

## Audio::IAudioPlatformDeviceInfoCache::FindActiveOutputDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 199 · prototype

```
TOptional<FAudioPlatformDeviceInfo> Audio::IAudioPlatformDeviceInfoCache::FindActiveOutputDevice(FName InDeviceID) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182453"></a>

## Audio::IAudioPlatformDeviceInfoCache::GetAllActiveOutputDevices

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 200 · prototype

```
TArray<FAudioPlatformDeviceInfo> Audio::IAudioPlatformDeviceInfoCache::GetAllActiveOutputDevices() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182454"></a>

## Audio::IAudioPlatformDeviceInfoCache::FindDefaultOutputDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 201 · prototype

```
TOptional<FAudioPlatformDeviceInfo> Audio::IAudioPlatformDeviceInfoCache::FindDefaultOutputDevice() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182455"></a>

## Audio::IAudioPlatformDeviceInfoCache::IsAggregateHardwareDeviceId

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 204 · prototype

```
bool Audio::IAudioPlatformDeviceInfoCache::IsAggregateHardwareDeviceId(const FName InDeviceId) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182456"></a>

## Audio::IAudioPlatformDeviceInfoCache::GetLogicalAggregateDevices

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 207 · prototype

```
TArray<FAudioPlatformDeviceInfo> Audio::IAudioPlatformDeviceInfoCache::GetLogicalAggregateDevices(const FName InHardwareId,const EDeviceEndpointType InEndpointType) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182457"></a>

## Audio::IAudioPlatformDeviceInfoCache::Refresh

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 210 · prototype

```
void Audio::IAudioPlatformDeviceInfoCache::Refresh()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182458"></a>

## Audio::IAudioPlatformDeviceInfoCache::InvalidateDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 213 · prototype

```
void Audio::IAudioPlatformDeviceInfoCache::InvalidateDevice(FName InDeviceId)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182459"></a>

## Audio::FAudioMixerOpenStreamParams::FAudioMixerOpenStreamParams

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 246 · function

```
Audio::FAudioMixerOpenStreamParams::FAudioMixerOpenStreamParams()
```

AST · строки 246–255

```
247 Инициализирует — : OutputDeviceIndex(INDEX_NONE) , NumFrames(1024) , NumBuffers(1) , AudioMixer(nullptr) , SampleRate(44100) , MaxSources(0) , bRestoreIfRemoved(false) , bUseSystemAudioDevice(true)
255 Пустое тело функции.
```

<a id="sym-1182460"></a>

## Audio::FAudioOutputStreamInfo::FAudioOutputStreamInfo

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 277 · function

```
Audio::FAudioOutputStreamInfo::FAudioOutputStreamInfo()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает Reset()
```

<a id="sym-1182461"></a>

## Audio::FAudioOutputStreamInfo::~FAudioOutputStreamInfo

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 282 · prototype

```
Audio::FAudioOutputStreamInfo::~FAudioOutputStreamInfo()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182462"></a>

## Audio::FAudioOutputStreamInfo::Reset

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 284 · function

```
void Audio::FAudioOutputStreamInfo::Reset()
```

AST · строки 284–292

```
286 Записывает в OutputDeviceIndex значение 0
287 Вызывает DeviceInfo.Reset()
288 Записывает в StreamState значение EAudioOutputStreamState::Closed
289 Записывает в AudioMixer значение nullptr
290 Записывает в NumBuffers значение 2
291 Записывает в NumOutputFrames значение 0
```

<a id="sym-1182463"></a>

## Audio::FAudioRenderTimeAnalysis::FAudioRenderTimeAnalysis

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 307 · prototype

```
Audio::FAudioRenderTimeAnalysis::FAudioRenderTimeAnalysis()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182391)

<a id="sym-1182464"></a>

## Audio::FAudioRenderTimeAnalysis::Start

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 308 · prototype

```
void Audio::FAudioRenderTimeAnalysis::Start()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182392)

<a id="sym-1182465"></a>

## Audio::FAudioRenderTimeAnalysis::End

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 309 · prototype

```
void Audio::FAudioRenderTimeAnalysis::End()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182393)

<a id="sym-1182466"></a>

## Audio::FOutputBuffer::FOutputBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 316 · function

```
Audio::FOutputBuffer::FOutputBuffer()
```

AST · строки 316–319

```
317 Инициализирует — : AudioMixer(nullptr) , DataFormat(EAudioMixerStreamDataFormat::Unknown)
319 Пустое тело функции.
```

<a id="sym-1182467"></a>

## Audio::FOutputBuffer::~FOutputBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 321 · prototype

```
Audio::FOutputBuffer::~FOutputBuffer()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182468"></a>

## Audio::FOutputBuffer::Init

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 324 · prototype

```
void Audio::FOutputBuffer::Init(IAudioMixer * InAudioMixer,const int32 InNumSamples,const int32 InNumBuffers,const EAudioMixerStreamDataFormat::Type InDataFormat)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182394)

Комментарий исходника

```
Initialize the buffer with the given samples and output format.
```

<a id="sym-1182469"></a>

## Audio::FOutputBuffer::MixNextBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 327 · prototype

```
bool Audio::FOutputBuffer::MixNextBuffer()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182395)

Комментарий исходника

```
Gets the next mixed buffer from the audio mixer. Returns false if our buffer is already full.
```

<a id="sym-1182470"></a>

## Audio::FOutputBuffer::PopBufferData

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 330 · prototype

```
TArrayView<const uint8> Audio::FOutputBuffer::PopBufferData(int32 & OutBytesPopped) const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182396)

Комментарий исходника

```
Gets the buffer data ptrs. Returns a TArrayView for the full buffer size requested, but in the case of an underrun, OutBytesPopped will be less that the size of the returned TArrayView.
```

<a id="sym-1182471"></a>

## Audio::FOutputBuffer::GetNumSamples

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 333 · prototype

```
int32 Audio::FOutputBuffer::GetNumSamples() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182397)

Комментарий исходника

```
Gets the number of frames of the buffer.
```

<a id="sym-1182472"></a>

## Audio::FOutputBuffer::GetFormat

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 336 · function

```
EAudioMixerStreamDataFormat::Type Audio::FOutputBuffer::GetFormat() const
```

AST · строки 336–336

```
336 Возвращает DataFormat
```

<a id="sym-1182473"></a>

## Audio::FOutputBuffer::GetSizeForDataFormat

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 355 · prototype

```
size_t Audio::FOutputBuffer::GetSizeForDataFormat(EAudioMixerStreamDataFormat::Type InDataFormat)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182398)

<a id="sym-1182474"></a>

## Audio::IAudioMixerDeviceChangedListener::~IAudioMixerDeviceChangedListener

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 363 · prototype

```
Audio::IAudioMixerDeviceChangedListener::~IAudioMixerDeviceChangedListener()
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182475"></a>

## Audio::IAudioMixerDeviceChangedListener::RegisterDeviceChangedListener

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 382 · function

```
void Audio::IAudioMixerDeviceChangedListener::RegisterDeviceChangedListener()
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1182476"></a>

## Audio::IAudioMixerDeviceChangedListener::UnregisterDeviceChangedListener

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 383 · function

```
void Audio::IAudioMixerDeviceChangedListener::UnregisterDeviceChangedListener()
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1182477"></a>

## Audio::IAudioMixerDeviceChangedListener::OnDefaultCaptureDeviceChanged

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 384 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 384–384

```
384 Пустое тело функции.
```

<a id="sym-1182478"></a>

## Audio::IAudioMixerDeviceChangedListener::OnDefaultRenderDeviceChanged

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 385 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1182479"></a>

## Audio::IAudioMixerDeviceChangedListener::OnDeviceAdded

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 386 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 386–386

```
386 Пустое тело функции.
```

<a id="sym-1182480"></a>

## Audio::IAudioMixerDeviceChangedListener::OnDeviceRemoved

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 387 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1182481"></a>

## Audio::IAudioMixerDeviceChangedListener::OnDeviceStateChanged

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 388 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRenderDevice)
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-1182482"></a>

## Audio::IAudioMixerDeviceChangedListener::OnFormatChanged

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 389 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnFormatChanged(const FString & InDeviceId,const FFormatChangedData & InFormat)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-1182483"></a>

## Audio::IAudioMixerDeviceChangedListener::OnSessionDisconnect

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 390 · function

```
void Audio::IAudioMixerDeviceChangedListener::OnSessionDisconnect(EDisconnectReason InReason)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1182484"></a>

## Audio::IAudioMixerDeviceChangedListener::GetDeviceId

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 392 · function

```
FString Audio::IAudioMixerDeviceChangedListener::GetDeviceId() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает FString()
```

<a id="sym-1182485"></a>

## Audio::FDeviceSwapContext::FDeviceSwapContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 398 · prototype

```
Audio::FDeviceSwapContext::FDeviceSwapContext()
```

Явное объявление · строки 398–398

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1182486"></a>

## Audio::FDeviceSwapContext::FDeviceSwapContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 399 · function

```
Audio::FDeviceSwapContext::FDeviceSwapContext(const FString & InRequestedDeviceID,const FString & InReason)
```

AST · строки 399–402

```
399 Инициализирует — : RequestedDeviceId(InRequestedDeviceID), DeviceSwapReason(InReason)
402 Пустое тело функции.
```

<a id="sym-1182487"></a>

## Audio::FDeviceSwapContext::~FDeviceSwapContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 403 · prototype

```
Audio::FDeviceSwapContext::~FDeviceSwapContext()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182488"></a>

## Audio::FDeviceSwapResult::~FDeviceSwapResult

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 412 · prototype

```
Audio::FDeviceSwapResult::~FDeviceSwapResult()
```

Явное объявление · строки 412–412

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182489"></a>

## Audio::FDeviceSwapResult::IsNewDeviceReady

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 414 · function

```
bool Audio::FDeviceSwapResult::IsNewDeviceReady() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 414–414

```
414 Возвращает false
```

<a id="sym-1182490"></a>

## Audio::IAudioMixerPlatformInterface::~IAudioMixerPlatformInterface

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 430 · prototype

```
Audio::IAudioMixerPlatformInterface::~IAudioMixerPlatformInterface()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182400)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1182491"></a>

## Audio::IAudioMixerPlatformInterface::GetPlatformApi

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 433 · prototype

```
FString Audio::IAudioMixerPlatformInterface::GetPlatformApi() const
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182492"></a>

## Audio::IAudioMixerPlatformInterface::InitializeHardware

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 436 · prototype

```
bool Audio::IAudioMixerPlatformInterface::InitializeHardware()
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182493"></a>

## Audio::IAudioMixerPlatformInterface::CheckAudioDeviceChange

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 439 · function

```
bool Audio::IAudioMixerPlatformInterface::CheckAudioDeviceChange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 439–439

```
439 Возвращает false
```

<a id="sym-1182494"></a>

## Audio::IAudioMixerPlatformInterface::ResumePlaybackOnNewDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 442 · function

```
void Audio::IAudioMixerPlatformInterface::ResumePlaybackOnNewDevice()
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1182495"></a>

## Audio::IAudioMixerPlatformInterface::TeardownHardware

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 445 · prototype

```
bool Audio::IAudioMixerPlatformInterface::TeardownHardware()
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182496"></a>

## Audio::IAudioMixerPlatformInterface::IsInitialized

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 448 · prototype

```
bool Audio::IAudioMixerPlatformInterface::IsInitialized() const
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182497"></a>

## Audio::IAudioMixerPlatformInterface::GetNumOutputDevices

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 451 · function

```
bool Audio::IAudioMixerPlatformInterface::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 451–451

```
451 Записывает в OutNumOutputDevices значение 1
451 Возвращает true
```

<a id="sym-1182498"></a>

## Audio::IAudioMixerPlatformInterface::GetOutputDeviceInfo

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 454 · prototype

```
bool Audio::IAudioMixerPlatformInterface::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182499"></a>

## Audio::IAudioMixerPlatformInterface::GetCurrentDeviceName

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 459 · function

```
FString Audio::IAudioMixerPlatformInterface::GetCurrentDeviceName() const
```

AST · строки 459–459

```
459 Возвращает CurrentDeviceName
```

<a id="sym-1182500"></a>

## Audio::IAudioMixerPlatformInterface::GetIndexForDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 466 · prototype

```
int32 Audio::IAudioMixerPlatformInterface::GetIndexForDevice(const FString & InDeviceName)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182404)

Комментарий исходника

```
Can be used to look up the current index for a given device name.
On most platforms, this index may be invalidated if any devices are added or removed.
Returns INDEX_NONE if no mapping is found
```

<a id="sym-1182501"></a>

## Audio::IAudioMixerPlatformInterface::GetPlatformSettings

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 469 · prototype

```
FAudioPlatformSettings Audio::IAudioMixerPlatformInterface::GetPlatformSettings() const
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182502"></a>

## Audio::IAudioMixerPlatformInterface::GetDefaultOutputDeviceIndex

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 472 · function

```
bool Audio::IAudioMixerPlatformInterface::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 472–472

```
472 Записывает в OutDefaultDeviceIndex значение 0
472 Возвращает true
```

<a id="sym-1182503"></a>

## Audio::IAudioMixerPlatformInterface::OpenAudioStream

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 475 · prototype

```
bool Audio::IAudioMixerPlatformInterface::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182504"></a>

## Audio::IAudioMixerPlatformInterface::CloseAudioStream

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 478 · prototype

```
bool Audio::IAudioMixerPlatformInterface::CloseAudioStream()
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182505"></a>

## Audio::IAudioMixerPlatformInterface::StartAudioStream

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 481 · prototype

```
bool Audio::IAudioMixerPlatformInterface::StartAudioStream()
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182506"></a>

## Audio::IAudioMixerPlatformInterface::StopAudioStream

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 484 · prototype

```
bool Audio::IAudioMixerPlatformInterface::StopAudioStream()
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182507"></a>

## Audio::IAudioMixerPlatformInterface::MoveAudioStreamToNewAudioDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 488 · function

```
bool Audio::IAudioMixerPlatformInterface::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

Возвращает результат MoveAudioStreamToNewAudioDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–488

```
488 Возвращает MoveAudioStreamToNewAudioDevice()
```

<a id="sym-1182508"></a>

## Audio::IAudioMixerPlatformInterface::MoveAudioStreamToNewAudioDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 489 · function

```
bool Audio::IAudioMixerPlatformInterface::MoveAudioStreamToNewAudioDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 489–489

```
489 Возвращает true
```

<a id="sym-1182509"></a>

## Audio::IAudioMixerPlatformInterface::RequestDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 492 · function

```
bool Audio::IAudioMixerPlatformInterface::RequestDeviceSwap(const FString & DeviceID,bool bInForce,const TCHAR * InReason=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 492–492

```
492 Возвращает false
```

<a id="sym-1182510"></a>

## Audio::IAudioMixerPlatformInterface::LockDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 495 · function

```
void Audio::IAudioMixerPlatformInterface::LockDeviceSwap()
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1182511"></a>

## Audio::IAudioMixerPlatformInterface::UnlockDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 498 · function

```
void Audio::IAudioMixerPlatformInterface::UnlockDeviceSwap()
```

AST · строки 498–498

```
498 Пустое тело функции.
```

<a id="sym-1182512"></a>

## Audio::IAudioMixerPlatformInterface::GetPlatformDeviceInfo

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 501 · prototype

```
FAudioPlatformDeviceInfo Audio::IAudioMixerPlatformInterface::GetPlatformDeviceInfo() const
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182513"></a>

## Audio::IAudioMixerPlatformInterface::SubmitBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 504 · function

```
void Audio::IAudioMixerPlatformInterface::SubmitBuffer(const uint8 * Buffer)
```

Границы Ctags · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1182514"></a>

## Audio::IAudioMixerPlatformInterface::SubmitDirectOutBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 507 · function

```
void Audio::IAudioMixerPlatformInterface::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const Audio::FAlignedFloatBuffer & InBuffer)
```

Границы Ctags · строки 507–507

```
507 Пустое тело функции.
```

<a id="sym-1182515"></a>

## Audio::IAudioMixerPlatformInterface::GetNumFrames

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 510 · function

```
int32 Audio::IAudioMixerPlatformInterface::GetNumFrames(const int32 InNumReqestedFrames)
```

AST · строки 510–510

```
510 Возвращает InNumReqestedFrames
```

<a id="sym-1182516"></a>

## Audio::IAudioMixerPlatformInterface::DisablePCMAudioCaching

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 514 · function

```
bool Audio::IAudioMixerPlatformInterface::DisablePCMAudioCaching() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 514–514

```
514 Возвращает true
```

<a id="sym-1182517"></a>

## Audio::IAudioMixerPlatformInterface::SupportsHardwareDecompression

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 517 · function

```
bool Audio::IAudioMixerPlatformInterface::SupportsHardwareDecompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 517–517

```
517 Возвращает false
```

<a id="sym-1182518"></a>

## Audio::IAudioMixerPlatformInterface::IsNonRealtime

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 520 · function

```
bool Audio::IAudioMixerPlatformInterface::IsNonRealtime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 520–520

```
520 Возвращает false
```

<a id="sym-1182519"></a>

## Audio::IAudioMixerPlatformInterface::GetDefaultDeviceName

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 523 · prototype

```
FString Audio::IAudioMixerPlatformInterface::GetDefaultDeviceName()
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182520"></a>

## Audio::IAudioMixerPlatformInterface::GetChannelTypeAtIndex

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 526 · prototype

```
bool Audio::IAudioMixerPlatformInterface::GetChannelTypeAtIndex(const int32 Index,EAudioMixerChannel::Type & OutType)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182420)

Комментарий исходника

```
Helper function to gets the channel map type at the given index.
```

<a id="sym-1182521"></a>

## Audio::IAudioMixerPlatformInterface::SuspendContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 529 · function

```
void Audio::IAudioMixerPlatformInterface::SuspendContext()
```

AST · строки 529–529

```
529 Пустое тело функции.
```

<a id="sym-1182522"></a>

## Audio::IAudioMixerPlatformInterface::ResumeContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 532 · function

```
void Audio::IAudioMixerPlatformInterface::ResumeContext()
```

AST · строки 532–532

```
532 Пустое тело функции.
```

<a id="sym-1182523"></a>

## Audio::IAudioMixerPlatformInterface::OnHardwareUpdate

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 535 · function

```
void Audio::IAudioMixerPlatformInterface::OnHardwareUpdate()
```

AST · строки 535–535

```
535 Пустое тело функции.
```

<a id="sym-1182524"></a>

## Audio::IAudioMixerPlatformInterface::GetDeviceInfoCache

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 538 · function

```
IAudioPlatformDeviceInfoCache * Audio::IAudioMixerPlatformInterface::GetDeviceInfoCache() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 538–538

```
538 Возвращает nullptr
```

<a id="sym-1182525"></a>

## Audio::IAudioMixerPlatformInterface::IsDeviceInfoValid

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 541 · function

```
bool Audio::IAudioMixerPlatformInterface::IsDeviceInfoValid(const FAudioPlatformDeviceInfo & InDeviceInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 541–541

```
541 Возвращает false
```

<a id="sym-1182526"></a>

## Audio::IAudioMixerPlatformInterface::ShouldUseDeviceInfoCache

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 544 · function

```
bool Audio::IAudioMixerPlatformInterface::ShouldUseDeviceInfoCache() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–544

```
544 Возвращает false
```

<a id="sym-1182527"></a>

## Audio::IAudioMixerPlatformInterface::Run

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 548 · prototype

```
uint32 Audio::IAudioMixerPlatformInterface::Run()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182419)

Комментарий исходника

```
~ Begin FRunnable
```

<a id="sym-1182528"></a>

## Audio::IAudioMixerPlatformInterface::GetSingleThreadInterface

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 555 · function

```
class:FSingleThreadRunnable * Audio::IAudioMixerPlatformInterface::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 555–555

```
555 Возвращает this
```

<a id="sym-1182529"></a>

## Audio::IAudioMixerPlatformInterface::Tick

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 558 · prototype

```
void Audio::IAudioMixerPlatformInterface::Tick()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182416)

Комментарий исходника

```
~ Begin FSingleThreadRunnable Interface
```

<a id="sym-1182530"></a>

## Audio::IAudioMixerPlatformInterface::IAudioMixerPlatformInterface

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 562 · prototype

```
Audio::IAudioMixerPlatformInterface::IAudioMixerPlatformInterface()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182399)

Комментарий исходника

```
Constructor.
```

<a id="sym-1182531"></a>

## Audio::IAudioMixerPlatformInterface::ReadNextBuffer

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 565 · prototype

```
void Audio::IAudioMixerPlatformInterface::ReadNextBuffer()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182411)

Комментарий исходника

```
Retrieves the next generated buffer and feeds it to the platform mixer output stream.
```

<a id="sym-1182532"></a>

## Audio::IAudioMixerPlatformInterface::FadeIn

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 568 · prototype

```
void Audio::IAudioMixerPlatformInterface::FadeIn()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182401)

Комментарий исходника

```
Reset the fade state (use if reusing audio platform interface, e.g. in main audio device.
```

<a id="sym-1182533"></a>

## Audio::IAudioMixerPlatformInterface::FadeOut

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 571 · prototype

```
void Audio::IAudioMixerPlatformInterface::FadeOut()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182402)

Комментарий исходника

```
Start a fadeout. Prevents pops during shutdown.
```

<a id="sym-1182534"></a>

## Audio::IAudioMixerPlatformInterface::GetLastError

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 574 · function

```
FString Audio::IAudioMixerPlatformInterface::GetLastError() const
```

AST · строки 574–574

```
574 Возвращает LastError
```

<a id="sym-1182535"></a>

## Audio::IAudioMixerPlatformInterface::PostInitializeHardware

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 577 · prototype

```
void Audio::IAudioMixerPlatformInterface::PostInitializeHardware()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182403)

Комментарий исходника

```
This is called after InitializeHardware() is called.
```

<a id="sym-1182536"></a>

## Audio::IAudioMixerPlatformInterface::GetIsListeningForDeviceEvents

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 580 · function

```
bool Audio::IAudioMixerPlatformInterface::GetIsListeningForDeviceEvents() const
```

AST · строки 580–580

```
580 Возвращает bIsListeningForDeviceEvents
```

<a id="sym-1182537"></a>

## Audio::IAudioMixerPlatformInterface::SetIsListeningForDeviceEvents

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 581 · function

```
void Audio::IAudioMixerPlatformInterface::SetIsListeningForDeviceEvents(bool bInListeningForDeviceEvents)
```

Выполняет присваивание bIsListeningForDeviceEvents из bInListeningForDeviceEvents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 581–581

```
581 Записывает в bIsListeningForDeviceEvents значение bInListeningForDeviceEvents
```

<a id="sym-1182538"></a>

## Audio::IAudioMixerPlatformInterface::MainAudioDeviceRun

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 586 · prototype

```
uint32 Audio::IAudioMixerPlatformInterface::MainAudioDeviceRun()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182417)

Комментарий исходника

```
Run the "main" audio device
```

<a id="sym-1182539"></a>

## Audio::IAudioMixerPlatformInterface::RunInternal

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 589 · prototype

```
uint32 Audio::IAudioMixerPlatformInterface::RunInternal()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182418)

Комментарий исходника

```
Wrapper around the thread Run. This is virtualized so a platform can fundamentally override the render function.
```

<a id="sym-1182540"></a>

## Audio::IAudioMixerPlatformInterface::AudioMixerPlatformLogOnce

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 592 · function

```
void Audio::IAudioMixerPlatformInterface::AudioMixerPlatformLogOnce(const FString & LogDetails,const FString & FileName,int32 LineNumber,ELogVerbosity::Type InVerbosity=ELogVerbosity::Error)
```

AST · строки 592–652

```
594 Ветка препроцессора — #if !NO_LOGGING
596   Объявляет — static FCriticalSection Cs;
597   Объявляет — static TSet<uint32> LogHistory;
599   Объявляет — FScopeLock Lock(&Cs);
600   Объявляет — FString Message = FString::Printf(TEXT("Audio Platform Device: %s (File %s, Line %d)"), *LogDetails, *FileName, LineNumber);
602   Если ((ELogVerbosity::Error == InVerbosity) || (ELogVerbosity::Fatal == InVerbosity))
605     Записывает в LastError значение Message
608   Объявляет — uint32 Hash = GetTypeHash(Message);
609   Если (!LogHistory.Contains(Hash))
611     Выбор ветви — switch (InVerbosity)
613       Ветка ELogVerbosity::Fatal
614         Вызывает UE_LOGF(LogAudioMixer, Fatal, "%ls", *Message)
615         Выходит из ближайшего цикла или switch — break;
617       Ветка ELogVerbosity::Error
618         Вызывает UE_LOGF(LogAudioMixer, Error, "%ls", *Message)
619         Выходит из ближайшего цикла или switch — break;
621       Ветка ELogVerbosity::Warning
622         Вызывает UE_LOGF(LogAudioMixer, Warning, "%ls", *Message)
623         Выходит из ближайшего цикла или switch — break;
625       Ветка ELogVerbosity::Display
626         Вызывает UE_LOGF(LogAudioMixer, Display, "%ls", *Message)
627         Выходит из ближайшего цикла или switch — break;
629       Ветка ELogVerbosity::Log
630         Вызывает UE_LOGF(LogAudioMixer, Log, "%ls", *Message)
631         Выходит из ближайшего цикла или switch — break;
633       Ветка ELogVerbosity::Verbose
634         Вызывает UE_LOGF(LogAudioMixer, Verbose, "%ls", *Message)
635         Выходит из ближайшего цикла или switch — break;
637       Ветка ELogVerbosity::VeryVerbose
638         Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "%ls", *Message)
639         Выходит из ближайшего цикла или switch — break;
641       Ветка default
642         Вызывает UE_LOGF(LogAudioMixer, Error, "%ls", *Message)
644         Операция — static_assert(static_cast<uint8>(ELogVerbosity::NumVerbosity) == 8, "Missing ELogVerbosity case coverage");
646         Выходит из ближайшего цикла или switch — break;
649     Вызывает LogHistory.Add(Hash)
```

<a id="sym-1182541"></a>

## Audio::IAudioMixerPlatformInterface::BeginGeneratingAudio

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 657 · prototype

```
void Audio::IAudioMixerPlatformInterface::BeginGeneratingAudio()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182412)

Комментарий исходника

```
Start generating audio from our mixer.
```

<a id="sym-1182542"></a>

## Audio::IAudioMixerPlatformInterface::StopGeneratingAudio

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 660 · prototype

```
void Audio::IAudioMixerPlatformInterface::StopGeneratingAudio()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182413)

Комментарий исходника

```
Stops the render thread from generating audio.
```

<a id="sym-1182543"></a>

## Audio::IAudioMixerPlatformInterface::SignalStopGeneratingAudio

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 664 · prototype

```
void Audio::IAudioMixerPlatformInterface::SignalStopGeneratingAudio()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182414)

Комментарий исходника

```
Non-blocking: signals the render thread to stop (sets Stopping state, triggers event)
 without waiting for the thread to exit. Use TryFinishStopGeneratingAudio() to complete cleanup.
```

<a id="sym-1182544"></a>

## Audio::IAudioMixerPlatformInterface::TryFinishStopGeneratingAudio

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 669 · prototype

```
bool Audio::IAudioMixerPlatformInterface::TryFinishStopGeneratingAudio()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182415)

Комментарий исходника

```
Checks if the render thread has stopped after SignalStopGeneratingAudio() was called.
 If the thread has stopped (or a timeout is reached), cleans up thread/events and returns true.
 If the thread is still running, returns false.
```

<a id="sym-1182545"></a>

## Audio::IAudioMixerPlatformInterface::ApplyMasterAttenuation

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 673 · prototype

```
void Audio::IAudioMixerPlatformInterface::ApplyMasterAttenuation(TArrayView<const uint8> & InOutPoppedAudio)
```

Комментарий исходника

```
Deprecated - use ApplyPrimaryAttenuation
```

<a id="sym-1182546"></a>

## Audio::IAudioMixerPlatformInterface::ApplyPrimaryAttenuation

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 676 · prototype

```
void Audio::IAudioMixerPlatformInterface::ApplyPrimaryAttenuation(TArrayView<const uint8> & InOutPoppedAudio)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182410)

Комментарий исходника

```
Performs buffer fades for shutdown/startup of audio mixer.
```

<a id="sym-1182547"></a>

## Audio::IAudioMixerPlatformInterface::ApplyAttenuationInternal

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 679 · prototype

```
void Audio::IAudioMixerPlatformInterface::ApplyAttenuationInternal(TArrayView<BufferType> & InOutBuffer)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182405)

<a id="sym-1182548"></a>

## Audio::IAudioMixerPlatformInterface::StartRunningNullDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 682 · prototype

```
void Audio::IAudioMixerPlatformInterface::StartRunningNullDevice()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182406)

Комментарий исходника

```
When called, spins up a thread to start consuming output when no audio device is available.
```

<a id="sym-1182549"></a>

## Audio::IAudioMixerPlatformInterface::StopRunningNullDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 685 · prototype

```
void Audio::IAudioMixerPlatformInterface::StopRunningNullDevice()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182408)

Комментарий исходника

```
When called, terminates the null device.
```

<a id="sym-1182550"></a>

## Audio::IAudioMixerPlatformInterface::CreateNullDeviceThread

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 688 · prototype

```
void Audio::IAudioMixerPlatformInterface::CreateNullDeviceThread(const TFunction<void ()> InCallback,float InBufferDuration,bool bShouldPauseOnStart)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182409)

Комментарий исходника

```
Called by platform specific logic to pre-create or create the null renderer thread
```

<a id="sym-1182551"></a>

## Audio::FAudioMixerPlatformSwappable::FAudioMixerPlatformSwappable

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 771 · prototype

```
UE_API Audio::FAudioMixerPlatformSwappable::FAudioMixerPlatformSwappable()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182424)

<a id="sym-1182552"></a>

## Audio::FAudioMixerPlatformSwappable::~FAudioMixerPlatformSwappable

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 772 · prototype

```
Audio::FAudioMixerPlatformSwappable::~FAudioMixerPlatformSwappable()
```

Явное объявление · строки 772–772

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182553"></a>

## Audio::FAudioMixerPlatformSwappable::RequestDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 775 · prototype

```
UE_API bool Audio::FAudioMixerPlatformSwappable::RequestDeviceSwap(const FString & DeviceID,const bool bInForce,const TCHAR * InReason)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182425)

Комментарий исходника

```
~ Begin IAudioMixerPlatformInterface
```

<a id="sym-1182554"></a>

## Audio::FAudioMixerPlatformSwappable::LockDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 776 · function

```
void Audio::FAudioMixerPlatformSwappable::LockDeviceSwap()
```

Передаёт управление DeviceSwapCriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 776–776

```
776 Вызывает DeviceSwapCriticalSection.Lock()
```

<a id="sym-1182555"></a>

## Audio::FAudioMixerPlatformSwappable::UnlockDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 777 · function

```
void Audio::FAudioMixerPlatformSwappable::UnlockDeviceSwap()
```

Передаёт управление DeviceSwapCriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 777–777

```
777 Вызывает DeviceSwapCriticalSection.Unlock()
```

<a id="sym-1182556"></a>

## Audio::FAudioMixerPlatformSwappable::CheckAudioDeviceChange

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 778 · prototype

```
UE_API bool Audio::FAudioMixerPlatformSwappable::CheckAudioDeviceChange()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182426)

<a id="sym-1182557"></a>

## Audio::FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 779 · prototype

```
UE_API bool Audio::FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182429)

<a id="sym-1182558"></a>

## Audio::FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 780 · prototype

```
UE_API void Audio::FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182430)

<a id="sym-1182559"></a>

## Audio::FAudioMixerPlatformSwappable::AllowDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 784 · prototype

```
UE_API bool Audio::FAudioMixerPlatformSwappable::AllowDeviceSwap(const bool bInForceSwap)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182427)

Комментарий исходника

```
Called to determine if the current device swap request should be allowed to proceed.
```

<a id="sym-1182560"></a>

## Audio::FAudioMixerPlatformSwappable::InitializeDeviceSwapContext

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 787 · prototype

```
bool Audio::FAudioMixerPlatformSwappable::InitializeDeviceSwapContext(const FString & InRequestedDeviceID,const TCHAR * InReason)
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182561"></a>

## Audio::FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 790 · prototype

```
UE_API bool Audio::FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182428)

Комментарий исходника

```
Called repeatedly to update an active, async device swap
```

<a id="sym-1182562"></a>

## Audio::FAudioMixerPlatformSwappable::PreDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 793 · function

```
bool Audio::FAudioMixerPlatformSwappable::PreDeviceSwap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 793–793

```
793 Возвращает true
```

<a id="sym-1182563"></a>

## Audio::FAudioMixerPlatformSwappable::EnqueueAsyncDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 796 · prototype

```
void Audio::FAudioMixerPlatformSwappable::EnqueueAsyncDeviceSwap()
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182564"></a>

## Audio::FAudioMixerPlatformSwappable::SynchronousDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 799 · prototype

```
void Audio::FAudioMixerPlatformSwappable::SynchronousDeviceSwap()
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1182565"></a>

## Audio::FAudioMixerPlatformSwappable::PostDeviceSwap

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 802 · function

```
bool Audio::FAudioMixerPlatformSwappable::PostDeviceSwap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 802–802

```
802 Возвращает true
```

<a id="sym-1182566"></a>

## Audio::FAudioMixerPlatformSwappable::GetOriginalAudioDeviceId

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 806 · function

```
FString Audio::FAudioMixerPlatformSwappable::GetOriginalAudioDeviceId() const
```

AST · строки 806–806

```
806 Возвращает OriginalAudioDeviceId
```

<a id="sym-1182567"></a>

## Audio::FAudioMixerPlatformSwappable::SetOriginalAudioDeviceId

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 807 · function

```
void Audio::FAudioMixerPlatformSwappable::SetOriginalAudioDeviceId(const FString & InAudioDeviceId)
```

Выполняет присваивание OriginalAudioDeviceId из InAudioDeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–807

```
807 Записывает в OriginalAudioDeviceId значение InAudioDeviceId
```

<a id="sym-1182568"></a>

## Audio::FAudioMixerPlatformSwappable::SetActiveDeviceSwapFuture

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 810 · function

```
void Audio::FAudioMixerPlatformSwappable::SetActiveDeviceSwapFuture(TFuture<TUniquePtr<FDeviceSwapResult>> && InFuture)
```

AST · строки 810–810

```
810 Записывает в ActiveDeviceSwap значение MoveTemp(InFuture)
```

<a id="sym-1182569"></a>

## Audio::FAudioMixerPlatformSwappable::ResetActiveDeviceSwapFuture

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 811 · function

```
void Audio::FAudioMixerPlatformSwappable::ResetActiveDeviceSwapFuture()
```

Передаёт управление ActiveDeviceSwap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–811

```
811 Вызывает ActiveDeviceSwap.Reset()
```

<a id="sym-1182570"></a>

## Audio::FAudioMixerPlatformSwappable::GetDeviceSwapResult

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 816 · function

```
const FDeviceSwapResult * Audio::FAudioMixerPlatformSwappable::GetDeviceSwapResult() const
```

AST · строки 816–816

```
816 Возвращает ActiveDeviceSwap.IsValid() ? ActiveDeviceSwap.Get().Get() : nullptr
```

<a id="sym-1182571"></a>

## Audio::FAudioMixerPlatformSwappable::GetDeviceSwapResult

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 817 · function

```
FDeviceSwapResult * Audio::FAudioMixerPlatformSwappable::GetDeviceSwapResult()
```

AST · строки 817–817

```
817 Возвращает ActiveDeviceSwap.IsValid() ? ActiveDeviceSwap.Get().Get() : nullptr
```

<a id="sym-1182572"></a>

## Audio::FScopedDeviceSwapLock::FScopedDeviceSwapLock

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 844 · prototype

```
Audio::FScopedDeviceSwapLock::FScopedDeviceSwapLock()
```

Явное объявление · строки 844–844

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1182573"></a>

## Audio::FScopedDeviceSwapLock::FScopedDeviceSwapLock

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 845 · function

```
Audio::FScopedDeviceSwapLock::FScopedDeviceSwapLock(IAudioMixerPlatformInterface * InPlatform)
```

AST · строки 845–852

```
846 Инициализирует — : AudioMixerPlatform(InPlatform)
848 Если (AudioMixerPlatform)
850   Вызывает AudioMixerPlatform->LockDeviceSwap()
```

<a id="sym-1182574"></a>

## Audio::FScopedDeviceSwapLock::~FScopedDeviceSwapLock

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 854 · function

```
Audio::FScopedDeviceSwapLock::~FScopedDeviceSwapLock()
```

AST · строки 854–860

```
856 Если (AudioMixerPlatform)
858   Вызывает AudioMixerPlatform->UnlockDeviceSwap()
```

<a id="sym-1182575"></a>

## IAudioDeviceModule::IsAudioMixerModule

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 879 · function

```
bool IAudioDeviceModule::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 879–879

```
879 Возвращает false
```

<a id="sym-1182576"></a>

## IAudioDeviceModule::IsAudioDeviceClassMulticlient

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 881 · function

```
bool IAudioDeviceModule::IsAudioDeviceClassMulticlient() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 881–881

```
881 Возвращает true
```

<a id="sym-1182577"></a>

## IAudioDeviceModule::CreateAudioDevice

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 882 · function

```
FAudioDevice * IAudioDeviceModule::CreateAudioDevice()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 882–882

```
882 Возвращает nullptr
```

<a id="sym-1182578"></a>

## IAudioDeviceModule::CreateAudioMixerPlatformInterface

Source/Runtime/AudioMixerCore/Public/AudioMixer.h, строка 883 · function

```
Audio::IAudioMixerPlatformInterface * IAudioDeviceModule::CreateAudioMixerPlatformInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 883–883

```
883 Возвращает nullptr
```

<a id="sym-1182579"></a>

## EAudioMixerChannel::ToString

Source/Runtime/AudioMixerCore/Public/AudioMixerChannel.h, строка 62 · function

```
const TCHAR * EAudioMixerChannel::ToString(const Type InType)
```

AST с фрагментами · строки 62–73

```
65 Операция — #define CASE_TO_STRING(X) case X: return TEXT(#X);
66 Выбор ветви — switch (InType)
68   Вызывает FOREACH_EAUDIOMIXERCHANNEL(CASE_TO_STRING)
69   Ветка default
69     Выходит из ближайшего цикла или switch — break;
71 Операция — #undef CASE_TO_STRING
72 Возвращает TEXT("UNSUPPORTED")
```

<a id="sym-1182580"></a>

## EAudioMixerChannel::ToName

Source/Runtime/AudioMixerCore/Public/AudioMixerChannel.h, строка 75 · function

```
FName EAudioMixerChannel::ToName(const Type InType)
```

AST с фрагментами · строки 75–93

```
78 Операция — #define CASE_TO_NAME(X) case X:\ {\ static FName Name(ToString(X));\ return Name;\ }
85 Выбор ветви — switch (InType)
87   Вызывает FOREACH_EAUDIOMIXERCHANNEL(CASE_TO_NAME)
88   Ветка default
88     Выходит из ближайшего цикла или switch — break;
90 Возвращает TEXT("Unknown")
92 Операция — #undef CASE_TO_NAME
```

<a id="sym-1182581"></a>

## EAudioMixerChannel::FromName

Source/Runtime/AudioMixerCore/Public/AudioMixerChannel.h, строка 95 · function

```
TOptional<Type> EAudioMixerChannel::FromName(const FName InType)
```

AST с фрагментами · строки 95–102

```
98 Операция — #define COMPARE_RETURN_NAME(X) if (InType == ToName(X)) return X;
99 Вызывает FOREACH_EAUDIOMIXERCHANNEL(COMPARE_RETURN_NAME)
100 Операция — #undef COMPARE_RETURN_NAME
101 Возвращает {}
```

<a id="sym-1182582"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioMixerCore/Public/AudioMixerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1182583"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioMixerCore/Public/AudioMixerLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerDebug,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1182584"></a>

## Audio::FMixerNullCallback::FMixerNullCallback

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 32 · prototype

```
Audio::FMixerNullCallback::FMixerNullCallback(float BufferDuration,TFunction<void ()> InCallback,EThreadPriority ThreadPriority=TPri_TimeCritical,bool bStartedPaused=false)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182437)

Комментарий исходника

```
Constructing the FMixerNullCallback immediately begins calling
InCallback every BufferDuration seconds.
```

<a id="sym-1182585"></a>

## Audio::FMixerNullCallback::~FMixerNullCallback

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 37 · prototype

```
Audio::FMixerNullCallback::~FMixerNullCallback()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182586"></a>

## Audio::FMixerNullCallback::Run

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 40 · prototype

```
uint32 Audio::FMixerNullCallback::Run()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182436)

Комментарий исходника

```
FRunnable override:
```

<a id="sym-1182587"></a>

## Audio::FMixerNullCallback::Stop

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 41 · prototype

```
void Audio::FMixerNullCallback::Stop()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182438)

<a id="sym-1182588"></a>

## Audio::FMixerNullCallback::Resume

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 44 · prototype

```
void Audio::FMixerNullCallback::Resume(const TFunction<void ()> & InCallback,float InBufferDuration)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182439)

Комментарий исходника

```
Resume a paused null renderer.
```

<a id="sym-1182589"></a>

## Audio::FMixerNullCallback::Pause

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 47 · prototype

```
void Audio::FMixerNullCallback::Pause()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182440)

Комментарий исходника

```
Pause the thread, making it sleep until woken, not consuming cycles or buffers.
```

<a id="sym-1182590"></a>

## Audio::FMixerNullCallback::FMixerNullCallback

Source/Runtime/AudioMixerCore/Public/AudioMixerNullDevice.h, строка 52 · prototype

```
Audio::FMixerNullCallback::FMixerNullCallback()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1182591"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/AudioMixerCore/Public/AudioMixerTrace.h, строка 16 · prototype

```
UE_TRACE_CHANNEL_EXTERN(AudioChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

<a id="sym-1182592"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/AudioMixerCore/Public/AudioMixerTrace.h, строка 17 · prototype

```
UE_TRACE_CHANNEL_EXTERN(AudioMixerChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

<a id="sym-1182593"></a>

## FAudioPlatformSettings::GetPlatformSettings

Source/Runtime/AudioMixerCore/Public/AudioMixerTypes.h, строка 79 · prototype

```
FAudioPlatformSettings FAudioPlatformSettings::GetPlatformSettings(const TCHAR * PlatformSettingsConfigFile)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182431)

<a id="sym-1182594"></a>

## FAudioPlatformSettings::FAudioPlatformSettings

Source/Runtime/AudioMixerCore/Public/AudioMixerTypes.h, строка 81 · function

```
FAudioPlatformSettings::FAudioPlatformSettings()
```

AST · строки 81–88

```
82 Инициализирует — : SampleRate(48000) , CallbackBufferFrameSize(1024) , NumBuffers(2) , MaxChannels(0) // This needs to be 0 to indicate it's not overridden from the audio settings object, which is the default used on all platforms , NumSourceWorkers(0)
87 Пустое тело функции.
```

<a id="sym-1182595"></a>

## FPlatformRuntimeAudioCompressionOverrides::FPlatformRuntimeAudioCompressionOverrides

Source/Runtime/AudioPlatformConfiguration/Private/AudioCompressionSettings.cpp, строка 8 · function

```
FPlatformRuntimeAudioCompressionOverrides::FPlatformRuntimeAudioCompressionOverrides()
```

AST · строки 8–15

```
9 Инициализирует — : bOverrideCompressionTimes(false) , DurationThreshold(5.0f) , MaxNumRandomBranches(0) , SoundCueQualityIndex(0)
13 Пустое тело функции.
```

<a id="sym-1182596"></a>

## FPlatformAudioCookOverrides::GetStreamCachingVersion

Source/Runtime/AudioPlatformConfiguration/Private/AudioCompressionSettings.cpp, строка 22 · function

```
int32 FPlatformAudioCookOverrides::GetStreamCachingVersion()
```

AST · строки 22–25

```
24 Возвращает 5028
```

<a id="sym-1182597"></a>

## FPlatformAudioCookOverrides::GetHashSuffix

Source/Runtime/AudioPlatformConfiguration/Private/AudioCompressionSettings.cpp, строка 28 · function

```
void FPlatformAudioCookOverrides::GetHashSuffix(const FPlatformAudioCookOverrides * InOverrides,FString & OutSuffix)
```

AST · строки 28–69

```
30 Если (InOverrides == nullptr)
32   Завершает вызов без значения
35 Операция — using FPCU = FPlatformCompressionUtilities;
36 Объявляет — FString SoundWaveHash;
39 Обновляет OutSuffix операцией += с TEXT("_")
42 Вызывает FPCU::AppendHash(OutSuffix, TEXT("SCVER"), GetStreamCachingVersion())
47 Вызывает FPCU::AppendHash(OutSuffix, TEXT("R4DV"), InOverrides->bResampleForDevice)
49 Объявляет — TArray<float> Rates;
50 Вызывает InOverrides->PlatformSampleRates.GenerateValueArray(Rates)
51 Цикл — for (int32 i = 0; i < Rates.Num(); ++i)
53   Вызывает FPCU::AppendHash(OutSuffix, *FString::Printf(TEXT("SR%d"), i), Rates[i])
56 Вызывает FPCU::AppendHash(OutSuffix, TEXT("QMOD"), InOverrides->CompressionQualityModifier)
57 Вызывает FPCU::AppendHash(OutSuffix, TEXT("CQLT"), InOverrides->SoundCueCookQualityIndex)
58 Вызывает FPCU::AppendHash(OutSuffix, TEXT("ASTH"), InOverrides->AutoStreamingThreshold)
59 Вызывает FPCU::AppendHash(OutSuffix, TEXT("INLC"), InOverrides->bInlineFirstAudioChunk)
60 Вызывает FPCU::AppendHash(OutSuffix, TEXT("LCK1"), InOverrides->LengthOfFirstAudioChunkInSecs)
63 Вызывает FPCU::AppendHash(OutSuffix, TEXT("CSZE"), InOverrides->StreamCachingSettings.CacheSizeKB)
64 Вызывает FPCU::AppendHash(OutSuffix, TEXT("LCF"), InOverrides->StreamCachingSettings.bForceLegacyStreamChunking)
65 Вызывает FPCU::AppendHash(OutSuffix, TEXT("ZCS"), InOverrides->StreamCachingSettings.ZerothChunkSizeForLegacyStreamChunkingKB)
66 Вызывает FPCU::AppendHash(OutSuffix, TEXT("MCSO"), InOverrides->StreamCachingSettings.MaxChunkSizeOverrideKB)
68 Обновляет OutSuffix операцией += с TEXT("END")
```

<a id="sym-1182598"></a>

## FAudioPlatformConfigurationModule::StartupModule

Source/Runtime/AudioPlatformConfiguration/Private/AudioPlatformConfigurationModule.cpp, строка 10 · function

```
void FAudioPlatformConfigurationModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1182599"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioPlatformConfiguration/Private/AudioPlatformConfigurationModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformConfigurationModule,AudioPlatformConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1182600"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioResampler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1182601"></a>

## Audio::CheckBufferValidity

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 19 · function

```
bool Audio::CheckBufferValidity(const FResamplingParameters & InParameters,FResamplerResults & OutData)
```

AST · строки 19–40

```
21 Если (OutData.OutBuffer == nullptr)
23   Вызывает UE_LOGF(LogAudioResampler, Error, "Please specify an output buffer when using Resample().")
24   Возвращает false
27 Если (InParameters.SourceSampleRate <= 0.0f || InParameters.DestinationSampleRate <= 0.0f)
29   Вызывает UE_LOGF(LogAudioResampler, Error, "Please use non-zero, positive sample rates when calling Resample().")
30   Возвращает false
33 Если (OutData.OutBuffer->Num() < GetOutputBufferSize(InParameters))
35   Вызывает UE_LOGF(LogAudioResampler, Error, "Insufficient space in output buffer: Please allocate space for %d samples.", GetOutputBufferSize(InParameters))
36   Возвращает false
39 Возвращает true
```

<a id="sym-1182602"></a>

## Audio::GetOutputBufferSize

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 42 · function

```
int32 Audio::GetOutputBufferSize(const FResamplingParameters & InParameters)
```

AST · строки 42–50

```
44 Объявляет — const int32 NumChannels = FMath::Max(1, InParameters.NumChannels);
45 Объявляет — const int32 NumInputFrames = InParameters.InputBuffer.Num() / NumChannels;
46 Объявляет — const float Ratio = InParameters.DestinationSampleRate / InParameters.SourceSampleRate;
47 Объявляет — const int32 NumOutputFrames = FMath::CeilToInt(Ratio * NumInputFrames);
49 Возвращает NumChannels * NumOutputFrames
```

<a id="sym-1182603"></a>

## Audio::Resample

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 52 · function

```
bool Audio::Resample(const FResamplingParameters & InParameters,FResamplerResults & OutData)
```

AST · строки 52–97

```
54 Ветка препроцессора — #if WITH_LIBSAMPLERATE
56   Если (!CheckBufferValidity(InParameters, OutData))
58     Возвращает false
62   Объявляет — int32 Error = 0;
63   Ветка препроцессора — #ifdef LIBSAMPLERATE_WITHOUT_SINC
64     Объявляет — SRC_STATE* Converter = src_new(SRC_LINEAR, InParameters.NumChannels, &Error);
65     Ветка препроцессора — #else
66       Объявляет — SRC_STATE* Converter = src_new(SRC_SINC_BEST_QUALITY, InParameters.NumChannels, &Error);
68   Если (Converter == nullptr || Error != 0)
70     Вызывает UE_LOGF(LogTemp, Error, "Error creating sample converter: %s", src_strerror(Error))
71     Возвращает false
74   Объявляет — SRC_DATA SrcData;
75   Записывает в SrcData.data_in значение InParameters.InputBuffer.GetData()
76   Записывает в SrcData.data_out значение OutData.OutBuffer->GetData()
77   Записывает в SrcData.input_frames значение InParameters.InputBuffer.Num() / InParameters.NumChannels
78   Записывает в SrcData.output_frames значение OutData.OutBuffer->Num() / InParameters.NumChannels
79   Записывает в SrcData.src_ratio значение InParameters.DestinationSampleRate / InParameters.SourceSampleRate
80   Записывает в SrcData.end_of_input значение 1
82   Записывает в Error значение src_process(Converter, &SrcData)
84   Если (Error != 0)
86     Вызывает UE_LOGF(LogTemp, Error, "Error on Resampling process: %s", src_strerror(Error))
87     Возвращает false
90   Записывает в OutData.InputFramesUsed значение SrcData.input_frames_used
91   Записывает в OutData.OutputFramesGenerated значение SrcData.output_frames_gen
94   Вызывает src_delete(Converter)
96 Возвращает true
```

<a id="sym-1182604"></a>

## Audio::FResamplerImpl::FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 102 · prototype

```
Audio::FResamplerImpl::FResamplerImpl()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1183.md#sym-1182609) · [вариант 2](symbols-1183.md#sym-1182614)

<a id="sym-1182605"></a>

## Audio::FResamplerImpl::~FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 103 · prototype

```
Audio::FResamplerImpl::~FResamplerImpl()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1183.md#sym-1182610) · [вариант 2](symbols-1183.md#sym-1182615)

<a id="sym-1182606"></a>

## Audio::FResamplerImpl::Init

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 105 · prototype

```
void Audio::FResamplerImpl::Init(EResamplingMethod ResamplingMethod,float StartingSampleRateRatio,int32 InNumChannels)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1183.md#sym-1182611) · [вариант 2](symbols-1183.md#sym-1182616)

<a id="sym-1182607"></a>

## Audio::FResamplerImpl::SetSampleRateRatio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 106 · prototype

```
void Audio::FResamplerImpl::SetSampleRateRatio(float InRatio)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1183.md#sym-1182612) · [вариант 2](symbols-1183.md#sym-1182617)

<a id="sym-1182608"></a>

## Audio::FResamplerImpl::ProcessAudio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 107 · prototype

```
int32 Audio::FResamplerImpl::ProcessAudio(float * InAudioBuffer,int32 InSamples,bool bEndOfInput,float * OutAudioBuffer,int32 MaxOutputFrames,int32 & OutNumFrames)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1183.md#sym-1182613) · [вариант 2](symbols-1183.md#sym-1182618)

<a id="sym-1182609"></a>

## Audio::FResamplerImpl::FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 118 · function

```
Audio::FResamplerImpl::FResamplerImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE
```

AST · строки 118–122

```
119 Инициализирует — : CurrentSampleRateRatio(-1.0f) , LibSRCState(nullptr)
121 Пустое тело функции.
```

<a id="sym-1182610"></a>

## Audio::FResamplerImpl::~FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 124 · function

```
Audio::FResamplerImpl::~FResamplerImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE
```

AST · строки 124–131

```
126 Если (LibSRCState)
128   Записывает в LibSRCState значение src_delete(LibSRCState)
130 Вызывает check(!LibSRCState)
```

<a id="sym-1182611"></a>

## Audio::FResamplerImpl::Init

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 133 · function

```
void Audio::FResamplerImpl::Init(EResamplingMethod ResamplingMethod,float StartingSampleRateRatio,int32 InNumChannels)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE
```

AST · строки 133–180

```
135 Объявляет — int32 ErrorResult = 0;
138 Если (LibSRCState)
140   Если (InNumChannels == src_get_channels(LibSRCState))
142     Записывает в ErrorResult значение src_reset(LibSRCState)
143     Если (ErrorResult != 0)
145       Объявляет — const char* ErrorString = src_strerror(ErrorResult);
146       Вызывает UE_LOGF(LogAudioResampler, Error, "Failed to reset sample converter state: %s.", ErrorString)
147       Завершает вызов без значения
150   Иначе
153     Записывает в LibSRCState значение src_delete(LibSRCState)
154     Вызывает check(nullptr == LibSRCState)
159 Если (nullptr == LibSRCState)
161   Записывает в LibSRCState значение src_new((int32)ResamplingMethod, InNumChannels, &ErrorResult)
162   Если (!LibSRCState)
164     Объявляет — const char* ErrorString = src_strerror(ErrorResult);
165     Вызывает UE_LOGF(LogAudioResampler, Error, "Failed to create a sample rate convertor state object: %s.", ErrorString)
169 Если (LibSRCState)
171   Записывает в ErrorResult значение src_set_ratio(LibSRCState, StartingSampleRateRatio)
172   Если (ErrorResult != 0)
174     Объявляет — const char* ErrorString = src_strerror(ErrorResult);
175     Вызывает UE_LOGF(LogAudioResampler, Error, "Failed to set sample rate ratio: %s.", ErrorString)
179 Записывает в CurrentSampleRateRatio значение StartingSampleRateRatio
```

<a id="sym-1182612"></a>

## Audio::FResamplerImpl::SetSampleRateRatio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 182 · function

```
void Audio::FResamplerImpl::SetSampleRateRatio(float InRatio)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE
```

AST · строки 182–185

```
184 Записывает в CurrentSampleRateRatio значение FMath::Max(InRatio, 0.00001f)
```

<a id="sym-1182613"></a>

## Audio::FResamplerImpl::ProcessAudio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 187 · function

```
int32 Audio::FResamplerImpl::ProcessAudio(float * InAudioBuffer,int32 InSamples,bool bEndOfInput,float * OutAudioBuffer,int32 MaxOutputFrames,int32 & OutNumFrames)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE
```

AST · строки 187–209

```
189 Если (LibSRCState)
191   Записывает в Data.data_in значение InAudioBuffer
192   Записывает в Data.input_frames значение InSamples
193   Записывает в Data.data_out значение OutAudioBuffer
194   Записывает в Data.output_frames значение MaxOutputFrames
195   Записывает в Data.src_ratio значение (double)CurrentSampleRateRatio
196   Записывает в Data.end_of_input значение bEndOfInput ? 1 : 0
198   Объявляет — int32 ErrorResult = src_process(LibSRCState, &Data);
199   Если (ErrorResult != 0)
201     Объявляет — const char* ErrorString = src_strerror(ErrorResult);
202     Вызывает UE_LOGF(LogAudioResampler, Error, "Failed to process audio: %s.", ErrorString)
203     Возвращает ErrorResult
206   Записывает в OutNumFrames значение Data.output_frames_gen
208 Возвращает 0
```

<a id="sym-1182614"></a>

## Audio::FResamplerImpl::FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 213 · function

```
Audio::FResamplerImpl::FResamplerImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE → #else
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1182615"></a>

## Audio::FResamplerImpl::~FResamplerImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 214 · function

```
Audio::FResamplerImpl::~FResamplerImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE → #else
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1182616"></a>

## Audio::FResamplerImpl::Init

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 215 · function

```
void Audio::FResamplerImpl::Init(EResamplingMethod ResamplingMethod,float StartingSampleRateRatio,int32 InNumChannels)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE → #else
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1182617"></a>

## Audio::FResamplerImpl::SetSampleRateRatio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 216 · function

```
void Audio::FResamplerImpl::SetSampleRateRatio(float InRatio)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE → #else
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1182618"></a>

## Audio::FResamplerImpl::ProcessAudio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 217 · function

```
int32 Audio::FResamplerImpl::ProcessAudio(float * InAudioBuffer,int32 InSamples,bool bEndOfInput,float * OutAudioBuffer,int32 MaxOutputFrames,int32 & OutNumFrames)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBSAMPLERATE → #else
```

AST · строки 217–217

```
217 Возвращает 0
```

<a id="sym-1182619"></a>

## Audio::FResampler::FResampler

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 220 · function

```
Audio::FResampler::FResampler()
```

AST · строки 220–223

```
222 Записывает в Impl значение CreateImpl()
```

<a id="sym-1182620"></a>

## Audio::FResampler::~FResampler

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 225 · function

```
Audio::FResampler::~FResampler()
```

AST · строки 225–228

```
226 Пустое тело функции.
```

<a id="sym-1182621"></a>

## Audio::FResampler::Init

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 230 · function

```
void Audio::FResampler::Init(EResamplingMethod ResamplingMethod,float StartingSampleRateRatio,int32 InNumChannels)
```

AST · строки 230–236

```
232 Если (Impl.IsValid())
234   Вызывает Impl->Init(ResamplingMethod, StartingSampleRateRatio, InNumChannels)
```

<a id="sym-1182622"></a>

## Audio::FResampler::SetSampleRateRatio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 238 · function

```
void Audio::FResampler::SetSampleRateRatio(float InRatio)
```

AST · строки 238–244

```
240 Если (Impl.IsValid())
242   Вызывает Impl->SetSampleRateRatio(InRatio)
```

<a id="sym-1182623"></a>

## Audio::FResampler::ProcessAudio

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 246 · function

```
int32 Audio::FResampler::ProcessAudio(float * InAudioBuffer,int32 InSamples,bool bEndOfInput,float * OutAudioBuffer,int32 MaxOutputFrames,int32 & OutNumFrames)
```

AST · строки 246–253

```
248 Если (Impl.IsValid())
250   Возвращает Impl->ProcessAudio(InAudioBuffer, InSamples, bEndOfInput, OutAudioBuffer, MaxOutputFrames, OutNumFrames)
252 Возвращает 0
```

<a id="sym-1182624"></a>

## Audio::FResampler::CreateImpl

Source/Runtime/AudioPlatformConfiguration/Private/AudioResampler.cpp, строка 255 · function

```
TUniquePtr<FResamplerImpl> Audio::FResampler::CreateImpl()
```

AST · строки 255–258

```
257 Возвращает TUniquePtr<FResamplerImpl>(new FResamplerImpl())
```

<a id="sym-1182625"></a>

## FAudioStreamCachingSettings::FAudioStreamCachingSettings

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 46 · function

```
FAudioStreamCachingSettings::FAudioStreamCachingSettings()
```

AST · строки 46–52

```
47 Инициализирует — : CacheSizeKB(DefaultCacheSize) , bForceLegacyStreamChunking(false) , ZerothChunkSizeForLegacyStreamChunkingKB(256) , MaxChunkSizeOverrideKB(INDEX_NONE)
51 Пустое тело функции.
```

<a id="sym-1182626"></a>

## FPlatformAudioCookOverrides::GetStreamCachingVersion

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 65 · prototype

```
int32 FPlatformAudioCookOverrides::GetStreamCachingVersion()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182596)

Комментарий исходника

```
Increment this return value to force a recook on all Stream Caching assets.
For testing, it's useful to set this to either a negative number or
absurdly large number, to ensure you do not pollute the DDC.
```

<a id="sym-1182627"></a>

## FPlatformAudioCookOverrides::FPlatformAudioCookOverrides

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 93 · function

```
FPlatformAudioCookOverrides::FPlatformAudioCookOverrides()
```

AST · строки 93–105

```
94 Инициализирует — : bResampleForDevice(false) , CompressionQualityModifier(1.0f) , AutoStreamingThreshold(0.0f) , bInlineFirstAudioChunk(false) , LengthOfFirstAudioChunkInSecs(0.f)
100 Вызывает PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Max, 48000)
101 Вызывает PlatformSampleRates.Add(ESoundwaveSampleRateSettings::High, 32000)
102 Вызывает PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Medium, 24000)
103 Вызывает PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Low, 12000)
104 Вызывает PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Min, 8000)
```

<a id="sym-1182628"></a>

## FPlatformAudioCookOverrides::GetHashSuffix

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 108 · prototype

```
void FPlatformAudioCookOverrides::GetHashSuffix(const FPlatformAudioCookOverrides * InOverrides,FString & OutSuffix)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182597)

Комментарий исходника

```
This is used to invalidate compressed audio for a specific platform.
```

<a id="sym-1182629"></a>

## FPlatformRuntimeAudioCompressionOverrides::GENERATED_USTRUCT_BODY

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 114 · prototype

```
FPlatformRuntimeAudioCompressionOverrides::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1182630"></a>

## FPlatformRuntimeAudioCompressionOverrides::FPlatformRuntimeAudioCompressionOverrides

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 135 · prototype

```
FPlatformRuntimeAudioCompressionOverrides::FPlatformRuntimeAudioCompressionOverrides()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182595)

<a id="sym-1182631"></a>

## FPlatformRuntimeAudioCompressionOverrides::GetDefaultCompressionOverrides

Source/Runtime/AudioPlatformConfiguration/Public/AudioCompressionSettings.h, строка 138 · function

```
FPlatformRuntimeAudioCompressionOverrides * FPlatformRuntimeAudioCompressionOverrides::GetDefaultCompressionOverrides()
```

AST · строки 138–146

```
140 Если (DefaultCompressionOverrides == nullptr)
142   Записывает в DefaultCompressionOverrides значение new FPlatformRuntimeAudioCompressionOverrides()
145 Возвращает DefaultCompressionOverrides
```

<a id="sym-1182632"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioResampler,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1182633"></a>

## Audio::FResamplerResults::FResamplerResults

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 54 · function

```
Audio::FResamplerResults::FResamplerResults()
```

AST · строки 54–59

```
55 Инициализирует — : OutBuffer(nullptr) , ResultingSampleRate(0.0f) , InputFramesUsed(0) , OutputFramesGenerated(0)
59 Пустое тело функции.
```

<a id="sym-1182634"></a>

## Audio::GetOutputBufferSize

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 63 · prototype

```
int32 Audio::GetOutputBufferSize(const FResamplingParameters & InParameters)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182602)

Комментарий исходника

```
Get how large the output buffer should be for a resampling operation.
```

<a id="sym-1182635"></a>

## Audio::Resample

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 66 · prototype

```
bool Audio::Resample(const FResamplingParameters & InParameters,FResamplerResults & OutData)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182603)

Комментарий исходника

```
Simple, inline resampler. Returns true on success, false otherwise.
```

<a id="sym-1182636"></a>

## Audio::FResampler::FResampler

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 74 · prototype

```
Audio::FResampler::FResampler()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182619)

<a id="sym-1182637"></a>

## Audio::FResampler::~FResampler

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 75 · prototype

```
Audio::FResampler::~FResampler()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182620)

<a id="sym-1182638"></a>

## Audio::FResampler::Init

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 77 · prototype

```
void Audio::FResampler::Init(EResamplingMethod ResamplingMethod,float StartingSampleRateRatio,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182621)

<a id="sym-1182639"></a>

## Audio::FResampler::SetSampleRateRatio

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 78 · prototype

```
void Audio::FResampler::SetSampleRateRatio(float InRatio)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182622)

<a id="sym-1182640"></a>

## Audio::FResampler::ProcessAudio

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 79 · prototype

```
int32 Audio::FResampler::ProcessAudio(float * InAudioBuffer,int32 InSamples,bool bEndOfInput,float * OutAudioBuffer,int32 MaxOutputFrames,int32 & OutNumFrames)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182623)

<a id="sym-1182641"></a>

## Audio::FResampler::CreateImpl

Source/Runtime/AudioPlatformConfiguration/Public/AudioResampler.h, строка 82 · prototype

```
TUniquePtr<FResamplerImpl> Audio::FResampler::CreateImpl()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182624)

<a id="sym-1182642"></a>

## FAudioPlatformSupportWasapiModule::StartupModule

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/AudioPlatformSupportWasapiModule.cpp, строка 13 · function

```
void FAudioPlatformSupportWasapiModule::StartupModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-1182643"></a>

## FAudioPlatformSupportWasapiModule::ShutdownModule

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/AudioPlatformSupportWasapiModule.cpp, строка 18 · function

```
void FAudioPlatformSupportWasapiModule::ShutdownModule()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-1182644"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/AudioPlatformSupportWasapiModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformSupportWasapiModule,AudioPlatformSupportWasapi)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1182645"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 16 · function

```
Audio::FWasapiAudioFormat::FWasapiAudioFormat()
```

AST · строки 16–20

```
18 Вызывает InitAudioFormat(DefaultChannelCount, DefaultSampleRate, DefaultEncoding)
19 Вызывает InitAudioEncoding()
```

<a id="sym-1182646"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 22 · function

```
Audio::FWasapiAudioFormat::FWasapiAudioFormat(WAVEFORMATEX * InFormat)
```

AST · строки 22–34

```
24 Если ((InFormat->wFormatTag == WAVE_FORMAT_EXTENSIBLE) && (InFormat->cbSize >= WaveFormatExtensibleCbsize))
26   Вызывает FMemory::Memcpy(&WaveFormat, InFormat, sizeof(WAVEFORMATEXTENSIBLE))
28 Иначе
30   Вызывает FMemory::Memcpy(&WaveFormat, InFormat, sizeof(WAVEFORMATEX))
33 Вызывает InitAudioEncoding()
```

<a id="sym-1182647"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 36 · function

```
Audio::FWasapiAudioFormat::FWasapiAudioFormat(uint16 InChannels,uint32 InSampleRate,EWasapiAudioEncoding InEncoding)
```

AST · строки 36–40

```
38 Вызывает InitAudioFormat(InChannels, InSampleRate, InEncoding)
39 Вызывает InitAudioEncoding()
```

<a id="sym-1182648"></a>

## Audio::FWasapiAudioFormat::InitAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 42 · function

```
void Audio::FWasapiAudioFormat::InitAudioFormat(uint16 InChannels,uint32 InSampleRate,EWasapiAudioEncoding InEncoding)
```

AST · строки 42–72

```
44 Объявляет — static constexpr uint32 BitsPerByte = 8;
45 Объявляет — uint16 BitDepth = EncodingToBitDepth(InEncoding);
46 Вызывает ensure(BitDepth != 0)
48 Если (BitDepth != 0)
50   Записывает в WaveFormat.Format.wFormatTag значение WAVE_FORMAT_EXTENSIBLE
51   Записывает в WaveFormat.Format.cbSize значение WaveFormatExtensibleCbsize
52   Записывает в WaveFormat.Format.nChannels значение InChannels
53   Записывает в WaveFormat.Format.nSamplesPerSec значение InSampleRate
54   Записывает в WaveFormat.Format.wBitsPerSample значение BitDepth
55   Записывает в WaveFormat.Format.nBlockAlign значение InChannels * (BitDepth / BitsPerByte)
56   Записывает в WaveFormat.Format.nAvgBytesPerSec значение InSampleRate * WaveFormat.Format.nBlockAlign
57   Записывает в WaveFormat.Samples.wValidBitsPerSample значение BitDepth
59   Если (InEncoding == EWasapiAudioEncoding::FLOATING_POINT_32 || InEncoding == EWasapiAudioEncoding::FLOATING_POINT_64)
61     Записывает в WaveFormat.SubFormat значение KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
63   Иначе
65     Записывает в WaveFormat.SubFormat значение KSDATAFORMAT_SUBTYPE_PCM
66     Если (InEncoding == EWasapiAudioEncoding::PCM_24_IN_32)
68       Записывает в WaveFormat.Samples.wValidBitsPerSample значение 24
```

<a id="sym-1182649"></a>

## Audio::FWasapiAudioFormat::InitAudioEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 74 · function

```
void Audio::FWasapiAudioFormat::InitAudioEncoding()
```

AST · строки 74–81

```
76 Записывает в Encoding значение DetermineAudioEncoding(WaveFormat)
77 Если (Encoding == EWasapiAudioEncoding::UNKNOWN)
79   Вызывает UE_LOGF(LogAudioPlatformSupportWasapi, Error, "FWasapiAudioFormat unknown audio format")
```

<a id="sym-1182650"></a>

## Audio::FWasapiAudioFormat::GetEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 83 · function

```
EWasapiAudioEncoding Audio::FWasapiAudioFormat::GetEncoding() const
```

AST · строки 83–86

```
85 Возвращает Encoding
```

<a id="sym-1182651"></a>

## Audio::FWasapiAudioFormat::GetNumChannels

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 88 · function

```
uint32 Audio::FWasapiAudioFormat::GetNumChannels() const
```

AST · строки 88–91

```
90 Возвращает WaveFormat.Format.nChannels
```

<a id="sym-1182652"></a>

## Audio::FWasapiAudioFormat::GetSampleRate

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 93 · function

```
uint32 Audio::FWasapiAudioFormat::GetSampleRate() const
```

AST · строки 93–96

```
95 Возвращает WaveFormat.Format.nSamplesPerSec
```

<a id="sym-1182653"></a>

## Audio::FWasapiAudioFormat::GetBitsPerSample

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 98 · function

```
uint32 Audio::FWasapiAudioFormat::GetBitsPerSample() const
```

AST · строки 98–101

```
100 Возвращает WaveFormat.Format.wBitsPerSample
```

<a id="sym-1182654"></a>

## Audio::FWasapiAudioFormat::GetBytesPerSample

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 103 · function

```
uint32 Audio::FWasapiAudioFormat::GetBytesPerSample() const
```

AST · строки 103–106

```
105 Возвращает WaveFormat.Format.wBitsPerSample / 8
```

<a id="sym-1182655"></a>

## Audio::FWasapiAudioFormat::GetFrameSizeInBytes

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 108 · function

```
uint32 Audio::FWasapiAudioFormat::GetFrameSizeInBytes() const
```

AST · строки 108–111

```
110 Возвращает WaveFormat.Format.nBlockAlign
```

<a id="sym-1182656"></a>

## Audio::FWasapiAudioFormat::GetWaveFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 113 · function

```
const WAVEFORMATEX * Audio::FWasapiAudioFormat::GetWaveFormat() const
```

AST · строки 113–116

```
115 Возвращает &(WaveFormat.Format)
```

<a id="sym-1182657"></a>

## Audio::FWasapiAudioFormat::DetermineAudioEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 118 · function

```
EWasapiAudioEncoding Audio::FWasapiAudioFormat::DetermineAudioEncoding(const WAVEFORMATEXTENSIBLE & InFormat)
```

AST · строки 118–217

```
120 Если (InFormat.Format.wFormatTag == WAVE_FORMAT_IEEE_FLOAT)
122   Если (InFormat.Format.wBitsPerSample == (sizeof(float) * 8))
124     Возвращает EWasapiAudioEncoding::FLOATING_POINT_32
126   Иначе
126     Если (InFormat.Format.wBitsPerSample == (sizeof(double) * 8))
128       Возвращает EWasapiAudioEncoding::FLOATING_POINT_64
130     Иначе
132       Возвращает EWasapiAudioEncoding::UNKNOWN
135 Иначе
137   Если (InFormat.Format.wFormatTag == WAVE_FORMAT_PCM)
139     Выбор ветви — switch (InFormat.Format.wBitsPerSample)
141       Ветка 8
142         Возвращает EWasapiAudioEncoding::PCM_8
144       Ветка 16
145         Возвращает EWasapiAudioEncoding::PCM_16
147       Ветка 24
148         Возвращает EWasapiAudioEncoding::PCM_24
150       Ветка 32
151         Возвращает EWasapiAudioEncoding::PCM_32
153       Ветка default
154         Возвращает EWasapiAudioEncoding::UNKNOWN
157   Иначе
159     Если ((InFormat.Format.wFormatTag == WAVE_FORMAT_EXTENSIBLE) && (InFormat.Format.cbSize >= WaveFormatExtensibleCbsize))
161       Если (InFormat.SubFormat == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT)
163         Если (InFormat.Format.wBitsPerSample == (sizeof(float) * 8))
165           Возвращает EWasapiAudioEncoding::FLOATING_POINT_32
167         Иначе
167           Если (InFormat.Format.wBitsPerSample == (sizeof(double) * 8))
169             Возвращает EWasapiAudioEncoding::FLOATING_POINT_64
171           Иначе
173             Возвращает EWasapiAudioEncoding::UNKNOWN
176       Иначе
178         Если (InFormat.SubFormat == KSDATAFORMAT_SUBTYPE_PCM)
180           Выбор ветви — switch (InFormat.Samples.wValidBitsPerSample)
182             Ветка 8
183               Возвращает (InFormat.Format.wBitsPerSample == 8) ? EWasapiAudioEncoding::PCM_8 : EWasapiAudioEncoding::UNKNOWN
185             Ветка 16
186               Возвращает (InFormat.Format.wBitsPerSample == 16) ? EWasapiAudioEncoding::PCM_16 : EWasapiAudioEncoding::UNKNOWN
188             Ветка 32
189               Возвращает (InFormat.Format.wBitsPerSample == 32) ? EWasapiAudioEncoding::PCM_32 : EWasapiAudioEncoding::UNKNOWN
191             Ветка 24
192               Если (InFormat.Format.wBitsPerSample == 32)
194                 Возвращает EWasapiAudioEncoding::PCM_24_IN_32
196               Иначе
198                 Если (InFormat.Format.wBitsPerSample == 24)
200                   Возвращает EWasapiAudioEncoding::PCM_24
202                 Иначе
204                   Возвращает EWasapiAudioEncoding::UNKNOWN
207             Ветка default
208               Выходит из ближайшего цикла или switch — break;
216 Возвращает EWasapiAudioEncoding::UNKNOWN
```

<a id="sym-1182658"></a>

## Audio::FWasapiAudioFormat::EncodingToBitDepth

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 219 · function

```
uint16 Audio::FWasapiAudioFormat::EncodingToBitDepth(EWasapiAudioEncoding InEncoding)
```

AST · строки 219–243

```
221 Выбор ветви — switch (InEncoding)
223   Ветка EWasapiAudioEncoding::PCM_8
224     Возвращает 8
226   Ветка EWasapiAudioEncoding::PCM_16
227     Возвращает 16
229   Ветка EWasapiAudioEncoding::PCM_24
230     Возвращает 24
232   Ветка EWasapiAudioEncoding::PCM_24_IN_32
233   Ветка EWasapiAudioEncoding::PCM_32
234   Ветка EWasapiAudioEncoding::FLOATING_POINT_32
235     Возвращает 32
237   Ветка EWasapiAudioEncoding::FLOATING_POINT_64
238     Возвращает 64
240   Ветка default
241     Возвращает 0
```

<a id="sym-1182659"></a>

## Audio::FWasapiAudioFormat::GetEncodingString

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioFormat.cpp, строка 245 · function

```
FString Audio::FWasapiAudioFormat::GetEncodingString() const
```

AST · строки 245–273

```
247 Выбор ветви — switch (GetEncoding())
249   Ветка EWasapiAudioEncoding::PCM_8
250     Возвращает TEXT("8-Bit PCM")
252   Ветка EWasapiAudioEncoding::PCM_16
253     Возвращает TEXT("16-Bit PCM")
255   Ветка EWasapiAudioEncoding::PCM_24
256     Возвращает TEXT("24-Bit PCM")
258   Ветка EWasapiAudioEncoding::PCM_24_IN_32
259     Возвращает TEXT("24-Bit PCM (32-bit Container)")
261   Ветка EWasapiAudioEncoding::PCM_32
262     Возвращает TEXT("PCM_32 PCM")
264   Ветка EWasapiAudioEncoding::FLOATING_POINT_32
265     Возвращает TEXT("32-Bit Floating Point")
267   Ветка EWasapiAudioEncoding::FLOATING_POINT_64
268     Возвращает TEXT("64-Bit Floating Point")
270   Ветка default
271     Возвращает TEXT("UNKNOWN")
```

<a id="sym-1182660"></a>

## Audio::FWasapiAudioUtils::FramesToRefTime

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioUtils.cpp, строка 12 · function

```
REFERENCE_TIME Audio::FWasapiAudioUtils::FramesToRefTime(const uint32 InNumFrames,const uint32 InSampleRate)
```

AST · строки 12–17

```
14 Объявляет — REFERENCE_TIME RefTimeDuration = FMath::RoundToInt(static_cast<double>(InNumFrames * ReferenceTimeBase) / InSampleRate);
16 Возвращает RefTimeDuration
```

<a id="sym-1182661"></a>

## Audio::FWasapiAudioUtils::RefTimeToFrames

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Private/WasapiAudioUtils.cpp, строка 19 · function

```
uint64 Audio::FWasapiAudioUtils::RefTimeToFrames(const REFERENCE_TIME InRefTime,const uint32 InSampleRate)
```

AST · строки 19–24

```
21 Объявляет — uint64 NumFrames = FMath::RoundToInt(static_cast<double>(InRefTime * InSampleRate) / ReferenceTimeBase);
23 Возвращает NumFrames
```

<a id="sym-1182662"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/AudioPlatformSupportWasapiLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioPlatformSupportWasapi,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1182663"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 42 · prototype

```
UE_API Audio::FWasapiAudioFormat::FWasapiAudioFormat()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182645)

Комментарий исходника

```
FWasapiAudioFormat - Constructs underlying WAVEFORMATEX with default values.
```

<a id="sym-1182664"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 50 · prototype

```
UE_API Audio::FWasapiAudioFormat::FWasapiAudioFormat(WAVEFORMATEX * InFormat)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182646)

Комментарий исходника

```
FWasapiAudioFormat - Constructs underlying data structure with given WAVEFORMATEX parameter.

@param InFormat - Pointer to a WAVEFORMATEX struct from which to construct this object. 
Correctly handles the extended form, WAVEFORMATEXTENSIBLE.
```

<a id="sym-1182665"></a>

## Audio::FWasapiAudioFormat::FWasapiAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 59 · prototype

```
UE_API Audio::FWasapiAudioFormat::FWasapiAudioFormat(uint16 InChannels,uint32 InSampleRate,EWasapiAudioEncoding InEncoding)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182647)

Комментарий исходника

```
FWasapiAudioFormat - Constructs underlying data structure using given parameters.

@param InChannels - Number of audio channels.
@param InSampleRate - Samples per second (Hz).
@param InEncoding - For PCM data, this is the bit depth of data (e.g. 16-bit integer, 32-bit float, etc.)
```

<a id="sym-1182666"></a>

## Audio::FWasapiAudioFormat::GetEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 62 · prototype

```
UE_API EWasapiAudioEncoding Audio::FWasapiAudioFormat::GetEncoding() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182650)

Комментарий исходника

```
GetEncoding - Returns the encoding for this audio format.
```

<a id="sym-1182667"></a>

## Audio::FWasapiAudioFormat::GetNumChannels

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 65 · prototype

```
UE_API uint32 Audio::FWasapiAudioFormat::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182651)

Комментарий исходника

```
GetNumChannels - Returns the number of audio channels present in this format.
```

<a id="sym-1182668"></a>

## Audio::FWasapiAudioFormat::GetSampleRate

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 68 · prototype

```
UE_API uint32 Audio::FWasapiAudioFormat::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182652)

Комментарий исходника

```
GetSampleRate - Returns the audio sample rate for this format.
```

<a id="sym-1182669"></a>

## Audio::FWasapiAudioFormat::GetBitsPerSample

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 71 · prototype

```
UE_API uint32 Audio::FWasapiAudioFormat::GetBitsPerSample() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182653)

Комментарий исходника

```
GetBitsPerSample - Returns the bit depth for the audio data as an integer value.
```

<a id="sym-1182670"></a>

## Audio::FWasapiAudioFormat::GetBytesPerSample

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 74 · prototype

```
UE_API uint32 Audio::FWasapiAudioFormat::GetBytesPerSample() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182654)

Комментарий исходника

```
GetBytesPerSample - Returns the number of bytes needed to store a single sample of audio data.
```

<a id="sym-1182671"></a>

## Audio::FWasapiAudioFormat::GetFrameSizeInBytes

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 77 · prototype

```
UE_API uint32 Audio::FWasapiAudioFormat::GetFrameSizeInBytes() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182655)

Комментарий исходника

```
GetFrameSizeInBytes - Returns the number of bytes needed to store a singe frame of audio data.
```

<a id="sym-1182672"></a>

## Audio::FWasapiAudioFormat::GetEncodingString

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 80 · prototype

```
UE_API FString Audio::FWasapiAudioFormat::GetEncodingString() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182659)

Комментарий исходника

```
GetEncodingString - Returns string form of encoding. Suitable for logging.
```

<a id="sym-1182673"></a>

## Audio::FWasapiAudioFormat::GetWaveFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 86 · prototype

```
UE_API const WAVEFORMATEX * Audio::FWasapiAudioFormat::GetWaveFormat() const
```

[Разбор связанной реализации](symbols-1183.md#sym-1182656)

Комментарий исходника

```
GetWaveFormat - Returns pointer to raw WAVEFORMATEX struct. Use this for specific OS API calls
which require it. Otherwise use the accessors above.
```

<a id="sym-1182674"></a>

## Audio::FWasapiAudioFormat::InitAudioFormat

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 91 · prototype

```
void Audio::FWasapiAudioFormat::InitAudioFormat(uint16 InChannels,uint32 InSampleRate,EWasapiAudioEncoding InEncoding)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182648)

Комментарий исходника

```
InitAudioFormat - Init method used by constructors to initialize data.
```

<a id="sym-1182675"></a>

## Audio::FWasapiAudioFormat::InitAudioEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 93 · prototype

```
void Audio::FWasapiAudioFormat::InitAudioEncoding()
```

[Разбор связанной реализации](symbols-1183.md#sym-1182649)

Комментарий исходника

```
InitAudioEncoding - Parses underlying WAVEFORMATEXTENSIBLE structure and determines corresponding encoding.
```

<a id="sym-1182676"></a>

## Audio::FWasapiAudioFormat::DetermineAudioEncoding

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 95 · prototype

```
EWasapiAudioEncoding Audio::FWasapiAudioFormat::DetermineAudioEncoding(const WAVEFORMATEXTENSIBLE & InFormat)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182657)

Комментарий исходника

```
DetermineAudioEncoding - Helper function for determining audio encoding from WAVEFORMATEXTENSIBLE struct.
```

<a id="sym-1182677"></a>

## Audio::FWasapiAudioFormat::EncodingToBitDepth

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioFormat.h, строка 97 · prototype

```
uint16 Audio::FWasapiAudioFormat::EncodingToBitDepth(EWasapiAudioEncoding InEncoding)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182658)

Комментарий исходника

```
EncodingToBitDepth - Helper function for getting bit depth from InEncoding parameter.
```

<a id="sym-1182678"></a>

## Audio::FWasapiAudioUtils::FramesToRefTime

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioUtils.h, строка 27 · prototype

```
UE_API REFERENCE_TIME Audio::FWasapiAudioUtils::FramesToRefTime(const uint32 InNumFrames,const uint32 InSampleRate)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182660)

Комментарий исходника

```
FramesToRefTime - Converts a given number of frames at the given sample rate to REFERENCE_TIME.
```

<a id="sym-1182679"></a>

## Audio::FWasapiAudioUtils::RefTimeToFrames

Source/Runtime/AudioPlatformSupport/Windows/WASAPI/Public/WasapiAudioUtils.h, строка 30 · prototype

```
UE_API uint64 Audio::FWasapiAudioUtils::RefTimeToFrames(const REFERENCE_TIME InRefTime,const uint32 InSampleRate)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182661)

Комментарий исходника

```
RefTimeToFrames - Converts the given REFERENCE_TIME to a number of frames at the given sample rate.
```

<a id="sym-1182680"></a>

## AARActor::AARActor

Source/Runtime/AugmentedReality/Private/ARActor.cpp, строка 17 · function

```
AARActor::AARActor()
```

AST · строки 17–21

```
19 Записывает в bReplicates значение true
20 Записывает в bAlwaysRelevant значение true
```

<a id="sym-1182681"></a>

## AARActor::AddARComponent

Source/Runtime/AugmentedReality/Private/ARActor.cpp, строка 23 · function

```
UARComponent * AARActor::AddARComponent(TSubclassOf<UARComponent> InComponentClass,const FGuid & NativeID)
```

AST · строки 23–36

```
25 Если (!InComponentClass)
27   Возвращает nullptr
30 Объявляет — UARComponent* ARComponent = NewObject<UARComponent>(this, InComponentClass);
31 Вызывает ARComponent->SetNativeID(NativeID)
32 Вызывает ARComponent->SetIsReplicated(true)
33 Вызывает ARComponent->SetupAttachment(GetRootComponent())
34 Вызывает ARComponent->RegisterComponent()
35 Возвращает ARComponent
```

<a id="sym-1182682"></a>

## AARActor::RequestSpawnARActor

Source/Runtime/AugmentedReality/Private/ARActor.cpp, строка 38 · function

```
void AARActor::RequestSpawnARActor(FGuid NativeID,UClass * InComponentClass)
```

AST · строки 38–82

```
41 Если (UARLifeCycleComponent::RequestSpawnARActorDelegate.IsBound())
43   Вызывает UARLifeCycleComponent::RequestSpawnARActorDelegate.Broadcast(InComponentClass, NativeID)
45 Иначе
48   Объявляет — UWorld* World = nullptr;
49   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
51     Записывает в World значение GameEngine->GetGameWorld()
54   Ветка препроцессора — #if WITH_EDITOR
55     Если (!World && GEditor)
57       Перебор — for (const auto& Context : GEditor->GetWorldContexts())
59         Если (Context.WorldType == EWorldType::PIE && Context.World())
61           Записывает в World значение Context.World()
62           Выходит из ближайшего цикла или switch — break;
67   Если (World)
69     Объявляет — const auto SpawnTransform = FTransform::Identity;
70     Если (auto TempARActor = Cast<AARActor>(World->SpawnActor(AARActor::StaticClass(), &SpawnTransform)))
73       Вызывает TempARActor->SetReplicates(true)
74       Вызывает TempARActor->AddARComponent(InComponentClass, NativeID)
77   Иначе
79     Вызывает UE_LOGF(LogAR, Log, "Failed to find world when trying to spawn ARActor!")
```

<a id="sym-1182683"></a>

## AARActor::RequestDestroyARActor

Source/Runtime/AugmentedReality/Private/ARActor.cpp, строка 84 · function

```
void AARActor::RequestDestroyARActor(AARActor * InActor)
```

AST · строки 84–100

```
86 Если (!InActor)
88   Завершает вызов без значения
91 Если (UARLifeCycleComponent::RequestDestroyARActorDelegate.IsBound())
93   Вызывает UARLifeCycleComponent::RequestDestroyARActorDelegate.Broadcast(InActor)
95 Иначе
98   Вызывает InActor->Destroy()
```

<a id="sym-1182684"></a>

## FTrackedGeometryGroup::FTrackedGeometryGroup

Source/Runtime/AugmentedReality/Private/ARActor.cpp, строка 102 · function

```
FTrackedGeometryGroup::FTrackedGeometryGroup(UARTrackedGeometry * InTrackedGeometry)
```

Выполняет присваивание TrackedGeometry из InTrackedGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в TrackedGeometry значение InTrackedGeometry
```

<a id="sym-1182685"></a>

## UARBlueprintLibrary::GetTrackingQuality

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 16 · function

```
EARTrackingQuality UARBlueprintLibrary::GetTrackingQuality()
```

AST · строки 16–27

```
18 Объявляет — auto ARSystem = GetARSystem();
19 Если (ARSystem.IsValid())
21   Возвращает ARSystem.Pin()->GetTrackingQuality()
23 Иначе
25   Возвращает EARTrackingQuality::NotTracking
```

<a id="sym-1182686"></a>

## UARBlueprintLibrary::GetTrackingQualityReason

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 29 · function

```
EARTrackingQualityReason UARBlueprintLibrary::GetTrackingQualityReason()
```

AST · строки 29–40

```
31 Объявляет — auto ARSystem = GetARSystem();
32 Если (ARSystem.IsValid())
34   Возвращает ARSystem.Pin()->GetTrackingQualityReason()
36 Иначе
38   Возвращает EARTrackingQualityReason::InsufficientFeatures
```

<a id="sym-1182687"></a>

## UARBlueprintLibrary::IsARSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 42 · function

```
bool UARBlueprintLibrary::IsARSupported(void)
```

AST · строки 42–50

```
44 Объявляет — auto ARSystem = GetARSystem();
45 Если (ARSystem.IsValid())
47   Возвращает ARSystem.Pin()->IsARAvailable()
49 Возвращает false
```

<a id="sym-1182688"></a>

## UARBlueprintLibrary::StartARSession

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 52 · function

```
void UARBlueprintLibrary::StartARSession(UARSessionConfig * SessionConfig)
```

AST · строки 52–76

```
54 Если (SessionConfig == nullptr)
56   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
57     Объявляет — static const TCHAR NoSession_Warning[] = TEXT("Attempting to start an AR session without a session config object");
58     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 3600.0f, FColor(255,48,16), NoSession_Warning)
60   Завершает вызов без значения
63 Объявляет — static const TCHAR NotARApp_Warning[] = TEXT("Attempting to start an AR session but there is no AR plugin configured. To use AR, enable the proper AR plugin in the Plugin Settings.");
65 Объявляет — auto ARSystem = GetARSystem();
66 Если (ARSystem.IsValid())
68   Вызывает ARSystem.Pin()->StartARSession(SessionConfig)
70 Иначе
72   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
73     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 3600.0f, FColor(255,48,16), NotARApp_Warning)
```

<a id="sym-1182689"></a>

## UARBlueprintLibrary::PauseARSession

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 78 · function

```
void UARBlueprintLibrary::PauseARSession()
```

AST · строки 78–85

```
80 Объявляет — auto ARSystem = GetARSystem();
81 Если (ARSystem.IsValid())
83   Вызывает ARSystem.Pin()->PauseARSession()
```

<a id="sym-1182690"></a>

## UARBlueprintLibrary::StopARSession

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 87 · function

```
void UARBlueprintLibrary::StopARSession()
```

AST · строки 87–94

```
89 Объявляет — auto ARSystem = GetARSystem();
90 Если (ARSystem.IsValid())
92   Вызывает ARSystem.Pin()->StopARSession()
```

<a id="sym-1182691"></a>

## UARBlueprintLibrary::GetARSessionStatus

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 96 · function

```
FARSessionStatus UARBlueprintLibrary::GetARSessionStatus()
```

AST · строки 96–107

```
98 Объявляет — auto ARSystem = GetARSystem();
99 Если (ARSystem.IsValid())
101   Возвращает ARSystem.Pin()->GetARSessionStatus()
103 Иначе
105   Возвращает FARSessionStatus(EARSessionStatus::NotStarted)
```

<a id="sym-1182692"></a>

## UARBlueprintLibrary::GetSessionConfig

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 108 · function

```
UARSessionConfig * UARBlueprintLibrary::GetSessionConfig()
```

AST · строки 108–119

```
110 Объявляет — auto ARSystem = GetARSystem();
111 Если (ARSystem.IsValid())
113   Возвращает &ARSystem.Pin()->AccessSessionConfig()
115 Иначе
117   Возвращает nullptr
```

<a id="sym-1182693"></a>

## UARBlueprintLibrary::ToggleARCapture

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 122 · function

```
bool UARBlueprintLibrary::ToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

AST · строки 122–130

```
124 Объявляет — auto ARSystem = GetARSystem();
125 Если (ARSystem.IsValid())
127   Возвращает ARSystem.Pin()->ToggleARCapture(bOnOff, CaptureType)
129 Возвращает false
```

<a id="sym-1182694"></a>

## UARBlueprintLibrary::SetEnabledXRCamera

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 132 · function

```
void UARBlueprintLibrary::SetEnabledXRCamera(bool bOnOff)
```

AST · строки 132–139

```
134 Объявляет — auto ARSystem = GetARSystem();
135 Если (ARSystem.IsValid())
137   Возвращает ARSystem.Pin()->SetEnabledXRCamera(bOnOff)
```

<a id="sym-1182695"></a>

## UARBlueprintLibrary::ResizeXRCamera

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 141 · function

```
FIntPoint UARBlueprintLibrary::ResizeXRCamera(const FIntPoint & InSize)
```

AST · строки 141–149

```
143 Объявляет — auto ARSystem = GetARSystem();
144 Если (ARSystem.IsValid())
146   Возвращает ARSystem.Pin()->ResizeXRCamera(InSize)
148 Возвращает FIntPoint(0, 0)
```

<a id="sym-1182696"></a>

## UARBlueprintLibrary::SetAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 152 · function

```
void UARBlueprintLibrary::SetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 152–159

```
154 Объявляет — auto ARSystem = GetARSystem();
155 Если (ARSystem.IsValid())
157   Возвращает ARSystem.Pin()->SetAlignmentTransform( InAlignmentTransform )
```

<a id="sym-1182697"></a>

## UARBlueprintLibrary::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 162 · function

```
TArray<FARTraceResult> UARBlueprintLibrary::LineTraceTrackedObjects(const FVector2D ScreenCoord,bool bTestFeaturePoints,bool bTestGroundPlane,bool bTestPlaneExtents,bool bTestPlaneBoundaryPolygon)
```

AST · строки 162–179

```
164 Объявляет — TArray<FARTraceResult> Result;
166 Объявляет — auto ARSystem = GetARSystem();
167 Если (ARSystem.IsValid())
169   Объявляет — EARLineTraceChannels ActiveTraceChannels = (bTestFeaturePoints ? EARLineTraceChannels::FeaturePoint : EARLineTraceChannels::None) | (bTestGroundPlane ? EARLineTraceChannels::GroundPlane : EARLineTraceChannels::None) | (bTestPlaneExtents ? EARLineTraceChannels::PlaneUsingExtent : EARLineTraceChannels::None ) | (bTestPlaneBoundaryPolygon ? EARLineTraceChannels::PlaneUsingBoundaryPolygon : EARLineTraceChannels::None);
175   Записывает в Result значение ARSystem.Pin()->LineTraceTrackedObjects(ScreenCoord, ActiveTraceChannels)
178 Возвращает Result
```

<a id="sym-1182698"></a>

## UARBlueprintLibrary::LineTraceTrackedObjects3D

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 181 · function

```
TArray<FARTraceResult> UARBlueprintLibrary::LineTraceTrackedObjects3D(const FVector Start,const FVector End,bool bTestFeaturePoints,bool bTestGroundPlane,bool bTestPlaneExtents,bool bTestPlaneBoundaryPolygon)
```

AST · строки 181–198

```
183 Объявляет — TArray<FARTraceResult> Result;
185 Объявляет — auto ARSystem = GetARSystem();
186 Если (ARSystem.IsValid())
188   Объявляет — EARLineTraceChannels ActiveTraceChannels = (bTestFeaturePoints ? EARLineTraceChannels::FeaturePoint : EARLineTraceChannels::None) | (bTestGroundPlane ? EARLineTraceChannels::GroundPlane : EARLineTraceChannels::None) | (bTestPlaneExtents ? EARLineTraceChannels::PlaneUsingExtent : EARLineTraceChannels::None) | (bTestPlaneBoundaryPolygon ? EARLineTraceChannels::PlaneUsingBoundaryPolygon : EARLineTraceChannels::None);
194   Записывает в Result значение ARSystem.Pin()->LineTraceTrackedObjects(Start, End, ActiveTraceChannels)
197 Возвращает Result
```

<a id="sym-1182699"></a>

## UARBlueprintLibrary::GetAllGeometries

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 200 · function

```
TArray<UARTrackedGeometry * > UARBlueprintLibrary::GetAllGeometries()
```

AST · строки 200–210

```
202 Объявляет — TArray<UARTrackedGeometry*> Geometries;
204 Объявляет — auto ARSystem = GetARSystem();
205 Если (ARSystem.IsValid())
207   Записывает в Geometries значение ARSystem.Pin()->GetAllTrackedGeometries()
209 Возвращает Geometries
```

<a id="sym-1182700"></a>

## UARBlueprintLibrary::GetAllGeometriesByClass

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 212 · function

```
TArray<UARTrackedGeometry * > UARBlueprintLibrary::GetAllGeometriesByClass(TSubclassOf<UARTrackedGeometry> GeometryClass)
```

AST · строки 212–228

```
214 Если (!GeometryClass)
216   Возвращает {}
219 Объявляет — TArray<UARTrackedGeometry*> Geometries;
220 Перебор — for (auto Geometry : GetAllGeometries())
222   Если (Geometry && Geometry->GetClass()->IsChildOf(GeometryClass))
224     Вызывает Geometries.Add(Geometry)
227 Возвращает MoveTemp(Geometries)
```

<a id="sym-1182701"></a>

## UARBlueprintLibrary::GetAllPins

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 230 · function

```
TArray<UARPin * > UARBlueprintLibrary::GetAllPins()
```

AST · строки 230–240

```
232 Объявляет — TArray<UARPin*> Pins;
234 Объявляет — auto ARSystem = GetARSystem();
235 Если (ARSystem.IsValid())
237   Записывает в Pins значение ARSystem.Pin()->GetAllPins()
239 Возвращает Pins
```

<a id="sym-1182702"></a>

## UARBlueprintLibrary::IsSessionTypeSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 242 · function

```
bool UARBlueprintLibrary::IsSessionTypeSupported(EARSessionType SessionType)
```

AST · строки 242–250

```
244 Объявляет — auto ARSystem = GetARSystem();
245 Если (ARSystem.IsValid())
247   Возвращает ARSystem.Pin()->IsSessionTypeSupported(SessionType)
249 Возвращает false
```

<a id="sym-1182703"></a>

## UARBlueprintLibrary::DebugDrawTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 253 · function

```
void UARBlueprintLibrary::DebugDrawTrackedGeometry(UARTrackedGeometry * TrackedGeometry,UObject * WorldContextObject,FLinearColor Color,float OutlineThickness,float PersistForSeconds)
```

AST · строки 253–260

```
255 Объявляет — UWorld* MyWorld = WorldContextObject->GetWorld();
256 Если (TrackedGeometry != nullptr && MyWorld != nullptr)
258   Вызывает TrackedGeometry->DebugDraw(MyWorld, Color, OutlineThickness, PersistForSeconds)
```

<a id="sym-1182704"></a>

## UARBlueprintLibrary::DebugDrawPin

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 262 · function

```
void UARBlueprintLibrary::DebugDrawPin(UARPin * ARPin,UObject * WorldContextObject,FLinearColor Color,float Scale,float PersistForSeconds)
```

AST · строки 262–269

```
264 Объявляет — UWorld* MyWorld = WorldContextObject->GetWorld();
265 Если (ARPin != nullptr && MyWorld != nullptr)
267   Вызывает ARPin->DebugDraw(MyWorld, Color, Scale, PersistForSeconds)
```

<a id="sym-1182705"></a>

## UARBlueprintLibrary::GetCurrentLightEstimate

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 272 · function

```
UARLightEstimate * UARBlueprintLibrary::GetCurrentLightEstimate()
```

AST · строки 272–280

```
274 Объявляет — auto ARSystem = GetARSystem();
275 Если (ARSystem.IsValid())
277   Возвращает ARSystem.Pin()->GetCurrentLightEstimate()
279 Возвращает nullptr
```

<a id="sym-1182706"></a>

## UARBlueprintLibrary::PinComponent

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 282 · function

```
UARPin * UARBlueprintLibrary::PinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,const FName DebugName)
```

AST · строки 282–290

```
284 Объявляет — auto ARSystem = GetARSystem();
285 Если (ARSystem.IsValid())
287   Возвращает ARSystem.Pin()->PinComponent( ComponentToPin, PinToWorldTransform, TrackedGeometry, DebugName )
289 Возвращает nullptr
```

<a id="sym-1182707"></a>

## UARBlueprintLibrary::PinComponentToTraceResult

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 292 · function

```
UARPin * UARBlueprintLibrary::PinComponentToTraceResult(USceneComponent * ComponentToPin,const FARTraceResult & TraceResult,const FName DebugName)
```

AST · строки 292–300

```
294 Объявляет — auto ARSystem = GetARSystem();
295 Если (ARSystem.IsValid())
297   Возвращает ARSystem.Pin()->PinComponent( ComponentToPin, TraceResult, DebugName )
299 Возвращает nullptr
```

<a id="sym-1182708"></a>

## UARBlueprintLibrary::PinComponentToARPin

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 302 · function

```
bool UARBlueprintLibrary::PinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

AST · строки 302–310

```
304 Объявляет — auto ARSystem = GetARSystem();
305 Если (!ARSystem.IsValid())
307   Возвращает false
309 Возвращает ARSystem.Pin()->PinComponent(ComponentToPin, Pin)
```

<a id="sym-1182709"></a>

## UARBlueprintLibrary::UnpinComponent

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 312 · function

```
void UARBlueprintLibrary::UnpinComponent(USceneComponent * ComponentToUnpin)
```

AST · строки 312–329

```
314 Объявляет — auto ARSystem = GetARSystem();
315 Если (ARSystem.IsValid())
317   Объявляет — auto PinnedARSystem = ARSystem.Pin();
318   Объявляет — TArray<UARPin*> AllPins = PinnedARSystem->GetAllPins();
319   Объявляет — const int32 AllPinsCount = AllPins.Num();
320   Цикл — for (int32 i=0; i<AllPinsCount; ++i)
322     Если (AllPins[i]->GetPinnedComponent() == ComponentToUnpin)
324       Вызывает PinnedARSystem->RemovePin( AllPins[i] )
325       Завершает вызов без значения
```

<a id="sym-1182710"></a>

## UARBlueprintLibrary::RemovePin

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 331 · function

```
void UARBlueprintLibrary::RemovePin(UARPin * PinToRemove)
```

AST · строки 331–338

```
333 Объявляет — auto ARSystem = GetARSystem();
334 Если (ARSystem.IsValid())
336   Вызывает ARSystem.Pin()->RemovePin( PinToRemove )
```

<a id="sym-1182711"></a>

## UARBlueprintLibrary::IsARPinLocalStoreSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 340 · function

```
bool UARBlueprintLibrary::IsARPinLocalStoreSupported()
```

AST · строки 340–351

```
342 Объявляет — bool bSuccess = false;
344 Объявляет — auto ARSystem = GetARSystem();
345 Если (ARSystem.IsValid())
347   Записывает в bSuccess значение ARSystem.Pin()->IsLocalPinSaveSupported()
350 Возвращает bSuccess
```

<a id="sym-1182712"></a>

## UARBlueprintLibrary::IsARPinLocalStoreReady

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 353 · function

```
bool UARBlueprintLibrary::IsARPinLocalStoreReady()
```

AST · строки 353–364

```
355 Объявляет — bool bSuccess = false;
357 Объявляет — auto ARSystem = GetARSystem();
358 Если (ARSystem.IsValid())
360   Записывает в bSuccess значение ARSystem.Pin()->ArePinsReadyToLoad()
363 Возвращает bSuccess
```

<a id="sym-1182713"></a>

## UARBlueprintLibrary::LoadARPinsFromLocalStore

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 366 · function

```
TMap<FName,UARPin * > UARBlueprintLibrary::LoadARPinsFromLocalStore()
```

AST · строки 366–377

```
368 Объявляет — TMap<FName, UARPin*> LoadedPins;
370 Объявляет — auto ARSystem = GetARSystem();
371 Если (ARSystem.IsValid())
373   Вызывает ARSystem.Pin()->LoadARPins(LoadedPins)
376 Возвращает LoadedPins
```

<a id="sym-1182714"></a>

## UARBlueprintLibrary::SaveARPinToLocalStore

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 379 · function

```
bool UARBlueprintLibrary::SaveARPinToLocalStore(FName InSaveName,UARPin * InPin)
```

AST · строки 379–390

```
381 Объявляет — bool bSuccess = false;
383 Объявляет — auto ARSystem = GetARSystem();
384 Если (ARSystem.IsValid())
386   Записывает в bSuccess значение ARSystem.Pin()->SaveARPin(InSaveName, InPin)
389 Возвращает bSuccess
```

<a id="sym-1182715"></a>

## UARBlueprintLibrary::RemoveARPinFromLocalStore

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 392 · function

```
void UARBlueprintLibrary::RemoveARPinFromLocalStore(FName InSaveName)
```

AST · строки 392–399

```
394 Объявляет — auto ARSystem = GetARSystem();
395 Если (ARSystem.IsValid())
397   Вызывает ARSystem.Pin()->RemoveSavedARPin(InSaveName)
```

<a id="sym-1182716"></a>

## UARBlueprintLibrary::RemoveAllARPinsFromLocalStore

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 401 · function

```
void UARBlueprintLibrary::RemoveAllARPinsFromLocalStore()
```

AST · строки 401–408

```
403 Объявляет — auto ARSystem = GetARSystem();
404 Если (ARSystem.IsValid())
406   Вызывает ARSystem.Pin()->RemoveAllSavedARPins()
```

<a id="sym-1182717"></a>

## UARBlueprintLibrary::RegisterAsARSystem

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 411 · function

```
void UARBlueprintLibrary::RegisterAsARSystem(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & NewARSystem)
```

Выполняет присваивание RegisteredARSystem из NewARSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–414

```
413 Записывает в RegisteredARSystem значение NewARSystem
```

<a id="sym-1182718"></a>

## UARBlueprintLibrary::GetARSystem

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 417 · function

```
const TWeakPtr<FARSupportInterface,ESPMode::ThreadSafe> & UARBlueprintLibrary::GetARSystem()
```

Границы Ctags · строки 417–420

```
419 Возвращает RegisteredARSystem
```

<a id="sym-1182719"></a>

## UARTraceResultLibrary::GetDistanceFromCamera

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 424 · function

```
float UARTraceResultLibrary::GetDistanceFromCamera(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetDistanceFromCamera без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает TraceResult.GetDistanceFromCamera()
```

<a id="sym-1182720"></a>

## UARTraceResultLibrary::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 429 · function

```
FTransform UARTraceResultLibrary::GetLocalToTrackingTransform(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetLocalToTrackingTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает TraceResult.GetLocalToTrackingTransform()
```

<a id="sym-1182721"></a>

## UARTraceResultLibrary::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 434 · function

```
FTransform UARTraceResultLibrary::GetLocalToWorldTransform(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetLocalToWorldTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает TraceResult.GetLocalToWorldTransform()
```

<a id="sym-1182722"></a>

## UARTraceResultLibrary::GetLocalTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 439 · function

```
FTransform UARTraceResultLibrary::GetLocalTransform(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetLocalTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает TraceResult.GetLocalTransform()
```

<a id="sym-1182723"></a>

## UARTraceResultLibrary::GetTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 444 · function

```
UARTrackedGeometry * UARTraceResultLibrary::GetTrackedGeometry(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetTrackedGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает TraceResult.GetTrackedGeometry()
```

<a id="sym-1182724"></a>

## UARTraceResultLibrary::GetTraceChannel

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 449 · function

```
EARLineTraceChannels UARTraceResultLibrary::GetTraceChannel(const FARTraceResult & TraceResult)
```

Возвращает результат TraceResult.GetTraceChannel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает TraceResult.GetTraceChannel()
```

<a id="sym-1182725"></a>

## UARBlueprintLibrary::AddManualEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 454 · function

```
bool UARBlueprintLibrary::AddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

AST · строки 454–462

```
456 Объявляет — auto ARSystem = GetARSystem();
457 Если (ARSystem.IsValid())
459   Возвращает ARSystem.Pin()->AddManualEnvironmentCaptureProbe(Location, Extent)
461 Возвращает false
```

<a id="sym-1182726"></a>

## UARBlueprintLibrary::GetWorldMappingStatus

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 464 · function

```
EARWorldMappingState UARBlueprintLibrary::GetWorldMappingStatus()
```

AST · строки 464–472

```
466 Объявляет — auto ARSystem = GetARSystem();
467 Если (ARSystem.IsValid())
469   Возвращает ARSystem.Pin()->GetWorldMappingStatus()
471 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-1182727"></a>

## UARBlueprintLibrary::SaveWorld

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 474 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> UARBlueprintLibrary::SaveWorld()
```

AST · строки 474–483

```
476 Объявляет — auto ARSystem = GetARSystem();
477 Если (ARSystem.IsValid())
479   Возвращает ARSystem.Pin()->SaveWorld()
482 Возвращает TSharedPtr<FARSaveWorldAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-1182728"></a>

## UARBlueprintLibrary::GetCandidateObject

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 485 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> UARBlueprintLibrary::GetCandidateObject(FVector Location,FVector Extent)
```

AST · строки 485–494

```
487 Объявляет — auto ARSystem = GetARSystem();
488 Если (ARSystem.IsValid())
490   Возвращает ARSystem.Pin()->GetCandidateObject(Location, Extent)
493 Возвращает TSharedPtr<FARGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-1182729"></a>

## UARBlueprintLibrary::GetPointCloud

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 496 · function

```
TArray<FVector> UARBlueprintLibrary::GetPointCloud()
```

AST · строки 496–504

```
498 Объявляет — auto ARSystem = GetARSystem();
499 Если (ARSystem.IsValid())
501   Возвращает ARSystem.Pin()->GetPointCloud()
503 Возвращает TArray<FVector>()
```

<a id="sym-1182730"></a>

## UARBlueprintLibrary::GetSupportedVideoFormats

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 506 · function

```
TArray<FARVideoFormat> UARBlueprintLibrary::GetSupportedVideoFormats(EARSessionType SessionType)
```

AST · строки 506–514

```
508 Объявляет — auto ARSystem = GetARSystem();
509 Если (ARSystem.IsValid())
511   Возвращает ARSystem.Pin()->GetSupportedVideoFormats(SessionType)
513 Возвращает TArray<FARVideoFormat>()
```

<a id="sym-1182731"></a>

## UARBlueprintLibrary::AddRuntimeCandidateImage

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 516 · function

```
UARCandidateImage * UARBlueprintLibrary::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

AST · строки 516–527

```
518 Объявляет — auto ARSystem = GetARSystem();
519 Если (ensure(ARSystem.IsValid()))
521   Возвращает ARSystem.Pin()->AddRuntimeCandidateImage(SessionConfig, CandidateTexture, FriendlyName, PhysicalWidth)
523 Иначе
525   Возвращает nullptr
```

<a id="sym-1182732"></a>

## UARBlueprintLibrary::IsSessionTrackingFeatureSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 529 · function

```
bool UARBlueprintLibrary::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature)
```

AST · строки 529–540

```
531 Объявляет — auto ARSystem = GetARSystem();
532 Если (ARSystem.IsValid())
534   Возвращает ARSystem.Pin()->IsSessionTrackingFeatureSupported(SessionType, SessionTrackingFeature)
536 Иначе
538   Возвращает false
```

<a id="sym-1182733"></a>

## UARBlueprintLibrary::GetAllTracked2DPoses

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 542 · function

```
TArray<FARPose2D> UARBlueprintLibrary::GetAllTracked2DPoses()
```

AST · строки 542–553

```
544 Объявляет — auto ARSystem = GetARSystem();
545 Если (ARSystem.IsValid())
547   Возвращает ARSystem.Pin()->GetTracked2DPose()
549 Иначе
551   Возвращает {}
```

<a id="sym-1182734"></a>

## UARBlueprintLibrary::IsSceneReconstructionSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 555 · function

```
bool UARBlueprintLibrary::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod)
```

AST · строки 555–566

```
557 Объявляет — auto ARSystem = GetARSystem();
558 Если (ARSystem.IsValid())
560   Возвращает ARSystem.Pin()->IsSceneReconstructionSupported(SessionType, SceneReconstructionMethod)
562 Иначе
564   Возвращает false
```

<a id="sym-1182735"></a>

## UARBlueprintLibrary::GetObjectClassificationAtLocation

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 568 · function

```
bool UARBlueprintLibrary::GetObjectClassificationAtLocation(const FVector & InWorldLocation,EARObjectClassification & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff)
```

AST · строки 568–583

```
570 Объявляет — auto AllGeometries = GetAllGeometries();
571 Перебор — for (auto Geometry : AllGeometries)
573   Если (auto MeshGeometry = Cast<UARMeshGeometry>(Geometry))
575     Если (MeshGeometry->GetObjectClassificationAtLocation(InWorldLocation, OutClassification, OutClassificationLocation, MaxLocationDiff))
577       Возвращает true
582 Возвращает false
```

<a id="sym-1182736"></a>

## UARBlueprintLibraryNamespace::FSquareMatrix3::FSquareMatrix3

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 592 · prototype

```
UARBlueprintLibraryNamespace::FSquareMatrix3::FSquareMatrix3()
```

Явное объявление · строки 592–592

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1182737"></a>

## UARBlueprintLibraryNamespace::FSquareMatrix3::SetColumn

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 594 · function

```
void UARBlueprintLibraryNamespace::FSquareMatrix3::SetColumn(int32 Index,FVector Axis)
```

AST · строки 594–599

```
596 Записывает в M[Index][0] значение (float) Axis.X
597 Записывает в M[Index][1] значение (float) Axis.Y
598 Записывает в M[Index][2] значение (float) Axis.Z
```

<a id="sym-1182738"></a>

## UARBlueprintLibraryNamespace::FSquareMatrix3::GetColumn

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 601 · function

```
FVector UARBlueprintLibraryNamespace::FSquareMatrix3::GetColumn(int32 Index) const
```

Возвращает результат FVector с аргументами M[Index][0], M[Index][1], M[Index][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает FVector(M[Index][0], M[Index][1], M[Index][2])
```

<a id="sym-1182739"></a>

## UARBlueprintLibraryNamespace::FSquareMatrix3::operator *

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 606 · function

```
FSquareMatrix3 UARBlueprintLibraryNamespace::FSquareMatrix3::operator *(float Scale) const
```

AST · строки 606–619

```
608 Объявляет — FSquareMatrix3 ResultMat;
610 Цикл — for (int32 X = 0; X < 3; X++)
612   Цикл — for (int32 Y = 0; Y < 3; Y++)
614     Записывает в ResultMat.M[X][Y] значение M[X][Y] * Scale
618 Возвращает ResultMat
```

<a id="sym-1182740"></a>

## UARBlueprintLibraryNamespace::Invert

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 623 · function

```
FSquareMatrix3 UARBlueprintLibraryNamespace::Invert(const FSquareMatrix3 & InMatrix)
```

AST · строки 623–648

```
625 Объявляет — FSquareMatrix3 inverse;
626 Объявляет — bool invertible;
627 Объявляет — auto& M = InMatrix.M;
628 Объявляет — float c00 = M[1][1] * M[2][2] - M[1][2] * M[2][1];
629 Объявляет — float c10 = M[1][2] * M[2][0] - M[1][0] * M[2][2];
630 Объявляет — float c20 = M[1][0] * M[2][1] - M[1][1] * M[2][0];
631 Объявляет — float det = M[0][0] * c00 + M[0][1] * c10 + M[0][2] * c20;
632 Если (FMath::Abs(det) > 0.000001f)
634   Объявляет — float invDet = 1.0f / det;
635   Вызывает inverse.SetColumn(0, { c00 * invDet, (M[0][2] * M[2][1] - M[0][1] * M[2][2]) * invDet, (M[0][1] * M[1][2] - M[0][2] * M[1][1]) * invDet })
636   Вызывает inverse.SetColumn(1, { c10 * invDet, (M[0][0] * M[2][2] - M[0][2] * M[2][0]) * invDet, (M[0][2] * M[1][0] - M[0][0] * M[1][2]) * invDet })
637   Вызывает inverse.SetColumn(2, { c20 * invDet, (M[0][1] * M[2][0] - M[0][0] * M[2][1]) * invDet, (M[0][0] * M[1][1] - M[0][1] * M[1][0]) * invDet })
638   Записывает в invertible значение true
640 Иначе
642   Вызывает inverse.SetColumn(0, { 1,0,0 })
643   Вызывает inverse.SetColumn(1, { 0,1,0 })
644   Вызывает inverse.SetColumn(2, { 0,0,1 })
645   Записывает в invertible значение false
647 Возвращает inverse
```

<a id="sym-1182741"></a>

## UARBlueprintLibraryNamespace::operator *

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 650 · function

```
FVector UARBlueprintLibraryNamespace::operator *(const FSquareMatrix3 & InMatrix,const FVector & InVector)
```

AST · строки 650–658

```
652 Объявляет — auto& M = InMatrix.M;
653 Возвращает { M[0][0] * InVector.X + M[1][0] * InVector.Y + M[2][0] * InVector.Z, M[0][1] * InVector.X + M[1][1] * InVector.Y + M[2][1] * InVector.Z, M[0][2] * InVector.X + M[1][2] * InVector.Y + M[2][2] * InVector.Z }
```

<a id="sym-1182742"></a>

## UARBlueprintLibrary::CalculateClosestIntersection

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 661 · function

```
void UARBlueprintLibrary::CalculateClosestIntersection(const TArray<FVector> & StartPoints,const TArray<FVector> & EndPoints,FVector & ClosestIntersection)
```

AST · строки 661–714

```
663 Вызывает checkf(StartPoints.Num() == EndPoints.Num(), TEXT("The StartPoints and Endpoints arrays must have the same size."))
665 Объявляет — float SXX = 0.0f;
666 Объявляет — float SYY = 0.0f;
667 Объявляет — float SZZ = 0.0f;
668 Объявляет — float SXY = 0.0f;
669 Объявляет — float SXZ = 0.0f;
670 Объявляет — float SYZ = 0.0f;
672 Объявляет — float CX = 0.0f;
673 Объявляет — float CY = 0.0f;
674 Объявляет — float CZ = 0.0f;
676 Цикл — for (int PointIdx = 0; PointIdx < StartPoints.Num(); ++PointIdx)
678   Объявляет — FVector NormView = (EndPoints[PointIdx] - StartPoints[PointIdx]).GetSafeNormal();
680   Объявляет — float XX = ((float)NormView.X * (float)NormView.X) - 1.0f;
681   Объявляет — float YY = ((float)NormView.Y * (float)NormView.Y) - 1.0f;
682   Объявляет — float ZZ = ((float)NormView.Z * (float)NormView.Z) - 1.0f;
683   Объявляет — float XY = ((float)NormView.X * (float)NormView.Y);
684   Объявляет — float XZ = ((float)NormView.X * (float)NormView.Z);
685   Объявляет — float YZ = ((float)NormView.Y * (float)NormView.Z);
687   Обновляет SXX операцией += с XX
688   Обновляет SYY операцией += с YY
689   Обновляет SZZ операцией += с ZZ
690   Обновляет SXY операцией += с XY
691   Обновляет SXZ операцией += с XZ
692   Обновляет SYZ операцией += с YZ
694   Обновляет CX операцией += с ((float)StartPoints[PointIdx].X * XX) + ((float)StartPoints[PointIdx].Y * XY) + ((float)StartPoints[PointIdx].Z * XZ)
698   Обновляет CY операцией += с ((float)StartPoints[PointIdx].X * XY) + ((float)StartPoints[PointIdx].Y * YY) + ((float)StartPoints[PointIdx].Z * YZ)
702   Обновляет CZ операцией += с ((float)StartPoints[PointIdx].X * XZ) + ((float)StartPoints[PointIdx].Y * YZ) + ((float)StartPoints[PointIdx].Z * ZZ)
706 Объявляет — UARBlueprintLibraryNamespace::FSquareMatrix3 S;
707 Вызывает S.SetColumn(0, { SXX, SXY, SXZ })
708 Вызывает S.SetColumn(1, { SXY, SYY, SYZ })
709 Вызывает S.SetColumn(2, { SXZ, SYZ, SZZ })
711 Объявляет — FVector C(CX, CY, CZ);
713 Записывает в ClosestIntersection значение UARBlueprintLibraryNamespace::Invert(S) * C
```

<a id="sym-1182743"></a>

## UARBlueprintLibrary::CalculateAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 716 · function

```
void UARBlueprintLibrary::CalculateAlignmentTransform(const FTransform & TransformInFirstCoordinateSystem,const FTransform & TransformInSecondCoordinateSystem,FTransform & AlignmentTransform)
```

AST · строки 716–719

```
718 Записывает в AlignmentTransform значение TransformInSecondCoordinateSystem * TransformInFirstCoordinateSystem.Inverse()
```

<a id="sym-1182744"></a>

## UARBlueprintLibrary::SetARWorldOriginLocationAndRotation

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 721 · function

```
void UARBlueprintLibrary::SetARWorldOriginLocationAndRotation(FVector OriginLocation,FRotator OriginRotation,bool bIsTransformInWorldSpace,bool bMaintainUpDirection)
```

AST · строки 721–766

```
724 Если (bMaintainUpDirection)
726   Записывает в OriginRotation.Pitch значение 0
727   Записывает в OriginRotation.Roll значение 0
732 Объявляет — auto ARSystem = GetARSystem();
733 Если (ARSystem.IsValid())
735   Если (auto TrackingSystem = ARSystem.Pin()->GetXRTrackingSystem())
737     Объявляет — const auto TrackingToWorldTransform = TrackingSystem->GetTrackingToWorldTransform();
738     Объявляет — const auto TrackingToWorldTransformInverse = TrackingToWorldTransform.Inverse();
739     Объявляет — const auto AlignmentTransform = GetAlignmentTransform();
740     Объявляет — FTransform LocalTransform;
741     Если (bIsTransformInWorldSpace)
743       Объявляет — const FTransform WorldTransform(OriginRotation, OriginLocation);
744       Записывает в LocalTransform значение WorldTransform * TrackingToWorldTransformInverse * AlignmentTransform.Inverse()
746     Иначе
750       Записывает в LocalTransform значение FTransform(OriginRotation, OriginLocation, FVector::OneVector / AlignmentTransform.GetScale3D())
754     Объявляет — auto NewAlignmentTransform = LocalTransform.Inverse() * TrackingToWorldTransformInverse;
755     Если (bMaintainUpDirection)
757       Объявляет — auto Rotator = NewAlignmentTransform.Rotator();
758       Записывает в Rotator.Pitch значение 0
759       Записывает в Rotator.Roll значение 0
760       Вызывает NewAlignmentTransform.SetRotation(Rotator.Quaternion())
762     Объявляет — auto Rotator = NewAlignmentTransform.Rotator();
763     Вызывает SetAlignmentTransform(NewAlignmentTransform)
```

<a id="sym-1182745"></a>

## UARBlueprintLibrary::SetARWorldScale

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 768 · function

```
void UARBlueprintLibrary::SetARWorldScale(float InWorldScale)
```

AST · строки 768–796

```
770 Если (ensure(InWorldScale > 0.f))
772   Объявляет — auto ARSystem = GetARSystem();
773   Если (ARSystem.IsValid())
775     Если (auto TrackingSystem = ARSystem.Pin()->GetXRTrackingSystem())
777       Объявляет — const auto AlignmentTransform = GetAlignmentTransform();
778       Объявляет — FTransform NewAlignmentTransform(AlignmentTransform.GetRotation(), AlignmentTransform.GetLocation(), FVector(1.f / InWorldScale));
779       Вызывает SetAlignmentTransform(NewAlignmentTransform)
781       Объявляет — const auto TrackingToWorldTransform = TrackingSystem->GetTrackingToWorldTransform();
782       Объявляет — const auto TrackingToWorldTransformInverse = TrackingToWorldTransform.Inverse();
787       Объявляет — const auto LocalTransform = TrackingToWorldTransform.Inverse() * AlignmentTransform.Inverse();
792       Вызывает SetARWorldOriginLocationAndRotation(LocalTransform.GetLocation(), LocalTransform.Rotator(), false, false)
```

<a id="sym-1182746"></a>

## UARBlueprintLibrary::GetARWorldScale

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 798 · function

```
float UARBlueprintLibrary::GetARWorldScale()
```

AST · строки 798–803

```
800 Объявляет — const auto AlignmentTransform = GetAlignmentTransform();
802 Возвращает 1.f / (float)AlignmentTransform.GetScale3D().X
```

<a id="sym-1182747"></a>

## UARBlueprintLibrary::GetAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 805 · function

```
FTransform UARBlueprintLibrary::GetAlignmentTransform()
```

AST · строки 805–813

```
807 Объявляет — auto ARSystem = GetARSystem();
808 Если (ARSystem.IsValid())
810   Возвращает ARSystem.Pin()->GetAlignmentTransform()
812 Возвращает FTransform::Identity
```

<a id="sym-1182748"></a>

## UARBlueprintLibrary::AddTrackedPointWithName

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 815 · function

```
bool UARBlueprintLibrary::AddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

AST · строки 815–824

```
817 Объявляет — auto ARSystem = GetARSystem();
818 Если (ARSystem.IsValid() && PointName.Len())
820   Возвращает ARSystem.Pin()->AddTrackedPointWithName(WorldTransform, PointName, bDeletePointsWithSameName)
823 Возвращает false
```

<a id="sym-1182749"></a>

## UARBlueprintLibrary::FindTrackedPointsByName

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 826 · function

```
TArray<UARTrackedPoint * > UARBlueprintLibrary::FindTrackedPointsByName(const FString & PointName)
```

AST · строки 826–839

```
828 Объявляет — TArray<UARTrackedPoint*> Points;
830 Перебор — for (auto Point : GetAllGeometriesByClass<UARTrackedPoint>())
832   Если (Point && Point->GetName() == PointName)
834     Вызывает Points.Add(Point)
838 Возвращает MoveTemp(Points)
```

<a id="sym-1182750"></a>

## UARBlueprintLibrary::GetNumberOfTrackedFacesSupported

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 841 · function

```
int32 UARBlueprintLibrary::GetNumberOfTrackedFacesSupported()
```

AST · строки 841–849

```
843 Объявляет — auto ARSystem = GetARSystem();
844 Если (ARSystem.IsValid())
846   Возвращает ARSystem.Pin()->GetNumberOfTrackedFacesSupported()
848 Возвращает 0
```

<a id="sym-1182751"></a>

## UARBlueprintLibrary::GetARTexture

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 851 · function

```
UARTexture * UARBlueprintLibrary::GetARTexture(EARTextureType TextureType)
```

AST · строки 851–859

```
853 Объявляет — auto ARSystem = GetARSystem();
854 Если (ARSystem.IsValid())
856   Возвращает ARSystem.Pin()->GetARTexture(TextureType)
858 Возвращает nullptr
```

<a id="sym-1182752"></a>

## UARBlueprintLibrary::GetCameraIntrinsics

Source/Runtime/AugmentedReality/Private/ARBlueprintLibrary.cpp, строка 861 · function

```
bool UARBlueprintLibrary::GetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics)
```

AST · строки 861–869

```
863 Объявляет — auto ARSystem = GetARSystem();
864 Если (ARSystem.IsValid())
866   Возвращает ARSystem.Pin()->GetCameraIntrinsics(OutCameraIntrinsics)
868 Возвращает false
```

<a id="sym-1182753"></a>

## UARBaseAsyncTaskBlueprintProxy::UARBaseAsyncTaskBlueprintProxy

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 10 · function

```
UARBaseAsyncTaskBlueprintProxy::UARBaseAsyncTaskBlueprintProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer) , bShouldTick(true)
13 Пустое тело функции.
```

<a id="sym-1182754"></a>

## UARBaseAsyncTaskBlueprintProxy::Tick

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 16 · function

```
void UARBaseAsyncTaskBlueprintProxy::Tick(float DeltaTime)
```

AST · строки 16–38

```
18 Если (!AsyncTask.IsValid())
20   Записывает в bShouldTick значение false
21   Вызывает ReportFailure()
22   Завершает вызов без значения
25 Если (AsyncTask->IsDone())
27   Записывает в bShouldTick значение false
29   Если (!AsyncTask->HadError())
31     Вызывает ReportSuccess()
33   Иначе
35     Вызывает ReportFailure()
```

<a id="sym-1182755"></a>

## UARBaseAsyncTaskBlueprintProxy::RegisterAsARSystem

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 40 · function

```
void UARBaseAsyncTaskBlueprintProxy::RegisterAsARSystem(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & NewARSystem)
```

Выполняет присваивание RegisteredARSystem из NewARSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в RegisteredARSystem значение NewARSystem
```

<a id="sym-1182756"></a>

## UARBaseAsyncTaskBlueprintProxy::GetARSystem

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 46 · function

```
const TWeakPtr<FARSupportInterface,ESPMode::ThreadSafe> & UARBaseAsyncTaskBlueprintProxy::GetARSystem()
```

Границы Ctags · строки 46–49

```
48 Возвращает RegisteredARSystem
```

<a id="sym-1182757"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ARSaveWorld

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 51 · function

```
UARSaveWorldAsyncTaskBlueprintProxy * UARSaveWorldAsyncTaskBlueprintProxy::ARSaveWorld(UObject * WorldContextObject)
```

AST · строки 51–56

```
53 Объявляет — UARSaveWorldAsyncTaskBlueprintProxy* Proxy = NewObject<UARSaveWorldAsyncTaskBlueprintProxy>();
54 Вызывает Proxy->RegisterWithGameInstance(WorldContextObject)
55 Возвращает Proxy
```

<a id="sym-1182758"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 58 · function

```
void UARSaveWorldAsyncTaskBlueprintProxy::Activate()
```

AST · строки 58–70

```
60 Объявляет — auto ARSystem = GetARSystem();
61 Если (ARSystem.IsValid())
63   Записывает в SaveWorldTask значение ARSystem.Pin()->SaveWorld()
64   Записывает в AsyncTask значение SaveWorldTask
66 Иначе
68   Записывает в AsyncTask значение MakeShared<FARErrorSaveWorldAsyncTask, ESPMode::ThreadSafe>(TEXT("ARSaveWorld - requires a valid, running session"))
```

<a id="sym-1182759"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 72 · function

```
void UARSaveWorldAsyncTaskBlueprintProxy::ReportSuccess()
```

AST · строки 72–75

```
74 Вызывает OnSuccess.Broadcast(SaveWorldTask->GetSavedWorldData())
```

<a id="sym-1182760"></a>

## UARSaveWorldAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 77 · function

```
void UARSaveWorldAsyncTaskBlueprintProxy::ReportFailure()
```

AST · строки 77–80

```
79 Вызывает OnFailed.Broadcast(TArray<uint8>())
```

<a id="sym-1182761"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ARGetCandidateObject

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 82 · function

```
UARGetCandidateObjectAsyncTaskBlueprintProxy * UARGetCandidateObjectAsyncTaskBlueprintProxy::ARGetCandidateObject(UObject * WorldContextObject,FVector Location,FVector Extent)
```

AST · строки 82–90

```
84 Объявляет — UARGetCandidateObjectAsyncTaskBlueprintProxy* Proxy = NewObject<UARGetCandidateObjectAsyncTaskBlueprintProxy>();
85 Вызывает Proxy->RegisterWithGameInstance(WorldContextObject)
86 Записывает в Proxy->Extent значение Extent
87 Записывает в Proxy->Location значение Location
89 Возвращает Proxy
```

<a id="sym-1182762"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 92 · function

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::Activate()
```

AST · строки 92–104

```
94 Объявляет — auto ARSystem = GetARSystem();
95 Если (ARSystem.IsValid())
97   Записывает в CandidateObjectTask значение ARSystem.Pin()->GetCandidateObject(Location, Extent)
98   Записывает в AsyncTask значение CandidateObjectTask
100 Иначе
102   Записывает в AsyncTask значение MakeShared<FARErrorGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>(TEXT("ARGetCandidateObject - requires a valid, running session"))
```

<a id="sym-1182763"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 106 · function

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportSuccess()
```

AST · строки 106–109

```
108 Вызывает OnSuccess.Broadcast(CandidateObjectTask->GetCandidateObject())
```

<a id="sym-1182764"></a>

## UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Private/ARBlueprintProxy.cpp, строка 111 · function

```
void UARGetCandidateObjectAsyncTaskBlueprintProxy::ReportFailure()
```

Передаёт управление OnFailed.Broadcast с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает OnFailed.Broadcast(nullptr)
```

<a id="sym-1182765"></a>

## NotifyDebugModeUpdated

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 39 · function

```
void NotifyDebugModeUpdated()
```

AST · строки 39–56

```
41 Ветка препроцессора — #if AR_DEBUG_MODE
42   Если (UKismetSystemLibrary::IsDedicatedServer(nullptr))
44     Завершает вызов без значения
47   Цикл — for (TObjectIterator<FReal> ComponentItr; ComponentItr; ++ComponentItr)
49     Объявляет — auto Component = *ComponentItr;
50     Если (Component->GetOwner())
52       Вызывает Component->UpdateVisualization()
```

<a id="sym-1182766"></a>

## UARComponent::UARComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 84 · function

```
UARComponent::UARComponent()
```

AST · строки 84–91

```
86 Вызывает SetIsReplicatedByDefault(true)
88 Ветка препроцессора — #if AR_DEBUG_MODE
89   Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-1182767"></a>

## UARComponent::BeginPlay

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 93 · function

```
void UARComponent::BeginPlay()
```

AST · строки 93–100

```
95 Вызывает Super::BeginPlay()
98 Объявляет — AARActor* NewActor = Cast<AARActor>(GetOwner());
99 Вызывает UARLifeCycleComponent::OnSpawnARActorDelegate.Broadcast(NewActor, this, NativeID)
```

<a id="sym-1182768"></a>

## UARComponent::SetNativeID

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 102 · function

```
void UARComponent::SetNativeID(FGuid InNativeID)
```

Выполняет присваивание NativeID из InNativeID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в NativeID значение InNativeID
```

<a id="sym-1182769"></a>

## UARComponent::GetLifetimeReplicatedProps

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 107 · function

```
void UARComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 107–112

```
109 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
111 Вызывает DOREPLIFETIME(UARComponent, NativeID)
```

<a id="sym-1182770"></a>

## UARComponent::GetDebugColor

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 114 · function

```
FLinearColor UARComponent::GetDebugColor() const
```

Выбирает возвращаемое выражение по условию MyTrackedGeometry. При истинном условии вычисляется FLinearColor::Green, при ложном — FLinearColor::Red.

AST · строки 114–117

```
116 Возвращает MyTrackedGeometry ? FLinearColor::Green : FLinearColor::Red
```

<a id="sym-1182771"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 177 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARPlaneComponent,ARPlaneGeometry,ARPlaneUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182772"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 178 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARPointComponent,ARTrackedPoint,ARPointUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182773"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 179 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARFaceComponent,ARFaceGeometry,ARFaceUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182774"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 180 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARImageComponent,ARTrackedImage,ARImageUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182775"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 181 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARQRCodeComponent,ARTrackedQRCode,ARQRCodeUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182776"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 182 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARPoseComponent,ARTrackedPose,ARPoseUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182777"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 183 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(AREnvironmentProbeComponent,AREnvironmentCaptureProbe,AREnvironmentProbeUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182778"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 184 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARObjectComponent,ARTrackedObject,ARObjectUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182779"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 185 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARMeshComponent,ARTrackedGeometry,ARMeshUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182780"></a>

## DEFINE_AR_COMPONENT_VIRTUALS

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 186 · prototype

```
DEFINE_AR_COMPONENT_VIRTUALS(ARGeoAnchorComponent,ARGeoAnchor,ARGeoAnchorUpdatePayload)
```

[Одноимённые определения макроса](macros.md#macro-390)

<a id="sym-1182781"></a>

## FARSessionPayload::SetFlag

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 189 · function

```
void FARSessionPayload::SetFlag(EARSessionConfigFlags InFlag)
```

AST · строки 189–192

```
191 Обновляет ConfigFlags операцией |= с (int32)InFlag
```

<a id="sym-1182782"></a>

## FARSessionPayload::HasFlag

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 194 · function

```
bool FARSessionPayload::HasFlag(EARSessionConfigFlags InFlag) const
```

AST · строки 194–197

```
196 Возвращает (ConfigFlags & (int32)InFlag) != 0
```

<a id="sym-1182783"></a>

## FARSessionPayload::ShouldCreateMeshComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 199 · function

```
bool FARSessionPayload::ShouldCreateMeshComponent() const
```

Возвращает результат HasFlag с аргументами EARSessionConfigFlags::GenerateMeshData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает HasFlag(EARSessionConfigFlags::GenerateMeshData)
```

<a id="sym-1182784"></a>

## FARSessionPayload::FromSessionConfig

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 204 · function

```
void FARSessionPayload::FromSessionConfig(const UARSessionConfig & InConfig)
```

AST · строки 204–234

```
206 Если (InConfig.bGenerateMeshDataFromTrackedGeometry)
208   Вызывает SetFlag(EARSessionConfigFlags::GenerateMeshData)
211 Если (InConfig.bGenerateCollisionForMeshData)
213   Вызывает SetFlag(EARSessionConfigFlags::GenerateCollisionForMeshData)
216 Если (InConfig.bGenerateNavMeshForMeshData)
218   Вызывает SetFlag(EARSessionConfigFlags::GenerateNavMeshForMeshData)
221 Если (InConfig.bUseMeshDataForOcclusion)
223   Вызывает SetFlag(EARSessionConfigFlags::UseMeshDataForOcclusion)
226 Если (InConfig.bRenderMeshDataInWireframe)
228   Вызывает SetFlag(EARSessionConfigFlags::RenderMeshDataInWireframe)
231 Записывает в DefaultMeshMaterial значение InConfig.GetDefaultMeshMaterial()
233 Записывает в DefaultWireframeMeshMaterial значение InConfig.GetDefaultWireframeMeshMaterial()
```

<a id="sym-1182785"></a>

## UARComponent::OnUnregister

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 236 · function

```
void UARComponent::OnUnregister()
```

AST · строки 236–245

```
238 Если (!bIsRemoved)
240   Вызывает ReceiveRemove()
241   Записывает в bIsRemoved значение true
244 Вызывает Super::OnUnregister()
```

<a id="sym-1182786"></a>

## UARComponent::Remove

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 247 · function

```
void UARComponent::Remove(UARTrackedGeometry * TrackedGeometry)
```

AST · строки 247–256

```
249 Если (!bIsRemoved)
251   Вызывает ReceiveRemove()
252   Записывает в bIsRemoved значение true
255 Вызывает RemoveMeshComponent(TrackedGeometry)
```

<a id="sym-1182787"></a>

## UARComponent::RemoveMeshComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 258 · function

```
void UARComponent::RemoveMeshComponent(UARTrackedGeometry * TrackedGeometry)
```

AST · строки 258–271

```
260 Если (MRMeshComponent)
262   Вызывает OnMRMeshDestroyed.Broadcast(MRMeshComponent)
263   Вызывает MRMeshComponent->UnregisterComponent()
264   Записывает в MRMeshComponent значение nullptr
267 Если (TrackedGeometry)
269   Вызывает TrackedGeometry->SetUnderlyingMesh(nullptr)
```

<a id="sym-1182788"></a>

## UARComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 273 · function

```
void UARComponent::UpdateVisualization_Implementation()
```

AST · строки 273–275

```
274 Пустое тело функции.
```

<a id="sym-1182789"></a>

## UARComponent::OnRep_Payload

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 277 · function

```
void UARComponent::OnRep_Payload()
```

AST · строки 277–284

```
279 Если (!UKismetSystemLibrary::IsDedicatedServer(this))
282   Вызывает UpdateVisualization()
```

<a id="sym-1182790"></a>

## UARComponent::ManageMeshComponentForDebugMode

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 286 · function

```
void UARComponent::ManageMeshComponentForDebugMode(bool bDebugModeEnabled,const FARSessionPayload & SessionPayload)
```

AST · строки 286–318

```
288 Ветка препроцессора — #if AR_DEBUG_MODE
289   Если (bDebugModeEnabled)
291     Если (!bInDebugMode)
294       Записывает в bSavedWireframeMode значение MRMeshComponent->GetUseWireframe()
295       Записывает в SavedWireframeColor значение MRMeshComponent->GetWireframeColor()
296       Записывает в bInDebugMode значение true
298     Вызывает MRMeshComponent->SetUseWireframe(true)
300   Иначе
302     Если (bInDebugMode)
305       Вызывает MRMeshComponent->SetUseWireframe(bSavedWireframeMode)
306       Вызывает MRMeshComponent->SetWireframeColor(SavedWireframeColor)
307       Записывает в bInDebugMode значение false
310     Если (!SessionPayload.ShouldCreateMeshComponent())
314       Вызывает RemoveMeshComponent(MyTrackedGeometry)
```

<a id="sym-1182791"></a>

## CreateMRMeshComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 320 · function

```
UMRMeshComponent * CreateMRMeshComponent(AActor * Owner,const FARSessionPayload & SessionPayload,UMaterialInterface * DefaultMeshMaterial,UMaterialInterface * DefaultWireframeMeshMaterial,bool bDebugModeEnabled=false)
```

AST · строки 320–366

```
322 Ветка препроцессора — #if !AR_DEBUG_MODE
323   Записывает в bDebugModeEnabled значение false
326 Если (SessionPayload.ShouldCreateMeshComponent() || bDebugModeEnabled)
328   Объявляет — auto MRMeshComponent = NewObject<UMRMeshComponent>(Owner);
330   Вызывает MRMeshComponent->SetUsingAbsoluteLocation(true)
331   Вызывает MRMeshComponent->SetUsingAbsoluteRotation(true)
332   Вызывает MRMeshComponent->SetUsingAbsoluteScale(true)
334   Вызывает MRMeshComponent->SetEnableMeshOcclusion(SessionPayload.HasFlag(EARSessionConfigFlags::UseMeshDataForOcclusion))
335   Вызывает MRMeshComponent->SetUseWireframe(SessionPayload.HasFlag(EARSessionConfigFlags::RenderMeshDataInWireframe))
336   Вызывает MRMeshComponent->SetNeverCreateCollisionMesh(!SessionPayload.HasFlag(EARSessionConfigFlags::GenerateCollisionForMeshData))
337   Вызывает MRMeshComponent->SetEnableNavMesh(SessionPayload.HasFlag(EARSessionConfigFlags::GenerateNavMeshForMeshData))
339   Если (!DefaultMeshMaterial)
341     Записывает в DefaultMeshMaterial значение SessionPayload.DefaultMeshMaterial
344   Если (DefaultMeshMaterial)
346     Вызывает MRMeshComponent->SetMaterial(0, DefaultMeshMaterial)
349   Если (!DefaultWireframeMeshMaterial)
351     Записывает в DefaultWireframeMeshMaterial значение SessionPayload.DefaultWireframeMeshMaterial
354   Если (DefaultWireframeMeshMaterial)
356     Вызывает MRMeshComponent->SetWireframeMaterial(DefaultWireframeMeshMaterial)
359   Вызывает MRMeshComponent->SetupAttachment(Owner->GetRootComponent())
360   Вызывает MRMeshComponent->RegisterComponent()
362   Возвращает MRMeshComponent
365 Возвращает nullptr
```

<a id="sym-1182792"></a>

## UpdatePlaneMesh

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 368 · function

```
void UpdatePlaneMesh(UMRMeshComponent * MeshComponent,const FTransform & WorldTransform,const FVector & Center,const FVector & Extent)
```

AST · строки 368–381

```
370 Вызывает check(MeshComponent)
372 Объявляет — TArray<FVector> Vertices;
373 Вызывает Vertices.Reset(4)
374 Вызывает Vertices.Add(Center + FVector(Extent.X, Extent.Y, 0.f))
375 Вызывает Vertices.Add(Center + FVector(Extent.X, -Extent.Y, 0.f))
376 Вызывает Vertices.Add(Center + FVector(-Extent.X, -Extent.Y, 0.f))
377 Вызывает Vertices.Add(Center + FVector(-Extent.X, Extent.Y, 0.f))
378 Объявляет — TArray<MRMESH_INDEX_TYPE> Indices = { 0, 1, 2, 2, 3, 0 };
380 Вызывает MeshComponent->UpdateMesh(WorldTransform.GetLocation(), WorldTransform.GetRotation(), WorldTransform.GetScale3D(), Vertices, Indices)
```

<a id="sym-1182793"></a>

## UARPlaneComponent::SetObjectClassificationDebugColors

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 383 · function

```
void UARPlaneComponent::SetObjectClassificationDebugColors(const TMap<EARObjectClassification,FLinearColor> & InColors)
```

Выполняет присваивание ClassificationColors из InColors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–386

```
385 Записывает в ClassificationColors значение InColors
```

<a id="sym-1182794"></a>

## UARPlaneComponent::GetObjectClassificationDebugColors

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 388 · function

```
const TMap<EARObjectClassification,FLinearColor> & UARPlaneComponent::GetObjectClassificationDebugColors()
```

Границы Ctags · строки 388–391

```
390 Возвращает ClassificationColors
```

<a id="sym-1182795"></a>

## UARPlaneComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 393 · function

```
void UARPlaneComponent::UpdateVisualization_Implementation()
```

AST · строки 393–443

```
395 Объявляет — const auto& SessionPayload = ReplicatedPayload.SessionPayload;
397 Объявляет — const bool bDebugModeEnabled = GetDebugMode() != 0;
399 Если (!MRMeshComponent)
401   Записывает в MRMeshComponent значение CreateMRMeshComponent(GetOwner(), SessionPayload, DefaultMeshMaterial, DefaultWireframeMeshMaterial, bDebugModeEnabled)
402   Вызывает OnMRMeshCreated.Broadcast(MRMeshComponent)
405 Если (MRMeshComponent)
407   Если (ReplicatedPayload.BoundaryVertices.Num())
409     Объявляет — auto Vertices = ReplicatedPayload.BoundaryVertices;
410     Объявляет — const auto NumPolygons = Vertices.Num();
411     Объявляет — TArray<MRMESH_INDEX_TYPE> Indices;
412     Вызывает Indices.Reset(3 * NumPolygons)
413     Цикл — for (auto Index = 0; Index < NumPolygons; ++Index)
415       Вызывает Indices.Add(0)
416       Вызывает Indices.Add((Index + 1) % NumPolygons)
417       Вызывает Indices.Add((Index + 2) % NumPolygons)
420     Вызывает MRMeshComponent->UpdateMesh(ReplicatedPayload.WorldTransform.GetLocation(), ReplicatedPayload.WorldTransform.GetRotation(), ReplicatedPayload.WorldTransform.GetScale3D(), Vertices, Indices)
422   Иначе
424     Вызывает UpdatePlaneMesh(MRMeshComponent, ReplicatedPayload.WorldTransform, ReplicatedPayload.Center, ReplicatedPayload.Extents)
427   Ветка препроцессора — #if AR_DEBUG_MODE
428     Вызывает ManageMeshComponentForDebugMode(bDebugModeEnabled, SessionPayload)
429     Если (bDebugModeEnabled && MRMeshComponent)
431       Если (GetDebugMode() == (int32)EPlaneComponentDebugMode::ShowNetworkRole)
433         Вызывает MRMeshComponent->SetWireframeColor(GetDebugColor())
435       Иначе
435         Если (GetDebugMode() == (int32)EPlaneComponentDebugMode::ShowClassification)
437           Объявляет — const auto ClassificationColor = ClassificationColors.Find(ReplicatedPayload.ObjectClassification);
438           Вызывает MRMeshComponent->SetWireframeColor(ClassificationColor ? *ClassificationColor : FLinearColor::White)
```

<a id="sym-1182796"></a>

## UARPlaneComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 445 · function

```
void UARPlaneComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 445–491

```
447 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
449 Ветка препроцессора — #if AR_DEBUG_MODE
450   Объявляет — const bool bDebugModeEnabled = GetDebugMode() != 0;
451   Если (bDebugModeEnabled)
453     Объявляет — FString DebugString;
454     Если (GetDebugMode() == (int32)EPlaneComponentDebugMode::ShowNetworkRole)
456       Записывает в DebugString значение MyTrackedGeometry ? TEXT("Local") : TEXT("Remote")
458     Иначе
458       Если (GetDebugMode() == (int32)EPlaneComponentDebugMode::ShowClassification)
460         Объявляет — static const TMap<EARObjectClassification, FString> ClassificationNames = { { EARObjectClassification::NotApplicable, TEXT("NotApplicable") }, { EARObjectClassification::Unknown, TEXT("Unknown") }, { EARObjectClassification::Wall, TEXT("Wall") }, { EARObjectClassification::Ceiling, TEXT("Ceiling") }, { EARObjectClassification::Floor, TEXT("Floor") }, { EARObjectClassification::Table, TEXT("Table") }, { EARObjectClassification::Seat, TEXT("Seat") }, { EARObjectClassification::Face, TEXT("Face") }, { EARObjectClassification::Image, TEXT("Image") }, { EARObjectClassification::World, TEXT("World") }, { EARObjectClassification::SceneObject, TEXT("SceneObject") }, { EARObjectClassification::HandMesh, TEXT("HandMesh") }, { EARObjectClassification::Door, TEXT("Door") }, { EARObjectClassification::Window, TEXT("Window") }, };
478         Объявляет — const auto ClassificationName = ClassificationNames.Find(ReplicatedPayload.ObjectClassification);
479         Записывает в DebugString значение ClassificationName ? *ClassificationName : TEXT("Unknown")
482     Объявляет — const auto AxisLength = 15.f;
483     Объявляет — const auto& WorldTransform = ReplicatedPayload.WorldTransform;
484     Объявляет — const auto CenterLocation = WorldTransform.TransformPosition(ReplicatedPayload.Center);
485     Вызывает UKismetSystemLibrary::DrawDebugCoordinateSystem(this, CenterLocation, WorldTransform.Rotator(), AxisLength)
487     Объявляет — const auto StringLocation = WorldTransform.TransformPosition(ReplicatedPayload.Center + FVector(0, 0, AxisLength + 1.f));
488     Вызывает UKismetSystemLibrary::DrawDebugString(this, StringLocation, DebugString, nullptr, FLinearColor::Yellow)
```

<a id="sym-1182797"></a>

## UARQRCodeComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 493 · function

```
void UARQRCodeComponent::UpdateVisualization_Implementation()
```

AST · строки 493–513

```
495 Объявляет — const auto& SessionPayload = ReplicatedPayload.SessionPayload;
497 Объявляет — const bool bDebugModeEnabled = GetDebugMode() != 0;
499 Если (!MRMeshComponent)
501   Записывает в MRMeshComponent значение CreateMRMeshComponent(GetOwner(), SessionPayload, DefaultMeshMaterial, DefaultWireframeMeshMaterial, bDebugModeEnabled)
502   Вызывает OnMRMeshCreated.Broadcast(MRMeshComponent)
505 Если (MRMeshComponent)
507   Вызывает UpdatePlaneMesh(MRMeshComponent, ReplicatedPayload.WorldTransform, FVector::ZeroVector, ReplicatedPayload.Extents)
509   Ветка препроцессора — #if AR_DEBUG_MODE
510     Вызывает ManageMeshComponentForDebugMode(bDebugModeEnabled, SessionPayload)
```

<a id="sym-1182798"></a>

## UARImageComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 515 · function

```
void UARImageComponent::UpdateVisualization_Implementation()
```

AST · строки 515–536

```
517 Объявляет — const auto& SessionPayload = ReplicatedPayload.SessionPayload;
519 Объявляет — const bool bDebugModeEnabled = GetDebugMode() != 0;
521 Если (!MRMeshComponent)
523   Записывает в MRMeshComponent значение CreateMRMeshComponent(GetOwner(), SessionPayload, DefaultMeshMaterial, DefaultWireframeMeshMaterial, bDebugModeEnabled)
524   Вызывает OnMRMeshCreated.Broadcast(MRMeshComponent)
527 Если (MRMeshComponent)
529   Объявляет — FVector Extent(ReplicatedPayload.EstimatedSize.X / 2.f, ReplicatedPayload.EstimatedSize.Y / 2.f, 0.f);
530   Вызывает UpdatePlaneMesh(MRMeshComponent, ReplicatedPayload.WorldTransform, FVector::ZeroVector, Extent)
532   Ветка препроцессора — #if AR_DEBUG_MODE
533     Вызывает ManageMeshComponentForDebugMode(bDebugModeEnabled, SessionPayload)
```

<a id="sym-1182799"></a>

## UARImageComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 538 · function

```
void UARImageComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 538–565

```
540 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
542 Ветка препроцессора — #if AR_DEBUG_MODE
543   Объявляет — const bool bDebugModeEnabled = GetDebugMode() != 0;
544   Если (bDebugModeEnabled)
546     Объявляет — FString DebugString;
548     Если (ReplicatedPayload.DetectedImage)
550       Записывает в DebugString значение FString::Printf(TEXT("%s (%s)"), *ReplicatedPayload.DetectedImage->GetName(), *ReplicatedPayload.DetectedImage->GetFriendlyName())
552     Иначе
554       Записывает в DebugString значение TEXT("Unknown")
557     Объявляет — const auto AxisLength = 15.f;
558     Объявляет — const auto& WorldTransform = ReplicatedPayload.WorldTransform;
559     Вызывает UKismetSystemLibrary::DrawDebugCoordinateSystem(this, WorldTransform.GetLocation(), WorldTransform.Rotator(), AxisLength)
561     Объявляет — const auto StringLocation = WorldTransform.TransformPosition(FVector(0, 0, AxisLength + 1.f));
562     Вызывает UKismetSystemLibrary::DrawDebugString(this, StringLocation, DebugString, nullptr, FLinearColor::Yellow)
```

<a id="sym-1182800"></a>

## UARMeshComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 567 · function

```
void UARMeshComponent::UpdateVisualization_Implementation()
```

AST · строки 567–577

```
569 Объявляет — const auto& SessionPayload = ReplicatedPayload.SessionPayload;
572 Если (!MRMeshComponent)
574   Записывает в MRMeshComponent значение CreateMRMeshComponent(GetOwner(), SessionPayload, DefaultMeshMaterial, DefaultWireframeMeshMaterial)
575   Вызывает OnMRMeshCreated.Broadcast(MRMeshComponent)
```

<a id="sym-1182801"></a>

## FAccumulatedNormal::CalculateVertexNormals

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 580 · function

```
void FAccumulatedNormal::CalculateVertexNormals(TArray<FAccumulatedNormal> & AccumulatedNormals,const TArray<VertexType> & Vertices,const TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FPackedNormal> & OutTangentData,FVector MeshCenter,float PositionScale)
```

AST · строки 580–637

```
582 Вызывает SCOPE_CYCLE_COUNTER(STAT_CalculateVertexNormals)
584 Объявляет — const auto NumVertices = Vertices.Num();
585 Вызывает AccumulatedNormals.Reset(NumVertices)
586 Вызывает AccumulatedNormals.SetNumZeroed(NumVertices)
588 Цикл — for (auto Index = 0; Index < Indices.Num(); Index += 3)
590   Объявляет — uint32 VertIndices[3] = { Indices[Index], Indices[Index + 1], Indices[Index + 2] };
596   Объявляет — const FVector Verts[3] = { (FVector)Vertices[VertIndices[0]] * PositionScale, (FVector)Vertices[VertIndices[1]] * PositionScale, (FVector)Vertices[VertIndices[2]] * PositionScale };
602   Объявляет — auto FaceNormal = (Verts[0] - Verts[1]) ^ (Verts[2] - Verts[0]);
603   Вызывает FaceNormal.Normalize()
606   Цикл — for (auto VertIndex = 0; VertIndex < 3; ++VertIndex)
608     Объявляет — auto& AccumulatedNormal = AccumulatedNormals[VertIndices[VertIndex]];
609     Записывает в AccumulatedNormal.Normal значение AccumulatedNormal.Normal + FaceNormal
610     Операция — ++AccumulatedNormal.NumFaces
614 Вызывает OutTangentData.SetNumUninitialized(NumVertices * 2)
615 Цикл — for (auto Index = 0; Index < NumVertices; ++Index)
618   Объявляет — auto& AccumulatedNormal = AccumulatedNormals[Index];
619   Если (ensure(AccumulatedNormal.NumFaces))
621     Обновляет AccumulatedNormal.Normal операцией /= с (float)AccumulatedNormal.NumFaces
622     Вызывает AccumulatedNormal.Normal.Normalize()
624   Иначе
626     Записывает в AccumulatedNormal.Normal значение FVector(0, 0, 1)
631   Объявляет — const auto Cross = (MeshCenter - (FVector)Vertices[Index]) ^ AccumulatedNormal.Normal;
632   Объявляет — auto Tangent = (AccumulatedNormal.Normal ^ Cross);
633   Вызывает Tangent.Normalize()
634   Записывает в OutTangentData[2 * Index + 0] значение FPackedNormal(Tangent)
635   Записывает в OutTangentData[2 * Index + 1] значение FPackedNormal(AccumulatedNormal.Normal)
```

<a id="sym-1182802"></a>

## FAccumulatedNormal::CalculateVertexNormals

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 639 · prototype

```
void FAccumulatedNormal::CalculateVertexNormals(TArray<FAccumulatedNormal> & AccumulatedNormals,const TArray<FVector3d> & Vertices,const TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FPackedNormal> & OutTangentData,FVector MeshCenter,float PositionScale)
```

Употребления имени в той же области · [строка 722](symbols-1183.md#sym-1182804)

Комментарий исходника

```
instantiate for FVector3d and FVector3f
```

<a id="sym-1182803"></a>

## FAccumulatedNormal::CalculateVertexNormals

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 640 · prototype

```
void FAccumulatedNormal::CalculateVertexNormals(TArray<FAccumulatedNormal> & AccumulatedNormals,const TArray<FVector3f> & Vertices,const TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FPackedNormal> & OutTangentData,FVector MeshCenter,float PositionScale)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 722](symbols-1183.md#sym-1182804)

<a id="sym-1182804"></a>

## UARFaceComponent::UpdateVisualization_Implementation

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 642 · function

```
void UARFaceComponent::UpdateVisualization_Implementation()
```

AST · строки 642–730

```
644 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateFaceComponent)
646 Объявляет — const auto& SessionPayload = ReplicatedPayload.SessionPayload;
648 Объявляет — const bool bShowFaceMesh = GetDebugMode() == (int32)EFaceComponentDebugMode::ShowFaceMesh;
650 Если (!MRMeshComponent)
652   Записывает в MRMeshComponent значение CreateMRMeshComponent(GetOwner(), SessionPayload, DefaultMeshMaterial, DefaultWireframeMeshMaterial, bShowFaceMesh)
653   Вызывает OnMRMeshCreated.Broadcast(MRMeshComponent)
656 Если (MRMeshComponent)
658   Вызывает ManageMeshComponentForDebugMode(bShowFaceMesh, SessionPayload)
659   Если (MRMeshComponent)
661     Если (auto FaceGeometry = Cast<UARFaceGeometry>(MyTrackedGeometry))
663       Объявляет — auto RenderTransform = FTransform::Identity;
664       Объявляет — auto FaceTransform = FaceGeometry->GetLocalToWorldTransform();
665       Выбор ветви — switch (TransformSetting)
667         Ветка EARFaceTransformMixing::ComponentOnly
669           Записывает в RenderTransform значение GetComponentTransform()
670           Выходит из ближайшего цикла или switch — break;
673         Ветка EARFaceTransformMixing::ComponentLocationTrackedRotation
675           Записывает в RenderTransform значение GetComponentTransform()
676           Объявляет — FQuat TrackedRot = FaceTransform.GetRotation();
677           Вызывает RenderTransform.SetRotation(TrackedRot)
678           Выходит из ближайшего цикла или switch — break;
681         Ветка EARFaceTransformMixing::ComponentWithTracked
683           Записывает в RenderTransform значение GetComponentTransform() * FaceTransform
684           Выходит из ближайшего цикла или switch — break;
686         Ветка EARFaceTransformMixing::TrackingOnly
688           Записывает в RenderTransform значение FaceTransform
689           Выходит из ближайшего цикла или switch — break;
693       Объявляет — auto bDefaultFaceOutOfScreen = true;
694       Ветка препроцессора — #if PLATFORM_IOS
696         Вызывает RenderTransform.MultiplyScale3D(FVector(100.f))
698         Записывает в bDefaultFaceOutOfScreen значение false
701       Если (bDefaultFaceOutOfScreen != bFaceOutOfScreen)
703         Записывает в RenderTransform значение FTransform(FRotator(0, 180, 0), FVector::ZeroVector) * RenderTransform
706       Объявляет — auto Vertices = FaceGeometry->GetVertexBuffer();
707       Если (const auto NumVertices = Vertices.Num())
709         Объявляет — const auto& UV = FaceGeometry->GetUVs();
710         Объявляет — const auto& IndexBuffer = FaceGeometry->GetIndexBuffer();
712         Объявляет — const auto NumIndices = IndexBuffer.Num();
713         Объявляет — TArray<MRMESH_INDEX_TYPE> Indices;
714         Вызывает Indices.AddUninitialized(NumIndices)
715         Цикл — for (auto Index = 0; Index < NumIndices; ++Index)
717           Записывает в Indices[Index] значение IndexBuffer[Index]
720         Если (bUpdateVertexNormal)
722           Вызывает FAccumulatedNormal::CalculateVertexNormals(AccumulatedNormals, Vertices, Indices, TangentData, FVector::ZeroVector, 100.f)
725         Вызывает MRMeshComponent->UpdateMesh(RenderTransform.GetLocation(), RenderTransform.GetRotation(), RenderTransform.GetScale3D(), Vertices, Indices, UV, bUpdateVertexNormal ? TangentData : TArray<FPackedNormal>(), {})
```

<a id="sym-1182805"></a>

## UARFaceComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 732 · function

```
void UARFaceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 732–743

```
734 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
736 Ветка препроцессора — #if AR_DEBUG_MODE
737   Если (GetDebugMode() == (int32)EFaceComponentDebugMode::ShowEyeVectors)
739     Вызывает UKismetSystemLibrary::DrawDebugLine(this, ReplicatedPayload.LookAtTarget, ReplicatedPayload.LeftEyePosition, GetDebugColor())
740     Вызывает UKismetSystemLibrary::DrawDebugLine(this, ReplicatedPayload.LookAtTarget, ReplicatedPayload.RightEyePosition, GetDebugColor())
```

<a id="sym-1182806"></a>

## UARPoseComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 745 · function

```
void UARPoseComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 745–758

```
747 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
749 Ветка препроцессора — #if AR_DEBUG_MODE
750   Если (GetDebugMode() == (int32)EPoseComponentDebugMode::ShowSkeleton)
752     Перебор — for (const auto& Joint : ReplicatedPayload.JointTransforms)
754       Вызывает UKismetSystemLibrary::DrawDebugPoint(this, ReplicatedPayload.WorldTransform.TransformPosition(Joint.GetLocation()), 2.f, GetDebugColor())
```

<a id="sym-1182807"></a>

## UARQRCodeComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 760 · function

```
void UARQRCodeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 760–772

```
762 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
764 Ветка препроцессора — #if AR_DEBUG_MODE
765   Если (GetDebugMode() == (int32)EQRCodeComponentDebugMode::ShowQRCode)
767     Объявляет — const auto& WorldTransform = ReplicatedPayload.WorldTransform;
768     Объявляет — const auto StringLocation = WorldTransform.TransformPosition(FVector(0, 0, 10.f));
769     Вызывает UKismetSystemLibrary::DrawDebugString(this, StringLocation, ReplicatedPayload.QRCode, nullptr, FLinearColor::Yellow)
```

<a id="sym-1182808"></a>

## UARGeoAnchorComponent::TickComponent

Source/Runtime/AugmentedReality/Private/ARComponent.cpp, строка 774 · function

```
void UARGeoAnchorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 774–802

```
776 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
778 Ветка препроцессора — #if AR_DEBUG_MODE
779   Если (GetDebugMode() == (int32)EGeoAnchorComponentDebugMode::ShowGeoData)
781     Объявляет — const auto& WorldTransform = ReplicatedPayload.WorldTransform;
782     Объявляет — const auto StringLocation = WorldTransform.TransformPosition(FVector(0, 0, 10.f));
784     Объявляет — static const TMap<EARAltitudeSource, FString> AltitudeSourceNames = { { EARAltitudeSource::Precise, TEXT("Precise") }, { EARAltitudeSource::Coarse, TEXT("Coarse") }, { EARAltitudeSource::UserDefined, TEXT("UserDefined") }, { EARAltitudeSource::Unknown, TEXT("Unknown") }, };
792     Объявляет — const auto DebugString = FString::Printf(TEXT("%s: Longitude (%f), Latitude (%f), AltitudeMeters (%f), AltitudeSource (%s)"), ReplicatedPayload.AnchorName.Len() ? *ReplicatedPayload.AnchorName : TEXT("Geo Anchor"), ReplicatedPayload.Longitude, ReplicatedPayload.Latitude, ReplicatedPayload.AltitudeMeters, *AltitudeSourceNames[ReplicatedPayload.AltitudeSource]);
796     Вызывает UKismetSystemLibrary::DrawDebugString(this, StringLocation, DebugString, nullptr, FLinearColor::Yellow)
798     Объявляет — const auto AxisLength = 15.f;
799     Вызывает UKismetSystemLibrary::DrawDebugCoordinateSystem(this, WorldTransform.GetLocation(), WorldTransform.Rotator(), AxisLength)
```

<a id="sym-1182809"></a>

## ARDebugHelpers::DrawDebugString

Source/Runtime/AugmentedReality/Private/ARDebugDrawHelpers.cpp, строка 15 · function

```
void ARDebugHelpers::DrawDebugString(const UWorld * InWorld,FVector const & TextLocation,const FString & Text,float Scale,FColor const & TextColor,float Duration,bool bDrawShadow)
```

AST · строки 15–37

```
17 Объявляет — bool bDrawnSuccessfully = false;
19 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
21   Вызывает check(InWorld)
22   Объявляет — AActor* BaseAct = InWorld->GetWorldSettings();
25   Цикл — for( FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
27     Объявляет — APlayerController* PlayerController = Iterator->Get();
28     Если (PlayerController && PlayerController->MyHUD && PlayerController->Player)
30       Вызывает PlayerController->MyHUD->AddDebugText(Text, BaseAct, Duration, TextLocation, TextLocation, TextColor, true, true, false, nullptr, Scale, bDrawShadow)
31       Записывает в bDrawnSuccessfully значение true
36 Вызывает ensureMsgf(bDrawnSuccessfully, TEXT("You must have am AHUD actor assigned for DrawDebugString to work."))
```

<a id="sym-1182810"></a>

## ARDebugHelpers::DrawDebugString

Source/Runtime/AugmentedReality/Private/ARDebugDrawHelpers.h, строка 13 · prototype

```
void ARDebugHelpers::DrawDebugString(const UWorld * InWorld,FVector const & TextLocation,const FString & Text,float Scale,FColor const & TextColor,float Duration,bool bDrawShadow)
```

[Разбор связанной реализации](symbols-1183.md#sym-1182809)

<a id="sym-1182811"></a>

## UARDependencyHandler::GetARDependencyHandler

Source/Runtime/AugmentedReality/Private/ARDependencyHandler.cpp, строка 9 · function

```
UARDependencyHandler * UARDependencyHandler::GetARDependencyHandler()
```

AST · строки 9–18

```
11 Объявляет — auto& ModularFeatures = IModularFeatures::Get();
12 Объявляет — const auto FeatureName = GetModularFeatureName();
13 Если (ModularFeatures.GetModularFeatureImplementationCount(FeatureName))
15   Возвращает static_cast<UARDependencyHandler*>(ModularFeatures.GetModularFeatureImplementation(FeatureName, 0))
17 Возвращает nullptr
```

<a id="sym-1182812"></a>

## UARGeoTrackingSupport::GetGeoTrackingSupport

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 10 · function

```
UARGeoTrackingSupport * UARGeoTrackingSupport::GetGeoTrackingSupport()
```

AST · строки 10–19

```
12 Объявляет — auto& ModularFeatures = IModularFeatures::Get();
13 Объявляет — const auto FeatureName = GetModularFeatureName();
14 Если (ModularFeatures.GetModularFeatureImplementationCount(FeatureName))
16   Возвращает static_cast<UARGeoTrackingSupport*>(ModularFeatures.GetModularFeatureImplementation(FeatureName, 0))
18 Возвращает nullptr
```

<a id="sym-1182813"></a>

## UARGeoTrackingSupport::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 21 · function

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::CheckGeoTrackingAvailability(FString & OutError)
```

AST · строки 21–25

```
23 Записывает в OutError значение TEXT("Not implemented")
24 Возвращает nullptr
```

<a id="sym-1182814"></a>

## UARGeoTrackingSupport::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 27 · function

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::CheckGeoTrackingAvailability(float Longitude,float Latitude,FString & OutError)
```

AST · строки 27–31

```
29 Записывает в OutError значение TEXT("Not implemented")
30 Возвращает nullptr
```

<a id="sym-1182815"></a>

## UARGeoTrackingSupport::GetGeoLocationAtWorldPosition

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 33 · function

```
TSharedPtr<FGetGeoLocationAsyncTask,ESPMode::ThreadSafe> UARGeoTrackingSupport::GetGeoLocationAtWorldPosition(const FVector & WorldPosition,FString & OutError)
```

AST · строки 33–37

```
35 Записывает в OutError значение TEXT("Not implemented")
36 Возвращает nullptr
```

<a id="sym-1182816"></a>

## FCheckGeoTrackingAvailabilityAsyncTask::FinishWithAvailability

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 39 · function

```
void FCheckGeoTrackingAvailabilityAsyncTask::FinishWithAvailability(bool bInIsAvailable)
```

AST · строки 39–44

```
41 Записывает в bIsAvailable значение bInIsAvailable
42 Записывает в bIsDone значение true
43 Записывает в bHadError значение false
```

<a id="sym-1182817"></a>

## FCheckGeoTrackingAvailabilityAsyncTask::FinishWithError

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 46 · function

```
void FCheckGeoTrackingAvailabilityAsyncTask::FinishWithError(const FString & InError)
```

AST · строки 46–52

```
48 Записывает в bIsAvailable значение false
49 Записывает в bIsDone значение true
50 Записывает в bHadError значение true
51 Записывает в Error значение InError
```

<a id="sym-1182818"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailability

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 54 · function

```
UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy * UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailability(UObject * WorldContextObject)
```

AST · строки 54–59

```
56 Объявляет — auto Task = NewObject<UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy>();
57 Вызывает Task->RegisterWithGameInstance(WorldContextObject)
58 Возвращает Task
```

<a id="sym-1182819"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailabilityAtLocation

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 61 · function

```
UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy * UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::CheckGeoTrackingAvailabilityAtLocation(UObject * WorldContextObject,float Longitude,float Latitude)
```

AST · строки 61–68

```
63 Объявляет — auto Task = NewObject<UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy>();
64 Вызывает Task->RegisterWithGameInstance(WorldContextObject)
65 Записывает в Task->Longitude значение Longitude
66 Записывает в Task->Latitude значение Latitude
67 Возвращает Task
```

<a id="sym-1182820"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 70 · function

```
void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::Activate()
```

AST · строки 70–88

```
72 Если (auto GeoTrackingSupport = UARGeoTrackingSupport::GetGeoTrackingSupport())
74   Если (Longitude.IsSet() && Latitude.IsSet())
76     Записывает в MyTask значение GeoTrackingSupport->CheckGeoTrackingAvailability(*Longitude, *Latitude, Error)
78   Иначе
80     Записывает в MyTask значение GeoTrackingSupport->CheckGeoTrackingAvailability(Error)
83   Если (MyTask)
85     Записывает в AsyncTask значение MyTask
```

<a id="sym-1182821"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 90 · function

```
void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportSuccess()
```

AST · строки 90–94

```
92 Вызывает check(MyTask)
93 Вызывает OnSuccess.Broadcast(MyTask->IsAvailable(), {})
```

<a id="sym-1182822"></a>

## UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 96 · function

```
void UCheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy::ReportFailure()
```

AST · строки 96–106

```
98 Если (MyTask)
100   Вызывает OnFailed.Broadcast(false, MyTask->GetErrorString())
102 Иначе
104   Вызывает OnFailed.Broadcast(false, Error)
```

<a id="sym-1182823"></a>

## FGetGeoLocationAsyncTask::FinishWithGeoLocation

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 108 · function

```
void FGetGeoLocationAsyncTask::FinishWithGeoLocation(float InLongitude,float InLatitude,float InAltitude)
```

AST · строки 108–115

```
110 Записывает в Longitude значение InLongitude
111 Записывает в Latitude значение InLatitude
112 Записывает в Altitude значение InAltitude
113 Записывает в bIsDone значение true
114 Записывает в bHadError значение false
```

<a id="sym-1182824"></a>

## FGetGeoLocationAsyncTask::FinishWithError

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 117 · function

```
void FGetGeoLocationAsyncTask::FinishWithError(const FString & InError)
```

AST · строки 117–122

```
119 Записывает в bIsDone значение true
120 Записывает в bHadError значение true
121 Записывает в Error значение InError
```

<a id="sym-1182825"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::GetGeoLocationAtWorldPosition

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 124 · function

```
UGetGeoLocationAsyncTaskBlueprintProxy * UGetGeoLocationAsyncTaskBlueprintProxy::GetGeoLocationAtWorldPosition(UObject * WorldContextObject,const FVector & WorldPosition)
```

AST · строки 124–130

```
126 Объявляет — auto Task = NewObject<UGetGeoLocationAsyncTaskBlueprintProxy>();
127 Вызывает Task->RegisterWithGameInstance(WorldContextObject)
128 Записывает в Task->WorldPosition значение WorldPosition
129 Возвращает Task
```

<a id="sym-1182826"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::Activate

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 132 · function

```
void UGetGeoLocationAsyncTaskBlueprintProxy::Activate()
```

AST · строки 132–142

```
134 Если (auto GeoTrackingSupport = UARGeoTrackingSupport::GetGeoTrackingSupport())
136   Записывает в MyTask значение GeoTrackingSupport->GetGeoLocationAtWorldPosition(WorldPosition, Error)
137   Если (MyTask)
139     Записывает в AsyncTask значение MyTask
```

<a id="sym-1182827"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::ReportSuccess

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 144 · function

```
void UGetGeoLocationAsyncTaskBlueprintProxy::ReportSuccess()
```

AST · строки 144–148

```
146 Вызывает check(MyTask)
147 Вызывает OnSuccess.Broadcast(MyTask->GetLongitude(), MyTask->GetLatitude(), MyTask->GetAltitude(), {})
```

<a id="sym-1182828"></a>

## UGetGeoLocationAsyncTaskBlueprintProxy::ReportFailure

Source/Runtime/AugmentedReality/Private/ARGeoTrackingSupport.cpp, строка 150 · function

```
void UGetGeoLocationAsyncTaskBlueprintProxy::ReportFailure()
```

AST · строки 150–160

```
152 Если (MyTask)
154   Вызывает OnFailed.Broadcast(0, 0, 0, MyTask->GetErrorString())
156 Иначе
158   Вызывает OnFailed.Broadcast(0, 0, 0, Error)
```

<a id="sym-1182829"></a>

## UARLifeCycleComponent::OnComponentCreated

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 17 · function

```
void UARLifeCycleComponent::OnComponentCreated()
```

AST · строки 17–38

```
19 Вызывает Super::OnComponentCreated()
21 Если (!SpawnDelegateHandle.IsValid())
23   Объявляет — APlayerController* PC = Cast<APlayerController>(GetOwner());
24   Если (PC)
26     Если (PC->IsLocalController())
29       Записывает в SpawnDelegateHandle значение RequestSpawnARActorDelegate.AddUObject(this, &UARLifeCycleComponent::CallInstanceRequestSpawnARActorDelegate)
30       Записывает в DestroyDelegateHandle значение RequestDestroyARActorDelegate.AddUObject(this, &UARLifeCycleComponent::CallInstanceRequestDestroyARActorDelegate)
33   Иначе
35     Вызывает UE_LOGF(LogAR, Error, "UARLifeCycleComponent should be attached to a player controller")
```

<a id="sym-1182830"></a>

## UARLifeCycleComponent::DestroyComponent

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 40 · function

```
void UARLifeCycleComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 40–46

```
42 Вызывает Super::DestroyComponent(bPromoteChildren)
44 Вызывает RequestSpawnARActorDelegate.Remove(SpawnDelegateHandle)
45 Вызывает RequestDestroyARActorDelegate.Remove(DestroyDelegateHandle)
```

<a id="sym-1182831"></a>

## UARLifeCycleComponent::OnUnregister

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 48 · function

```
void UARLifeCycleComponent::OnUnregister()
```

AST · строки 48–74

```
50 Если (auto MyOwner = GetOwner())
52   Если (MyOwner->HasAuthority())
55     Объявляет — TArray<AARActor*> ActorsToDestroy;
56     Цикл — for (TActorIterator<AARActor> ActorItr(GetWorld()); ActorItr; ++ActorItr)
58       Объявляет — AARActor* ARActor = *ActorItr;
59       Если (ARActor->GetOwner() == MyOwner)
61         Вызывает ActorsToDestroy.Add(ARActor)
65     Перебор — for (auto ARActor : ActorsToDestroy)
67       Вызывает UE_LOGF(LogAR, Log, "Destroying AR actor on the server as part of cleanup: [%ls]", *ARActor->GetName())
68       Вызывает ARActor->Destroy()
73 Вызывает Super::OnUnregister()
```

<a id="sym-1182832"></a>

## UARLifeCycleComponent::CallInstanceRequestSpawnARActorDelegate

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 76 · function

```
void UARLifeCycleComponent::CallInstanceRequestSpawnARActorDelegate(UClass * Class,FGuid NativeID)
```

Передаёт управление ServerSpawnARActor с аргументами Class, NativeID. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает ServerSpawnARActor(Class, NativeID)
```

<a id="sym-1182833"></a>

## UARLifeCycleComponent::CallInstanceRequestDestroyARActorDelegate

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 81 · function

```
void UARLifeCycleComponent::CallInstanceRequestDestroyARActorDelegate(AARActor * Actor)
```

Передаёт управление ServerDestroyARActor с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ServerDestroyARActor(Actor)
```

<a id="sym-1182834"></a>

## UARLifeCycleComponent::ServerSpawnARActor_Validate

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 86 · function

```
bool UARLifeCycleComponent::ServerSpawnARActor_Validate(UClass * ComponentClass,FGuid NativeID)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-1182835"></a>

## UARLifeCycleComponent::ServerSpawnARActor_Implementation

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 91 · function

```
void UARLifeCycleComponent::ServerSpawnARActor_Implementation(UClass * ComponentClass,FGuid NativeID)
```

AST · строки 91–106

```
93 Если (ComponentClass)
95   Объявляет — const auto SpawnTransform = FTransform::Identity;
96   Если (auto ARActor = Cast<AARActor>(GetWorld()->SpawnActor(AARActor::StaticClass(), &SpawnTransform)))
98     Вызывает ARActor->SetOwner(GetOwner())
99     Вызывает ARActor->AddARComponent(ComponentClass, NativeID)
100     Вызывает UE_LOGF(LogAR, Log, "Spawned AR actor on the server: [%ls] with component class [%ls] and GUID [%ls]", *ARActor->GetName(), *ComponentClass->GetName(), *NativeID.ToString())
103     Вызывает OnARActorSpawnedDelegate.Broadcast(ComponentClass, NativeID, ARActor)
```

<a id="sym-1182836"></a>

## UARLifeCycleComponent::ServerDestroyARActor_Validate

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 108 · function

```
bool UARLifeCycleComponent::ServerDestroyARActor_Validate(AARActor * Actor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-1182837"></a>

## UARLifeCycleComponent::ServerDestroyARActor_Implementation

Source/Runtime/AugmentedReality/Private/ARLifeCycleComponent.cpp, строка 113 · function

```
void UARLifeCycleComponent::ServerDestroyARActor_Implementation(AARActor * Actor)
```

AST · строки 113–121

```
115 Если (Actor)
117   Вызывает UE_LOGF(LogAR, Log, "Destroying AR actor on the server: [%ls]", *Actor->GetName())
118   Вызывает OnARActorToBeDestroyedDelegate.Broadcast(Actor)
119   Вызывает Actor->Destroy()
```

<a id="sym-1182838"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 10 · function

```
void UARBasicLightEstimate::SetLightEstimate(float InAmbientIntensityLumens,float InColorTemperatureKelvin)
```

AST · строки 10–15

```
12 Записывает в AmbientIntensityLumens значение InAmbientIntensityLumens
13 Записывает в AmbientColorTemperatureKelvin значение InColorTemperatureKelvin
14 Записывает в AmbientColor значение FLinearColor::MakeFromColorTemperature(GetAmbientColorTemperatureKelvin())
```

<a id="sym-1182839"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 17 · function

```
void UARBasicLightEstimate::SetLightEstimate(FVector InRGBScaleFactor,float InPixelIntensity)
```

AST · строки 17–24

```
20 Записывает в AmbientIntensityLumens значение InPixelIntensity / 0.18f * 1000
21 Записывает в AmbientColor значение FLinearColor(InRGBScaleFactor)
```

<a id="sym-1182840"></a>

## UARBasicLightEstimate::SetLightEstimate

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 26 · function

```
void UARBasicLightEstimate::SetLightEstimate(float InColorTemperatureKelvin,FLinearColor InAmbientColor)
```

AST · строки 26–30

```
28 Записывает в AmbientColorTemperatureKelvin значение InColorTemperatureKelvin
29 Записывает в AmbientColor значение InAmbientColor
```

<a id="sym-1182841"></a>

## UARBasicLightEstimate::GetAmbientIntensityLumens

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 32 · function

```
float UARBasicLightEstimate::GetAmbientIntensityLumens() const
```

AST · строки 32–35

```
34 Возвращает AmbientIntensityLumens
```

<a id="sym-1182842"></a>

## UARBasicLightEstimate::GetAmbientColorTemperatureKelvin

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 37 · function

```
float UARBasicLightEstimate::GetAmbientColorTemperatureKelvin() const
```

AST · строки 37–40

```
39 Возвращает AmbientColorTemperatureKelvin
```

<a id="sym-1182843"></a>

## UARBasicLightEstimate::GetAmbientColor

Source/Runtime/AugmentedReality/Private/ARLightEstimate.cpp, строка 42 · function

```
FLinearColor UARBasicLightEstimate::GetAmbientColor() const
```

AST · строки 42–45

```
44 Возвращает AmbientColor
```

<a id="sym-1182844"></a>

## AAROriginActor::AAROriginActor

Source/Runtime/AugmentedReality/Private/AROriginActor.cpp, строка 9 · function

```
AAROriginActor::AAROriginActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в PrimaryActorTick.bCanEverTick значение false
13 Записывает в bAllowTickBeforeBeginPlay значение false
14 Записывает в bReplicates значение false
15 Вызывает SetReplicatingMovement(false)
16 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1182845"></a>

## AAROriginActor::GetOriginActor

Source/Runtime/AugmentedReality/Private/AROriginActor.cpp, строка 19 · function

```
AAROriginActor * AAROriginActor::GetOriginActor()
```

AST · строки 19–50

```
22 Объявляет — UWorld* GameWorld = nullptr;
23 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
25   Если (Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE)
27     Записывает в GameWorld значение Context.World()
31 Если (GameWorld != nullptr)
33   Объявляет — AAROriginActor* FoundActor = nullptr;
34   Цикл — for (TActorIterator<AAROriginActor> Iter(GameWorld); Iter; ++Iter)
36     Если (IsValid(*Iter))
38       Записывает в FoundActor значение *Iter
39       Выходит из ближайшего цикла или switch — break;
42   Если (FoundActor == nullptr)
45     Записывает в FoundActor значение GameWorld->SpawnActor<AAROriginActor>(AAROriginActor::StaticClass(), FVector::ZeroVector, FRotator::ZeroRotator)
47   Возвращает FoundActor
49 Возвращает nullptr
```

<a id="sym-1182846"></a>

## UARPin::InitARPin

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 21 · function

```
void UARPin::InitARPin(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystemOwner,USceneComponent * InComponentToPin,const FTransform & InLocalToTrackingTransform,UARTrackedGeometry * InTrackedGeometry,const FName InDebugName)
```

AST · строки 21–40

```
23 Записывает в ARSystem значение InTrackingSystemOwner
24 Записывает в LocalToTrackingTransform значение InLocalToTrackingTransform
25 Записывает в LocalToAlignedTrackingTransform значение LocalToTrackingTransform * InTrackingSystemOwner->GetAlignmentTransform()
26 Записывает в TrackingState значение EARTrackingState::Tracking
27 Записывает в TrackedGeometry значение InTrackedGeometry
28 Записывает в PinnedComponent значение InComponentToPin
31 Если (PinnedComponent)
33   Объявляет — const FTransform NewLocalToWorldTransform = GetLocalToWorldTransform();
34   Вызывает PinnedComponent->SetWorldTransform(NewLocalToWorldTransform)
37 Записывает в DebugName значение (InDebugName != NAME_None) ? InDebugName : FName(*FString::Printf(TEXT("PIN %02d"), DebugPinId++))
```

<a id="sym-1182847"></a>

## UARPin::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 42 · function

```
FTransform UARPin::GetLocalToTrackingTransform() const
```

AST · строки 42–45

```
44 Возвращает LocalToAlignedTrackingTransform
```

<a id="sym-1182848"></a>

## UARPin::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 47 · function

```
FTransform UARPin::GetLocalToWorldTransform() const
```

AST · строки 47–50

```
49 Возвращает GetLocalToTrackingTransform() * GetARSystem()->GetXRTrackingSystem()->GetTrackingToWorldTransform()
```

<a id="sym-1182849"></a>

## UARPin::GetTrackingState

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 52 · function

```
EARTrackingState UARPin::GetTrackingState() const
```

AST · строки 52–55

```
54 Возвращает TrackingState
```

<a id="sym-1182850"></a>

## UARPin::GetTrackedGeometry

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 57 · function

```
UARTrackedGeometry * UARPin::GetTrackedGeometry() const
```

AST · строки 57–60

```
59 Возвращает TrackedGeometry
```

<a id="sym-1182851"></a>

## UARPin::GetPinnedComponent

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 62 · function

```
USceneComponent * UARPin::GetPinnedComponent() const
```

AST · строки 62–65

```
64 Возвращает PinnedComponent
```

<a id="sym-1182852"></a>

## UARPin::GetLocalToTrackingTransform_NoAlignment

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 68 · function

```
FTransform UARPin::GetLocalToTrackingTransform_NoAlignment() const
```

AST · строки 68–71

```
70 Возвращает LocalToTrackingTransform
```

<a id="sym-1182853"></a>

## UARPin::OnTrackingStateChanged

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 74 · function

```
void UARPin::OnTrackingStateChanged(EARTrackingState NewTrackingState)
```

AST · строки 74–84

```
76 Если (NewTrackingState == EARTrackingState::StoppedTracking)
78   Записывает в TrackedGeometry значение nullptr
79   Записывает в DebugName значение FName( *FString::Printf(TEXT("%s [ORPHAN]"), *DebugName.ToString()) )
82 Записывает в TrackingState значение NewTrackingState
83 Вызывает OnARTrackingStateChanged.Broadcast(NewTrackingState)
```

<a id="sym-1182854"></a>

## UARPin::OnTransformUpdated

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 87 · function

```
void UARPin::OnTransformUpdated(const FTransform & NewLocalToTrackingTransform)
```

AST · строки 87–103

```
89 Объявляет — FTransform LocalToNewLocal = LocalToTrackingTransform.GetRelativeTransform(NewLocalToTrackingTransform);
91 Записывает в LocalToTrackingTransform значение NewLocalToTrackingTransform
92 Записывает в LocalToAlignedTrackingTransform значение LocalToTrackingTransform * GetARSystem()->GetAlignmentTransform()
95 Если (PinnedComponent)
97   Объявляет — const FTransform NewLocalToWorldTransform = GetLocalToWorldTransform();
98   Вызывает PinnedComponent->SetWorldTransform(NewLocalToWorldTransform)
102 Вызывает OnARTransformUpdated.Broadcast(LocalToNewLocal)
```

<a id="sym-1182855"></a>

## UARPin::UpdateAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 105 · function

```
void UARPin::UpdateAlignmentTransform(const FTransform & NewAlignmentTransform)
```

AST · строки 105–123

```
107 Объявляет — const FTransform OldLocalToAlignedTracking = LocalToAlignedTrackingTransform;
109 Записывает в LocalToAlignedTrackingTransform значение LocalToTrackingTransform * NewAlignmentTransform
114 Если (PinnedComponent)
116   Объявляет — const FTransform NewLocalToWorldTransform = GetLocalToWorldTransform();
117   Вызывает PinnedComponent->SetWorldTransform(NewLocalToWorldTransform)
120 Объявляет — FTransform DeltaTransform = OldLocalToAlignedTracking.GetRelativeTransform(LocalToAlignedTrackingTransform);
122 Вызывает OnARTransformUpdated.Broadcast( DeltaTransform )
```

<a id="sym-1182856"></a>

## UARPin::DebugDraw

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 125 · function

```
void UARPin::DebugDraw(UWorld * World,const FLinearColor & Color,float Scale,float PersistForSeconds) const
```

AST · строки 125–134

```
127 Объявляет — const FTransform LocalToWorldTransform = GetLocalToWorldTransform();
128 Объявляет — const FVector Location_WorldSpace = LocalToWorldTransform.GetLocation();
129 Вызывает DrawDebugCrosshairs( World, Location_WorldSpace, FRotator(LocalToWorldTransform.GetRotation()), Scale, Color.ToFColor(false), (PersistForSeconds > 0.0f), PersistForSeconds )
131 Объявляет — const FName MyDebugName = GetDebugName();
132 Объявляет — const FString CurAnchorDebugName = MyDebugName.ToString();
133 Вызывает ARDebugHelpers::DrawDebugString( World, Location_WorldSpace, CurAnchorDebugName, 0.25f*Scale, Color.ToFColor(false), PersistForSeconds, true)
```

<a id="sym-1182857"></a>

## UARPin::GetDebugName

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 136 · function

```
FName UARPin::GetDebugName() const
```

AST · строки 136–139

```
138 Возвращает DebugName
```

<a id="sym-1182858"></a>

## UARPin::SetOnARTrackingStateChanged

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 141 · function

```
void UARPin::SetOnARTrackingStateChanged(const FOnARTrackingStateChanged & InHandler)
```

Выполняет присваивание OnARTrackingStateChanged из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в OnARTrackingStateChanged значение InHandler
```

<a id="sym-1182859"></a>

## UARPin::SetOnARTransformUpdated

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 146 · function

```
void UARPin::SetOnARTransformUpdated(const FOnARTransformUpdated & InHandler)
```

Выполняет присваивание OnARTransformUpdated из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в OnARTransformUpdated значение InHandler
```

<a id="sym-1182860"></a>

## UARPin::GetARSystem

Source/Runtime/AugmentedReality/Private/ARPin.cpp, строка 151 · function

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> UARPin::GetARSystem() const
```

AST · строки 151–155

```
153 Объявляет — auto MyARSystem = ARSystem.Pin();
154 Возвращает MyARSystem
```

<a id="sym-1182861"></a>

## UARSessionConfig::UARSessionConfig

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 16 · function

```
UARSessionConfig::UARSessionConfig()
```

AST · строки 16–44

```
17 Инициализирует — : bTrackSceneObjects(true) , WorldAlignment(EARWorldAlignment::Gravity) , SessionType(EARSessionType::World) , PlaneDetectionMode_DEPRECATED(EARPlaneDetectionMode::HorizontalPlaneDetection) , bHorizontalPlaneDetection(true) , bVerticalPlaneDetection(true) , bEnableAutoFocus(true) , LightEstimationMode(EARLightEstimationMode::AmbientLightEstimate) , FrameSyncMode(EARFrameSyncMode::SyncTickWithCameraImage) , bEnableAutomaticCameraOverlay(true) , bEnableAutomaticCameraTracking(true) , bResetCameraTracking(true) , bResetTrackedObjects(true) , MaxNumSimultaneousImagesTracked(1) , PlaneComponentClass(UARPlaneComponent::StaticClass()) , PointComponentClass(UARPointComponent::StaticClass()) , FaceComponentClass(UARFaceComponent::StaticClass()) , ImageComponentClass(UARImageComponent::StaticClass()) , QRCodeComponentClass(UARTrackedQRCode::StaticClass()) , PoseComponentClass(UARPoseComponent::StaticClass()) , EnvironmentProbeComponentClass(UAREnvironmentProbeComponent::StaticClass()) , ObjectComponentClass(UARObjectComponent::StaticClass()) , MeshComponentClass(UARMeshComponent::StaticClass()) , GeoAnchorComponentClass(UARGeoAnchorComponent::StaticClass())
42 Записывает в DefaultMeshMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
43 Записывает в DefaultWireframeMeshMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1182862"></a>

## UARSessionConfig::GetWorldAlignment

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 46 · function

```
EARWorldAlignment UARSessionConfig::GetWorldAlignment() const
```

AST · строки 46–49

```
48 Возвращает WorldAlignment
```

<a id="sym-1182863"></a>

## UARSessionConfig::GetSessionType

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 51 · function

```
EARSessionType UARSessionConfig::GetSessionType() const
```

AST · строки 51–54

```
53 Возвращает SessionType
```

<a id="sym-1182864"></a>

## UARSessionConfig::GetPlaneDetectionMode

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 56 · function

```
EARPlaneDetectionMode UARSessionConfig::GetPlaneDetectionMode() const
```

AST · строки 56–61

```
58 Возвращает static_cast<EARPlaneDetectionMode>( (bHorizontalPlaneDetection ? static_cast<int32>(EARPlaneDetectionMode::HorizontalPlaneDetection) : 0) | (bVerticalPlaneDetection ? static_cast<int32>(EARPlaneDetectionMode::VerticalPlaneDetection) : 0))
```

<a id="sym-1182865"></a>

## UARSessionConfig::GetLightEstimationMode

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 63 · function

```
EARLightEstimationMode UARSessionConfig::GetLightEstimationMode() const
```

AST · строки 63–66

```
65 Возвращает LightEstimationMode
```

<a id="sym-1182866"></a>

## UARSessionConfig::GetFrameSyncMode

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 68 · function

```
EARFrameSyncMode UARSessionConfig::GetFrameSyncMode() const
```

AST · строки 68–71

```
70 Возвращает FrameSyncMode
```

<a id="sym-1182867"></a>

## UARSessionConfig::ShouldRenderCameraOverlay

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 73 · function

```
bool UARSessionConfig::ShouldRenderCameraOverlay() const
```

AST · строки 73–76

```
75 Возвращает bEnableAutomaticCameraOverlay
```

<a id="sym-1182868"></a>

## UARSessionConfig::ShouldEnableCameraTracking

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 78 · function

```
bool UARSessionConfig::ShouldEnableCameraTracking() const
```

AST · строки 78–81

```
80 Возвращает bEnableAutomaticCameraTracking
```

<a id="sym-1182869"></a>

## UARSessionConfig::ShouldEnableAutoFocus

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 83 · function

```
bool UARSessionConfig::ShouldEnableAutoFocus() const
```

AST · строки 83–86

```
85 Возвращает bEnableAutoFocus
```

<a id="sym-1182870"></a>

## UARSessionConfig::SetEnableAutoFocus

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 88 · function

```
void UARSessionConfig::SetEnableAutoFocus(bool bNewValue)
```

Выполняет присваивание bEnableAutoFocus из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bEnableAutoFocus значение bNewValue
```

<a id="sym-1182871"></a>

## UARSessionConfig::ShouldResetCameraTracking

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 93 · function

```
bool UARSessionConfig::ShouldResetCameraTracking() const
```

AST · строки 93–96

```
95 Возвращает bResetCameraTracking
```

<a id="sym-1182872"></a>

## UARSessionConfig::SetResetCameraTracking

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 98 · function

```
void UARSessionConfig::SetResetCameraTracking(bool bNewValue)
```

Выполняет присваивание bResetCameraTracking из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в bResetCameraTracking значение bNewValue
```

<a id="sym-1182873"></a>

## UARSessionConfig::ShouldResetTrackedObjects

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 103 · function

```
bool UARSessionConfig::ShouldResetTrackedObjects() const
```

AST · строки 103–106

```
105 Возвращает bResetTrackedObjects
```

<a id="sym-1182874"></a>

## UARSessionConfig::SetResetTrackedObjects

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 108 · function

```
void UARSessionConfig::SetResetTrackedObjects(bool bNewValue)
```

Выполняет присваивание bResetTrackedObjects из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bResetTrackedObjects значение bNewValue
```

<a id="sym-1182875"></a>

## UARSessionConfig::GetCandidateImageList

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 113 · function

```
const TArray<UARCandidateImage * > & UARSessionConfig::GetCandidateImageList() const
```

Границы Ctags · строки 113–116

```
115 Возвращает CandidateImages
```

<a id="sym-1182876"></a>

## UARSessionConfig::AddCandidateImage

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 118 · function

```
void UARSessionConfig::AddCandidateImage(UARCandidateImage * NewCandidateImage)
```

Передаёт управление CandidateImages.Add с аргументами NewCandidateImage. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает CandidateImages.Add(NewCandidateImage)
```

<a id="sym-1182877"></a>

## UARSessionConfig::RemoveCandidateImage

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 123 · function

```
void UARSessionConfig::RemoveCandidateImage(UARCandidateImage * CandidateImage)
```

AST · строки 123–126

```
125 Объявляет — int ImagesRemoved = CandidateImages.Remove(CandidateImage);
```

<a id="sym-1182878"></a>

## UARSessionConfig::RemoveCandidateImageAtIndex

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 128 · function

```
void UARSessionConfig::RemoveCandidateImageAtIndex(int Index)
```

AST · строки 128–138

```
130 Если (Index < 0 || Index >= CandidateImages.Num())
132   Вызывает UE_LOGF(LogBlueprint, Warning, "RemoveCandidateImageAtIndex failed because the index is invalid.  No image removed.")
134 Иначе
136   Вызывает CandidateImages.RemoveAt(Index)
```

<a id="sym-1182879"></a>

## UARSessionConfig::ClearCandidateImages

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 140 · function

```
void UARSessionConfig::ClearCandidateImages()
```

Передаёт управление CandidateImages.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает CandidateImages.Empty()
```

<a id="sym-1182880"></a>

## UARSessionConfig::GetMaxNumSimultaneousImagesTracked

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 145 · function

```
int32 UARSessionConfig::GetMaxNumSimultaneousImagesTracked() const
```

AST · строки 145–148

```
147 Возвращает MaxNumSimultaneousImagesTracked
```

<a id="sym-1182881"></a>

## UARSessionConfig::GetEnvironmentCaptureProbeType

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 150 · function

```
EAREnvironmentCaptureProbeType UARSessionConfig::GetEnvironmentCaptureProbeType() const
```

AST · строки 150–153

```
152 Возвращает EnvironmentCaptureProbeType
```

<a id="sym-1182882"></a>

## UARSessionConfig::GetWorldMapData

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 155 · function

```
const TArray<uint8> & UARSessionConfig::GetWorldMapData() const
```

Границы Ctags · строки 155–158

```
157 Возвращает WorldMapData
```

<a id="sym-1182883"></a>

## UARSessionConfig::SetWorldMapData

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 160 · function

```
void UARSessionConfig::SetWorldMapData(TArray<uint8> InWorldMapData)
```

AST · строки 160–163

```
162 Записывает в WorldMapData значение MoveTemp(InWorldMapData)
```

<a id="sym-1182884"></a>

## UARSessionConfig::GetCandidateObjectList

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 165 · function

```
const TArray<UARCandidateObject * > & UARSessionConfig::GetCandidateObjectList() const
```

Границы Ctags · строки 165–168

```
167 Возвращает CandidateObjects
```

<a id="sym-1182885"></a>

## UARSessionConfig::SetCandidateObjectList

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 170 · function

```
void UARSessionConfig::SetCandidateObjectList(const TArray<UARCandidateObject * > & InCandidateObjects)
```

Выполняет присваивание CandidateObjects из InCandidateObjects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в CandidateObjects значение InCandidateObjects
```

<a id="sym-1182886"></a>

## UARSessionConfig::AddCandidateObject

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 175 · function

```
void UARSessionConfig::AddCandidateObject(UARCandidateObject * CandidateObject)
```

AST · строки 175–181

```
177 Если (CandidateObject != nullptr)
179   Вызывает CandidateObjects.Add(CandidateObject)
```

<a id="sym-1182887"></a>

## UARSessionConfig::GetSerializedARCandidateImageDatabase

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 183 · function

```
const TArray<uint8> & UARSessionConfig::GetSerializedARCandidateImageDatabase() const
```

Границы Ctags · строки 183–186

```
185 Возвращает SerializedARCandidateImageDatabase
```

<a id="sym-1182888"></a>

## UARSessionConfig::GetPlaneComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 188 · function

```
UClass * UARSessionConfig::GetPlaneComponentClass(void) const
```

AST · строки 188–191

```
190 Возвращает PlaneComponentClass.Get() ? PlaneComponentClass.Get() : UARPlaneComponent::StaticClass()
```

<a id="sym-1182889"></a>

## UARSessionConfig::GetPointComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 193 · function

```
UClass * UARSessionConfig::GetPointComponentClass(void) const
```

AST · строки 193–196

```
195 Возвращает PointComponentClass.Get() ? PointComponentClass.Get() : UARPointComponent::StaticClass()
```

<a id="sym-1182890"></a>

## UARSessionConfig::GetFaceComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 197 · function

```
UClass * UARSessionConfig::GetFaceComponentClass(void) const
```

AST · строки 197–200

```
199 Возвращает FaceComponentClass.Get() ? FaceComponentClass.Get() : UARFaceComponent::StaticClass()
```

<a id="sym-1182891"></a>

## UARSessionConfig::GetImageComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 201 · function

```
UClass * UARSessionConfig::GetImageComponentClass(void) const
```

AST · строки 201–204

```
203 Возвращает ImageComponentClass.Get() ? ImageComponentClass.Get() : UARImageComponent::StaticClass()
```

<a id="sym-1182892"></a>

## UARSessionConfig::GetQRCodeComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 205 · function

```
UClass * UARSessionConfig::GetQRCodeComponentClass(void) const
```

AST · строки 205–208

```
207 Возвращает QRCodeComponentClass.Get() ? QRCodeComponentClass.Get() : UARQRCodeComponent::StaticClass()
```

<a id="sym-1182893"></a>

## UARSessionConfig::GetPoseComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 209 · function

```
UClass * UARSessionConfig::GetPoseComponentClass(void) const
```

AST · строки 209–212

```
211 Возвращает PoseComponentClass.Get() ? PoseComponentClass.Get() : UARPoseComponent::StaticClass()
```

<a id="sym-1182894"></a>

## UARSessionConfig::GetEnvironmentProbeComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 213 · function

```
UClass * UARSessionConfig::GetEnvironmentProbeComponentClass(void) const
```

AST · строки 213–216

```
215 Возвращает EnvironmentProbeComponentClass.Get() ? EnvironmentProbeComponentClass.Get() : UAREnvironmentProbeComponent::StaticClass()
```

<a id="sym-1182895"></a>

## UARSessionConfig::GetObjectComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 217 · function

```
UClass * UARSessionConfig::GetObjectComponentClass(void) const
```

AST · строки 217–220

```
219 Возвращает ObjectComponentClass.Get() ? ObjectComponentClass.Get() : UARObjectComponent::StaticClass()
```

<a id="sym-1182896"></a>

## UARSessionConfig::GetMeshComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 222 · function

```
UClass * UARSessionConfig::GetMeshComponentClass(void) const
```

AST · строки 222–225

```
224 Возвращает MeshComponentClass.Get() ? MeshComponentClass.Get() : UARMeshComponent::StaticClass()
```

<a id="sym-1182897"></a>

## UARSessionConfig::GetGeoAnchorComponentClass

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 227 · function

```
UClass * UARSessionConfig::GetGeoAnchorComponentClass(void) const
```

AST · строки 227–230

```
229 Возвращает GeoAnchorComponentClass.Get() ? GeoAnchorComponentClass.Get() : UARGeoAnchorComponent::StaticClass()
```

<a id="sym-1182898"></a>

## UARSessionConfig::GetDesiredVideoFormat

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 232 · function

```
FARVideoFormat UARSessionConfig::GetDesiredVideoFormat() const
```

AST · строки 232–235

```
234 Возвращает DesiredVideoFormat
```

<a id="sym-1182899"></a>

## UARSessionConfig::SetDesiredVideoFormat

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 237 · function

```
void UARSessionConfig::SetDesiredVideoFormat(FARVideoFormat NewFormat)
```

Выполняет присваивание DesiredVideoFormat из NewFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в DesiredVideoFormat значение NewFormat
```

<a id="sym-1182900"></a>

## UARSessionConfig::GetFaceTrackingDirection

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 242 · function

```
EARFaceTrackingDirection UARSessionConfig::GetFaceTrackingDirection() const
```

AST · строки 242–245

```
244 Возвращает FaceTrackingDirection
```

<a id="sym-1182901"></a>

## UARSessionConfig::SetFaceTrackingDirection

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 247 · function

```
void UARSessionConfig::SetFaceTrackingDirection(EARFaceTrackingDirection InDirection)
```

Выполняет присваивание FaceTrackingDirection из InDirection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в FaceTrackingDirection значение InDirection
```

<a id="sym-1182902"></a>

## UARSessionConfig::GetFaceTrackingUpdate

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 252 · function

```
EARFaceTrackingUpdate UARSessionConfig::GetFaceTrackingUpdate() const
```

AST · строки 252–255

```
254 Возвращает FaceTrackingUpdate
```

<a id="sym-1182903"></a>

## UARSessionConfig::SetFaceTrackingUpdate

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 257 · function

```
void UARSessionConfig::SetFaceTrackingUpdate(EARFaceTrackingUpdate InUpdate)
```

Выполняет присваивание FaceTrackingUpdate из InUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в FaceTrackingUpdate значение InUpdate
```

<a id="sym-1182904"></a>

## UARSessionConfig::Serialize

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 262 · function

```
void UARSessionConfig::Serialize(FArchive & Ar)
```

AST · строки 262–287

```
264 Вызывает Ar.UsingCustomVersion(FVRObjectVersion::GUID)
266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
267   Если (!Ar.IsLoading() && Ar.IsCooking())
269     Объявляет — TArray<IARSessionConfigCookSupport*> CookSupportModules = IModularFeatures::Get().GetModularFeatureImplementations<IARSessionConfigCookSupport>(IARSessionConfigCookSupport::GetModularFeatureName());
270     Перебор — for (IARSessionConfigCookSupport* CookSupportModule : CookSupportModules)
272       Вызывает CookSupportModule->OnSerializeSessionConfig(this, Ar, SerializedARCandidateImageDatabase)
277 Вызывает Super::Serialize(Ar)
279 Если (Ar.CustomVer(FVRObjectVersion::GUID) < FVRObjectVersion::UseBoolsForARSessionConfigPlaneDetectionConfiguration)
281   Если (PlaneDetectionMode_DEPRECATED == EARPlaneDetectionMode::None)
283     Записывает в bHorizontalPlaneDetection значение false
284     Записывает в bVerticalPlaneDetection значение false
```

<a id="sym-1182905"></a>

## UARSessionConfig::GetEnabledSessionTrackingFeature

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 289 · function

```
EARSessionTrackingFeature UARSessionConfig::GetEnabledSessionTrackingFeature() const
```

AST · строки 289–292

```
291 Возвращает EnabledSessionTrackingFeature
```

<a id="sym-1182906"></a>

## UARSessionConfig::SetSessionTrackingFeatureToEnable

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 294 · function

```
void UARSessionConfig::SetSessionTrackingFeatureToEnable(EARSessionTrackingFeature InSessionTrackingFeature)
```

Выполняет присваивание EnabledSessionTrackingFeature из InSessionTrackingFeature. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–297

```
296 Записывает в EnabledSessionTrackingFeature значение InSessionTrackingFeature
```

<a id="sym-1182907"></a>

## UARSessionConfig::GetSceneReconstructionMethod

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 299 · function

```
EARSceneReconstruction UARSessionConfig::GetSceneReconstructionMethod() const
```

AST · строки 299–302

```
301 Возвращает SceneReconstructionMethod
```

<a id="sym-1182908"></a>

## UARSessionConfig::SetSceneReconstructionMethod

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 304 · function

```
void UARSessionConfig::SetSceneReconstructionMethod(EARSceneReconstruction InSceneReconstructionMethod)
```

Выполняет присваивание SceneReconstructionMethod из InSceneReconstructionMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 304–307

```
306 Записывает в SceneReconstructionMethod значение InSceneReconstructionMethod
```

<a id="sym-1182909"></a>

## UARSessionConfig::ShouldUseOptimalVideoFormat

Source/Runtime/AugmentedReality/Private/ARSessionConfig.cpp, строка 309 · function

```
bool UARSessionConfig::ShouldUseOptimalVideoFormat() const
```

AST · строки 309–312

```
311 Возвращает bUseOptimalVideoFormat
```

<a id="sym-1182910"></a>

## AARSharedWorldGameMode::AARSharedWorldGameMode

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 9 · function

```
AARSharedWorldGameMode::AARSharedWorldGameMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer) , BufferSizePerChunk(512)
13 Записывает в GameStateClass значение AARSharedWorldGameState::StaticClass()
14 Записывает в PlayerControllerClass значение AARSharedWorldPlayerController::StaticClass()
```

<a id="sym-1182911"></a>

## AARSharedWorldGameMode::SetPreviewImageData

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 17 · function

```
void AARSharedWorldGameMode::SetPreviewImageData(TArray<uint8> ImageData)
```

AST · строки 17–20

```
19 Записывает в GetARSharedWorldGameState()->PreviewImageData значение MoveTemp(ImageData)
```

<a id="sym-1182912"></a>

## AARSharedWorldGameMode::SetARSharedWorldData

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 22 · function

```
void AARSharedWorldGameMode::SetARSharedWorldData(TArray<uint8> ARWorldData)
```

AST · строки 22–25

```
24 Записывает в GetARSharedWorldGameState()->ARWorldData значение MoveTemp(ARWorldData)
```

<a id="sym-1182913"></a>

## AARSharedWorldGameMode::GetARSharedWorldGameState

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 27 · function

```
AARSharedWorldGameState * AARSharedWorldGameMode::GetARSharedWorldGameState()
```

AST · строки 27–30

```
29 Возвращает CastChecked<AARSharedWorldGameState>(GameState)
```

<a id="sym-1182914"></a>

## AARSharedWorldGameMode::SetARWorldSharingIsReady

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 32 · function

```
void AARSharedWorldGameMode::SetARWorldSharingIsReady()
```

AST · строки 32–42

```
35 Если (!bShouldSendSharedWorldData)
37   Записывает в bShouldSendSharedWorldData значение true
39   Объявляет — const AARSharedWorldGameState* SharedGameState = GetARSharedWorldGameState();
40   Вызывает UE_LOGF(LogAR, Log, "Ready to share AR data with clients. AR world size is (%d) and preview image size is (%d)", SharedGameState->ARWorldData.Num(), SharedGameState->PreviewImageData.Num())
```

<a id="sym-1182915"></a>

## AARSharedWorldGameMode::Tick

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 44 · function

```
void AARSharedWorldGameMode::Tick(float DeltaSeconds)
```

AST · строки 44–104

```
46 Вызывает Super::Tick(DeltaSeconds)
48 Если (bShouldSendSharedWorldData)
50   Объявляет — const AARSharedWorldGameState* SharedGameState = GetARSharedWorldGameState();
53   Цикл — for (auto It = GetWorld()->GetControllerIterator(); It; ++It)
55     Объявляет — AARSharedWorldPlayerController* PC = Cast<AARSharedWorldPlayerController>(It->Get());
56     Если (PC != nullptr && !PC->IsLocalController() && PC->IsReadyToReceive())
58       Если (PlayerToReplicationStateMap.Contains(PC))
60         Объявляет — FARSharedWorldReplicationState& ReplState = PlayerToReplicationStateMap[PC];
62         Объявляет — int32 CurrentOffset = ReplState.PreviewImageOffset;
63         Если (CurrentOffset < SharedGameState->PreviewImageData.Num())
65           Вызывает SendBuffer.Reset(BufferSizePerChunk)
68           Объявляет — int32 BytesToSend = FMath::Min(BufferSizePerChunk, SharedGameState->PreviewImageData.Num() - CurrentOffset);
69           Вызывает SendBuffer.AddUninitialized(BytesToSend)
70           Вызывает FMemory::Memcpy((void*)SendBuffer.GetData(), (void*)(SharedGameState->PreviewImageData.GetData() + CurrentOffset), BytesToSend)
72           Вызывает PC->ClientUpdatePreviewImageData(CurrentOffset, SendBuffer)
73           Обновляет ReplState.PreviewImageOffset операцией += с BytesToSend
75           Вызывает UE_LOGF(LogAR, Verbose, "Sent ClientUpdatePreviewImageData(%d, %d) to PC (%ls)", CurrentOffset, BytesToSend, *PC->GetName())
78         Записывает в CurrentOffset значение ReplState.ARWorldOffset
79         Если (CurrentOffset < SharedGameState->ARWorldData.Num())
81           Вызывает SendBuffer.Reset(BufferSizePerChunk)
84           Объявляет — int32 BytesToSend = FMath::Min(BufferSizePerChunk, SharedGameState->ARWorldData.Num() - CurrentOffset);
85           Вызывает SendBuffer.AddUninitialized(BytesToSend)
86           Вызывает FMemory::Memcpy((void*)SendBuffer.GetData(), (void*)(SharedGameState->ARWorldData.GetData() + CurrentOffset), BytesToSend)
88           Вызывает PC->ClientUpdateARWorldData(CurrentOffset, SendBuffer)
89           Обновляет ReplState.ARWorldOffset операцией += с BytesToSend
91           Вызывает UE_LOGF(LogAR, Verbose, "Sent ClientUpdateARWorldData(%d, %d) to PC (%ls)", CurrentOffset, BytesToSend, *PC->GetName())
94       Иначе
97         Вызывает PlayerToReplicationStateMap.Add(PC, FARSharedWorldReplicationState())
98         Вызывает PC->ClientInitSharedWorld(SharedGameState->PreviewImageData.Num(), SharedGameState->ARWorldData.Num())
99         Вызывает UE_LOGF(LogAR, Verbose, "Sent InitSharedWorld(%d, %d) to PC (%ls)", SharedGameState->PreviewImageData.Num(), SharedGameState->ARWorldData.Num(), *PC->GetName())
```

<a id="sym-1182916"></a>

## AARSharedWorldGameMode::Logout

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameMode.cpp, строка 106 · function

```
void AARSharedWorldGameMode::Logout(AController * Exiting)
```

AST · строки 106–117

```
108 Вызывает Super::Logout(Exiting)
110 Объявляет — AARSharedWorldPlayerController* PC = Cast<AARSharedWorldPlayerController>(Exiting);
111 Если (PC != nullptr && PlayerToReplicationStateMap.Contains(PC))
113   Вызывает UE_LOGF(LogAR, Verbose, "Removing PC (%ls)", *PC->GetName())
115   Вызывает PlayerToReplicationStateMap.Remove(PC)
```

<a id="sym-1182917"></a>

## AARSharedWorldGameState::AARSharedWorldGameState

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameState.cpp, строка 8 · function

```
AARSharedWorldGameState::AARSharedWorldGameState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–17

```
9 Инициализирует — : Super(ObjectInitializer) , PreviewImageBytesTotal(0) , ARWorldBytesTotal(0) , PreviewImageBytesDelivered(0) , ARWorldBytesDelivered(0) , bFiredCompletionEvent(false)
15 Пустое тело функции.
```

<a id="sym-1182918"></a>

## AARSharedWorldGameState::InitSharedWorld

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameState.cpp, строка 19 · function

```
void AARSharedWorldGameState::InitSharedWorld(int32 PreviewImageSize,int32 ARWorldDataSize)
```

AST · строки 19–48

```
22 Если (GIsServer)
24   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::InitSharedWorld() was called on the server. This is client only")
25   Завершает вызов без значения
28 Записывает в ARWorldBytesTotal значение 0
29 Записывает в PreviewImageBytesTotal значение 0
30 Записывает в ARWorldBytesDelivered значение 0
31 Записывает в PreviewImageBytesDelivered значение 0
34 Если (PreviewImageSize > 0 && ARWorldDataSize > 0)
36   Вызывает PreviewImageData.Reset(PreviewImageSize)
37   Вызывает PreviewImageData.AddUninitialized(PreviewImageSize)
38   Записывает в PreviewImageBytesTotal значение PreviewImageSize
40   Вызывает ARWorldData.Reset(ARWorldDataSize)
41   Вызывает ARWorldData.AddUninitialized(ARWorldDataSize)
42   Записывает в ARWorldBytesTotal значение ARWorldDataSize
44 Иначе
46   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::InitSharedWorld() was called with invalid sizes (%d, %d)", PreviewImageSize, ARWorldDataSize)
```

<a id="sym-1182919"></a>

## AARSharedWorldGameState::UpdatePreviewImageData

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameState.cpp, строка 50 · function

```
void AARSharedWorldGameState::UpdatePreviewImageData(int32 Offset,const uint8 * Buffer,int32 Size)
```

AST · строки 50–73

```
53 Если (GIsServer)
55   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::UpdatePreviewImageData() was called on the server. This is client only")
56   Завершает вызов без значения
60 Если (Offset >= 0 && (Offset + Size) <= PreviewImageBytesTotal && (Offset + Size) >= 0)
62   Объявляет — uint8* PreviewImageBuffer = PreviewImageData.GetData();
63   Вызывает FMemory::Memcpy((void*)&PreviewImageBuffer[Offset], (void*)Buffer, Size)
64   Обновляет PreviewImageBytesDelivered операцией += с Size
67   Вызывает TriggerCompletionIfDone()
69 Иначе
71   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::UpdatePreviewImageData() was called with bad offset (%d) or size (%d)", Offset, Size)
```

<a id="sym-1182920"></a>

## AARSharedWorldGameState::UpdateARWorldData

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameState.cpp, строка 75 · function

```
void AARSharedWorldGameState::UpdateARWorldData(int32 Offset,const uint8 * Buffer,int32 Size)
```

AST · строки 75–98

```
78 Если (GIsServer)
80   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::UpdateARWorldData() was called on the server. This is client only")
81   Завершает вызов без значения
85 Если (Offset >= 0 && (Offset + Size) <= ARWorldBytesTotal && (Offset + Size) >= 0)
87   Объявляет — uint8* ARWorldBuffer = ARWorldData.GetData();
88   Вызывает FMemory::Memcpy((void*)&ARWorldBuffer[Offset], (void*)Buffer, Size)
89   Обновляет ARWorldBytesDelivered операцией += с Size
92   Вызывает TriggerCompletionIfDone()
94 Иначе
96   Вызывает UE_LOGF(LogAR, Warning, "AARSharedWorldGameState::UpdateARWorldData() was called with bad offset (%d) or size (%d)", Offset, Size)
```

<a id="sym-1182921"></a>

## AARSharedWorldGameState::TriggerCompletionIfDone

Source/Runtime/AugmentedReality/Private/ARSharedWorldGameState.cpp, строка 100 · function

```
void AARSharedWorldGameState::TriggerCompletionIfDone()
```

AST · строки 100–109

```
102 Если (!bFiredCompletionEvent && ARWorldBytesDelivered == ARWorldBytesTotal && PreviewImageBytesDelivered == PreviewImageBytesTotal)
104   Вызывает UE_LOGF(LogAR, Log, "Notifying client AR world data is ready")
106   Записывает в bFiredCompletionEvent значение true
107   Вызывает K2_OnARWorldMapIsReady()
```

<a id="sym-1182922"></a>

## AARSharedWorldPlayerController::AARSharedWorldPlayerController

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 10 · function

```
AARSharedWorldPlayerController::AARSharedWorldPlayerController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer) , bIsReadyToReceive(false)
13 Пустое тело функции.
```

<a id="sym-1182923"></a>

## AARSharedWorldPlayerController::GetGameState

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 17 · function

```
AARSharedWorldGameState * AARSharedWorldPlayerController::GetGameState()
```

AST · строки 17–22

```
19 Объявляет — UWorld* World = GetWorld();
20 Объявляет — AARSharedWorldGameState* GameState = World != nullptr ? CastChecked<AARSharedWorldGameState>(World->GetGameState()) : nullptr;
21 Возвращает GameState
```

<a id="sym-1182924"></a>

## AARSharedWorldPlayerController::IsGameStateReady

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 24 · function

```
bool AARSharedWorldPlayerController::IsGameStateReady()
```

AST · строки 24–29

```
26 Объявляет — UWorld* World = GetWorld();
27 Объявляет — AARSharedWorldGameState* GameState = World != nullptr ? Cast<AARSharedWorldGameState>(World->GetGameState()) : nullptr;
28 Возвращает GameState != nullptr
```

<a id="sym-1182925"></a>

## AARSharedWorldPlayerController::Tick

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 31 · function

```
void AARSharedWorldPlayerController::Tick(float DeltaSeconds)
```

AST · строки 31–43

```
33 Вызывает Super::Tick(DeltaSeconds)
36 Если (!HasAuthority() && !bIsReadyToReceive && IsGameStateReady())
38   Записывает в bIsReadyToReceive значение true
39   Вызывает ServerMarkReadyForReceiving()
41   Вызывает UE_LOGF(LogAR, Verbose, "Notifying server ready to receive via ServerMarkReadyForReceiving()")
```

<a id="sym-1182926"></a>

## AARSharedWorldPlayerController::ServerMarkReadyForReceiving_Validate

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 45 · function

```
bool AARSharedWorldPlayerController::ServerMarkReadyForReceiving_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1182927"></a>

## AARSharedWorldPlayerController::ServerMarkReadyForReceiving_Implementation

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 50 · function

```
void AARSharedWorldPlayerController::ServerMarkReadyForReceiving_Implementation()
```

AST · строки 50–54

```
52 Записывает в bIsReadyToReceive значение true
53 Вызывает UE_LOGF(LogAR, Verbose, "Client is ready to receive")
```

<a id="sym-1182928"></a>

## AARSharedWorldPlayerController::ClientInitSharedWorld_Validate

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 56 · function

```
bool AARSharedWorldPlayerController::ClientInitSharedWorld_Validate(int32 PreviewImageSize,int32 ARWorldDataSize)
```

AST · строки 56–59

```
58 Возвращает PreviewImageSize >= 0 && PreviewImageSize <= (8 * 1024 * 1024) && ARWorldDataSize >= 0 && ARWorldDataSize <= (128 * 1024 * 1024)
```

<a id="sym-1182929"></a>

## AARSharedWorldPlayerController::ClientInitSharedWorld_Implementation

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 61 · function

```
void AARSharedWorldPlayerController::ClientInitSharedWorld_Implementation(int32 PreviewImageSize,int32 ARWorldDataSize)
```

AST · строки 61–66

```
63 Вызывает UE_LOGF(LogAR, Verbose, "Client received ClientInitSharedWorld(%d, %d)", PreviewImageSize, ARWorldDataSize)
65 Вызывает GetGameState()->InitSharedWorld(PreviewImageSize, ARWorldDataSize)
```

<a id="sym-1182930"></a>

## AARSharedWorldPlayerController::ClientUpdatePreviewImageData_Validate

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 68 · function

```
bool AARSharedWorldPlayerController::ClientUpdatePreviewImageData_Validate(int32 Offset,const TArray<uint8> & Buffer)
```

AST · строки 68–72

```
71 Возвращает Offset >= 0 && (Offset + Buffer.Num()) >= 0
```

<a id="sym-1182931"></a>

## AARSharedWorldPlayerController::ClientUpdatePreviewImageData_Implementation

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 74 · function

```
void AARSharedWorldPlayerController::ClientUpdatePreviewImageData_Implementation(int32 Offset,const TArray<uint8> & Buffer)
```

AST · строки 74–79

```
76 Вызывает UE_LOGF(LogAR, Verbose, "Client received ClientUpdatePreviewImageData(%d, %d)", Offset, Buffer.Num())
78 Вызывает GetGameState()->UpdatePreviewImageData(Offset, Buffer.GetData(), Buffer.Num())
```

<a id="sym-1182932"></a>

## AARSharedWorldPlayerController::ClientUpdateARWorldData_Validate

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 81 · function

```
bool AARSharedWorldPlayerController::ClientUpdateARWorldData_Validate(int32 Offset,const TArray<uint8> & Buffer)
```

AST · строки 81–85

```
84 Возвращает Offset >= 0 && (Offset + Buffer.Num()) >= 0
```

<a id="sym-1182933"></a>

## AARSharedWorldPlayerController::ClientUpdateARWorldData_Implementation

Source/Runtime/AugmentedReality/Private/ARSharedWorldPlayerController.cpp, строка 87 · function

```
void AARSharedWorldPlayerController::ClientUpdateARWorldData_Implementation(int32 Offset,const TArray<uint8> & Buffer)
```

AST · строки 87–92

```
89 Вызывает UE_LOGF(LogAR, Verbose, "Client received ClientUpdateARWorldData(%d, %d)", Offset, Buffer.Num())
91 Вызывает GetGameState()->UpdateARWorldData(Offset, Buffer.GetData(), Buffer.Num())
```

<a id="sym-1182934"></a>

## AARSkyLight::AARSkyLight

Source/Runtime/AugmentedReality/Private/ARSkyLight.cpp, строка 11 · function

```
AARSkyLight::AARSkyLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–25

```
12 Инициализирует — : Super(ObjectInitializer) , CaptureProbe(nullptr) , LastUpdateTimestamp(0.f)
16 Записывает в PrimaryActorTick.bCanEverTick значение true
18 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
20 Записывает в PrimaryActorTick.TickInterval значение 0.25f
23 Записывает в GetLightComponent()->SourceType значение ESkyLightSourceType::SLS_SpecifiedCubemap
24 Записывает в GetLightComponent()->bLowerHemisphereIsBlack значение false
```

<a id="sym-1182935"></a>

## AARSkyLight::Tick

Source/Runtime/AugmentedReality/Private/ARSkyLight.cpp, строка 28 · function

```
void AARSkyLight::Tick(float DeltaTime)
```

AST · строки 28–45

```
30 Если (CaptureProbe == nullptr)
33   Вызывает SetActorTickEnabled(false)
34   Завершает вызов без значения
38 Если (LastUpdateTimestamp < CaptureProbe->GetLastUpdateTimestamp())
41   Вызывает GetLightComponent()->MarkRenderStateDirty()
42   Вызывает GetLightComponent()->SetCaptureIsDirty()
43   Записывает в LastUpdateTimestamp значение CaptureProbe->GetLastUpdateTimestamp()
```

<a id="sym-1182936"></a>

## AARSkyLight::SetEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Private/ARSkyLight.cpp, строка 47 · function

```
void AARSkyLight::SetEnvironmentCaptureProbe(UAREnvironmentCaptureProbe * InCaptureProbe)
```

AST · строки 47–63

```
49 Записывает в CaptureProbe значение InCaptureProbe
51 Вызывает SetActorTickEnabled(CaptureProbe != nullptr)
53 Если (CaptureProbe != nullptr)
55   Объявляет — UTextureCube* CubeTexture = CaptureProbe->GetEnvironmentCaptureTexture();
56   Вызывает GetLightComponent()->SetCubemap(CubeTexture)
57   Записывает в LastUpdateTimestamp значение CaptureProbe->GetLastUpdateTimestamp()
59 Иначе
61   Записывает в LastUpdateTimestamp значение 0.f
```

<a id="sym-1182937"></a>

## FARSupportInterface::FARSupportInterface

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 11 · function

```
FARSupportInterface::FARSupportInterface(IARSystemSupport * InARImplementation,IXRTrackingSystem * InXRTrackingSystem)
```

AST · строки 11–17

```
12 Инициализирует — : ARImplemention(InARImplementation) , XRTrackingSystem(InXRTrackingSystem) , AlignmentTransform(FTransform::Identity) , ARSettings(NewObject<UARSessionConfig>())
16 Пустое тело функции.
```

<a id="sym-1182938"></a>

## FARSupportInterface::~FARSupportInterface

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 19 · function

```
FARSupportInterface::~FARSupportInterface()
```

AST · строки 19–22

```
21 Вызывает IModularFeatures::Get().UnregisterModularFeature(FARSupportInterface ::GetModularFeatureName(), this)
```

<a id="sym-1182939"></a>

## FARSupportInterface::InitializeARSystem

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 24 · function

```
void FARSupportInterface::InitializeARSystem()
```

AST · строки 24–36

```
27 Вызывает IModularFeatures::Get().RegisterModularFeature(FARSupportInterface ::GetModularFeatureName(), this)
29 Если (ARImplemention)
31   Вызывает UARBlueprintLibrary::RegisterAsARSystem(AsShared())
32   Вызывает UARBaseAsyncTaskBlueprintProxy::RegisterAsARSystem(AsShared())
34   Вызывает ARImplemention->OnARSystemInitialized()
```

<a id="sym-1182940"></a>

## FARSupportInterface::GetXRTrackingSystem

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 38 · function

```
IXRTrackingSystem * FARSupportInterface::GetXRTrackingSystem()
```

AST · строки 38–41

```
40 Возвращает XRTrackingSystem
```

<a id="sym-1182941"></a>

## FARSupportInterface::GetAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 43 · function

```
const FTransform & FARSupportInterface::GetAlignmentTransform() const
```

Границы Ctags · строки 43–46

```
45 Возвращает AlignmentTransform
```

<a id="sym-1182942"></a>

## FARSupportInterface::GetSessionConfig

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 48 · function

```
const UARSessionConfig & FARSupportInterface::GetSessionConfig() const
```

Границы Ctags · строки 48–52

```
50 Вызывает check(ARSettings != nullptr)
51 Возвращает *ARSettings
```

<a id="sym-1182943"></a>

## FARSupportInterface::AccessSessionConfig

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 54 · function

```
UARSessionConfig & FARSupportInterface::AccessSessionConfig()
```

Границы Ctags · строки 54–58

```
56 Вызывает check(ARSettings != nullptr)
57 Возвращает *ARSettings
```

<a id="sym-1182944"></a>

## FARSupportInterface::StartARGameFrame

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 60 · function

```
bool FARSupportInterface::StartARGameFrame(FWorldContext & WorldContext)
```

AST · строки 60–67

```
62 Если (ARImplemention)
64   Возвращает ARImplemention->OnStartARGameFrame(WorldContext)
66 Возвращает false
```

<a id="sym-1182945"></a>

## FARSupportInterface::GetTrackingQuality

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 70 · function

```
EARTrackingQuality FARSupportInterface::GetTrackingQuality() const
```

AST · строки 70–77

```
72 Если (ARImplemention)
74   Возвращает ARImplemention->OnGetTrackingQuality()
76 Возвращает EARTrackingQuality::NotTracking
```

<a id="sym-1182946"></a>

## FARSupportInterface::GetTrackingQualityReason

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 79 · function

```
EARTrackingQualityReason FARSupportInterface::GetTrackingQualityReason() const
```

AST · строки 79–86

```
81 Если (ARImplemention)
83   Возвращает ARImplemention->OnGetTrackingQualityReason()
85 Возвращает EARTrackingQualityReason::None
```

<a id="sym-1182947"></a>

## FARSupportInterface::StartARSession

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 88 · function

```
void FARSupportInterface::StartARSession(UARSessionConfig * InSessionConfig)
```

AST · строки 88–95

```
90 Если (ARImplemention)
92   Записывает в ARSettings значение InSessionConfig
93   Вызывает ARImplemention->OnStartARSession(InSessionConfig)
```

<a id="sym-1182948"></a>

## FARSupportInterface::PauseARSession

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 97 · function

```
void FARSupportInterface::PauseARSession()
```

AST · строки 97–106

```
99 Если (ARImplemention)
101   Если (GetARSessionStatus().Status == EARSessionStatus::Running)
103     Вызывает ARImplemention->OnPauseARSession()
```

<a id="sym-1182949"></a>

## FARSupportInterface::StopARSession

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 108 · function

```
void FARSupportInterface::StopARSession()
```

AST · строки 108–118

```
110 Если (ARImplemention)
115   Вызывает ARImplemention->OnStopARSession()
```

<a id="sym-1182950"></a>

## FARSupportInterface::GetARSessionStatus

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 120 · function

```
FARSessionStatus FARSupportInterface::GetARSessionStatus() const
```

AST · строки 120–127

```
122 Если (ARImplemention)
124   Возвращает ARImplemention->OnGetARSessionStatus()
126 Возвращает EARSessionStatus::NotSupported
```

<a id="sym-1182951"></a>

## FARSupportInterface::IsSessionTypeSupported

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 129 · function

```
bool FARSupportInterface::IsSessionTypeSupported(EARSessionType SessionType) const
```

AST · строки 129–136

```
131 Если (ARImplemention)
133   Возвращает ARImplemention->OnIsTrackingTypeSupported(SessionType)
135 Возвращает false
```

<a id="sym-1182952"></a>

## FARSupportInterface::ToggleARCapture

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 138 · function

```
bool FARSupportInterface::ToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

AST · строки 138–145

```
140 Если (ARImplemention)
142   Возвращает ARImplemention->OnToggleARCapture(bOnOff, CaptureType)
144 Возвращает false
```

<a id="sym-1182953"></a>

## FARSupportInterface::SetEnabledXRCamera

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 148 · function

```
void FARSupportInterface::SetEnabledXRCamera(bool bOnOff)
```

AST · строки 148–154

```
150 Если (ARImplemention)
152   Вызывает ARImplemention->OnSetEnabledXRCamera(bOnOff)
```

<a id="sym-1182954"></a>

## FARSupportInterface::ResizeXRCamera

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 156 · function

```
FIntPoint FARSupportInterface::ResizeXRCamera(const FIntPoint & InSize)
```

AST · строки 156–163

```
158 Если (ARImplemention)
160   Возвращает ARImplemention->OnResizeXRCamera(InSize)
162 Возвращает FIntPoint(0, 0)
```

<a id="sym-1182955"></a>

## FARSupportInterface::SetAlignmentTransform

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 166 · function

```
void FARSupportInterface::SetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 166–174

```
168 Если (ARImplemention)
170   Вызывает ARImplemention->OnSetAlignmentTransform(InAlignmentTransform)
172 Записывает в AlignmentTransform значение InAlignmentTransform
173 Вызывает OnAlignmentTransformUpdated.Broadcast(InAlignmentTransform)
```

<a id="sym-1182956"></a>

## FARSupportInterface::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 176 · function

```
TArray<FARTraceResult> FARSupportInterface::LineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

AST · строки 176–183

```
178 Если (ARImplemention)
180   Возвращает ARImplemention->OnLineTraceTrackedObjects(ScreenCoord, TraceChannels)
182 Возвращает TArray<FARTraceResult>()
```

<a id="sym-1182957"></a>

## FARSupportInterface::LineTraceTrackedObjects

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 185 · function

```
TArray<FARTraceResult> FARSupportInterface::LineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

AST · строки 185–193

```
187 Если (ARImplemention)
189   Возвращает ARImplemention->OnLineTraceTrackedObjects(Start, End, TraceChannels)
191 Возвращает TArray<FARTraceResult>()
```

<a id="sym-1182958"></a>

## FARSupportInterface::GetAllTrackedGeometries

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 195 · function

```
TArray<UARTrackedGeometry * > FARSupportInterface::GetAllTrackedGeometries() const
```

AST · строки 195–202

```
197 Если (ARImplemention)
199   Возвращает ARImplemention->OnGetAllTrackedGeometries()
201 Возвращает TArray<UARTrackedGeometry*>()
```

<a id="sym-1182959"></a>

## FARSupportInterface::GetAllPins

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 204 · function

```
TArray<UARPin * > FARSupportInterface::GetAllPins() const
```

AST · строки 204–211

```
206 Если (ARImplemention)
208   Возвращает ARImplemention->OnGetAllPins()
210 Возвращает TArray<UARPin*>()
```

<a id="sym-1182960"></a>

## FARSupportInterface::AddManualEnvironmentCaptureProbe

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 213 · function

```
bool FARSupportInterface::AddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

AST · строки 213–220

```
215 Если (ARImplemention)
217   Возвращает ARImplemention->OnAddManualEnvironmentCaptureProbe(Location, Extent)
219 Возвращает false
```

<a id="sym-1182961"></a>

## FARSupportInterface::GetCandidateObject

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 222 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FARSupportInterface::GetCandidateObject(FVector Location,FVector Extent) const
```

AST · строки 222–229

```
224 Если (ARImplemention)
226   Возвращает ARImplemention->OnGetCandidateObject(Location, Extent)
228 Возвращает TSharedPtr<FARGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-1182962"></a>

## FARSupportInterface::SaveWorld

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 231 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FARSupportInterface::SaveWorld() const
```

AST · строки 231–238

```
233 Если (ARImplemention)
235   Возвращает ARImplemention->OnSaveWorld()
237 Возвращает TSharedPtr<FARSaveWorldAsyncTask, ESPMode::ThreadSafe>()
```

<a id="sym-1182963"></a>

## FARSupportInterface::GetWorldMappingStatus

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 240 · function

```
EARWorldMappingState FARSupportInterface::GetWorldMappingStatus() const
```

AST · строки 240–247

```
242 Если (ARImplemention)
244   Возвращает ARImplemention->OnGetWorldMappingStatus()
246 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-1182964"></a>

## FARSupportInterface::GetCurrentLightEstimate

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 250 · function

```
UARLightEstimate * FARSupportInterface::GetCurrentLightEstimate() const
```

AST · строки 250–257

```
252 Если (ARImplemention)
254   Возвращает ARImplemention->OnGetCurrentLightEstimate()
256 Возвращает nullptr
```

<a id="sym-1182965"></a>

## FARSupportInterface::PinComponent

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 259 · function

```
UARPin * FARSupportInterface::PinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,const FName DebugName)
```

AST · строки 259–266

```
261 Если (ARImplemention)
263   Возвращает ARImplemention->OnPinComponent(ComponentToPin, PinToWorldTransform, TrackedGeometry, DebugName)
265 Возвращает nullptr
```

<a id="sym-1182966"></a>

## FARSupportInterface::PinComponent

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 268 · function

```
UARPin * FARSupportInterface::PinComponent(USceneComponent * ComponentToPin,const FARTraceResult & HitResult,const FName DebugName)
```

AST · строки 268–275

```
270 Если (ARImplemention)
272   Возвращает ARImplemention->OnPinComponent(ComponentToPin, HitResult.GetLocalToWorldTransform(), HitResult.GetTrackedGeometry(), DebugName)
274 Возвращает nullptr
```

<a id="sym-1182967"></a>

## FARSupportInterface::RemovePin

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 277 · function

```
void FARSupportInterface::RemovePin(UARPin * PinToRemove)
```

AST · строки 277–283

```
279 Если (ARImplemention)
281   Вызывает ARImplemention->OnRemovePin(PinToRemove)
```

<a id="sym-1182968"></a>

## FARSupportInterface::TryGetOrCreatePinForNativeResource

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 285 · function

```
bool FARSupportInterface::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

AST · строки 285–294

```
287 Записывает в OutPin значение nullptr
288 Если (ARImplemention)
290   Возвращает ARImplemention->OnTryGetOrCreatePinForNativeResource(InNativeResource, InPinName, OutPin)
293 Возвращает false
```

<a id="sym-1182969"></a>

## FARSupportInterface::GetSupportedVideoFormats

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 296 · function

```
TArray<FARVideoFormat> FARSupportInterface::GetSupportedVideoFormats(EARSessionType SessionType) const
```

AST · строки 296–303

```
298 Если (ARImplemention)
300   Возвращает ARImplemention->OnGetSupportedVideoFormats(SessionType)
302 Возвращает TArray<FARVideoFormat>()
```

<a id="sym-1182970"></a>

## FARSupportInterface::GetPointCloud

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 306 · function

```
TArray<FVector> FARSupportInterface::GetPointCloud() const
```

AST · строки 306–313

```
308 Если (ARImplemention)
310   Возвращает ARImplemention->OnGetPointCloud()
312 Возвращает TArray<FVector>()
```

<a id="sym-1182971"></a>

## FARSupportInterface::AddRuntimeCandidateImage

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 315 · function

```
UARCandidateImage * FARSupportInterface::AddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

AST · строки 315–328

```
317 Если (ARImplemention && ARImplemention->OnAddRuntimeCandidateImage(SessionConfig, CandidateTexture, FriendlyName, PhysicalWidth))
319   Объявляет — float PhysicalHeight = PhysicalWidth / FMath::Max<int32>(1, CandidateTexture->GetSizeX()) * CandidateTexture->GetSizeY();
320   Объявляет — UARCandidateImage* NewCandidateImage = UARCandidateImage::CreateNewARCandidateImage(CandidateTexture, FriendlyName, PhysicalWidth, PhysicalHeight, EARCandidateImageOrientation::Landscape);
321   Вызывает SessionConfig->AddCandidateImage(NewCandidateImage)
322   Возвращает NewCandidateImage
324 Иначе
326   Возвращает nullptr
```

<a id="sym-1182972"></a>

## FARSupportInterface::GetARSessionRawPointer

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 330 · function

```
void * FARSupportInterface::GetARSessionRawPointer()
```

AST · строки 330–337

```
332 Если (ARImplemention)
334   Возвращает ARImplemention->GetARSessionRawPointer()
336 Возвращает nullptr
```

<a id="sym-1182973"></a>

## FARSupportInterface::GetGameThreadARFrameRawPointer

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 339 · function

```
void * FARSupportInterface::GetGameThreadARFrameRawPointer()
```

AST · строки 339–346

```
341 Если (ARImplemention)
343   Возвращает ARImplemention->GetGameThreadARFrameRawPointer()
345 Возвращает nullptr
```

<a id="sym-1182974"></a>

## FARSupportInterface::AddReferencedObjects

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 349 · function

```
void FARSupportInterface::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 349–355

```
351 Если (ARSettings != nullptr)
353   Вызывает Collector.AddReferencedObject(ARSettings)
```

<a id="sym-1182975"></a>

## FARSupportInterface::PinComponent

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 357 · function

```
bool FARSupportInterface::PinComponent(USceneComponent * ComponentToPin,UARPin * Pin)
```

AST · строки 357–364

```
359 Если (ARImplemention)
361   Возвращает ARImplemention->OnPinComponentToARPin(ComponentToPin, Pin)
363 Возвращает false
```

<a id="sym-1182976"></a>

## FARSupportInterface::IsLocalPinSaveSupported

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 366 · function

```
bool FARSupportInterface::IsLocalPinSaveSupported() const
```

AST · строки 366–373

```
368 Если (ARImplemention)
370   Возвращает ARImplemention->IsLocalPinSaveSupported()
372 Возвращает false
```

<a id="sym-1182977"></a>

## FARSupportInterface::ArePinsReadyToLoad

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 375 · function

```
bool FARSupportInterface::ArePinsReadyToLoad()
```

AST · строки 375–382

```
377 Если (ARImplemention)
379   Возвращает ARImplemention->ArePinsReadyToLoad()
381 Возвращает false
```

<a id="sym-1182978"></a>

## FARSupportInterface::LoadARPins

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 384 · function

```
void FARSupportInterface::LoadARPins(TMap<FName,UARPin * > & LoadedPins)
```

AST · строки 384–390

```
386 Если (ARImplemention)
388   Возвращает ARImplemention->LoadARPins(LoadedPins)
```

<a id="sym-1182979"></a>

## FARSupportInterface::SaveARPin

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 392 · function

```
bool FARSupportInterface::SaveARPin(FName InName,UARPin * InPin)
```

AST · строки 392–399

```
394 Если (ARImplemention)
396   Возвращает ARImplemention->SaveARPin(InName, InPin)
398 Возвращает false
```

<a id="sym-1182980"></a>

## FARSupportInterface::RemoveSavedARPin

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 401 · function

```
void FARSupportInterface::RemoveSavedARPin(FName InName)
```

AST · строки 401–407

```
403 Если (ARImplemention)
405   Возвращает ARImplemention->RemoveSavedARPin(InName)
```

<a id="sym-1182981"></a>

## FARSupportInterface::RemoveAllSavedARPins

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 408 · function

```
void FARSupportInterface::RemoveAllSavedARPins()
```

AST · строки 408–414

```
410 Если (ARImplemention)
412   Возвращает ARImplemention->RemoveAllSavedARPins()
```

<a id="sym-1182982"></a>

## FARSupportInterface::IsSessionTrackingFeatureSupported

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 417 · function

```
bool FARSupportInterface::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

AST · строки 417–424

```
419 Если (ARImplemention)
421   Возвращает ARImplemention->OnIsSessionTrackingFeatureSupported(SessionType, SessionTrackingFeature)
423 Возвращает false
```

<a id="sym-1182983"></a>

## FARSupportInterface::GetTracked2DPose

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 426 · function

```
TArray<FARPose2D> FARSupportInterface::GetTracked2DPose() const
```

AST · строки 426–433

```
428 Если (ARImplemention)
430   Возвращает ARImplemention->OnGetTracked2DPose()
432 Возвращает {}
```

<a id="sym-1182984"></a>

## FARSupportInterface::IsSceneReconstructionSupported

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 435 · function

```
bool FARSupportInterface::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

AST · строки 435–442

```
437 Если (ARImplemention)
439   Возвращает ARImplemention->OnIsSceneReconstructionSupported(SessionType, SceneReconstructionMethod)
441 Возвращает false
```

<a id="sym-1182985"></a>

## FARSupportInterface::AddTrackedPointWithName

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 444 · function

```
bool FARSupportInterface::AddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

AST · строки 444–451

```
446 Если (ARImplemention)
448   Возвращает ARImplemention->OnAddTrackedPointWithName(WorldTransform, PointName, bDeletePointsWithSameName)
450 Возвращает false
```

<a id="sym-1182986"></a>

## FARSupportInterface::GetNumberOfTrackedFacesSupported

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 453 · function

```
int32 FARSupportInterface::GetNumberOfTrackedFacesSupported() const
```

AST · строки 453–460

```
455 Если (ARImplemention)
457   Возвращает ARImplemention->OnGetNumberOfTrackedFacesSupported()
459 Возвращает 0
```

<a id="sym-1182987"></a>

## FARSupportInterface::GetARTexture

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 462 · function

```
UARTexture * FARSupportInterface::GetARTexture(EARTextureType TextureType) const
```

AST · строки 462–469

```
464 Если (ARImplemention)
466   Возвращает ARImplemention->OnGetARTexture(TextureType)
468 Возвращает nullptr
```

<a id="sym-1182988"></a>

## FARSupportInterface::GetCameraIntrinsics

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 471 · function

```
bool FARSupportInterface::GetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 471–478

```
473 Если (ARImplemention)
475   Возвращает ARImplemention->OnGetCameraIntrinsics(OutCameraIntrinsics)
477 Возвращает false
```

<a id="sym-1182989"></a>

## FARSupportInterface::IsARAvailable

Source/Runtime/AugmentedReality/Private/ARSupportInterface.cpp, строка 480 · function

```
bool FARSupportInterface::IsARAvailable() const
```

AST · строки 480–487

```
482 Если (ARImplemention)
484   Возвращает ARImplemention->IsARAvailable()
486 Возвращает false
```

<a id="sym-1182990"></a>

## FARSystemSupportBase::OnPinComponentToARPin

Source/Runtime/AugmentedReality/Private/ARSystemSupportBase.cpp, строка 7 · function

```
bool FARSystemSupportBase::OnPinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

AST · строки 7–39

```
9 Если (Pin == nullptr)
11   Вызывает UE_LOGF(LogAR, Warning, "OnPinComponentToARPin: Pin was null.  Doing nothing.")
12   Возвращает false
14 Если (ComponentToPin == nullptr)
16   Вызывает UE_LOGF(LogAR, Warning, "OnPinComponentToARPin: Tried to pin null component to pin %ls.  Doing nothing.", *Pin->GetDebugName().ToString())
17   Возвращает false
21 Если (UARPin* FindResult = FindARPinByComponent(ComponentToPin))
23   Если (FindResult == Pin)
25     Вызывает UE_LOGF(LogAR, Warning, "OnPinComponentToARPin: Component %ls is already pinned to pin %ls.  Doing nothing.", *ComponentToPin->GetReadableName(), *Pin->GetDebugName().ToString())
26     Возвращает true
28   Иначе
30     Вызывает UE_LOGF(LogAR, Warning, "OnPinComponentToARPin: Component %ls is pinned to pin %ls. Unpinning it from that pin first.  The pin will not be destroyed.", *ComponentToPin->GetReadableName(), *Pin->GetDebugName().ToString())
31     Вызывает FindResult->SetPinnedComponent(nullptr)
35 Вызывает Pin->SetPinnedComponent(ComponentToPin)
37 Возвращает true
```

<a id="sym-1182991"></a>

## UARTexture::UARTexture

Source/Runtime/AugmentedReality/Private/ARTextures.cpp, строка 7 · function

```
UARTexture::UARTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1182992"></a>

## UARTextureCameraImage::UARTextureCameraImage

Source/Runtime/AugmentedReality/Private/ARTextures.cpp, строка 12 · function

```
UARTextureCameraImage::UARTextureCameraImage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в TextureType значение EARTextureType::CameraImage
```

<a id="sym-1182993"></a>

## UARTextureCameraDepth::UARTextureCameraDepth

Source/Runtime/AugmentedReality/Private/ARTextures.cpp, строка 18 · function

```
UARTextureCameraDepth::UARTextureCameraDepth(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в TextureType значение EARTextureType::CameraDepth
```

<a id="sym-1182994"></a>

## UAREnvironmentCaptureProbeTexture::UAREnvironmentCaptureProbeTexture

Source/Runtime/AugmentedReality/Private/ARTextures.cpp, строка 24 · function

```
UAREnvironmentCaptureProbeTexture::UAREnvironmentCaptureProbeTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–28

```
25 Инициализирует — : Super(ObjectInitializer) , TextureType(EARTextureType::EnvironmentCapture)
27 Пустое тело функции.
```

<a id="sym-1182995"></a>

## FARTraceResult::FARTraceResult

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 14 · function

```
FARTraceResult::FARTraceResult()
```

AST · строки 14–18

```
15 Инициализирует — : FARTraceResult(nullptr, 0.0f, EARLineTraceChannels::None, FTransform(), nullptr)
16 Пустое тело функции.
```

<a id="sym-1182996"></a>

## FARTraceResult::FARTraceResult

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 21 · function

```
FARTraceResult::FARTraceResult(const TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> & InARSystem,float InDistanceFromCamera,EARLineTraceChannels InTraceChannel,const FTransform & InLocalTransform,UARTrackedGeometry * InTrackedGeometry)
```

AST · строки 21–29

```
22 Инициализирует — : DistanceFromCamera(InDistanceFromCamera) , TraceChannel(InTraceChannel) , LocalTransform(InLocalTransform) , TrackedGeometry(InTrackedGeometry) , ARSystem(InARSystem)
27 Пустое тело функции.
```

<a id="sym-1182997"></a>

## FARTraceResult::GetDistanceFromCamera

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 31 · function

```
float FARTraceResult::GetDistanceFromCamera() const
```

AST · строки 31–34

```
33 Возвращает DistanceFromCamera
```

<a id="sym-1182998"></a>

## FARTraceResult::SetLocalToWorldTransform

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 36 · function

```
void FARTraceResult::SetLocalToWorldTransform(const FTransform & LocalToWorldTransform)
```

AST · строки 36–41

```
38 Объявляет — const auto TrackingToWorldTransform = ARSystem->GetXRTrackingSystem()->GetTrackingToWorldTransform();
39 Объявляет — const auto AlignmentTransform = ARSystem->GetAlignmentTransform();
40 Записывает в LocalTransform значение LocalToWorldTransform * TrackingToWorldTransform.Inverse() * AlignmentTransform.Inverse()
```

<a id="sym-1182999"></a>

## FARTraceResult::GetLocalToTrackingTransform

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 43 · function

```
FTransform FARTraceResult::GetLocalToTrackingTransform() const
```

AST · строки 43–46

```
45 Возвращает LocalTransform * ARSystem->GetAlignmentTransform()
```

<a id="sym-1183000"></a>

## FARTraceResult::GetLocalToWorldTransform

Source/Runtime/AugmentedReality/Private/ARTraceResult.cpp, строка 48 · function

```
FTransform FARTraceResult::GetLocalToWorldTransform() const
```

AST · строки 48–51

```
50 Возвращает GetLocalToTrackingTransform() * ARSystem->GetXRTrackingSystem()->GetTrackingToWorldTransform()
```

