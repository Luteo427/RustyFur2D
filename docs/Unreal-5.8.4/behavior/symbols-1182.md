# Записи 1181001–1182000

[По модулям](README.md) · [Предыдущий том](symbols-1181.md) · [Следующий том](symbols-1183.md)

<a id="sym-1181001"></a>

## Audio::FAudioRenderSchedulerTesterImpl::FTestStep::FTestStep

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 19 · function

```
Audio::FAudioRenderSchedulerTesterImpl::FTestStep::FTestStep(FAudioRenderSchedulerTesterImpl & InOwner,int InId)
```

AST · строки 19–23

```
19 Инициализирует — : Owner(InOwner), Id(InId)
22 Пустое тело функции.
```

<a id="sym-1181002"></a>

## Audio::FAudioRenderSchedulerTesterImpl::FTestStep::DoRenderStep

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 26 · function

```
void Audio::FAudioRenderSchedulerTesterImpl::FTestStep::DoRenderStep()
```

AST · строки 26–30

```
28 Объявляет — FScopeLock Lock(&Owner.ResultsLock);
29 Вызывает Owner.Results.Add(Id)
```

<a id="sym-1181003"></a>

## Audio::FAudioRenderSchedulerTesterImpl::FTestStep::GetRenderStepName

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 32 · function

```
const TCHAR * Audio::FAudioRenderSchedulerTesterImpl::FTestStep::GetRenderStepName()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("")
```

<a id="sym-1181004"></a>

## Audio::FAudioRenderSchedulerTesterImpl::AddStep

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 47 · function

```
void Audio::FAudioRenderSchedulerTesterImpl::AddStep(int Id)
```

AST · строки 47–54

```
49 Если (!Steps.Contains(Id))
51   Вызывает Steps.Emplace(Id, MakeUnique<FTestStep>(*this, Id))
52   Вызывает Scheduler.AddStep(FAudioRenderStepId::FromWaveInstancePlayOrder(Id), Steps[Id].Get())
```

<a id="sym-1181005"></a>

## Audio::FAudioRenderSchedulerTesterImpl::AddDependency

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 56 · function

```
void Audio::FAudioRenderSchedulerTesterImpl::AddDependency(int FirstStep,int SecondStep)
```

AST · строки 56–59

```
58 Вызывает Scheduler.AddDependency(FAudioRenderStepId::FromWaveInstancePlayOrder(FirstStep), FAudioRenderStepId::FromWaveInstancePlayOrder(SecondStep))
```

<a id="sym-1181006"></a>

## Audio::FAudioRenderSchedulerTesterImpl::RemoveDependency

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 61 · function

```
void Audio::FAudioRenderSchedulerTesterImpl::RemoveDependency(int FirstStep,int SecondStep)
```

AST · строки 61–64

```
63 Вызывает Scheduler.RemoveDependency(FAudioRenderStepId::FromWaveInstancePlayOrder(FirstStep), FAudioRenderStepId::FromWaveInstancePlayOrder(SecondStep))
```

<a id="sym-1181007"></a>

## Audio::FAudioRenderSchedulerTesterImpl::Run

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 66 · function

```
TArray<int> Audio::FAudioRenderSchedulerTesterImpl::Run()
```

AST · строки 66–71

```
68 Вызывает Results.Reset()
69 Вызывает Scheduler.RenderBlock(false)
70 Возвращает Results
```

<a id="sym-1181008"></a>

## IAudioRenderSchedulerTester::Create

Source/Runtime/AudioMixer/Private/AudioRenderSchedulerTester.cpp, строка 75 · function

```
TUniquePtr<IAudioRenderSchedulerTester> IAudioRenderSchedulerTester::Create()
```

AST · строки 75–78

```
77 Возвращает MakeUnique<Audio::FAudioRenderSchedulerTesterImpl>()
```

<a id="sym-1181009"></a>

## USynthSound::USynthSound

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 13 · function

```
USynthSound::USynthSound(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1181010"></a>

## USynthSound::Init

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 18 · function

```
void USynthSound::Init(USynthComponent * InSynthComponent,const int32 InNumChannels,const int32 InSampleRate,const int32 InCallbackSize)
```

AST · строки 18–31

```
20 Вызывает check(InSynthComponent)
22 Записывает в OwningSynthComponent значение InSynthComponent
23 Записывает в VirtualizationMode значение EVirtualizationMode::PlayWhenSilent
24 Записывает в NumChannels значение InNumChannels
25 Записывает в NumSamplesToGeneratePerCallback значение InCallbackSize
26 Записывает в bCanProcessAsync значение true
28 Записывает в Duration значение INDEFINITELY_LOOPING_DURATION
29 Записывает в bLooping значение true
30 Записывает в SampleRate значение InSampleRate
```

<a id="sym-1181011"></a>

## USynthSound::StartOnAudioDevice

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 33 · function

```
void USynthSound::StartOnAudioDevice(FAudioDevice * InAudioDevice)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1181012"></a>

## USynthSound::OnBeginGenerate

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 37 · function

```
void USynthSound::OnBeginGenerate()
```

AST · строки 37–43

```
39 Если (ensure(OwningSynthComponent.IsValid()))
41   Вызывает OwningSynthComponent->OnBeginGenerate()
```

<a id="sym-1181013"></a>

## USynthSound::OnGeneratePCMAudio

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 45 · function

```
int32 USynthSound::OnGeneratePCMAudio(TArray<uint8> & OutAudio,int32 NumSamples)
```

AST · строки 45–62

```
47 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
49 Вызывает OutAudio.Reset()
52 Вызывает OutAudio.AddZeroed(NumSamples * sizeof(float))
55 Если (!OwningSynthComponent.IsValid())
57   Возвращает 0
60 Возвращает OwningSynthComponent->OnGeneratePCMAudio((float*)OutAudio.GetData(), NumSamples)
```

<a id="sym-1181014"></a>

## USynthSound::OnEndGenerate

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 64 · function

```
void USynthSound::OnEndGenerate()
```

AST · строки 64–71

```
67 Если (OwningSynthComponent.IsValid())
69   Вызывает OwningSynthComponent->OnEndGenerate()
```

<a id="sym-1181015"></a>

## USynthSound::CreateSoundGenerator

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 73 · function

```
ISoundGeneratorPtr USynthSound::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 73–80

```
75 Если (OwningSynthComponent.IsValid())
77   Возвращает OwningSynthComponent->CreateSoundGeneratorInternal(InParams)
79 Возвращает nullptr
```

<a id="sym-1181016"></a>

## USynthSound::GetGeneratedPCMDataFormat

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 82 · function

```
Audio::EAudioMixerStreamDataFormat::Type USynthSound::GetGeneratedPCMDataFormat() const
```

AST · строки 82–86

```
85 Возвращает Audio::EAudioMixerStreamDataFormat::Float
```

<a id="sym-1181017"></a>

## USynthComponent::USynthComponent

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 88 · function

```
USynthComponent::USynthComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–113

```
89 Инициализирует — : Super(ObjectInitializer)
91 Записывает в bAutoActivate значение false
93 Записывает в bStopWhenOwnerDestroyed значение true
95 Записывает в bEnableBusSends значение true
96 Записывает в bEnableBaseSubmix значение true
97 Записывает в bEnableSubmixSends значение true
99 Записывает в bNeverNeedsRenderUpdate значение true
100 Записывает в bUseAttachParentBound значение true
102 Записывает в bIsSynthPlaying значение false
103 Записывает в bIsInitialized значение false
104 Записывает в bIsUISound значение false
105 Записывает в bAlwaysPlay значение true
106 Записывает в Synth значение nullptr
108 Записывает в PreferredBufferLength значение DEFAULT_PROCEDURAL_SOUNDWAVE_BUFFER_SIZE
110 Ветка препроцессора — #if WITH_EDITORONLY_DATA
111   Записывает в bVisualizeComponent значение false
```

<a id="sym-1181018"></a>

## USynthComponent::OnAudioComponentEnvelopeValue

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 115 · function

```
void USynthComponent::OnAudioComponentEnvelopeValue(const UAudioComponent * InAudioComponent,const USoundWave * SoundWave,const float EnvelopeValue)
```

AST · строки 115–126

```
117 Если (OnAudioEnvelopeValue.IsBound())
119   Вызывает OnAudioEnvelopeValue.Broadcast(EnvelopeValue)
122 Если (OnAudioEnvelopeValueNative.IsBound())
124   Вызывает OnAudioEnvelopeValueNative.Broadcast(InAudioComponent, EnvelopeValue)
```

<a id="sym-1181019"></a>

## USynthComponent::BeginDestroy

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 128 · function

```
void USynthComponent::BeginDestroy()
```

AST · строки 128–132

```
130 Вызывает Super::BeginDestroy()
131 Вызывает Stop()
```

<a id="sym-1181020"></a>

## USynthComponent::Activate

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 134 · function

```
void USynthComponent::Activate(bool bReset)
```

AST · строки 134–144

```
136 Если (bReset || ShouldActivate())
138   Вызывает Start()
139   Если (IsActive())
141     Вызывает OnComponentActivated.Broadcast(this, bReset)
```

<a id="sym-1181021"></a>

## USynthComponent::Deactivate

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 146 · function

```
void USynthComponent::Deactivate()
```

AST · строки 146–157

```
148 Если (ShouldActivate() == false)
150   Вызывает Stop()
152   Если (!IsActive())
154     Вызывает OnComponentDeactivated.Broadcast(this)
```

<a id="sym-1181022"></a>

## USynthComponent::Initialize

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 159 · function

```
void USynthComponent::Initialize(int32 SampleRateOverride)
```

AST · строки 159–218

```
162 Вызывает CreateAudioComponent()
165 Объявляет — int32 SampleRate = SampleRateOverride;
166 Если (SampleRate == INDEX_NONE)
169   Объявляет — FAudioDevice* AudioDevice = GetAudioDevice();
170   Если (AudioDevice)
172     Записывает в SampleRate значение AudioDevice->SampleRate
177 Если (SampleRate != INDEX_NONE)
179   Ветка препроцессора — #if SYNTH_GENERATOR_TEST_TONE
180     Записывает в NumChannels значение 2
181     Вызывает TestSineLeft.Init(SampleRate, 440.0f, 0.5f)
182     Вызывает TestSineRight.Init(SampleRate, 220.0f, 0.5f)
183     Ветка препроцессора — #else
185       Вызывает Init(SampleRate)
187       Если (NumChannels < 0 || NumChannels > 8)
189         Вызывает UE_LOGF(LogAudioMixer, Error, "Synthesis component '%ls' has set an invalid channel count '%d'.", *GetName(), NumChannels)
192       Записывает в NumChannels значение FMath::Clamp(NumChannels, 1, 8)
195   Если (!Synth)
197     Записывает в Synth значение NewObject<USynthSound>()
201   Записывает в Synth->SourceEffectChain значение SourceEffectChain
202   Записывает в Synth->SoundSubmixObject значение SoundSubmix
203   Записывает в Synth->SoundSubmixSends значение SoundSubmixSends
204   Записывает в Synth->BusSends значение BusSends
205   Записывает в Synth->PreEffectBusSends значение PreEffectBusSends
206   Записывает в Synth->bEnableBusSends значение bEnableBusSends
207   Записывает в Synth->bEnableBaseSubmix значение bEnableBaseSubmix
208   Записывает в Synth->bEnableSubmixSends значение bEnableSubmixSends
210   Вызывает Synth->Init(this, NumChannels, SampleRate, PreferredBufferLength)
213   Если (FAudioDevice* AudioDevice = GetAudioDevice())
215     Вызывает Synth->StartOnAudioDevice(AudioDevice)
```

<a id="sym-1181023"></a>

## USynthComponent::GetAudioComponent

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 220 · function

```
UAudioComponent * USynthComponent::GetAudioComponent()
```

AST · строки 220–223

```
222 Возвращает AudioComponent
```

<a id="sym-1181024"></a>

## USynthComponent::CreateAudioComponent

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 225 · function

```
void USynthComponent::CreateAudioComponent()
```

AST · строки 225–278

```
227 Если (!AudioComponent)
230   Записывает в AudioComponent значение NewObject<UAudioComponent>(this, NAME_None, RF_Transactional | RF_Transient | RF_TextExportTransient)
231   Записывает в AudioComponent->CreationMethod значение CreationMethod
233   Вызывает AudioComponent->OnAudioSingleEnvelopeValueNative.AddUObject(this, &USynthComponent::OnAudioComponentEnvelopeValue)
235   Если (!AudioComponent->GetAttachParent() && !AudioComponent->IsAttachedTo(this))
237     Объявляет — AActor* Owner = GetOwner();
240     Если (!Owner || !Owner->GetWorld())
244       Если (UWorld* World = GetWorld())
246         Вызывает AudioComponent->RegisterComponentWithWorld(World)
247         Вызывает AudioComponent->AttachToComponent(this, FAttachmentTransformRules::KeepRelativeTransform)
249       Иначе
251         Вызывает AudioComponent->SetupAttachment(this)
254     Иначе
256       Вызывает AudioComponent->AttachToComponent(this, FAttachmentTransformRules::KeepRelativeTransform)
257       Вызывает AudioComponent->RegisterComponent()
262 Если (AudioComponent)
264   Записывает в AudioComponent->bAutoActivate значение false
265   Записывает в AudioComponent->bStopWhenOwnerDestroyed значение true
266   Записывает в AudioComponent->bShouldRemainActiveIfDropped значение true
267   Записывает в AudioComponent->Mobility значение EComponentMobility::Movable
269   Ветка препроцессора — #if WITH_EDITORONLY_DATA
270     Записывает в AudioComponent->bVisualizeComponent значение false
274   Записывает в AudioComponent->EnvelopeFollowerAttackTime значение EnvelopeFollowerAttackTime
275   Записывает в AudioComponent->EnvelopeFollowerReleaseTime значение EnvelopeFollowerReleaseTime
276   Записывает в AudioComponent->bAlwaysPlay значение bAlwaysPlay
```

<a id="sym-1181025"></a>

## USynthComponent::OnRegister

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 280 · function

```
void USynthComponent::OnRegister()
```

AST · строки 280–285

```
282 Вызывает CreateAudioComponent()
284 Вызывает Super::OnRegister()
```

<a id="sym-1181026"></a>

## USynthComponent::OnUnregister

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 287 · function

```
void USynthComponent::OnUnregister()
```

AST · строки 287–316

```
290 Вызывает Super::OnUnregister()
295 Объявляет — AActor* Owner = GetOwner();
296 Если (!Owner || bStopWhenOwnerDestroyed)
298   Вызывает Stop()
302 Если (AudioComponent && !AudioComponent->IsBeingDestroyed())
304   Если (Owner && Owner->GetWorld())
306     Вызывает AudioComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
307     Вызывает AudioComponent->UnregisterComponent()
309   Вызывает AudioComponent->DestroyComponent()
310   Записывает в AudioComponent значение nullptr
315 Вызывает SoundGenerator.Reset()
```

<a id="sym-1181027"></a>

## USynthComponent::EndPlay

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 318 · function

```
void USynthComponent::EndPlay(const EEndPlayReason::Type Reason)
```

AST · строки 318–327

```
320 Вызывает Super::EndPlay(Reason)
322 Если (GetOwner() && (Reason == EEndPlayReason::LevelTransition || Reason == EEndPlayReason::RemovedFromWorld || Reason == EEndPlayReason::Destroyed))
325   Вызывает Stop()
```

<a id="sym-1181028"></a>

## USynthComponent::GetSoundClass

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 329 · function

```
USoundClass * USynthComponent::GetSoundClass()
```

AST · строки 329–343

```
331 Если (SoundClass)
333   Возвращает SoundClass
336 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
337 Если (ensure(AudioSettings))
339   Возвращает AudioSettings->GetDefaultSoundClass()
342 Возвращает nullptr
```

<a id="sym-1181029"></a>

## USynthComponent::IsReadyForOwnerToAutoDestroy

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 345 · function

```
bool USynthComponent::IsReadyForOwnerToAutoDestroy() const
```

AST · строки 345–350

```
347 Объявляет — const bool bIsAudioComponentReadyForDestroy = !AudioComponent || (AudioComponent && !AudioComponent->IsPlaying());
348 Объявляет — const bool bIsSynthSoundReadyForDestroy = !Synth || !Synth->IsGeneratingAudio();
349 Возвращает bIsAudioComponentReadyForDestroy && bIsSynthSoundReadyForDestroy
```

<a id="sym-1181030"></a>

## USynthComponent::PostEditChangeProperty

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 353 · function

```
void USynthComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 353–366

```
355 Если (IsActive())
358   Объявляет — const bool bWasAutoDestroy = bAutoDestroy;
359   Записывает в bAutoDestroy значение false
360   Вызывает Stop()
361   Записывает в bAutoDestroy значение bWasAutoDestroy
362   Вызывает Start()
365 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1181031"></a>

## USynthComponent::PostLoad

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 370 · function

```
void USynthComponent::PostLoad()
```

AST · строки 370–380

```
372 Вызывает Super::PostLoad()
373 Если (bOutputToBusOnly_DEPRECATED)
375   Записывает в bEnableBusSends значение true
376   Записывает в bEnableBaseSubmix значение !bOutputToBusOnly_DEPRECATED
377   Записывает в bEnableSubmixSends значение !bOutputToBusOnly_DEPRECATED
378   Записывает в bOutputToBusOnly_DEPRECATED значение false
```

<a id="sym-1181032"></a>

## USynthComponent::Serialize

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 383 · function

```
void USynthComponent::Serialize(FArchive & Ar)
```

AST · строки 383–398

```
385 Вызывает Super::Serialize(Ar)
387 Ветка препроцессора — #if WITH_EDITORONLY_DATA
388   Если (Ar.IsLoading())
390     Если (ConcurrencySettings_DEPRECATED != nullptr)
392       Вызывает ConcurrencySet.Add(ConcurrencySettings_DEPRECATED)
393       Записывает в ConcurrencySettings_DEPRECATED значение nullptr
```

<a id="sym-1181033"></a>

## USynthComponent::PumpPendingMessages

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 400 · function

```
void USynthComponent::PumpPendingMessages()
```

AST · строки 400–407

```
402 Объявляет — TFunction<void()> Command;
403 Цикл с условием — while (CommandQueue.Dequeue(Command))
405   Вызывает Command()
```

<a id="sym-1181034"></a>

## USynthComponent::GetAudioDevice

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 409 · function

```
FAudioDevice * USynthComponent::GetAudioDevice() const
```

AST · строки 409–425

```
412 Если (UWorld* World = GetWorld())
414   Возвращает World->AudioDeviceHandle.GetAudioDevice()
418 Если (AudioComponent)
420   Возвращает AudioComponent->GetAudioDevice()
424 Возвращает nullptr
```

<a id="sym-1181035"></a>

## USynthComponent::OnGeneratePCMAudio

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 427 · function

```
int32 USynthComponent::OnGeneratePCMAudio(float * GeneratedPCMData,int32 NumSamples)
```

AST · строки 427–441

```
429 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
431 Вызывает PumpPendingMessages()
433 Вызывает check(NumSamples > 0)
436 Если (bIsSynthPlaying)
438   Возвращает OnGenerateAudio(GeneratedPCMData, NumSamples)
440 Возвращает NumSamples
```

<a id="sym-1181036"></a>

## USynthComponent::Start

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 443 · function

```
void USynthComponent::Start()
```

AST · строки 443–491

```
446 Если (IsActive())
448   Завершает вызов без значения
452 Вызывает Initialize()
457 Если (!Synth)
459   Завершает вызов без значения
462 Если (AudioComponent)
465   Записывает в AudioComponent->AttenuationSettings значение AttenuationSettings
466   Записывает в AudioComponent->bOverrideAttenuation значение bOverrideAttenuation
467   Записывает в AudioComponent->bIsUISound значение bIsUISound
468   Записывает в AudioComponent->bIsPreviewSound значение bIsPreviewSound
469   Записывает в AudioComponent->bAllowSpatialization значение bAllowSpatialization
470   Записывает в AudioComponent->ConcurrencySet значение ConcurrencySet
471   Записывает в AudioComponent->AttenuationOverrides значение AttenuationOverrides
472   Записывает в AudioComponent->SoundClassOverride значение SoundClass
473   Записывает в AudioComponent->EnvelopeFollowerAttackTime значение EnvelopeFollowerAttackTime
474   Записывает в AudioComponent->EnvelopeFollowerReleaseTime значение EnvelopeFollowerReleaseTime
475   Записывает в AudioComponent->ModulationRouting значение ModulationRouting
478   Записывает в Synth->AttenuationSettings значение AttenuationSettings
479   Записывает в Synth->SourceEffectChain значение SourceEffectChain
480   Записывает в Synth->SoundSubmixObject значение SoundSubmix
481   Записывает в Synth->SoundSubmixSends значение SoundSubmixSends
484   Вызывает AudioComponent->SetSound(Synth)
485   Вызывает AudioComponent->Play(0)
487   Вызывает SetActiveFlag(AudioComponent->IsActive())
489   Записывает в bIsSynthPlaying значение true
```

<a id="sym-1181037"></a>

## USynthComponent::Stop

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 493 · function

```
void USynthComponent::Stop()
```

AST · строки 493–509

```
495 Если (IsActive())
497   Если (AudioComponent)
499     Вызывает AudioComponent->Stop()
501     Если (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice())
503       Вызывает AudioDevice->StopSoundsUsingResource(Synth)
507   Вызывает SetActiveFlag(false)
```

<a id="sym-1181038"></a>

## USynthComponent::IsPlaying

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 511 · function

```
bool USynthComponent::IsPlaying() const
```

AST · строки 511–514

```
513 Возвращает AudioComponent && AudioComponent->IsPlaying()
```

<a id="sym-1181039"></a>

## USynthComponent::SetVolumeMultiplier

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 516 · function

```
void USynthComponent::SetVolumeMultiplier(float VolumeMultiplier)
```

AST · строки 516–522

```
518 Если (AudioComponent)
520   Вызывает AudioComponent->SetVolumeMultiplier(VolumeMultiplier)
```

<a id="sym-1181040"></a>

## USynthComponent::SetSubmixSend

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 524 · function

```
void USynthComponent::SetSubmixSend(USoundSubmixBase * Submix,float SendLevel)
```

AST · строки 524–530

```
526 Если (AudioComponent)
528   Вызывает AudioComponent->SetSubmixSend(Submix, SendLevel)
```

<a id="sym-1181041"></a>

## USynthComponent::SetSourceBusSendPreEffect

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 532 · function

```
void USynthComponent::SetSourceBusSendPreEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

AST · строки 532–538

```
534 Если (AudioComponent)
536   Вызывает AudioComponent->SetSourceBusSendPreEffect(SoundSourceBus, SourceBusSendLevel)
```

<a id="sym-1181042"></a>

## USynthComponent::SetSourceBusSendPostEffect

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 540 · function

```
void USynthComponent::SetSourceBusSendPostEffect(USoundSourceBus * SoundSourceBus,float SourceBusSendLevel)
```

AST · строки 540–546

```
542 Если (AudioComponent)
544   Вызывает AudioComponent->SetSourceBusSendPostEffect(SoundSourceBus, SourceBusSendLevel)
```

<a id="sym-1181043"></a>

## USynthComponent::SetAudioBusSendPreEffect

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 548 · function

```
void USynthComponent::SetAudioBusSendPreEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

AST · строки 548–554

```
550 Если (AudioComponent)
552   Вызывает AudioComponent->SetAudioBusSendPreEffect(AudioBus, AudioBusSendLevel)
```

<a id="sym-1181044"></a>

## USynthComponent::SetAudioBusSendPostEffect

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 556 · function

```
void USynthComponent::SetAudioBusSendPostEffect(UAudioBus * AudioBus,float AudioBusSendLevel)
```

AST · строки 556–562

```
558 Если (AudioComponent)
560   Вызывает AudioComponent->SetAudioBusSendPostEffect(AudioBus, AudioBusSendLevel)
```

<a id="sym-1181045"></a>

## USynthComponent::SetLowPassFilterEnabled

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 564 · function

```
void USynthComponent::SetLowPassFilterEnabled(bool InLowPassFilterEnabled)
```

AST · строки 564–570

```
566 Если (AudioComponent)
568   Вызывает AudioComponent->SetLowPassFilterEnabled(InLowPassFilterEnabled)
```

<a id="sym-1181046"></a>

## USynthComponent::SetLowPassFilterFrequency

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 572 · function

```
void USynthComponent::SetLowPassFilterFrequency(float InLowPassFilterFrequency)
```

AST · строки 572–578

```
574 Если (AudioComponent)
576   Вызывает AudioComponent->SetLowPassFilterFrequency(InLowPassFilterFrequency)
```

<a id="sym-1181047"></a>

## USynthComponent::SetOutputToBusOnly

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 580 · function

```
void USynthComponent::SetOutputToBusOnly(bool bInOutputToBusOnly)
```

AST · строки 580–586

```
582 Если (AudioComponent)
584   Вызывает AudioComponent->SetOutputToBusOnly(bInOutputToBusOnly)
```

<a id="sym-1181048"></a>

## USynthComponent::FadeIn

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 588 · function

```
void USynthComponent::FadeIn(float FadeInDuration,float FadeVolumeLevel,float StartTime,const EAudioFaderCurve FadeCurve) const
```

AST · строки 588–594

```
590 Если (AudioComponent)
592   Вызывает AudioComponent->FadeIn(FadeInDuration, FadeVolumeLevel, StartTime, FadeCurve)
```

<a id="sym-1181049"></a>

## USynthComponent::FadeOut

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 596 · function

```
void USynthComponent::FadeOut(float FadeOutDuration,float FadeVolumeLevel,const EAudioFaderCurve FadeCurve) const
```

AST · строки 596–602

```
598 Если (AudioComponent)
600   Вызывает AudioComponent->FadeOut(FadeOutDuration, FadeVolumeLevel, FadeCurve)
```

<a id="sym-1181050"></a>

## USynthComponent::AdjustVolume

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 604 · function

```
void USynthComponent::AdjustVolume(float AdjustVolumeDuration,float AdjustVolumeLevel,const EAudioFaderCurve FadeCurve) const
```

AST · строки 604–610

```
606 Если (AudioComponent)
608   Вызывает AudioComponent->AdjustVolume(AdjustVolumeDuration, AdjustVolumeLevel, FadeCurve)
```

<a id="sym-1181051"></a>

## USynthComponent::SetModulationRouting

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 612 · function

```
void USynthComponent::SetModulationRouting(const TSet<USoundModulatorBase * > & Modulators,const EModulationDestination Destination,const EModulationRouting RoutingMethod)
```

AST · строки 612–618

```
614 Если (AudioComponent)
616   Вызывает AudioComponent->SetModulationRouting(Modulators, Destination, RoutingMethod)
```

<a id="sym-1181052"></a>

## USynthComponent::GetModulators

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 620 · function

```
TSet<USoundModulatorBase * > USynthComponent::GetModulators(const EModulationDestination Destination)
```

AST · строки 620–628

```
622 Если (AudioComponent)
624   Возвращает AudioComponent->GetModulators(Destination)
627 Возвращает TSet<USoundModulatorBase*>()
```

<a id="sym-1181053"></a>

## USynthComponent::SynthCommand

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 630 · function

```
void USynthComponent::SynthCommand(TFunction<void ()> Command)
```

AST · строки 630–640

```
632 Если (SoundGenerator.IsValid())
634   Вызывает UE_LOGF(LogAudioMixer, Error, "Synthesis component '%ls' has implemented a sound generator interface. Do not call SynthCommand on the USynthComponent).", *GetName())
636 Иначе
638   Вызывает CommandQueue.Enqueue(MoveTemp(Command))
```

<a id="sym-1181054"></a>

## USynthComponent::CreateSoundGeneratorInternal

Source/Runtime/AudioMixer/Private/Components/SynthComponent.cpp, строка 642 · function

```
ISoundGeneratorPtr USynthComponent::CreateSoundGeneratorInternal(const FSoundGeneratorInitParams & InParams)
```

AST · строки 642–646

```
644 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
645 Возвращает SoundGenerator = CreateSoundGenerator(InParams)
```

<a id="sym-1181055"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixDynamics)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1181056"></a>

## FSubmixEffectDynamicsProcessor::FSubmixEffectDynamicsProcessor

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 26 · function

```
FSubmixEffectDynamicsProcessor::FSubmixEffectDynamicsProcessor()
```

AST · строки 26–30

```
28 Записывает в DeviceCreatedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddRaw(this, &FSubmixEffectDynamicsProcessor::OnDeviceCreated)
29 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &FSubmixEffectDynamicsProcessor::OnDeviceDestroyed)
```

<a id="sym-1181057"></a>

## FSubmixEffectDynamicsProcessor::~FSubmixEffectDynamicsProcessor

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 32 · function

```
FSubmixEffectDynamicsProcessor::~FSubmixEffectDynamicsProcessor()
```

AST · строки 32–38

```
34 Вызывает ResetKey()
36 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
37 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-1181058"></a>

## FSubmixEffectDynamicsProcessor::GetDeviceId

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 40 · function

```
Audio::FDeviceId FSubmixEffectDynamicsProcessor::GetDeviceId() const
```

AST · строки 40–43

```
42 Возвращает DeviceId
```

<a id="sym-1181059"></a>

## FSubmixEffectDynamicsProcessor::Init

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 45 · function

```
void FSubmixEffectDynamicsProcessor::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 45–82

```
47 Объявляет — static const int32 ProcessorScratchNumChannels = 8;
49 Вызывает DynamicsProcessor.Init(InitData.SampleRate, ProcessorScratchNumChannels)
51 Записывает в DeviceId значение InitData.DeviceID
53 Если (USubmixEffectDynamicsProcessorPreset* ProcPreset = Cast<USubmixEffectDynamicsProcessorPreset>(Preset.Get()))
55   Выбор ветви — switch (ProcPreset->Settings.KeySource)
57     Ветка ESubmixEffectDynamicsKeySource::AudioBus
59       Если (UAudioBus* AudioBus = ProcPreset->Settings.ExternalAudioBus)
61         Вызывает KeySource.Update(ESubmixEffectDynamicsKeySource::AudioBus, AudioBus->GetUniqueID(), static_cast<int32>(AudioBus->AudioBusChannels) + 1)
64       Выходит из ближайшего цикла или switch — break;
66     Ветка ESubmixEffectDynamicsKeySource::Submix
68       Если (USoundSubmix* Submix = ProcPreset->Settings.ExternalSubmix)
70         Вызывает KeySource.Update(ESubmixEffectDynamicsKeySource::Submix, Submix->GetUniqueID())
73       Выходит из ближайшего цикла или switch — break;
75     Ветка default
79       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1181060"></a>

## FSubmixEffectDynamicsProcessor::ResetKey

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 84 · function

```
void FSubmixEffectDynamicsProcessor::ResetKey()
```

Передаёт управление KeySource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает KeySource.Reset()
```

<a id="sym-1181061"></a>

## FSubmixEffectDynamicsProcessor::OnPresetChanged

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 89 · function

```
void FSubmixEffectDynamicsProcessor::OnPresetChanged()
```

AST · строки 89–158

```
91 Вызывает GET_EFFECT_SETTINGS(SubmixEffectDynamicsProcessor)
93 Записывает в bBypass значение Settings.bBypass
95 Выбор ветви — switch (Settings.DynamicsProcessorType)
97   Ветка default
98   Ветка ESubmixEffectDynamicsProcessorType::Compressor
99     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Compressor)
100     Выходит из ближайшего цикла или switch — break;
102   Ветка ESubmixEffectDynamicsProcessorType::Limiter
103     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Limiter)
104     Выходит из ближайшего цикла или switch — break;
106   Ветка ESubmixEffectDynamicsProcessorType::Expander
107     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Expander)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка ESubmixEffectDynamicsProcessorType::Gate
111     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::Gate)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ESubmixEffectDynamicsProcessorType::UpwardsCompressor
115     Вызывает DynamicsProcessor.SetProcessingMode(Audio::EDynamicsProcessingMode::UpwardsCompressor)
116     Выходит из ближайшего цикла или switch — break;
119 Выбор ветви — switch (Settings.PeakMode)
121   Ветка default
122   Ветка ESubmixEffectDynamicsPeakMode::MeanSquared
123     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::MeanSquared)
124     Выходит из ближайшего цикла или switch — break;
126   Ветка ESubmixEffectDynamicsPeakMode::RootMeanSquared
127     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::RootMeanSquared)
128     Выходит из ближайшего цикла или switch — break;
130   Ветка ESubmixEffectDynamicsPeakMode::Peak
131     Вызывает DynamicsProcessor.SetPeakMode(Audio::EPeakMode::Peak)
132     Выходит из ближайшего цикла или switch — break;
135 Вызывает DynamicsProcessor.SetLookaheadMsec(Settings.LookAheadMsec)
136 Вызывает DynamicsProcessor.SetAttackTime(Settings.AttackTimeMsec)
137 Вызывает DynamicsProcessor.SetReleaseTime(Settings.ReleaseTimeMsec)
138 Вызывает DynamicsProcessor.SetThreshold(Settings.ThresholdDb)
139 Вызывает DynamicsProcessor.SetRatio(Settings.Ratio)
140 Вызывает DynamicsProcessor.SetKneeBandwidth(Settings.KneeBandwidthDb)
141 Вызывает DynamicsProcessor.SetInputGain(Settings.InputGainDb)
142 Вызывает DynamicsProcessor.SetOutputGain(Settings.OutputGainDb)
143 Вызывает DynamicsProcessor.SetAnalogMode(Settings.bAnalogMode)
145 Вызывает DynamicsProcessor.SetKeyAudition(Settings.bKeyAudition)
146 Вызывает DynamicsProcessor.SetKeyGain(Settings.KeyGainDb)
147 Вызывает DynamicsProcessor.SetKeyHighshelfCutoffFrequency(Settings.KeyHighshelf.Cutoff)
148 Вызывает DynamicsProcessor.SetKeyHighshelfEnabled(Settings.KeyHighshelf.bEnabled)
149 Вызывает DynamicsProcessor.SetKeyHighshelfGain(Settings.KeyHighshelf.GainDb)
150 Вызывает DynamicsProcessor.SetKeyLowshelfCutoffFrequency(Settings.KeyLowshelf.Cutoff)
151 Вызывает DynamicsProcessor.SetKeyLowshelfEnabled(Settings.KeyLowshelf.bEnabled)
152 Вызывает DynamicsProcessor.SetKeyLowshelfGain(Settings.KeyLowshelf.GainDb)
154 Операция — static_assert(static_cast<int32>(ESubmixEffectDynamicsChannelLinkMode::Count) == static_cast<int32>(Audio::EDynamicsProcessorChannelLinkMode::Count), "Enumerations must match");
155 Вызывает DynamicsProcessor.SetChannelLinkMode(static_cast<Audio::EDynamicsProcessorChannelLinkMode>(Settings.LinkMode))
157 Вызывает UpdateKeyFromSettings(Settings)
```

<a id="sym-1181062"></a>

## FSubmixEffectDynamicsProcessor::GetMixerDevice

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 160 · function

```
Audio::FMixerDevice * FSubmixEffectDynamicsProcessor::GetMixerDevice()
```

AST · строки 160–168

```
162 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
164   Возвращает static_cast<Audio::FMixerDevice*>(DeviceManager->GetAudioDeviceRaw(DeviceId))
167 Возвращает nullptr
```

<a id="sym-1181063"></a>

## FSubmixEffectDynamicsProcessor::UpdateKeySourcePatch

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 170 · function

```
bool FSubmixEffectDynamicsProcessor::UpdateKeySourcePatch()
```

AST · строки 170–276

```
172 Объявляет — using namespace Audio;
176 Если (KeySource.GetType() == ESubmixEffectDynamicsKeySource::Default)
178   Возвращает false
182 Объявляет — const uint32 ObjectId = KeySource.GetObjectId();
183 Если (ObjectId == INDEX_NONE)
185   Возвращает false
192 Объявляет — FMixerDevice* MixerDevice = GetMixerDevice();
193 Если (!MixerDevice)
195   Возвращает false
202 Выбор ветви — switch (KeySource.GetType())
204   Ветка ESubmixEffectDynamicsKeySource::AudioBus
206     Если (UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>())
210       Если (KeySource.Patch.IsValid() && !KeySource.Patch->IsInputStale())
212         Возвращает true
215       Объявляет — const int32 NumFrames = MixerDevice->GetNumOutputFrames();
216       Объявляет — const int32 NumChannels = KeySource.GetNumChannels();
217       Объявляет — const FAudioBusKey BusKey(ObjectId);
220       Объявляет — const FString SubmixEffectDynamicsKeySourceAudioBusName = FString::Format(TEXT("_SubmixEffectDynamicsKeySourceId_{0}"), { ObjectId });
221       Вызывает AudioBusSubsystem->StartAudioBus(BusKey, SubmixEffectDynamicsKeySourceAudioBusName, NumChannels, /*bInIsAutomatic=*/false)
224       Записывает в KeySource.Patch значение AudioBusSubsystem->AddPatchOutputForAudioBus(BusKey, NumFrames, NumChannels)
228       Вызывает DynamicsProcessor.SetKeyNumChannels(NumChannels)
231       Возвращает KeySource.Patch.IsValid() && !KeySource.Patch->IsInputStale()
234     Выходит из ближайшего цикла или switch — break;
236   Ветка ESubmixEffectDynamicsKeySource::Submix
238     Если (const FMixerSubmixPtr SubmixPtr = MixerDevice->FindSubmixInstanceByObjectId(ObjectId); SubmixPtr.IsValid())
240       Объявляет — const int32 NumSubmixChannels = SubmixPtr->GetNumOutputChannels();
244       Если (KeySource.Patch.IsValid() && !KeySource.Patch->IsInputStale() && KeySource.GetNumChannels() == NumSubmixChannels)
247         Возвращает true
251       Вызывает KeySource.SetNumChannels(NumSubmixChannels)
254       Записывает в KeySource.Patch значение MixerDevice->AddPatchForSubmix(ObjectId, 1.0f /* PatchGain */)
258       Вызывает DynamicsProcessor.SetKeyNumChannels(NumSubmixChannels)
261       Возвращает KeySource.Patch.IsValid() && !KeySource.Patch->IsInputStale()
264     Выходит из ближайшего цикла или switch — break;
266   Ветка ESubmixEffectDynamicsKeySource::Default
267   Ветка default
269     Вызывает checkNoEntry()
271     Выходит из ближайшего цикла или switch — break;
275 Возвращает false
```

<a id="sym-1181064"></a>

## FSubmixEffectDynamicsProcessor::OnProcessAudio

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 278 · function

```
void FSubmixEffectDynamicsProcessor::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 278–356

```
280 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixDynamics)
281 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixDynamics)
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSubmixEffectDynamicsProcessor::OnProcessAudio)
284 Вызывает ensure(InData.NumChannels == OutData.NumChannels)
286 Объявляет — const Audio::FAlignedFloatBuffer& InBuffer = *InData.AudioBuffer;
287 Объявляет — Audio::FAlignedFloatBuffer& OutBuffer = *OutData.AudioBuffer;
289 Если (bBypassSubmixDynamicsProcessor || bBypass)
291   Вызывает FMemory::Memcpy(OutBuffer.GetData(), InBuffer.GetData(), sizeof(float) * InBuffer.Num())
292   Завершает вызов без значения
295 Вызывает AudioExternal.Reset()
298 Если (InData.NumChannels != DynamicsProcessor.GetNumChannels())
300   Вызывает DynamicsProcessor.SetNumChannels(InData.NumChannels)
306 Если (KeySource.GetType() == ESubmixEffectDynamicsKeySource::Default)
308   Если (InData.NumChannels != DynamicsProcessor.GetKeyNumChannels())
310     Вызывает DynamicsProcessor.SetKeyNumChannels(InData.NumChannels)
313 Иначе
317   Объявляет — const bool bPatchIsValid = UpdateKeySourcePatch();
318   Если (!bPatchIsValid)
324     Если (InData.NumChannels != DynamicsProcessor.GetKeyNumChannels())
326       Вызывает DynamicsProcessor.SetKeyNumChannels(InData.NumChannels)
330   Объявляет — const int32 NumKeyChannels = DynamicsProcessor.GetKeyNumChannels();
331   Объявляет — const int32 NumKeySamples = InData.NumFrames * NumKeyChannels;
335   Вызывает AudioExternal.AddZeroed(NumKeySamples)
337   Если (bPatchIsValid)
341     Объявляет — const int32 NumSamplesPopped = KeySource.Patch->PopAudio(AudioExternal.GetData(), AudioExternal.Num(), true /* bUseLatestAudio */);
342     Вызывает ensure(NumSamplesPopped <= AudioExternal.Num())
347 Если (KeySource.GetType() == ESubmixEffectDynamicsKeySource::Default)
349   Вызывает DynamicsProcessor.ProcessAudio(InBuffer.GetData(), InData.NumChannels * InData.NumFrames, OutBuffer.GetData())
352 Иначе
354   Вызывает DynamicsProcessor.ProcessAudio(InBuffer.GetData(), InData.NumChannels * InData.NumFrames, OutBuffer.GetData(), AudioExternal.GetData())
```

<a id="sym-1181065"></a>

## FSubmixEffectDynamicsProcessor::UpdateKeyFromSettings

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 358 · function

```
void FSubmixEffectDynamicsProcessor::UpdateKeyFromSettings(const FSubmixEffectDynamicsProcessorSettings & InSettings)
```

AST · строки 358–390

```
360 Объявляет — uint32 ObjectId = INDEX_NONE;
361 Объявляет — int32 SourceNumChannels = 0;
362 Выбор ветви — switch (InSettings.KeySource)
364   Ветка ESubmixEffectDynamicsKeySource::AudioBus
366     Если (InSettings.ExternalAudioBus)
368       Записывает в ObjectId значение InSettings.ExternalAudioBus->GetUniqueID()
369       Записывает в SourceNumChannels значение static_cast<int32>(InSettings.ExternalAudioBus->AudioBusChannels) + 1
372     Выходит из ближайшего цикла или switch — break;
374   Ветка ESubmixEffectDynamicsKeySource::Submix
376     Если (InSettings.ExternalSubmix)
378       Записывает в ObjectId значение InSettings.ExternalSubmix->GetUniqueID()
381     Выходит из ближайшего цикла или switch — break;
383   Ветка default
386     Выходит из ближайшего цикла или switch — break;
389 Вызывает KeySource.Update(InSettings.KeySource, ObjectId, SourceNumChannels)
```

<a id="sym-1181066"></a>

## FSubmixEffectDynamicsProcessor::OnDeviceCreated

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 392 · function

```
void FSubmixEffectDynamicsProcessor::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

AST · строки 392–401

```
394 Если (InDeviceId == DeviceId)
396   Вызывает GET_EFFECT_SETTINGS(SubmixEffectDynamicsProcessor)
397   Вызывает UpdateKeyFromSettings(Settings)
399   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
```

<a id="sym-1181067"></a>

## FSubmixEffectDynamicsProcessor::OnDeviceDestroyed

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 403 · function

```
void FSubmixEffectDynamicsProcessor::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

AST · строки 403–412

```
405 Если (InDeviceId == DeviceId)
409   Вызывает ResetKey()
410   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-1181068"></a>

## USubmixEffectDynamicsProcessorPreset::OnInit

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 414 · function

```
void USubmixEffectDynamicsProcessorPreset::OnInit()
```

AST · строки 414–435

```
416 Выбор ветви — switch (Settings.KeySource)
418   Ветка ESubmixEffectDynamicsKeySource::AudioBus
420     Вызывает SetAudioBus(Settings.ExternalAudioBus)
422     Выходит из ближайшего цикла или switch — break;
424   Ветка ESubmixEffectDynamicsKeySource::Submix
426     Вызывает SetExternalSubmix(Settings.ExternalSubmix)
428     Выходит из ближайшего цикла или switch — break;
430   Ветка default
433     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1181069"></a>

## USubmixEffectDynamicsProcessorPreset::PostEditChangeChainProperty

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 438 · function

```
void USubmixEffectDynamicsProcessorPreset::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InChainEvent)
```

AST · строки 438–468

```
440 Если (InChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FSubmixEffectDynamicsProcessorSettings, KeySource))
442   Выбор ветви — switch (Settings.KeySource)
444     Ветка ESubmixEffectDynamicsKeySource::AudioBus
446       Записывает в Settings.ExternalSubmix значение nullptr
448       Выходит из ближайшего цикла или switch — break;
450     Ветка ESubmixEffectDynamicsKeySource::Submix
452       Записывает в Settings.ExternalAudioBus значение nullptr
454       Выходит из ближайшего цикла или switch — break;
456     Ветка ESubmixEffectDynamicsKeySource::Default
457     Ветка default
459       Записывает в Settings.ExternalSubmix значение nullptr
460       Записывает в Settings.ExternalAudioBus значение nullptr
461       Операция — static_assert(static_cast<int32>(ESubmixEffectDynamicsKeySource::Count) == 3, "Possible missing KeySource switch case coverage");
463       Выходит из ближайшего цикла или switch — break;
467 Вызывает Super::PostEditChangeChainProperty(InChainEvent)
```

<a id="sym-1181070"></a>

## USubmixEffectDynamicsProcessorPreset::Serialize

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 471 · function

```
void USubmixEffectDynamicsProcessorPreset::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 471–484

```
473 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
474 Если (UnderlyingArchive.IsLoading())
476   Если (Settings.bChannelLinked_DEPRECATED)
478     Записывает в Settings.LinkMode значение ESubmixEffectDynamicsChannelLinkMode::Average
479     Записывает в Settings.bChannelLinked_DEPRECATED значение 0
483 Вызывает Super::Serialize(Record)
```

<a id="sym-1181071"></a>

## USubmixEffectDynamicsProcessorPreset::ResetKey

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 486 · function

```
void USubmixEffectDynamicsProcessorPreset::ResetKey()
```

AST · строки 486–492

```
488 Вызывает EffectCommand<FSubmixEffectDynamicsProcessor>([](FSubmixEffectDynamicsProcessor& Instance) { Instance.ResetKey(); })
```

<a id="sym-1181072"></a>

## USubmixEffectDynamicsProcessorPreset::ResetKey::__anon945a817c0102

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 489 · function

```
USubmixEffectDynamicsProcessorPreset::ResetKey::__anon945a817c0102(FSubmixEffectDynamicsProcessor& Instance)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — []
490 Вызывает Instance.ResetKey()
```

<a id="sym-1181073"></a>

## USubmixEffectDynamicsProcessorPreset::SetAudioBus

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 494 · function

```
void USubmixEffectDynamicsProcessorPreset::SetAudioBus(UAudioBus * InAudioBus)
```

AST · строки 494–506

```
496 Объявляет — int32 BusChannels = 0;
497 Если (InAudioBus)
499   Записывает в BusChannels значение static_cast<int32>(InAudioBus->AudioBusChannels) + 1
500   Вызывает SetKey(ESubmixEffectDynamicsKeySource::AudioBus, InAudioBus, BusChannels)
502 Иначе
504   Вызывает ResetKey()
```

<a id="sym-1181074"></a>

## USubmixEffectDynamicsProcessorPreset::SetExternalSubmix

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 508 · function

```
void USubmixEffectDynamicsProcessorPreset::SetExternalSubmix(USoundSubmix * InSubmix)
```

AST · строки 508–518

```
510 Если (InSubmix)
512   Вызывает SetKey(ESubmixEffectDynamicsKeySource::Submix, InSubmix)
514 Иначе
516   Вызывает ResetKey()
```

<a id="sym-1181075"></a>

## USubmixEffectDynamicsProcessorPreset::SetKey

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 520 · function

```
void USubmixEffectDynamicsProcessorPreset::SetKey(ESubmixEffectDynamicsKeySource InKeySource,UObject * InObject,int32 InNumChannels)
```

AST · строки 520–529

```
522 Если (InObject)
524   Вызывает EffectCommand<FSubmixEffectDynamicsProcessor>([this, ObjectId = InObject->GetUniqueID(), InKeySource, InNumChannels](FSubmixEffectDynamicsProcessor& Instance) { Instance.KeySource.Update(InKeySource, ObjectId, InNumChannels); })
```

<a id="sym-1181076"></a>

## USubmixEffectDynamicsProcessorPreset::SetKey::__anon945a817c0202

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 525 · function

```
USubmixEffectDynamicsProcessorPreset::SetKey::__anon945a817c0202(FSubmixEffectDynamicsProcessor& Instance)
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [this, ObjectId = InObject->GetUniqueID(), InKeySource, InNumChannels]
526 Вызывает Instance.KeySource.Update(InKeySource, ObjectId, InNumChannels)
```

<a id="sym-1181077"></a>

## USubmixEffectDynamicsProcessorPreset::SetSettings

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 531 · function

```
void USubmixEffectDynamicsProcessorPreset::SetSettings(const FSubmixEffectDynamicsProcessorSettings & InSettings)
```

AST · строки 531–539

```
533 Вызывает UpdateSettings(InSettings)
535 Вызывает IterateEffects<FSubmixEffectDynamicsProcessor>([&](FSubmixEffectDynamicsProcessor& Instance) { Instance.UpdateKeyFromSettings(InSettings); })
```

<a id="sym-1181078"></a>

## USubmixEffectDynamicsProcessorPreset::SetSettings::__anon945a817c0302

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectDynamicsProcessor.cpp, строка 536 · function

```
USubmixEffectDynamicsProcessorPreset::SetSettings::__anon945a817c0302(FSubmixEffectDynamicsProcessor& Instance)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [&]
537 Вызывает Instance.UpdateKeyFromSettings(InSettings)
```

<a id="sym-1181079"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixEQ)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1181080"></a>

## IsEqual

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 16 · function

```
bool IsEqual(const FSubmixEffectSubmixEQSettings & Left,const FSubmixEffectSubmixEQSettings & Right)
```

AST · строки 16–53

```
19 Если (Left.EQBands.Num() != Right.EQBands.Num())
21   Возвращает false
25 Цикл — for (int32 i = 0; i < Right.EQBands.Num(); ++i)
27   Объявляет — const FSubmixEffectEQBand& OtherBand = Right.EQBands[i];
28   Объявляет — const FSubmixEffectEQBand& ThisBand = Left.EQBands[i];
30   Если (OtherBand.bEnabled != ThisBand.bEnabled)
32     Возвращает false
35   Если (!FMath::IsNearlyEqual(OtherBand.Bandwidth, ThisBand.Bandwidth))
37     Возвращает false
40   Если (!FMath::IsNearlyEqual(OtherBand.Frequency, ThisBand.Frequency))
42     Возвращает false
45   Если (!FMath::IsNearlyEqual(OtherBand.GainDb, ThisBand.GainDb))
47     Возвращает false
52 Возвращает true
```

<a id="sym-1181081"></a>

## FSubmixEffectSubmixEQ::FSubmixEffectSubmixEQ

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 56 · function

```
FSubmixEffectSubmixEQ::FSubmixEffectSubmixEQ()
```

AST · строки 56–62

```
57 Инициализирует — : SampleRate(0) , NumOutputChannels(2)
60 Вызывает FMemory::Memzero((void*)ScratchInBuffer, sizeof(float) * 2)
61 Вызывает FMemory::Memzero((void*)ScratchOutBuffer, sizeof(float) * 2)
```

<a id="sym-1181082"></a>

## FSubmixEffectSubmixEQ::Init

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 64 · function

```
void FSubmixEffectSubmixEQ::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 64–78

```
66 Записывает в SampleRate значение InitData.SampleRate
69 Записывает в NumOutputChannels значение 8
71 Объявляет — const int32 NumFilters = NumOutputChannels / 2;
72 Цикл — for (int32 i = 0; i < NumFilters; ++i)
74   Объявляет — int32 Index = FiltersPerChannel.Add(FEQ());
77 Записывает в bEQSettingsSet значение false
```

<a id="sym-1181083"></a>

## FSubmixEffectSubmixEQ::OnPresetChanged

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 81 · function

```
void FSubmixEffectSubmixEQ::OnPresetChanged()
```

AST · строки 81–93

```
83 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
85 Вызывает GET_EFFECT_SETTINGS(SubmixEffectSubmixEQ)
88 Если (!IsEqual(GameThreadEQSettings, Settings))
90   Записывает в GameThreadEQSettings значение Settings
91   Вызывает PendingSettings.SetParams(GameThreadEQSettings)
```

<a id="sym-1181084"></a>

## FSubmixEffectSubmixEQ::OnProcessAudio

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 95 · function

```
void FSubmixEffectSubmixEQ::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 95–153

```
97 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
99 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixEQ)
100 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixEQ)
103 Вызывает UpdateParameters(InData.NumChannels)
105 Объявляет — Audio::FAlignedFloatBuffer& InAudioBuffer = *InData.AudioBuffer;
106 Объявляет — Audio::FAlignedFloatBuffer& OutAudioBuffer = *OutData.AudioBuffer;
108 Если (bEQSettingsSet && RenderThreadEQSettings.EQBands.Num() > 0)
111   Объявляет — int32 NumFilters = InData.NumChannels / 2;
112   Цикл — for (int32 FilterIndex = 0; FilterIndex < NumFilters; ++FilterIndex)
114     Объявляет — FEQ& EQFilter = FiltersPerChannel[FilterIndex];
115     Объявляет — const int32 ChannelOffset = FilterIndex * 2;
116     Цикл — for (int32 FrameIndex = 0; FrameIndex < InData.NumFrames; ++FrameIndex)
119       Объявляет — const int32 SampleIndex = FrameIndex * InData.NumChannels + ChannelOffset;
122       Записывает в ScratchInBuffer[0] значение InAudioBuffer[SampleIndex]
123       Записывает в ScratchInBuffer[1] значение InAudioBuffer[SampleIndex + 1]
125       Объявляет — const int32 NumBands = EQFilter.Bands.Num();
126       Цикл — for (int32 BandIndex = 0; BandIndex < NumBands; ++BandIndex)
128         Вызывает EQFilter.Bands[BandIndex].ProcessAudioFrame(ScratchInBuffer, ScratchOutBuffer)
131         Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
133           Записывает в ScratchInBuffer[Channel] значение ScratchOutBuffer[Channel]
138       Записывает в OutAudioBuffer[SampleIndex] значение ScratchOutBuffer[0]
139       Записывает в OutAudioBuffer[SampleIndex + 1] значение ScratchOutBuffer[1]
143 Иначе
146   Цикл — for (int32 i = 0; i < InAudioBuffer.Num(); ++i)
148     Записывает в OutAudioBuffer[i] значение InAudioBuffer[i]
```

<a id="sym-1181085"></a>

## GetClampedGain

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 155 · function

```
float GetClampedGain(const float InGain)
```

Возвращает результат FMath::Clamp с аргументами InGain, 0.001f, 7.94f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–159

```
158 Возвращает FMath::Clamp(InGain, 0.001f, 7.94f)
```

<a id="sym-1181086"></a>

## GetClampedBandwidth

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 161 · function

```
float GetClampedBandwidth(const float InBandwidth)
```

Возвращает результат FMath::Clamp с аргументами InBandwidth, 0.1f, 2.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–165

```
164 Возвращает FMath::Clamp(InBandwidth, 0.1f, 2.0f)
```

<a id="sym-1181087"></a>

## GetClampedFrequency

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 167 · function

```
float GetClampedFrequency(const float InFrequency)
```

Возвращает результат FMath::Clamp с аргументами InFrequency, 20.0f, 20000.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
170 Возвращает FMath::Clamp(InFrequency, 20.0f, 20000.0f)
```

<a id="sym-1181088"></a>

## FSubmixEffectSubmixEQ::SetParameters

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 173 · function

```
bool FSubmixEffectSubmixEQ::SetParameters(const FAudioEffectParameters & InParameters)
```

AST · строки 173–214

```
175 Объявляет — const FAudioEQEffect& EQEffectParameters = static_cast<const FAudioEQEffect&>(InParameters);
179 Объявляет — FSubmixEffectSubmixEQSettings NewSettings;
180 Объявляет — FSubmixEffectEQBand Band;
182 Записывает в Band.bEnabled значение true
183 Записывает в Band.Frequency значение GetClampedFrequency(EQEffectParameters.FrequencyCenter0)
184 Записывает в Band.Bandwidth значение GetClampedBandwidth(EQEffectParameters.Bandwidth0)
185 Записывает в Band.GainDb значение Audio::ConvertToDecibels(GetClampedGain(EQEffectParameters.Gain0))
186 Вызывает NewSettings.EQBands.Add(Band)
188 Записывает в Band.bEnabled значение true
189 Записывает в Band.Frequency значение GetClampedFrequency(EQEffectParameters.FrequencyCenter1)
190 Записывает в Band.Bandwidth значение GetClampedBandwidth(EQEffectParameters.Bandwidth1)
191 Записывает в Band.GainDb значение Audio::ConvertToDecibels(GetClampedGain(EQEffectParameters.Gain1))
192 Вызывает NewSettings.EQBands.Add(Band)
194 Записывает в Band.bEnabled значение true
195 Записывает в Band.Frequency значение GetClampedFrequency(EQEffectParameters.FrequencyCenter2)
196 Записывает в Band.Bandwidth значение GetClampedBandwidth(EQEffectParameters.Bandwidth2)
197 Записывает в Band.GainDb значение Audio::ConvertToDecibels(GetClampedGain(EQEffectParameters.Gain2))
198 Вызывает NewSettings.EQBands.Add(Band)
200 Записывает в Band.bEnabled значение true
201 Записывает в Band.Frequency значение GetClampedFrequency(EQEffectParameters.FrequencyCenter3)
202 Записывает в Band.Bandwidth значение GetClampedBandwidth(EQEffectParameters.Bandwidth3)
203 Записывает в Band.GainDb значение Audio::ConvertToDecibels(GetClampedGain(EQEffectParameters.Gain3))
204 Вызывает NewSettings.EQBands.Add(Band)
207 Если (!IsEqual(GameThreadEQSettings, NewSettings))
209   Записывает в GameThreadEQSettings значение NewSettings
210   Вызывает PendingSettings.SetParams(GameThreadEQSettings)
213 Возвращает true
```

<a id="sym-1181089"></a>

## FSubmixEffectSubmixEQ::UpdateParameters

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 216 · function

```
void FSubmixEffectSubmixEQ::UpdateParameters(const int32 InNumOutputChannels)
```

AST · строки 216–284

```
219 Объявляет — bool bParamsChanged = false;
222 Объявляет — FSubmixEffectSubmixEQSettings NewSettings;
223 Если (PendingSettings.GetParams(&NewSettings))
225   Записывает в bParamsChanged значение true
228   Перебор — for (FSubmixEffectEQBand& Band : NewSettings.EQBands)
230     Записывает в Band.Frequency значение GetClampedFrequency(Band.Frequency)
231     Записывает в Band.Bandwidth значение GetClampedBandwidth(Band.Bandwidth)
234   Записывает в RenderThreadEQSettings значение NewSettings
237 Если (bParamsChanged || !bEQSettingsSet)
239   Записывает в bEQSettingsSet значение true
241   Объявляет — const int32 NumBandsInSetting = RenderThreadEQSettings.EQBands.Num();
242   Объявляет — const int32 CurrentFilterCount = FiltersPerChannel.Num();
245   Цикл — for (int32 FilterIndex = 0; FilterIndex < CurrentFilterCount; ++FilterIndex)
247     Объявляет — FEQ& EqFilter = FiltersPerChannel[FilterIndex];
248     Записывает в EqFilter.bEnabled значение true
251     Объявляет — const int32 NumCurrentBands = EqFilter.Bands.Num();
252     Если (NumCurrentBands < NumBandsInSetting)
255       Цикл — for (int32 BandIndex = NumCurrentBands; BandIndex < NumBandsInSetting; ++BandIndex)
258         Объявляет — int32 BiquadIndex = EqFilter.Bands.Add(Audio::FBiquadFilter());
261         Вызывает EqFilter.Bands[BiquadIndex].Init(SampleRate, 2, Audio::EBiquadFilter::ParametricEQ)
265     Иначе
265       Если (NumCurrentBands > NumBandsInSetting)
268         Цикл — for (int32 BandIndex = NumBandsInSetting; BandIndex < NumCurrentBands; ++BandIndex)
270           Вызывает EqFilter.Bands[BandIndex].SetEnabled(false)
275     Вызывает check(NumBandsInSetting <= EqFilter.Bands.Num())
276     Цикл — for (int32 BandIndex = 0; BandIndex < NumBandsInSetting; ++BandIndex)
278       Объявляет — const FSubmixEffectEQBand& EQBandSetting = RenderThreadEQSettings.EQBands[BandIndex];
279       Вызывает EqFilter.Bands[BandIndex].SetEnabled(EQBandSetting.bEnabled)
280       Вызывает EqFilter.Bands[BandIndex].SetParams(Audio::EBiquadFilter::ParametricEQ, EQBandSetting.Frequency, EQBandSetting.Bandwidth, EQBandSetting.GainDb)
```

<a id="sym-1181090"></a>

## USubmixEffectSubmixEQPreset::SetSettings

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectEQ.cpp, строка 286 · function

```
void USubmixEffectSubmixEQPreset::SetSettings(const FSubmixEffectSubmixEQSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает UpdateSettings(InSettings)
```

<a id="sym-1181091"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixReverb)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1181092"></a>

## FSubmixEffectReverb::FSubmixEffectReverb

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 51 · function

```
FSubmixEffectReverb::FSubmixEffectReverb()
```

AST · строки 51–54

```
52 Инициализирует — : CurrentWetDry(-1.0f, -1.0f)
53 Пустое тело функции.
```

<a id="sym-1181093"></a>

## FSubmixEffectReverb::Init

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 56 · function

```
void FSubmixEffectReverb::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 56–101

```
58 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
69 Объявляет — Audio::FPlateReverbFastSettings NewSettings;
71 Записывает в SampleRate значение InitData.SampleRate
73 Записывает в NewSettings.EarlyReflections.Decay значение 0.9f
74 Записывает в NewSettings.EarlyReflections.Absorption значение 0.7f
75 Записывает в NewSettings.EarlyReflections.Gain значение 1.0f
76 Записывает в NewSettings.EarlyReflections.PreDelayMsec значение 0.0f
77 Записывает в NewSettings.EarlyReflections.Bandwidth значение 0.8f
79 Записывает в NewSettings.LateReflections.LateDelayMsec значение 0.0f
80 Записывает в NewSettings.LateReflections.LateGainDB значение 0.0f
81 Записывает в NewSettings.LateReflections.Bandwidth значение 0.54f
82 Записывает в NewSettings.LateReflections.Diffusion значение 0.60f
83 Записывает в NewSettings.LateReflections.Dampening значение 0.35f
84 Записывает в NewSettings.LateReflections.Decay значение 0.15f
85 Записывает в NewSettings.LateReflections.Density значение 0.85f
87 Вызывает ReverbParams.SetParams(NewSettings)
89 Вызывает DecayCurve.AddKey(0.0f, 0.99f)
90 Вызывает DecayCurve.AddKey(2.0f, 0.45f)
91 Вызывает DecayCurve.AddKey(5.0f, 0.15f)
92 Вызывает DecayCurve.AddKey(10.0f, 0.1f)
93 Вызывает DecayCurve.AddKey(18.0f, 0.01f)
94 Вызывает DecayCurve.AddKey(19.0f, 0.002f)
95 Вызывает DecayCurve.AddKey(20.0f, 0.0001f)
97 Если (DisableSubmixReverbCVarFast == 0)
99   Записывает в PlateReverb значение MakeUnique<Audio::FPlateReverbFast>(SampleRate, 512, NewSettings)
```

<a id="sym-1181094"></a>

## FSubmixEffectReverb::OnPresetChanged

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 103 · function

```
void FSubmixEffectReverb::OnPresetChanged()
```

AST · строки 103–135

```
105 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
107 Вызывает GET_EFFECT_SETTINGS(SubmixEffectReverb)
109 Объявляет — FAudioReverbEffect ReverbEffect;
110 Записывает в ReverbEffect.bBypassEarlyReflections значение Settings.bBypassEarlyReflections
111 Записывает в ReverbEffect.bBypassLateReflections значение Settings.bBypassLateReflections
112 Записывает в ReverbEffect.Density значение Settings.Density
113 Записывает в ReverbEffect.Diffusion значение Settings.Diffusion
114 Записывает в ReverbEffect.Gain значение Settings.Gain
115 Записывает в ReverbEffect.GainHF значение Settings.GainHF
116 Записывает в ReverbEffect.DecayTime значение Settings.DecayTime
117 Записывает в ReverbEffect.DecayHFRatio значение Settings.DecayHFRatio
118 Записывает в ReverbEffect.ReflectionsGain значение Settings.ReflectionsGain
119 Записывает в ReverbEffect.ReflectionsDelay значение Settings.ReflectionsDelay
120 Записывает в ReverbEffect.LateGain значение Settings.LateGain
121 Записывает в ReverbEffect.LateDelay значение Settings.LateDelay
122 Записывает в ReverbEffect.AirAbsorptionGainHF значение Settings.AirAbsorptionGainHF
124 Записывает в ReverbEffect.Volume значение Settings.bBypass ? 0.0f : FMath::Clamp(Settings.WetLevel, MinWetness, MaxWetness)
126 Вызывает SetParameters(ReverbEffect)
130 Объявляет — Audio::FWetDry NewWetDryParams;
131 Записывает в NewWetDryParams.DryLevel значение Settings.bBypass ? 1.0f : Settings.DryLevel
132 Записывает в NewWetDryParams.WetLevel значение Settings.bBypass ? 0.0f : FMath::Clamp(Settings.WetLevel, MinWetness, MaxWetness)
134 Вызывает WetDryParams.SetParams(NewWetDryParams)
```

<a id="sym-1181095"></a>

## FSubmixEffectReverb::OnProcessAudio

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 137 · function

```
void FSubmixEffectReverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 137–180

```
139 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
141 Вызывает check(InData.NumChannels == 2)
142 Если (OutData.NumChannels < 2 || DisableSubmixReverbCVarFast == 1)
145   Завершает вызов без значения
148 Если (!PlateReverb.IsValid())
150   Объявляет — Audio::FPlateReverbFastSettings NewSettings;
151   Вызывает ReverbParams.CopyParams(NewSettings)
152   Записывает в PlateReverb значение MakeUnique<Audio::FPlateReverbFast>(SampleRate, 512, NewSettings)
155 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixReverb)
156 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixReverb)
158 Вызывает UpdateParameters()
160 Объявляет — float LastWet = CurrentWetDry.WetLevel;
161 Объявляет — float LastDry = CurrentWetDry.DryLevel;
162 Вызывает WetDryParams.GetParams(&CurrentWetDry)
165 Если (LastWet < 0.0f)
167   Записывает в LastWet значение CurrentWetDry.WetLevel
171 Вызывает WetInputBuffer.Reset()
172 Если (InData.AudioBuffer->Num() > 0)
175   Вызывает WetInputBuffer.AddZeroed(InData.AudioBuffer->Num())
176   Вызывает Audio::ArrayMixIn(*InData.AudioBuffer, WetInputBuffer, LastWet, CurrentWetDry.WetLevel)
179 Вызывает PlateReverb->ProcessAudio(WetInputBuffer, InData.NumChannels, *OutData.AudioBuffer, OutData.NumChannels)
```

<a id="sym-1181096"></a>

## FSubmixEffectReverb::SetParameters

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 182 · function

```
bool FSubmixEffectReverb::SetParameters(const FAudioEffectParameters & InParams)
```

AST · строки 182–231

```
184 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
186 Объявляет — const FAudioReverbEffect& ReverbEffectParams = static_cast<const FAudioReverbEffect&>(InParams);
197 Объявляет — Audio::FPlateReverbFastSettings NewSettings;
199 Записывает в NewSettings.bEnableEarlyReflections значение !ReverbEffectParams.bBypassEarlyReflections
200 Записывает в NewSettings.bEnableLateReflections значение !ReverbEffectParams.bBypassLateReflections
203 Записывает в NewSettings.EarlyReflections.Gain значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 3.16f }, FVector2f{ 0.0f, 1.0f }, ReverbEffectParams.ReflectionsGain)
204 Записывает в NewSettings.EarlyReflections.PreDelayMsec значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 0.3f }, FVector2f{ 0.0f, 300.0f }, ReverbEffectParams.ReflectionsDelay)
205 Записывает в NewSettings.EarlyReflections.Bandwidth значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 1.0f }, FVector2f{ 0.0f, 1.0f }, 1.0f - ReverbEffectParams.GainHF)
208 Записывает в NewSettings.LateReflections.LateDelayMsec значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 0.1f }, FVector2f{ 0.0f, 100.0f }, ReverbEffectParams.LateDelay)
209 Записывает в NewSettings.LateReflections.LateGainDB значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 1.0f }, FVector2f{ 0.0f, 1.0f }, ReverbEffectParams.Gain)
210 Записывает в NewSettings.LateReflections.Bandwidth значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 1.0f }, FVector2f{ 0.1f, 0.6f }, ReverbEffectParams.AirAbsorptionGainHF)
211 Записывает в NewSettings.LateReflections.Diffusion значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.05f, 1.0f }, FVector2f{ 0.0f, 0.95f }, ReverbEffectParams.Diffusion)
212 Записывает в NewSettings.LateReflections.Dampening значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.05f, 1.95f }, FVector2f{ 0.0f, 0.999f }, ReverbEffectParams.DecayHFRatio)
213 Записывает в NewSettings.LateReflections.Density значение FMath::GetMappedRangeValueClamped(FVector2f{ 0.0f, 0.95f }, FVector2f{ 0.06f, 1.0f }, ReverbEffectParams.Density)
216 Объявляет — const float DecayValue = DecayCurve.Eval(ReverbEffectParams.DecayTime);
217 Записывает в NewSettings.LateReflections.Decay значение DecayValue
220 Записывает в NewSettings.LateReflections.LateGainDB значение Audio::ConvertToDecibels(NewSettings.LateReflections.LateGainDB)
223 Вызывает ReverbParams.SetParams(NewSettings)
227 Объявляет — Audio::FWetDry NewWetDry(ReverbEffectParams.Volume, 0.f);
228 Вызывает WetDryParams.SetParams(NewWetDry)
230 Возвращает true
```

<a id="sym-1181097"></a>

## FSubmixEffectReverb::UpdateParameters

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 233 · function

```
void FSubmixEffectReverb::UpdateParameters()
```

AST · строки 233–273

```
235 Объявляет — Audio::FPlateReverbFastSettings NewSettings;
236 Если (PlateReverb.IsValid() && ReverbParams.GetParams(&NewSettings))
238   Вызывает PlateReverb->SetSettings(NewSettings)
242 Объявляет — Audio::FPlateReverbFastSettings::EQuadBehavior TargetQuadBehavior;
243 Если (DisableQuadReverbCVarFast)
246   Записывает в TargetQuadBehavior значение Audio::FPlateReverbFastSettings::EQuadBehavior::StereoOnly
248 Иначе
248   Если (!DisableQuadReverbCVarFast && EnableReverbStereoFlipForQuadCVarFast)
251     Записывает в TargetQuadBehavior значение Audio::FPlateReverbFastSettings::EQuadBehavior::QuadFlipped
253   Иначе
256     Записывает в TargetQuadBehavior значение Audio::FPlateReverbFastSettings::EQuadBehavior::QuadMatched
259 Если (!PlateReverb.IsValid())
261   Завершает вызов без значения
265 Объявляет — const Audio::FPlateReverbFastSettings& ReverbSettings = PlateReverb->GetSettings();
266 Если (ReverbSettings.QuadBehavior != TargetQuadBehavior)
269   Записывает в NewSettings значение ReverbSettings
270   Записывает в NewSettings.QuadBehavior значение TargetQuadBehavior
271   Вызывает PlateReverb->SetSettings(NewSettings)
```

<a id="sym-1181098"></a>

## USubmixEffectReverbPreset::PostInitProperties

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 275 · function

```
void USubmixEffectReverbPreset::PostInitProperties()
```

AST · строки 275–289

```
277 Вызывает Super::PostInitProperties()
285 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
287   Записывает в Settings.Gain значение 1.0f
```

<a id="sym-1181099"></a>

## USubmixEffectReverbPreset::SetSettingsWithReverbEffect

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 291 · function

```
void USubmixEffectReverbPreset::SetSettingsWithReverbEffect(const UReverbEffect * InReverbEffect,const float InWetLevel,const float InDryLevel)
```

AST · строки 291–313

```
293 Если (InReverbEffect)
295   Записывает в Settings.bBypassEarlyReflections значение InReverbEffect->bBypassEarlyReflections
296   Записывает в Settings.bBypassLateReflections значение InReverbEffect->bBypassLateReflections
297   Записывает в Settings.Density значение InReverbEffect->Density
298   Записывает в Settings.Diffusion значение InReverbEffect->Diffusion
299   Записывает в Settings.Gain значение InReverbEffect->Gain
300   Записывает в Settings.GainHF значение InReverbEffect->GainHF
301   Записывает в Settings.DecayTime значение InReverbEffect->DecayTime
302   Записывает в Settings.DecayHFRatio значение InReverbEffect->DecayHFRatio
303   Записывает в Settings.ReflectionsGain значение InReverbEffect->ReflectionsGain
304   Записывает в Settings.ReflectionsDelay значение InReverbEffect->ReflectionsDelay
305   Записывает в Settings.LateGain значение InReverbEffect->LateGain
306   Записывает в Settings.LateDelay значение InReverbEffect->LateDelay
307   Записывает в Settings.AirAbsorptionGainHF значение InReverbEffect->AirAbsorptionGainHF
308   Записывает в Settings.WetLevel значение InWetLevel
309   Записывает в Settings.DryLevel значение InDryLevel
311   Вызывает Update()
```

<a id="sym-1181100"></a>

## USubmixEffectReverbPreset::SetSettings

Source/Runtime/AudioMixer/Private/Effects/AudioMixerSubmixEffectReverb.cpp, строка 315 · function

```
void USubmixEffectReverbPreset::SetSettings(const FSubmixEffectReverbSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает UpdateSettings(InSettings)
```

<a id="sym-1181101"></a>

## FAudioFileReader::FAudioFileReader

Source/Runtime/AudioMixer/Private/FileDecoder.cpp, строка 7 · function

```
FAudioFileReader::FAudioFileReader(const FString & InPath)
```

AST · строки 7–37

```
9 Записывает в QualityInfo значение { 0 }
11 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
12 Вызывает FileHandle.Reset(PlatformFile.OpenRead(*InPath))
13 Если (FileHandle.IsValid())
15   Объявляет — int64 FileSize = FileHandle->Size();
16   Вызывает CompressedFile.Reset()
17   Вызывает CompressedFile.AddUninitialized(FileSize)
18   Вызывает FileHandle->Read(CompressedFile.GetData(), FileSize)
20   Вызывает Decompressor.Reset(GetNewDecompressorForFile(InPath))
22   Если (Decompressor.IsValid())
24     Вызывает Decompressor->ReadCompressedInfo(CompressedFile.GetData(), FileSize, &QualityInfo)
26   Иначе
28     Записывает в QualityInfo.NumChannels значение 0
29     Вызывает UE_LOGF(LogTemp, Error, "Invalid file extension!")
32 Иначе
34   Записывает в QualityInfo.NumChannels значение 0
35   Вызывает UE_LOGF(LogTemp, Error, "Invalid file %ls!", *InPath)
```

<a id="sym-1181102"></a>

## FAudioFileReader::GetFileInfo

Source/Runtime/AudioMixer/Private/FileDecoder.cpp, строка 39 · function

```
void FAudioFileReader::GetFileInfo(FSoundQualityInfo & OutInfo)
```

Выполняет присваивание OutInfo из QualityInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в OutInfo значение QualityInfo
```

<a id="sym-1181103"></a>

## FAudioFileReader::PopAudio

Source/Runtime/AudioMixer/Private/FileDecoder.cpp, строка 44 · function

```
bool FAudioFileReader::PopAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 44–58

```
46 Вызывает check(FileHandle.IsValid())
47 Вызывает check(Decompressor.IsValid())
49 Вызывает DecompressionBuffer.Reset()
50 Вызывает DecompressionBuffer.AddUninitialized(NumSamples)
52 Объявляет — bool bIsFinished = Decompressor->ReadCompressedData((uint8*) DecompressionBuffer.GetData(), false, NumSamples * sizeof(Audio::DefaultUSoundWaveSampleType));
55 Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)DecompressionBuffer.GetData(), NumSamples), MakeArrayView(OutAudio, NumSamples))
57 Возвращает bIsFinished
```

<a id="sym-1181104"></a>

## FAudioFileReader::GetNewDecompressorForFile

Source/Runtime/AudioMixer/Private/FileDecoder.cpp, строка 60 · function

```
ICompressedAudioInfo * FAudioFileReader::GetNewDecompressorForFile(const FString & InPath)
```

AST · строки 60–78

```
62 Объявляет — using namespace Audio;
63 Операция — using FMapping = TTuple<FString, FName>;
64 Объявляет — const FMapping Extensions[] = { { TEXT(".opus"), NAME_OPUS }, { TEXT(".vorbis"), NAME_OGG }, { TEXT(".binka"), NAME_BINKA } };
71 Объявляет — const FString LowerPath = InPath.ToLower();
72 Если (const FMapping* Found = Algo::FindByPredicate(Extensions, [LowerPath](const auto &i) -> bool { return LowerPath.EndsWith(i.Key); }) )
74   Возвращает IAudioInfoFactoryRegistry::Get().Create(Found->Value)
76 Вызывает UE_LOGF(LogTemp, Error, "Unable to determin/create decompressor for '%ls'", *InPath)
77 Возвращает nullptr
```

<a id="sym-1181105"></a>

## FAudioFileReader::GetNewDecompressorForFile::__anon8db319cf0102

Source/Runtime/AudioMixer/Private/FileDecoder.cpp, строка 72 · function

```
bool FAudioFileReader::GetNewDecompressorForFile::__anon8db319cf0102(const auto &i)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [LowerPath]
72 Возвращает LowerPath.EndsWith(i.Key)
```

<a id="sym-1181106"></a>

## UAudioGenerator::UAudioGenerator

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 7 · function

```
UAudioGenerator::UAudioGenerator()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1181107"></a>

## UAudioGenerator::~UAudioGenerator

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 11 · function

```
UAudioGenerator::~UAudioGenerator()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1181108"></a>

## UAudioGenerator::AddGeneratorDelegate

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 15 · function

```
FAudioGeneratorHandle UAudioGenerator::AddGeneratorDelegate(FOnAudioGenerate InFunction)
```

AST · строки 15–25

```
17 Объявляет — static int32 Id = 0;
19 Объявляет — FAudioGeneratorHandle NewHandle;
20 Записывает в NewHandle.Id значение Id++
22 Объявляет — FScopeLock Lock(&CritSect);
23 Вызывает OnGeneratedMap.Add(NewHandle.Id, MoveTemp(InFunction))
24 Возвращает NewHandle
```

<a id="sym-1181109"></a>

## UAudioGenerator::RemoveGeneratorDelegate

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 27 · function

```
void UAudioGenerator::RemoveGeneratorDelegate(FAudioGeneratorHandle InHandle)
```

AST · строки 27–31

```
29 Объявляет — FScopeLock Lock(&CritSect);
30 Вызывает OnGeneratedMap.Remove(InHandle.Id)
```

<a id="sym-1181110"></a>

## UAudioGenerator::Init

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 33 · function

```
void UAudioGenerator::Init(int32 InSampleRate,int32 InNumChannels)
```

AST · строки 33–37

```
35 Записывает в SampleRate значение InSampleRate
36 Записывает в NumChannels значение InNumChannels
```

<a id="sym-1181111"></a>

## UAudioGenerator::OnGeneratedAudio

Source/Runtime/AudioMixer/Private/Generators/AudioGenerator.cpp, строка 39 · function

```
void UAudioGenerator::OnGeneratedAudio(const float * InAudio,int32 NumSamples)
```

AST · строки 39–46

```
41 Объявляет — FScopeLock Lock(&CritSect);
42 Перебор — for (auto& It : OnGeneratedMap)
44   Вызывает It.Value(InAudio, NumSamples)
```

<a id="sym-1181112"></a>

## Audio::FSoundWaveScrubber::FSoundWaveScrubber

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 12 · function

```
Audio::FSoundWaveScrubber::FSoundWaveScrubber()
```

AST · строки 12–19

```
13 Инициализирует — : CurrentPlayheadTimeSeconds(0.0f) , SRC(Audio::ISampleRateConverter::CreateSampleRateConverter()) , GrainDurationSeconds(0.0f)
18 Вызывает Audio::Grain::GenerateEnvelopeData(GrainEnvelope, 512, Audio::Grain::EEnvelope::Hann)
```

<a id="sym-1181113"></a>

## Audio::FSoundWaveScrubber::~FSoundWaveScrubber

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 21 · function

```
Audio::FSoundWaveScrubber::~FSoundWaveScrubber()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1181114"></a>

## Audio::FSoundWaveScrubber::Init

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 25 · function

```
void Audio::FSoundWaveScrubber::Init(TSharedRef<const FSoundWaveProxy> InSoundWaveProxyRef,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds)
```

AST · строки 25–53

```
27 Записывает в SoundWaveDataPtr значение InSoundWaveProxyRef->GetSoundWaveDataRef()
28 Вызывает check(SoundWaveDataPtr.IsValid())
29 Вызывает check(InSampleRate > 0)
31 Записывает в AudioMixerSampleRate значение InSampleRate
32 Записывает в SourceFileSampleRate значение SoundWaveDataPtr->GetSampleRate()
33 Записывает в SourceFileDurationSeconds значение SoundWaveDataPtr->GetDuration()
34 Записывает в NumChannels значение InNumChannels
36 Записывает в TargetGrainDurationRange значение { 0.4f, 0.05f }
37 Записывает в GrainDurationRange значение TargetGrainDurationRange
38 Записывает в GrainDurationSeconds значение TargetGrainDurationRange.X
40 Вызывает CurrentPlayheadTimeSeconds.Set(InPlayheadTimeSeconds, 0.0f)
41 Записывает в TargetPlayheadTimeSeconds значение CurrentPlayheadTimeSeconds.GetValue()
44 Вызывает DecodedChunks.Reset()
45 Вызывает DecodedChunks.AddDefaulted(3)
47 Объявляет — float DecoderSeekTimeSeconds = FMath::Max(CurrentPlayheadTimeSeconds.GetValue() - 0.5f * DecodedAudioSizeInSeconds, 0.0f);
49 Записывает в bHasErrorWithDecoder значение false
52 Вызывает DecodeToDataChunk(DecodedChunks[0], DecoderSeekTimeSeconds)
```

<a id="sym-1181115"></a>

## Audio::FSoundWaveScrubber::Init

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 55 · function

```
void Audio::FSoundWaveScrubber::Init(FSoundWaveProxyPtr InSoundWaveProxyPtr,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds)
```

AST · строки 55–64

```
57 Если (!ensure(InSoundWaveProxyPtr))
59   Завершает вызов без значения
62 Объявляет — TSharedRef<const FSoundWaveProxy> ProxyRef = InSoundWaveProxyPtr->AsShared();
63 Вызывает this->Init(ProxyRef, InSampleRate, InNumChannels, InPlayheadTimeSeconds)
```

<a id="sym-1181116"></a>

## Audio::FSoundWaveScrubber::GetDecodedDataChunkIndexForCurrentReadIndex

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 66 · function

```
int32 Audio::FSoundWaveScrubber::GetDecodedDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

AST · строки 66–82

```
68 Цикл — for (int32 i = 0; i < DecodedChunks.Num(); ++i)
70   Объявляет — const FDecodedDataChunk& DecodedChunk = DecodedChunks[i];
71   Если (DecodedChunk.PCMAudio.Num() > 0)
73     Объявляет — int32 DecodedFrameCount = DecodedChunk.PCMAudio.Num() / NumChannels;
74     Если (InReadFrameIndex >= DecodedChunk.FrameStart && InReadFrameIndex < DecodedChunk.FrameStart + DecodedFrameCount)
77       Возвращает i
81 Возвращает INDEX_NONE
```

<a id="sym-1181117"></a>

## Audio::FSoundWaveScrubber::DecodeDataChunkIndexForCurrentReadIndex

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 84 · function

```
int32 Audio::FSoundWaveScrubber::DecodeDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

AST · строки 84–112

```
86 Вызывает check(!bHasErrorWithDecoder)
90 Цикл — for (int32 i = 0; i < DecodedChunks.Num(); ++i)
92   Объявляет — FDecodedDataChunk& DecodedChunk = DecodedChunks[i];
93   Если (!DecodedChunk.NumGrainsUsingChunk)
95     Объявляет — float DecoderSeekTimeSeconds = InReadFrameIndex / AudioMixerSampleRate;
96     Вызывает DecodeToDataChunk(DecodedChunk, DecoderSeekTimeSeconds)
97     Вызывает check(DecodedChunk.PCMAudio.Num() > 0)
98     Возвращает i
102 Объявляет — FDecodedDataChunk NewChunk;
103 Объявляет — float DecoderSeekTimeSeconds = InReadFrameIndex / AudioMixerSampleRate;
104 Вызывает DecodeToDataChunk(NewChunk, DecoderSeekTimeSeconds)
105 Вызывает check(NewChunk.PCMAudio.Num() > 0)
106 Вызывает DecodedChunks.Add(MoveTemp(NewChunk))
109 Вызывает check(!bHasErrorWithDecoder)
111 Возвращает DecodedChunks.Num() - 1
```

<a id="sym-1181118"></a>

## Audio::FSoundWaveScrubber::DecodeToDataChunk

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 115 · function

```
void Audio::FSoundWaveScrubber::DecodeToDataChunk(FDecodedDataChunk & InOutDataChunk,float InDecoderSeekTimeSeconds)
```

AST · строки 115–174

```
117 Вызывает check(InOutDataChunk.NumGrainsUsingChunk == 0)
118 Вызывает check(DecodedAudioSizeInSeconds > 0.0f)
119 Вызывает check(SourceFileSampleRate > 0.0f)
120 Вызывает check(InDecoderSeekTimeSeconds >= 0.0f)
121 Вызывает check(NumChannels > 0)
122 Вызывает check(SoundWaveDataPtr.IsValid())
124 Если (!SoundWaveProxyPlayerPtr.IsValid())
127   Вызывает check(!bHasErrorWithDecoder)
130   Объявляет — int32 SourceFileNumChanels = SoundWaveDataPtr->GetNumChannels();
131   Объявляет — FSoundWaveProxyPlayer::FSettings ProxyPlayerSettings(SourceFileSampleRate, SourceFileNumChanels);
132   Записывает в ProxyPlayerSettings.MaxDecodeSizeFrames значение DecodedAudioSizeInSeconds * SourceFileSampleRate
133   Записывает в SoundWaveProxyPlayerPtr значение FSoundWaveProxyPlayer::Create(ProxyPlayerSettings)
134   Вызывает SoundWaveProxyPlayerPtr->SetSoundWave(SoundWaveDataPtr.ToSharedRef())
136   Если (!SoundWaveProxyPlayerPtr->IsPlayerValid())
138     Записывает в bHasErrorWithDecoder значение true
139     Вызывает UE_LOGF(LogAudioMixer, Warning, "Unable to make a Sound Wave Proxy Player for sound wave '%ls' in the sound wave scrubber.", *SoundWaveDataPtr->GetFName().ToString())
140     Завершает вызов без значения
143   Вызывает SoundWaveProxyPlayerPtr->SeekToTime(InDecoderSeekTimeSeconds)
145 Иначе
147   Вызывает check(SoundWaveProxyPlayerPtr.IsValid())
148   Объявляет — float DecoderSeekTimeSeconds = InDecoderSeekTimeSeconds;
150   Вызывает SoundWaveProxyPlayerPtr->SeekToTime(DecoderSeekTimeSeconds)
153 Записывает в InOutDataChunk.FrameStart значение InDecoderSeekTimeSeconds * AudioMixerSampleRate
156 Объявляет — int32 DecodedAudioSize = DecodedAudioSizeInSeconds * SourceFileSampleRate * NumChannels;
157 Вызывает check(DecodedAudioSize > 0)
158 Вызывает InOutDataChunk.PCMAudio.Reset()
159 Вызывает InOutDataChunk.PCMAudio.AddUninitialized(DecodedAudioSize)
162 Вызывает SoundWaveProxyPlayerPtr->GenerateSourceAudio(InOutDataChunk.PCMAudio)
167 Если (!FMath::IsNearlyEqual(SourceFileSampleRate, AudioMixerSampleRate))
169   Вызывает SRC->Init((float)SourceFileSampleRate / AudioMixerSampleRate, NumChannels)
170   Объявляет — TArray<float> SampleRateConvertedPCM;
171   Вызывает SRC->ProcessFullbuffer(InOutDataChunk.PCMAudio.GetData(), InOutDataChunk.PCMAudio.Num(), SampleRateConvertedPCM)
172   Записывает в InOutDataChunk.PCMAudio значение MoveTemp(SampleRateConvertedPCM)
```

<a id="sym-1181119"></a>

## Audio::FSoundWaveScrubber::SpawnGrain

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 176 · function

```
FSoundWaveScrubber::FGrain Audio::FSoundWaveScrubber::SpawnGrain()
```

AST · строки 176–209

```
179 Если (bHasErrorWithDecoder)
181   Возвращает { 0 }
185 Объявляет — int32 CurrentReadFrame = CurrentPlayheadTimeSeconds.GetValue() * AudioMixerSampleRate;
186 Объявляет — int32 DecodedDataChunkIndex = GetDecodedDataChunkIndexForCurrentReadIndex(CurrentReadFrame);
187 Если (DecodedDataChunkIndex == INDEX_NONE)
189   Записывает в DecodedDataChunkIndex значение DecodeDataChunkIndexForCurrentReadIndex(CurrentReadFrame)
192 Если (!ensureMsgf(DecodedDataChunkIndex != INDEX_NONE, TEXT("Failed to retreived decoded chunk for read frame index: %d"), CurrentReadFrame))
194   Возвращает { 0 }
198 Объявляет — FGrain NewGrain;
199 Записывает в NewGrain.CurrentRenderedFramesCount значение 0
200 Записывает в NewGrain.DecodedDataChunkIndex значение DecodedDataChunkIndex
201 Записывает в NewGrain.CurrentReadFrame значение CurrentReadFrame
202 Записывает в NewGrain.GrainDurationFrames значение CurrentGrainDurationFrames
203 Операция — DecodedChunks[DecodedDataChunkIndex].NumGrainsUsingChunk++
205 Операция — GrainCount++
206 Операция — NumActiveGrains++
208 Возвращает NewGrain
```

<a id="sym-1181120"></a>

## Audio::FSoundWaveScrubber::SetIsScrubbing

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 211 · function

```
void Audio::FSoundWaveScrubber::SetIsScrubbing(bool bInIsScrubbing)
```

Выполняет присваивание bIsScrubbing из bInIsScrubbing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в bIsScrubbing значение bInIsScrubbing
```

<a id="sym-1181121"></a>

## Audio::FSoundWaveScrubber::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 216 · function

```
void Audio::FSoundWaveScrubber::SetIsScrubbingWhileStationary(bool bInIsScrubWhileStationary)
```

Выполняет присваивание bIsScrubbingWhileStationary из bInIsScrubWhileStationary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в bIsScrubbingWhileStationary значение bInIsScrubWhileStationary
```

<a id="sym-1181122"></a>

## Audio::FSoundWaveScrubber::SetPlayheadTime

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 221 · function

```
void Audio::FSoundWaveScrubber::SetPlayheadTime(float InPlayheadTimeSeconds)
```

AST · строки 221–226

```
223 Объявляет — FScopeLock Lock(&CritSect);
225 Записывает в TargetPlayheadTimeSeconds значение FMath::Fmod(FMath::Max(InPlayheadTimeSeconds, 0.0f), SourceFileDurationSeconds)
```

<a id="sym-1181123"></a>

## Audio::FSoundWaveScrubber::SetGrainDurationRange

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 228 · function

```
void Audio::FSoundWaveScrubber::SetGrainDurationRange(const FVector2D & InGrainDurationRange)
```

AST · строки 228–238

```
230 Объявляет — FVector2D GrainDurationRangeClamped = { FMath::Clamp(InGrainDurationRange.X, 0.05f, 0.5f), FMath::Clamp(InGrainDurationRange.Y, 0.05f, 0.5f), };
236 Объявляет — FScopeLock Lock(&CritSect);
237 Записывает в TargetGrainDurationRange значение GrainDurationRangeClamped
```

<a id="sym-1181124"></a>

## Audio::FSoundWaveScrubber::RenderAudio

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 240 · function

```
int32 Audio::FSoundWaveScrubber::RenderAudio(TArrayView<float> & OutAudio)
```

AST · строки 240–369

```
242 Вызывает SCOPED_NAMED_EVENT_TEXT("FSoundWaveScrubber::RenderAudio", FColor::Emerald)
246 Если (bHasErrorWithDecoder || !SoundWaveDataPtr.IsValid())
248   Возвращает OutAudio.Num()
252 Объявляет — int32 NumFrames = OutAudio.Num() / NumChannels;
253 Объявляет — float DeltaTimeSecond = (float)NumFrames / AudioMixerSampleRate;
255 Объявляет — float PlayheadTimeDistanceSeconds = 0.0f;
257 Объявляет — constexpr float PlayheadLerpTime = 0.2f;
261 Объявляет — FScopeLock Lock(&CritSect);
264 Если (!FMath::IsNearlyEqual(TargetPlayheadTimeSeconds, CurrentPlayheadTimeSeconds.GetTargetValue()))
266   Объявляет — float PlayheadTimeDelta = FMath::Abs(CurrentPlayheadTimeSeconds.GetValue() - TargetPlayheadTimeSeconds);
268   Если (PlayheadTimeDelta > 0.5f)
270     Вызывает CurrentPlayheadTimeSeconds.Set(TargetPlayheadTimeSeconds, 0.0f)
272   Иначе
274     Вызывает CurrentPlayheadTimeSeconds.Set(TargetPlayheadTimeSeconds, PlayheadLerpTime)
277 Объявляет — float PrevPlayHeadTime = CurrentPlayheadTimeSeconds.GetValue();
278 Вызывает CurrentPlayheadTimeSeconds.Update(DeltaTimeSecond)
281 Если (!bIsScrubbingWhileStationary)
283   Если (FMath::IsNearlyEqual(PrevPlayHeadTime, CurrentPlayheadTimeSeconds.GetValue(), 0.001f))
285     Обновляет TimeSincePlayheadHasNotChanged операцией += с DeltaTimeSecond
287   Иначе
289     Записывает в TimeSincePlayheadHasNotChanged значение 0.0f
292   Записывает в bIsScrubbingDueToBeingStationary значение TimeSincePlayheadHasNotChanged < 0.1f
294 Иначе
296   Записывает в bIsScrubbingDueToBeingStationary значение true
299 Записывает в PlayheadTimeDistanceSeconds значение FMath::Abs(CurrentPlayheadTimeSeconds.GetTargetValue() - CurrentPlayheadTimeSeconds.GetValue())
301 Записывает в GrainDurationRange значение TargetGrainDurationRange
305 Объявляет — float MappedGrainDurationRange = FMath::GetMappedRangeValueClamped({ 0.0f, PlayheadLerpTime }, GrainDurationRange, PlayheadTimeDistanceSeconds);
306 Записывает в GrainDurationSeconds значение MappedGrainDurationRange
309 Записывает в CurrentGrainDurationFrames значение GrainDurationSeconds * AudioMixerSampleRate
310 Записывает в CurrentHalfGrainDurationFrames значение 0.5f * CurrentGrainDurationFrames
313 Если (bIsScrubbing && bIsScrubbingDueToBeingStationary)
315   Если (!ActiveGrains.Num())
317     Объявляет — FSoundWaveScrubber::FGrain NewGrain = SpawnGrain();
318     Если (NewGrain.GrainDurationFrames > 0)
320       Вызывает ActiveGrains.Add(NewGrain)
323     Записывает в NumFramesTillNextGrainSpawn значение CurrentHalfGrainDurationFrames
326   Объявляет — int32 StartRenderFrame = 0;
327   Объявляет — int32 NumFramesToRender = FMath::Min(NumFramesTillNextGrainSpawn, NumFrames);
328   Объявляет — int32 NumFramesRendered = 0;
329   Объявляет — int32 RemainingFrames = NumFrames;
331   Цикл с условием — while (RemainingFrames > 0)
333     Если (ActiveGrains.Num() > 0)
337       Вызывает RenderActiveGrains(OutAudio, StartRenderFrame, NumFramesToRender)
341     Обновляет NumFramesRendered операцией += с NumFramesToRender
343     Обновляет NumFramesTillNextGrainSpawn операцией -= с NumFramesToRender
344     Вызывает check(NumFramesTillNextGrainSpawn >= 0)
347     Записывает в RemainingFrames значение FMath::Max(NumFrames - NumFramesRendered, 0)
350     Если (NumFramesTillNextGrainSpawn == 0)
353       Записывает в StartRenderFrame значение NumFrames - RemainingFrames
354       Объявляет — FSoundWaveScrubber::FGrain NewGrain = SpawnGrain();
355       Если (NewGrain.GrainDurationFrames > 0)
357         Вызывает ActiveGrains.Add(NewGrain)
361       Записывает в NumFramesTillNextGrainSpawn значение CurrentHalfGrainDurationFrames
363       Записывает в NumFramesToRender значение FMath::Min(NumFramesTillNextGrainSpawn, RemainingFrames)
368 Возвращает OutAudio.Num()
```

<a id="sym-1181125"></a>

## Audio::FSoundWaveScrubber::UpdateGrainDecodeData

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 371 · function

```
void Audio::FSoundWaveScrubber::UpdateGrainDecodeData(FGrain & InGrain)
```

AST · строки 371–449

```
374 Если (!ensureMsgf(DecodedChunks.IsValidIndex(InGrain.DecodedDataChunkIndex), TEXT("Decoded data chunk index was invalid: %d"), InGrain.DecodedDataChunkIndex))
377   Записывает в InGrain.DecodedDataChunkIndex значение INDEX_NONE
378   Записывает в InGrain.CurrentRenderedFramesCount значение InGrain.GrainDurationFrames
379   Завершает вызов без значения
382 Объявляет — FDecodedDataChunk& DecodedData = DecodedChunks[InGrain.DecodedDataChunkIndex];
385 Объявляет — int32 NumReadFramesInDecodedData = DecodedData.PCMAudio.Num() / NumChannels;
388 Объявляет — int32 NumFramesOffsetInDecodedData = InGrain.CurrentReadFrame - DecodedData.FrameStart;
389 Объявляет — int32 NumFramesPossibleToRenderInChunk = NumReadFramesInDecodedData - NumFramesOffsetInDecodedData;
393 Если (NumFramesOffsetInDecodedData < 0 || NumFramesPossibleToRenderInChunk < 0)
396   Записывает в DecodedData.NumGrainsUsingChunk значение FMath::Max(DecodedData.NumGrainsUsingChunk - 1, 0)
397   Объявляет — int32 NewIndex = GetDecodedDataChunkIndexForCurrentReadIndex(InGrain.CurrentReadFrame);
398   Если (NewIndex == INDEX_NONE)
400     Записывает в NewIndex значение DecodeDataChunkIndexForCurrentReadIndex(InGrain.CurrentReadFrame)
404   Если (!ensureMsgf(NewIndex != INDEX_NONE, TEXT("Failed to reacquire decode chunk in soundwave scrubber at current read frame: %d"), InGrain.CurrentReadFrame))
406     Записывает в InGrain.DecodedDataChunkIndex значение INDEX_NONE
407     Записывает в InGrain.CurrentRenderedFramesCount значение InGrain.GrainDurationFrames
408     Завершает вызов без значения
412   Записывает в InGrain.DecodedDataChunkIndex значение NewIndex
413   Операция — DecodedChunks[InGrain.DecodedDataChunkIndex].NumGrainsUsingChunk++
416 Иначе
416   Если (NumFramesPossibleToRenderInChunk == 0)
419     Записывает в DecodedData.NumGrainsUsingChunk значение FMath::Max(DecodedData.NumGrainsUsingChunk - 1, 0)
421     Объявляет — int32 NewIndex = GetDecodedDataChunkIndexForCurrentReadIndex(InGrain.CurrentReadFrame);
422     Если (NewIndex == INDEX_NONE)
424       Записывает в NewIndex значение DecodeDataChunkIndexForCurrentReadIndex(InGrain.CurrentReadFrame)
426     Если (!ensureMsgf(NewIndex != INDEX_NONE, TEXT("Couldn't find a decoded data chunk for current read frame: %d"), InGrain.CurrentReadFrame))
429       Записывает в InGrain.DecodedDataChunkIndex значение INDEX_NONE
430       Записывает в InGrain.CurrentRenderedFramesCount значение InGrain.GrainDurationFrames
431       Завершает вызов без значения
436     Объявляет — const int32 NewFrameStart = DecodedChunks[NewIndex].FrameStart;
437     Объявляет — const int32 NewFrameEnd = NewFrameStart + DecodedChunks[NewIndex].PCMAudio.Num() / NumChannels;
438     Если (!ensureMsgf(InGrain.CurrentReadFrame >= NewFrameStart && InGrain.CurrentReadFrame < NewFrameEnd, TEXT("Current read frame (%d) is out of range [%d, %d)."), InGrain.CurrentReadFrame, NewFrameStart, NewFrameEnd))
441       Записывает в InGrain.CurrentRenderedFramesCount значение InGrain.GrainDurationFrames
442       Завершает вызов без значения
446     Записывает в InGrain.DecodedDataChunkIndex значение NewIndex
447     Операция — DecodedChunks[InGrain.DecodedDataChunkIndex].NumGrainsUsingChunk++
```

<a id="sym-1181126"></a>

## Audio::FSoundWaveScrubber::RenderActiveGrains

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 451 · function

```
void Audio::FSoundWaveScrubber::RenderActiveGrains(TArrayView<float> & OutAudio,int32 InStartFrame,int32 NumFramesToRender)
```

AST · строки 451–543

```
453 Вызывает check(NumChannels > 0)
456 Цикл — for (int32 GrainIndex = ActiveGrains.Num() - 1; GrainIndex >= 0; --GrainIndex)
458   Объявляет — FGrain& Grain = ActiveGrains[GrainIndex];
461   Объявляет — int32 NumFramesLeftInGrain = Grain.GrainDurationFrames - Grain.CurrentRenderedFramesCount;
462   Объявляет — int32 NumFramesLeftToRender = FMath::Min(NumFramesToRender, NumFramesLeftInGrain);
463   Записывает в NumFramesLeftToRender значение FMath::Max(NumFramesLeftToRender, 0)
465   Объявляет — int32 GrainWriteIndex = InStartFrame;
467   Объявляет — bool bGrainFinished = (NumFramesLeftInGrain == 0);
468   Цикл с условием — while (NumFramesLeftToRender > 0 && !bGrainFinished)
471     Вызывает UpdateGrainDecodeData(Grain)
474     Если (!DecodedChunks.IsValidIndex(Grain.DecodedDataChunkIndex))
476       Записывает в bGrainFinished значение true
477       Выходит из ближайшего цикла или switch — break;
481     Объявляет — const FDecodedDataChunk& DecodedData = DecodedChunks[Grain.DecodedDataChunkIndex];
484     Объявляет — int32 NumReadFramesInDecodedData = DecodedData.PCMAudio.Num() / NumChannels;
487     Объявляет — int32 NumFramesOffsetInDecodedData = FMath::Max(Grain.CurrentReadFrame - DecodedData.FrameStart, 0);
488     Объявляет — int32 NumFramesPossibleToRenderInChunk = FMath::Max(NumReadFramesInDecodedData - NumFramesOffsetInDecodedData, 0);
492     Объявляет — int32 NumFramesToRenderInThisChunk = FMath::Min(NumFramesPossibleToRenderInChunk, NumFramesLeftToRender);
493     Записывает в NumFramesToRenderInThisChunk значение FMath::Max(NumFramesToRenderInThisChunk, 0)
495     Объявляет — int32 SampleWriteIndex = GrainWriteIndex * NumChannels;
496     Объявляет — int32 SampleReadIndex = NumFramesOffsetInDecodedData * NumChannels;
499     Объявляет — const float* DecodedPCMDataPtr = DecodedData.PCMAudio.GetData();
500     Объявляет — float* OutDataPtr = OutAudio.GetData();
502     Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFramesToRenderInThisChunk; ++FrameIndex)
507       Объявляет — float EnvelopeFraction = FMath::Clamp((float)Grain.CurrentRenderedFramesCount++ / Grain.GrainDurationFrames, 0.0f, 1.0f);
508       Объявляет — float GrainAmplitude = Audio::Grain::GetValue(GrainEnvelope, EnvelopeFraction);
510       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
513         Объявляет — float DecodedSampleValue = DecodedPCMDataPtr[SampleReadIndex++];
516         Обновляет DecodedSampleValue операцией *= с GrainAmplitude
519         Обновляет OutDataPtr[SampleWriteIndex++] операцией += с DecodedSampleValue
523     Обновляет Grain.CurrentReadFrame операцией += с NumFramesToRenderInThisChunk
525     Обновляет GrainWriteIndex операцией += с NumFramesToRenderInThisChunk
526     Обновляет NumFramesLeftToRender операцией -= с NumFramesToRenderInThisChunk
528     Записывает в bGrainFinished значение (Grain.CurrentRenderedFramesCount >= Grain.GrainDurationFrames)
532   Если (bGrainFinished)
534     Если (DecodedChunks.IsValidIndex(Grain.DecodedDataChunkIndex))
536       Объявляет — FDecodedDataChunk& DataChunk = DecodedChunks[Grain.DecodedDataChunkIndex];
537       Записывает в DataChunk.NumGrainsUsingChunk значение FMath::Max(DataChunk.NumGrainsUsingChunk - 1, 0)
539     Вызывает ActiveGrains.RemoveAtSwap(GrainIndex, EAllowShrinking::No)
540     Записывает в NumActiveGrains значение FMath::Max(NumActiveGrains - 1, 0)
```

<a id="sym-1181127"></a>

## Audio::FSoundWaveScrubberGenerator::Init

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 545 · function

```
void Audio::FSoundWaveScrubberGenerator::Init(TSharedRef<const FSoundWaveProxy> InSoundWaveProxyRef,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds)
```

AST · строки 545–549

```
547 Записывает в NumChannels значение InNumChannels
548 Вызывает SoundWaveScrubber.Init(InSoundWaveProxyRef, InSampleRate, InNumChannels, InPlayheadTimeSeconds)
```

<a id="sym-1181128"></a>

## Audio::FSoundWaveScrubberGenerator::Init

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 551 · function

```
void Audio::FSoundWaveScrubberGenerator::Init(FSoundWaveProxyPtr InSoundWaveProxyPtr,float InSampleRate,int32 InNumChannels,float InPlayheadTimeSeconds)
```

AST · строки 551–560

```
553 Если (!ensure(InSoundWaveProxyPtr))
555   Завершает вызов без значения
558 Объявляет — TSharedRef<const FSoundWaveProxy> ProxyRef = InSoundWaveProxyPtr->AsShared();
559 Вызывает this->Init(ProxyRef, InSampleRate, InNumChannels, InPlayheadTimeSeconds)
```

<a id="sym-1181129"></a>

## Audio::FSoundWaveScrubberGenerator::SetIsScrubbing

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 562 · function

```
void Audio::FSoundWaveScrubberGenerator::SetIsScrubbing(bool bInIsScrubbing)
```

Передаёт управление SoundWaveScrubber.SetIsScrubbing с аргументами bInIsScrubbing. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает SoundWaveScrubber.SetIsScrubbing(bInIsScrubbing)
```

<a id="sym-1181130"></a>

## Audio::FSoundWaveScrubberGenerator::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 567 · function

```
void Audio::FSoundWaveScrubberGenerator::SetIsScrubbingWhileStationary(bool bInScrubWhileStationary)
```

Передаёт управление SoundWaveScrubber.SetIsScrubbingWhileStationary с аргументами bInScrubWhileStationary. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает SoundWaveScrubber.SetIsScrubbingWhileStationary(bInScrubWhileStationary)
```

<a id="sym-1181131"></a>

## Audio::FSoundWaveScrubberGenerator::SetPlayheadTime

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 572 · function

```
void Audio::FSoundWaveScrubberGenerator::SetPlayheadTime(float InPlayheadTimeSeconds)
```

Передаёт управление SoundWaveScrubber.SetPlayheadTime с аргументами InPlayheadTimeSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает SoundWaveScrubber.SetPlayheadTime(InPlayheadTimeSeconds)
```

<a id="sym-1181132"></a>

## Audio::FSoundWaveScrubberGenerator::SetGrainDurationRange

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 577 · function

```
void Audio::FSoundWaveScrubberGenerator::SetGrainDurationRange(const FVector2D & InGrainDurationRange)
```

Передаёт управление SoundWaveScrubber.SetGrainDurationRange с аргументами InGrainDurationRange. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает SoundWaveScrubber.SetGrainDurationRange(InGrainDurationRange)
```

<a id="sym-1181133"></a>

## Audio::FSoundWaveScrubberGenerator::OnGenerateAudio

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 582 · function

```
int32 Audio::FSoundWaveScrubberGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 582–587

```
584 Вызывает FMemory::Memzero(OutAudio, NumSamples*sizeof(float))
585 Объявляет — TArrayView<float> OutView = TArrayView<float>(OutAudio, NumSamples);
586 Возвращает SoundWaveScrubber.RenderAudio(OutView)
```

<a id="sym-1181134"></a>

## Audio::FSoundWaveScrubberGenerator::GetDesiredNumSamplesToRenderPerCallback

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 589 · function

```
int32 Audio::FSoundWaveScrubberGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

AST · строки 589–592

```
591 Возвращает 256 * NumChannels
```

<a id="sym-1181135"></a>

## Audio::FSoundWaveScrubberGenerator::IsFinished

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 594 · function

```
bool Audio::FSoundWaveScrubberGenerator::IsFinished() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–598

```
597 Возвращает false
```

<a id="sym-1181136"></a>

## UScrubbedSound::UScrubbedSound

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 602 · function

```
UScrubbedSound::UScrubbedSound(const FObjectInitializer & ObjectInitializer)
```

AST · строки 602–606

```
603 Инициализирует — : Super(ObjectInitializer)
605 Записывает в bProcedural значение true
```

<a id="sym-1181137"></a>

## UScrubbedSound::CreateSoundGenerator

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 608 · function

```
ISoundGeneratorPtr UScrubbedSound::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 608–628

```
610 Объявляет — using namespace Audio;
612 Если (SoundWaveToScrub)
614   Объявляет — TSharedRef<const FSoundWaveProxy> SoundWaveProxyRef = SoundWaveToScrub->GetSoundWaveProxy();
616   Записывает в SoundWaveScrubber значение ISoundGeneratorPtr(new FSoundWaveScrubberGenerator())
618   Объявляет — FSoundWaveScrubberGenerator* Scrubber = static_cast<FSoundWaveScrubberGenerator*>(SoundWaveScrubber.Get());
619   Вызывает Scrubber->Init(SoundWaveProxyRef, InParams.SampleRate, NumChannels, PlayheadTimeSeconds)
620   Вызывает Scrubber->SetIsScrubbing(bIsScrubbing)
621   Вызывает Scrubber->SetIsScrubbingWhileStationary(bScrubWhileStationary)
622   Вызывает Scrubber->SetGrainDurationRange(GrainDurationRange)
624   Возвращает SoundWaveScrubber
627 Возвращает nullptr
```

<a id="sym-1181138"></a>

## UScrubbedSound::SetSoundWave

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 630 · function

```
void UScrubbedSound::SetSoundWave(USoundWave * InSoundWave)
```

AST · строки 630–634

```
632 Записывает в SoundWaveToScrub значение InSoundWave
633 Записывает в NumChannels значение InSoundWave->NumChannels
```

<a id="sym-1181139"></a>

## UScrubbedSound::SetIsScrubbing

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 636 · function

```
void UScrubbedSound::SetIsScrubbing(bool bInIsScrubbing)
```

AST · строки 636–646

```
638 Объявляет — using namespace Audio;
640 Записывает в bIsScrubbing значение bInIsScrubbing
641 Если (SoundWaveScrubber.IsValid())
643   Объявляет — FSoundWaveScrubberGenerator* Scrubber = static_cast<FSoundWaveScrubberGenerator*>(SoundWaveScrubber.Get());
644   Вызывает Scrubber->SetIsScrubbing(bIsScrubbing)
```

<a id="sym-1181140"></a>

## UScrubbedSound::SetIsScrubbingWhileStationary

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 648 · function

```
void UScrubbedSound::SetIsScrubbingWhileStationary(bool bInScrubWhileStationary)
```

AST · строки 648–658

```
650 Объявляет — using namespace Audio;
652 Записывает в bScrubWhileStationary значение bInScrubWhileStationary
653 Если (SoundWaveScrubber.IsValid())
655   Объявляет — FSoundWaveScrubberGenerator* Scrubber = static_cast<FSoundWaveScrubberGenerator*>(SoundWaveScrubber.Get());
656   Вызывает Scrubber->SetIsScrubbingWhileStationary(bInScrubWhileStationary)
```

<a id="sym-1181141"></a>

## UScrubbedSound::SetPlayheadTime

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 660 · function

```
void UScrubbedSound::SetPlayheadTime(float InPlayheadTimeSeconds)
```

AST · строки 660–670

```
662 Объявляет — using namespace Audio;
664 Записывает в PlayheadTimeSeconds значение InPlayheadTimeSeconds
665 Если (SoundWaveScrubber.IsValid())
667   Объявляет — FSoundWaveScrubberGenerator* Scrubber = static_cast<FSoundWaveScrubberGenerator*>(SoundWaveScrubber.Get());
668   Вызывает Scrubber->SetPlayheadTime(InPlayheadTimeSeconds)
```

<a id="sym-1181142"></a>

## UScrubbedSound::SetGrainDurationRange

Source/Runtime/AudioMixer/Private/Generators/SoundWaveScrubber.cpp, строка 672 · function

```
void UScrubbedSound::SetGrainDurationRange(const FVector2D & InGrainDurationRangeSeconds)
```

AST · строки 672–682

```
674 Объявляет — using namespace Audio;
676 Записывает в GrainDurationRange значение InGrainDurationRangeSeconds
677 Если (SoundWaveScrubber.IsValid())
679   Объявляет — FSoundWaveScrubberGenerator* Scrubber = static_cast<FSoundWaveScrubberGenerator*>(SoundWaveScrubber.Get());
680   Вызывает Scrubber->SetGrainDurationRange(GrainDurationRange)
```

<a id="sym-1181143"></a>

## Audio::IAudioMixerRenderStep::~IAudioMixerRenderStep

Source/Runtime/AudioMixer/Private/IAudioMixerRenderStep.h, строка 14 · prototype

```
Audio::IAudioMixerRenderStep::~IAudioMixerRenderStep()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181144"></a>

## Audio::IAudioMixerRenderStep::DoRenderStep

Source/Runtime/AudioMixer/Private/IAudioMixerRenderStep.h, строка 17 · prototype

```
void Audio::IAudioMixerRenderStep::DoRenderStep()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181145"></a>

## Audio::IAudioMixerRenderStep::GetRenderStepName

Source/Runtime/AudioMixer/Private/IAudioMixerRenderStep.h, строка 20 · prototype

```
const TCHAR * Audio::IAudioMixerRenderStep::GetRenderStepName()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181146"></a>

## Audio::FQuartzClockProxy::FQuartzClockProxy

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 22 · function

```
Audio::FQuartzClockProxy::FQuartzClockProxy(TSharedPtr<FQuartzClock,ESPMode::ThreadSafe> InClock)
```

AST · строки 22–27

```
23 Инициализирует — : ClockId(InClock->GetName()) , SharedQueue(InClock->GetCommandQueue()) , ClockWeakPtr(InClock)
26 Пустое тело функции.
```

<a id="sym-1181147"></a>

## Audio::FQuartzClockProxy::IsValid

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 29 · function

```
bool Audio::FQuartzClockProxy::IsValid() const
```

AST · строки 29–32

```
31 Возвращает SharedQueue.Pin().IsValid()
```

<a id="sym-1181148"></a>

## Audio::FQuartzClockProxy::DoesClockExist

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 34 · function

```
bool Audio::FQuartzClockProxy::DoesClockExist() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает IsValid()
```

<a id="sym-1181149"></a>

## Audio::FQuartzClockProxy::IsClockRunning

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 39 · function

```
bool Audio::FQuartzClockProxy::IsClockRunning() const
```

AST · строки 39–48

```
41 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
42 Если (!ClockPtr)
44   Возвращает false
47 Возвращает ClockPtr->IsRunning()
```

<a id="sym-1181150"></a>

## Audio::FQuartzClockProxy::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 50 · function

```
float Audio::FQuartzClockProxy::GetDurationOfQuantizationTypeInSeconds(const EQuartzCommandQuantization & QuantizationType,float Multiplier) const
```

AST · строки 50–59

```
52 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
53 Если (!ClockPtr)
55   Возвращает 0.f
58 Возвращает ClockPtr->GetDurationOfQuantizationTypeInSeconds(QuantizationType, Multiplier)
```

<a id="sym-1181151"></a>

## Audio::FQuartzClockProxy::GetBeatProgressPercent

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 61 · function

```
float Audio::FQuartzClockProxy::GetBeatProgressPercent(const EQuartzCommandQuantization & QuantizationType) const
```

AST · строки 61–71

```
64 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
65 Если (!ClockPtr)
67   Возвращает 0.f
70 Возвращает ClockPtr->GetBeatProgressPercent(QuantizationType)
```

<a id="sym-1181152"></a>

## Audio::FQuartzClockProxy::GetTickRate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 73 · function

```
Audio::FQuartzClockTickRate Audio::FQuartzClockProxy::GetTickRate() const
```

AST · строки 73–82

```
75 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
76 Если (!ClockPtr)
78   Возвращает {}
81 Возвращает ClockPtr->GetTickRate()
```

<a id="sym-1181153"></a>

## Audio::FQuartzClockProxy::GetCurrentClockTimestamp

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 84 · function

```
FQuartzTransportTimeStamp Audio::FQuartzClockProxy::GetCurrentClockTimestamp() const
```

AST · строки 84–93

```
86 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
87 Если (!ClockPtr)
89   Возвращает {}
92 Возвращает ClockPtr->GetCurrentTimestamp()
```

<a id="sym-1181154"></a>

## Audio::FQuartzClockProxy::GetEstimatedClockRunTimeSeconds

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 95 · function

```
float Audio::FQuartzClockProxy::GetEstimatedClockRunTimeSeconds() const
```

AST · строки 95–104

```
97 Объявляет — TSharedPtr<FQuartzClock, ESPMode::ThreadSafe> ClockPtr = ClockWeakPtr.Pin();
98 Если (!ClockPtr)
100   Возвращает 0.f
103 Возвращает ClockPtr->GetEstimatedRunTime()
```

<a id="sym-1181155"></a>

## Audio::FQuartzClockProxy::SendCommandToClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 107 · function

```
bool Audio::FQuartzClockProxy::SendCommandToClock(TFunction<void (FQuartzClock *)> InCommand)
```

AST · строки 107–121

```
109 Если (FQuartzClockCommandQueuePtr QueuePtr = SharedQueue.Pin())
111   Вызывает QueuePtr->PushLambda<Quartz::IQuartzClock>( [Command = MoveTemp(InCommand)](Quartz::IQuartzClock& InListener) { Command(static_cast<FQuartzClock*>(&InListener)); })
117   Возвращает true
120 Возвращает false
```

<a id="sym-1181156"></a>

## Audio::FQuartzClockProxy::SendCommandToClock::__anonc050a3320102

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 113 · function

```
Audio::FQuartzClockProxy::SendCommandToClock::__anonc050a3320102(Quartz::IQuartzClock& InListener)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [Command = MoveTemp(InCommand)]
114 Вызывает Command(static_cast<FQuartzClock*>(&InListener))
```

<a id="sym-1181157"></a>

## Audio::FQuartzClock::FQuartzClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 124 · function

```
Audio::FQuartzClock::FQuartzClock(const FName & InName,const FQuartzClockSettings & InClockSettings,FQuartzClockManager * InOwningClockManagerPtr)
```

AST · строки 124–143

```
125 Инициализирует — : Metronome(InClockSettings.TimeSignature, InName) , OwningClockManagerPtr(InOwningClockManagerPtr) , Name(InName) , bIsRunning(false) , bIgnoresFlush(InClockSettings.bIgnoreLevelChange)
131 Объявляет — FMixerDevice* MixerDevice = GetMixerDevice();
133 Если (MixerDevice)
135   Вызывает Metronome.SetSampleRate(MixerDevice->GetSampleRate())
137 Иначе
139   Вызывает Metronome.SetSampleRate(HeadlessClockSampleRateCvar)
142 Вызывает UpdateCachedState()
```

<a id="sym-1181158"></a>

## Audio::FQuartzClock::~FQuartzClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 145 · function

```
Audio::FQuartzClock::~FQuartzClock()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Shutdown()
```

<a id="sym-1181159"></a>

## Audio::FQuartzClock::ChangeTickRate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 150 · function

```
void Audio::FQuartzClock::ChangeTickRate(FQuartzClockTickRate InNewTickRate,int32 NumFramesLeft)
```

AST · строки 150–187

```
152 Объявляет — FMixerDevice* MixerDevice = GetMixerDevice();
154 Если (MixerDevice)
156   Вызывает InNewTickRate.SetSampleRate(MixerDevice->GetSampleRate())
158 Иначе
160   Вызывает InNewTickRate.SetSampleRate(HeadlessClockSampleRateCvar)
163 Вызывает Metronome.SetTickRate(InNewTickRate, NumFramesLeft)
164 Объявляет — FQuartzClockTickRate CurrentTickRate = Metronome.GetTickRate();
167 Объявляет — const double Ratio = InNewTickRate.GetFramesPerTick() / CurrentTickRate.GetFramesPerTick();
170 Перебор — for (auto& Command : PendingCommands)
172   Если (Command.Command && !Command.Command->ShouldDeadlineIgnoresBpmChanges())
174     Записывает в Command.NumFramesUntilExec значение NumFramesLeft + Ratio * (Command.NumFramesUntilExec - NumFramesLeft)
178 Перебор — for (auto& Command : ClockAlteringPendingCommands)
180   Если (Command.Command && !Command.Command->ShouldDeadlineIgnoresBpmChanges())
182     Записывает в Command.NumFramesUntilExec значение NumFramesLeft + Ratio * (Command.NumFramesUntilExec - NumFramesLeft)
186 Вызывает UpdateCachedState()
```

<a id="sym-1181160"></a>

## Audio::FQuartzClock::ChangeTimeSignature

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 189 · function

```
void Audio::FQuartzClock::ChangeTimeSignature(const FQuartzTimeSignature & InNewTimeSignature)
```

AST · строки 189–193

```
191 Вызывает Metronome.SetTimeSignature(InNewTimeSignature)
192 Вызывает UpdateCachedState()
```

<a id="sym-1181161"></a>

## Audio::FQuartzClock::Resume

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 195 · function

```
void Audio::FQuartzClock::Resume()
```

AST · строки 195–213

```
197 Если (bIsRunning == false)
199   Перебор — for (auto& Command : PendingCommands)
202     Вызывает Command.Command->OnClockStarted()
205   Перебор — for (auto& Command : ClockAlteringPendingCommands)
208     Вызывает Command.Command->OnClockStarted()
212 Записывает в bIsRunning значение true
```

<a id="sym-1181162"></a>

## Audio::FQuartzClock::Stop

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 215 · function

```
void Audio::FQuartzClock::Stop(bool CancelPendingEvents)
```

AST · строки 215–236

```
217 Записывает в bIsRunning значение false
218 Вызывает Metronome.ResetTransport()
219 Записывает в TickDelayLengthInFrames значение 0
221 Если (CancelPendingEvents)
223   Перебор — for (auto& Command : PendingCommands)
225     Вызывает Command.Command->Cancel()
228   Перебор — for (auto& Command : ClockAlteringPendingCommands)
230     Вызывает Command.Command->Cancel()
233   Вызывает PendingCommands.Reset()
234   Вызывает ClockAlteringPendingCommands.Reset()
```

<a id="sym-1181163"></a>

## Audio::FQuartzClock::Pause

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 238 · function

```
void Audio::FQuartzClock::Pause()
```

AST · строки 238–256

```
240 Если (bIsRunning)
242   Перебор — for (auto& Command : PendingCommands)
245     Вызывает Command.Command->OnClockPaused()
248   Перебор — for (auto& Command : ClockAlteringPendingCommands)
251     Вызывает Command.Command->OnClockPaused()
255 Записывает в bIsRunning значение false
```

<a id="sym-1181164"></a>

## Audio::FQuartzClock::Restart

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 258 · function

```
void Audio::FQuartzClock::Restart(bool bPause)
```

AST · строки 258–262

```
260 Записывает в bIsRunning значение !bPause
261 Записывает в TickDelayLengthInFrames значение 0
```

<a id="sym-1181165"></a>

## Audio::FQuartzClock::Shutdown

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 264 · function

```
void Audio::FQuartzClock::Shutdown()
```

AST · строки 264–278

```
266 Перебор — for (PendingCommand& PendingCommand : PendingCommands)
268   Вызывает PendingCommand.Command->Cancel()
271 Перебор — for (PendingCommand& PendingCommand : ClockAlteringPendingCommands)
273   Вызывает PendingCommand.Command->Cancel()
276 Вызывает PendingCommands.Reset()
277 Вызывает ClockAlteringPendingCommands.Reset()
```

<a id="sym-1181166"></a>

## Audio::FQuartzClock::LowResolutionTick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 280 · function

```
void Audio::FQuartzClock::LowResolutionTick(float InDeltaTimeSeconds)
```

AST · строки 280–286

```
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClock::Tick_LowRes)
283 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Quartz Clock Tick (low-res): %ls", *Name.ToString())
284 Вызывает PreTickCommands->PumpCommandQueue(*this)
285 Вызывает Tick(static_cast<int32>(InDeltaTimeSeconds * Metronome.GetTickRate().GetSampleRate()))
```

<a id="sym-1181167"></a>

## Audio::FQuartzClock::Tick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 288 · function

```
void Audio::FQuartzClock::Tick(int32 InNumFramesUntilNextTick)
```

AST · строки 288–324

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClock::Tick)
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClock::GameThreadCommands)
293 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Quartz Clock Tick: %ls", *Name.ToString())
295 Вызывает PreTickCommands->PumpCommandQueue(*this)
297 Если (!bIsRunning)
299   Завершает вызов без значения
302 Если (TickDelayLengthInFrames >= InNumFramesUntilNextTick)
304   Обновляет TickDelayLengthInFrames операцией -= с InNumFramesUntilNextTick
305   Завершает вызов без значения
308 Объявляет — const int32 FramesOfLatency = (ThreadLatencyInMilliseconds / 1000) * Metronome.GetTickRate().GetSampleRate();
309 Объявляет — int32 FramesToTick = InNumFramesUntilNextTick - TickDelayLengthInFrames;
313 Объявляет — const int32 OriginalTickDelayLengthInFrames = TickDelayLengthInFrames;
314 Вызывает TickInternal(FramesToTick, ClockAlteringPendingCommands, FramesOfLatency, OriginalTickDelayLengthInFrames)
315 Вызывает TickInternal(FramesToTick, PendingCommands, FramesOfLatency, OriginalTickDelayLengthInFrames)
318 Записывает в FramesToTick значение InNumFramesUntilNextTick - TickDelayLengthInFrames
319 Вызывает Metronome.Tick(FramesToTick, FramesOfLatency)
321 Записывает в TickDelayLengthInFrames значение 0
323 Вызывает UpdateCachedState()
```

<a id="sym-1181168"></a>

## Audio::FQuartzClock::GetCommandQueue

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 326 · function

```
FQuartzClockCommandQueueWeakPtr Audio::FQuartzClock::GetCommandQueue() const
```

AST · строки 326–334

```
328 Если (!PreTickCommands.IsValid())
330   Записывает в PreTickCommands значение MakeShared<FQuartzClockCommandQueueType>()
333 Возвращает PreTickCommands
```

<a id="sym-1181169"></a>

## Audio::FQuartzClock::TickInternal

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 336 · function

```
void Audio::FQuartzClock::TickInternal(int32 InNumFramesUntilNextTick,TArray<PendingCommand> & CommandsToTick,int32 FramesOfLatency,int32 FramesOfDelay)
```

AST · строки 336–376

```
338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClock::TickInternal)
339 Объявляет — bool bHaveCommandsToRemove = false;
342 Перебор — for (PendingCommand& PendingCommand : CommandsToTick)
345   Если (PendingCommand.NumFramesUntilExec < FramesOfLatency)
347     Вызывает PendingCommand.Command->AboutToStart()
351   Если (PendingCommand.NumFramesUntilExec < InNumFramesUntilNextTick)
353     Вызывает PendingCommand.Command->OnFinalCallback(PendingCommand.NumFramesUntilExec + FramesOfDelay)
354     Вызывает PendingCommand.Command.Reset()
355     Записывает в bHaveCommandsToRemove значение true
358   Иначе
360     Обновляет PendingCommand.NumFramesUntilExec операцией -= с InNumFramesUntilNextTick
361     Вызывает PendingCommand.Command->Update(PendingCommand.NumFramesUntilExec)
366 Если (bHaveCommandsToRemove)
368   Цикл — for (int32 i = CommandsToTick.Num() - 1; i >= 0; --i)
370     Если (!CommandsToTick[i].Command.IsValid())
372       Вызывает CommandsToTick.RemoveAtSwap(i)
```

<a id="sym-1181170"></a>

## Audio::FQuartzClock::UpdateCachedState

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 378 · function

```
void Audio::FQuartzClock::UpdateCachedState()
```

AST · строки 378–402

```
380 Объявляет — FScopeLock ScopeLock(&CachedClockStateCritSec);
382 Записывает в CachedClockState.TickRate значение Metronome.GetTickRate()
383 Записывает в CachedClockState.TimeStamp значение Metronome.GetTimeStamp()
384 Записывает в CachedClockState.RunTimeInSeconds значение (float)Metronome.GetTimeSinceStart()
386 Объявляет — const uint64 TempLastCacheTimestamp = CachedClockState.LastCacheTickCpuCycles64;
387 Записывает в CachedClockState.LastCacheTickCpuCycles64 значение Metronome.GetLastTickCpuCycles64()
388 Записывает в CachedClockState.LastCacheTickDeltaCpuCycles64 значение CachedClockState.LastCacheTickCpuCycles64 - TempLastCacheTimestamp
391 Вызывает FMemory::Memcpy(CachedClockState.MusicalDurationPhaseDeltas, CachedClockState.MusicalDurationPhases)
394 Вызывает Metronome.CalculateDurationPhases(CachedClockState.MusicalDurationPhases)
397 Объявляет — constexpr int32 NumDurations = static_cast<int32>(EQuartzCommandQuantization::Count);
398 Цикл — for(int32 i = 0; i < NumDurations; ++i)
400   Записывает в CachedClockState.MusicalDurationPhaseDeltas[i] значение FMath::Wrap(CachedClockState.MusicalDurationPhases[i] - CachedClockState.MusicalDurationPhaseDeltas[i], 0.f, 1.f)
```

<a id="sym-1181171"></a>

## Audio::FQuartzClock::SetSampleRate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 404 · function

```
void Audio::FQuartzClock::SetSampleRate(float InNewSampleRate)
```

AST · строки 404–415

```
406 Если (FMath::IsNearlyEqual(InNewSampleRate, Metronome.GetTickRate().GetSampleRate()))
408   Завершает вызов без значения
412 Вызывает Metronome.SetSampleRate(InNewSampleRate)
414 Вызывает UpdateCachedState()
```

<a id="sym-1181172"></a>

## Audio::FQuartzClock::IgnoresFlush

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 417 · function

```
bool Audio::FQuartzClock::IgnoresFlush() const
```

AST · строки 417–420

```
419 Возвращает bIgnoresFlush
```

<a id="sym-1181173"></a>

## Audio::FQuartzClock::DoesMatchSettings

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 422 · function

```
bool Audio::FQuartzClock::DoesMatchSettings(const FQuartzClockSettings & InClockSettings) const
```

AST · строки 422–425

```
424 Возвращает Metronome.GetTimeSignature() == InClockSettings.TimeSignature
```

<a id="sym-1181174"></a>

## Audio::FQuartzClock::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 427 · function

```
void Audio::FQuartzClock::SubscribeToTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

Передаёт управление Metronome.SubscribeToTimeDivision с аргументами InSubscriber, InQuantizationBoundary. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает Metronome.SubscribeToTimeDivision(InSubscriber, InQuantizationBoundary)
```

<a id="sym-1181175"></a>

## Audio::FQuartzClock::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 432 · function

```
void Audio::FQuartzClock::SubscribeToAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

Передаёт управление Metronome.SubscribeToAllTimeDivisions с аргументами InSubscriber. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает Metronome.SubscribeToAllTimeDivisions(InSubscriber)
```

<a id="sym-1181176"></a>

## Audio::FQuartzClock::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 437 · function

```
void Audio::FQuartzClock::UnsubscribeFromTimeDivision(FQuartzGameThreadSubscriber InSubscriber,EQuartzCommandQuantization InQuantizationBoundary)
```

Передаёт управление Metronome.UnsubscribeFromTimeDivision с аргументами InSubscriber, InQuantizationBoundary. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает Metronome.UnsubscribeFromTimeDivision(InSubscriber, InQuantizationBoundary)
```

<a id="sym-1181177"></a>

## Audio::FQuartzClock::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 442 · function

```
void Audio::FQuartzClock::UnsubscribeFromAllTimeDivisions(FQuartzGameThreadSubscriber InSubscriber)
```

Передаёт управление Metronome.UnsubscribeFromAllTimeDivisions с аргументами InSubscriber. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает Metronome.UnsubscribeFromAllTimeDivisions(InSubscriber)
```

<a id="sym-1181178"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 448 · function

```
void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizationBoundary InQuantizationBondary,TSharedPtr<IQuartzQuantizedCommand> InNewEvent)
```

AST · строки 448–522

```
450 Если (!ensure(InNewEvent.IsValid()))
452   Завершает вызов без значения
455 Если (!bIsRunning && InQuantizationBondary.bCancelCommandIfClockIsNotRunning)
457   Вызывает InNewEvent->Cancel()
458   Завершает вызов без значения
461 Если (InQuantizationBondary.bResetClockOnQueued)
463   Вызывает Stop(/* clear pending events = */true)
464   Вызывает Restart(!bIsRunning)
467 Если (!bIsRunning && InQuantizationBondary.bResumeClockOnQueued)
469   Вызывает Resume()
472 Объявляет — int32 FramesUntilExec = 0;
475 Если (InQuantizationBondary.Quantization == EQuartzCommandQuantization::None)
477   Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Quartz Command:(%ls) | Deadline (frames):[%i] | Boundary: [%ls]" , *InNewEvent->GetCommandName().ToString() , FramesUntilExec , *InQuantizationBondary.ToString() )
483   Вызывает InNewEvent->AboutToStart()
484   Вызывает InNewEvent->OnFinalCallback(0)
485   Завершает вызов без значения
489 Записывает в FramesUntilExec значение FMath::RoundToInt(Metronome.GetFramesUntilBoundary(InQuantizationBondary))
490 Объявляет — const int32 OverriddenFramesUntilExec = FMath::Max(0, InNewEvent->OverrideFramesUntilExec(FramesUntilExec));
491 Объявляет — const bool bOverridden = (FramesUntilExec != OverriddenFramesUntilExec);
493 Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Quartz Command:(%ls) | Deadline (frames):[%i%ls] | Boundary: [%ls]" , *InNewEvent->GetCommandName().ToString() , OverriddenFramesUntilExec , bOverridden? *FString::Printf(TEXT("(overridden from %i)"), FramesUntilExec) : TEXT("") , *InQuantizationBondary.ToString() )
501 Записывает в FramesUntilExec значение OverriddenFramesUntilExec
504 Вызывает InNewEvent->OnScheduled(Metronome.GetTickRate())
505 Вызывает InNewEvent->Update(FramesUntilExec)
508 Если (FramesUntilExec == 0)
510   Вызывает InNewEvent->AboutToStart()
514 Если (InNewEvent->IsClockAltering())
516   Вызывает ClockAlteringPendingCommands.Emplace(PendingCommand(MoveTemp(InNewEvent), FramesUntilExec))
518 Иначе
520   Вызывает PendingCommands.Emplace(PendingCommand(MoveTemp(InNewEvent), FramesUntilExec))
```

<a id="sym-1181179"></a>

## Audio::FQuartzClock::CancelQuantizedCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 524 · function

```
bool Audio::FQuartzClock::CancelQuantizedCommand(TSharedPtr<IQuartzQuantizedCommand> InCommandPtr)
```

AST · строки 524–532

```
526 Если (InCommandPtr->IsClockAltering())
528   Возвращает CancelQuantizedCommandInternal(InCommandPtr, ClockAlteringPendingCommands)
531 Возвращает CancelQuantizedCommandInternal(InCommandPtr, PendingCommands)
```

<a id="sym-1181180"></a>

## Audio::FQuartzClock::HasPendingEvents

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 534 · function

```
bool Audio::FQuartzClock::HasPendingEvents() const
```

AST · строки 534–538

```
537 Возвращает (NumPendingEvents() > 0)
```

<a id="sym-1181181"></a>

## Audio::FQuartzClock::NumPendingEvents

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 540 · function

```
int32 Audio::FQuartzClock::NumPendingEvents() const
```

AST · строки 540–543

```
542 Возвращает PendingCommands.Num() + ClockAlteringPendingCommands.Num()
```

<a id="sym-1181182"></a>

## Audio::FQuartzClock::IsRunning

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 545 · function

```
bool Audio::FQuartzClock::IsRunning() const
```

AST · строки 545–548

```
547 Возвращает bIsRunning
```

<a id="sym-1181183"></a>

## Audio::FQuartzClock::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 550 · function

```
float Audio::FQuartzClock::GetDurationOfQuantizationTypeInSeconds(const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

AST · строки 550–574

```
552 Объявляет — FScopeLock ScopeLock(&CachedClockStateCritSec);
555 Если (QuantizationType == EQuartzCommandQuantization::None)
557   Возвращает 0
561 Объявляет — double FramesUntilExec = CachedClockState.TickRate.GetFramesPerDuration(QuantizationType);
564 Объявляет — double SampleRate = CachedClockState.TickRate.GetSampleRate();
566 Если (!FMath::IsNearlyZero(SampleRate))
568   Возвращает (FramesUntilExec * Multiplier) / SampleRate
570 Иначе
572   Возвращает INDEX_NONE
```

<a id="sym-1181184"></a>

## Audio::FQuartzClock::GetBeatProgressPercent

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 576 · function

```
float Audio::FQuartzClock::GetBeatProgressPercent(const EQuartzCommandQuantization & QuantizationType) const
```

AST · строки 576–590

```
578 Если (CachedClockState.LastCacheTickDeltaCpuCycles64 == 0)
580   Возвращает CachedClockState.MusicalDurationPhases[static_cast<int32>(QuantizationType)]
584 Объявляет — const float LastPhase = CachedClockState.MusicalDurationPhases[static_cast<int32>(QuantizationType)];
585 Объявляет — const float PhaseDelta = CachedClockState.MusicalDurationPhaseDeltas[static_cast<int32>(QuantizationType)];
586 Объявляет — const uint64 CyclesSinceLastTick = FPlatformTime::Cycles64() - CachedClockState.LastCacheTickCpuCycles64;
587 Объявляет — const float EstimatedPercentToNextTick = static_cast<float>(CyclesSinceLastTick) / static_cast<float>(CachedClockState.LastCacheTickDeltaCpuCycles64);
589 Возвращает LastPhase + PhaseDelta * EstimatedPercentToNextTick
```

<a id="sym-1181185"></a>

## Audio::FQuartzClock::GetCurrentTimestamp

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 592 · function

```
FQuartzTransportTimeStamp Audio::FQuartzClock::GetCurrentTimestamp()
```

AST · строки 592–596

```
594 Объявляет — FScopeLock ScopeLock(&CachedClockStateCritSec);
595 Возвращает CachedClockState.TimeStamp
```

<a id="sym-1181186"></a>

## Audio::FQuartzClock::GetEstimatedRunTime

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 598 · function

```
float Audio::FQuartzClock::GetEstimatedRunTime()
```

AST · строки 598–602

```
600 Объявляет — FScopeLock ScopeLock(&CachedClockStateCritSec);
601 Возвращает CachedClockState.RunTimeInSeconds
```

<a id="sym-1181187"></a>

## Audio::FQuartzClock::GetMixerDevice

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 604 · function

```
FMixerDevice * Audio::FQuartzClock::GetMixerDevice()
```

AST · строки 604–613

```
606 Вызывает checkSlow(OwningClockManagerPtr)
607 Если (OwningClockManagerPtr)
609   Возвращает OwningClockManagerPtr->GetMixerDevice()
612 Возвращает nullptr
```

<a id="sym-1181188"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 615 · function

```
void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizedRequestData & InQuantizedRequestData)
```

AST · строки 615–625

```
617 Объявляет — float SampleRate = HeadlessClockSampleRateCvar;
618 Если (FMixerDevice* MixerDevice = GetMixerDevice())
620   Записывает в SampleRate значение MixerDevice->GetSampleRate()
623 Объявляет — FQuartzQuantizedCommandInitInfo Info(InQuantizedRequestData, SampleRate);
624 Вызывает AddQuantizedCommand(Info)
```

<a id="sym-1181189"></a>

## Audio::FQuartzClock::AddQuantizedCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 627 · function

```
void Audio::FQuartzClock::AddQuantizedCommand(FQuartzQuantizedCommandInitInfo & InQuantizationCommandInitInfo)
```

AST · строки 627–653

```
629 Если (!ensure(InQuantizationCommandInitInfo.QuantizedCommandPtr))
631   Завершает вызов без значения
636 Если (!ensure(EQuartzCommandType::PlaySound != InQuantizationCommandInitInfo.QuantizedCommandPtr->GetCommandType()))
638   Завершает вызов без значения
642 Объявляет — FMixerDevice* MixerDevice = GetMixerDevice();
643 Если (!MixerDevice && InQuantizationCommandInitInfo.QuantizedCommandPtr->RequiresAudioDevice())
645   Вызывает InQuantizationCommandInitInfo.QuantizedCommandPtr->Cancel()
650 Вызывает InQuantizationCommandInitInfo.SetOwningClockPtr(GetClockManager()->FindClock(GetName()))
651 Вызывает InQuantizationCommandInitInfo.QuantizedCommandPtr->OnQueued(InQuantizationCommandInitInfo)
652 Вызывает AddQuantizedCommand(InQuantizationCommandInitInfo.QuantizationBoundary, InQuantizationCommandInitInfo.QuantizedCommandPtr)
```

<a id="sym-1181190"></a>

## Audio::FQuartzClock::GetSourceManager

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 655 · function

```
FMixerSourceManager * Audio::FQuartzClock::GetSourceManager()
```

AST · строки 655–666

```
657 Объявляет — FMixerDevice* MixerDevice = GetMixerDevice();
659 Вызывает checkSlow(MixerDevice)
660 Если (MixerDevice)
662   Возвращает MixerDevice->GetSourceManager()
665 Возвращает nullptr
```

<a id="sym-1181191"></a>

## Audio::FQuartzClock::GetTickRate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 668 · function

```
FQuartzClockTickRate Audio::FQuartzClock::GetTickRate()
```

AST · строки 668–672

```
670 Объявляет — FScopeLock ScopeLock(&CachedClockStateCritSec);
671 Возвращает CachedClockState.TickRate
```

<a id="sym-1181192"></a>

## Audio::FQuartzClock::GetName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 674 · function

```
FName Audio::FQuartzClock::GetName() const
```

AST · строки 674–677

```
676 Возвращает Name
```

<a id="sym-1181193"></a>

## Audio::FQuartzClock::GetClockManager

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 679 · function

```
FQuartzClockManager * Audio::FQuartzClock::GetClockManager()
```

AST · строки 679–687

```
681 Вызывает checkSlow(OwningClockManagerPtr)
682 Если (OwningClockManagerPtr)
684   Возвращает OwningClockManagerPtr
686 Возвращает nullptr
```

<a id="sym-1181194"></a>

## Audio::FQuartzClock::ResetTransport

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 689 · function

```
void Audio::FQuartzClock::ResetTransport(const int32 NumFramesToTickBeforeReset)
```

AST · строки 689–697

```
691 Если (NumFramesToTickBeforeReset != 0)
693   Вызывает Metronome.Tick(NumFramesToTickBeforeReset)
696 Вызывает Metronome.ResetTransport()
```

<a id="sym-1181195"></a>

## Audio::FQuartzClock::AddToTickDelay

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 699 · function

```
void Audio::FQuartzClock::AddToTickDelay(int32 NumFramesOfDelayToAdd)
```

AST · строки 699–702

```
701 Обновляет TickDelayLengthInFrames операцией += с NumFramesOfDelayToAdd
```

<a id="sym-1181196"></a>

## Audio::FQuartzClock::SetTickDelay

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 704 · function

```
void Audio::FQuartzClock::SetTickDelay(int32 NumFramesOfDelay)
```

Выполняет присваивание TickDelayLengthInFrames из NumFramesOfDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–707

```
706 Записывает в TickDelayLengthInFrames значение NumFramesOfDelay
```

<a id="sym-1181197"></a>

## Audio::FQuartzClock::CancelQuantizedCommandInternal

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClock.cpp, строка 709 · function

```
bool Audio::FQuartzClock::CancelQuantizedCommandInternal(TSharedPtr<IQuartzQuantizedCommand> InCommandPtr,TArray<PendingCommand> & CommandsToTick)
```

AST · строки 709–724

```
711 Цикл — for (int32 i = CommandsToTick.Num() - 1; i >= 0; --i)
713   Объявляет — PendingCommand& PendingCommand = CommandsToTick[i];
715   Если (PendingCommand.Command == InCommandPtr)
717     Вызывает PendingCommand.Command->Cancel()
718     Вызывает CommandsToTick.RemoveAtSwap(i)
719     Возвращает true
723 Возвращает false
```

<a id="sym-1181198"></a>

## UQuartzClockHandle::UQuartzClockHandle

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 14 · function

```
UQuartzClockHandle::UQuartzClockHandle()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1181199"></a>

## UQuartzClockHandle::~UQuartzClockHandle

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 18 · function

```
UQuartzClockHandle::~UQuartzClockHandle()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1181200"></a>

## UQuartzClockHandle::BeginDestroy

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 22 · function

```
void UQuartzClockHandle::BeginDestroy()
```

AST · строки 22–28

```
24 Вызывает Super::BeginDestroy()
26 Объявляет — auto Subscriber = GetQuartzSubscriber();
27 Вызывает RawHandle.SendCommandToClock([Subscriber](Audio::FQuartzClock* InClock) { InClock->UnsubscribeFromAllTimeDivisions(Subscriber); })
```

<a id="sym-1181201"></a>

## UQuartzClockHandle::BeginDestroy::__anon28e5d57e0102

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 27 · function

```
UQuartzClockHandle::BeginDestroy::__anon28e5d57e0102(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [Subscriber]
27 Вызывает InClock->UnsubscribeFromAllTimeDivisions(Subscriber)
```

<a id="sym-1181202"></a>

## UQuartzClockHandle::ShouldUnsubscribe

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 30 · function

```
bool UQuartzClockHandle::ShouldUnsubscribe()
```

AST · строки 30–33

```
32 Возвращает !RawHandle.IsValid()
```

<a id="sym-1181203"></a>

## UQuartzClockHandle::StartClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 35 · function

```
void UQuartzClockHandle::StartClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

AST · строки 35–39

```
37 Записывает в ClockHandle значение this
38 Вызывает ResumeClock(WorldContextObject, ClockHandle)
```

<a id="sym-1181204"></a>

## UQuartzClockHandle::StopClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 41 · function

```
void UQuartzClockHandle::StopClock(const UObject * WorldContextObject,bool bCancelPendingEvents,UQuartzClockHandle * & ClockHandle)
```

AST · строки 41–45

```
43 Записывает в ClockHandle значение this
44 Вызывает RawHandle.SendCommandToClock([bCancelPendingEvents](Audio::FQuartzClock* InClock) { InClock->Stop(bCancelPendingEvents); })
```

<a id="sym-1181205"></a>

## UQuartzClockHandle::StopClock::__anon28e5d57e0202

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 44 · function

```
UQuartzClockHandle::StopClock::__anon28e5d57e0202(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [bCancelPendingEvents]
44 Вызывает InClock->Stop(bCancelPendingEvents)
```

<a id="sym-1181206"></a>

## UQuartzClockHandle::PauseClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 47 · function

```
void UQuartzClockHandle::PauseClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

AST · строки 47–51

```
49 Записывает в ClockHandle значение this
50 Вызывает RawHandle.SendCommandToClock([](Audio::FQuartzClock* InClock) { InClock->Pause(); })
```

<a id="sym-1181207"></a>

## UQuartzClockHandle::PauseClock::__anon28e5d57e0302

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 50 · function

```
UQuartzClockHandle::PauseClock::__anon28e5d57e0302(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Вызывает InClock->Pause()
```

<a id="sym-1181208"></a>

## UQuartzClockHandle::ResumeClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 54 · function

```
void UQuartzClockHandle::ResumeClock(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

AST · строки 54–58

```
56 Записывает в ClockHandle значение this
57 Вызывает RawHandle.SendCommandToClock([](Audio::FQuartzClock* InClock) { InClock->Resume(); })
```

<a id="sym-1181209"></a>

## UQuartzClockHandle::ResumeClock::__anon28e5d57e0402

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 57 · function

```
UQuartzClockHandle::ResumeClock::__anon28e5d57e0402(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Вызывает InClock->Resume()
```

<a id="sym-1181210"></a>

## UQuartzClockHandle::QueueQuantizedSound

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 60 · function

```
void UQuartzClockHandle::QueueQuantizedSound(const UObject * WorldContextObject,UQuartzClockHandle * & InClockHandle,const FAudioComponentCommandInfo & InAudioComponentData,const FOnQuartzCommandEventBP & InDelegate,const FQuartzQuantizationBoundary & InTargetBoundary)
```

AST · строки 60–77

```
62 Записывает в InClockHandle значение this
63 Объявляет — FName ClockName = GetClockName();
66 Объявляет — TSharedPtr<Audio::FQuantizedQueueCommand> QueueCommandPtr = MakeShared<Audio::FQuantizedQueueCommand>();
67 Вызывает QueueCommandPtr->SetQueueCommand(InAudioComponentData)
70 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo = UQuartzSubsystem::CreateRequestDataForSchedulePlaySound(InClockHandle, InDelegate, InTargetBoundary);
73 Вызывает CommandInitInfo.QuantizedCommandPtr.Reset()
74 Записывает в CommandInitInfo.QuantizedCommandPtr значение QueueCommandPtr
76 Вызывает RawHandle.SendCommandToClock([CommandInitInfo](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(CommandInitInfo); })
```

<a id="sym-1181211"></a>

## UQuartzClockHandle::QueueQuantizedSound::__anon28e5d57e0502

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 76 · function

```
UQuartzClockHandle::QueueQuantizedSound::__anon28e5d57e0502(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [CommandInitInfo]
76 Вызывает InClock->AddQuantizedCommand(CommandInitInfo)
```

<a id="sym-1181212"></a>

## UQuartzClockHandle::ResetTransport

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 80 · function

```
void UQuartzClockHandle::ResetTransport(const UObject * WorldContextObject,const FOnQuartzCommandEventBP & InDelegate)
```

AST · строки 80–84

```
82 Объявляет — Audio::FQuartzQuantizedRequestData Data(UQuartzSubsystem::CreateRequestDataForTransportReset(this, FQuartzQuantizationBoundary(EQuartzCommandQuantization::Bar), InDelegate));
83 Вызывает RawHandle.SendCommandToClock([Data](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(Data); })
```

<a id="sym-1181213"></a>

## UQuartzClockHandle::ResetTransport::__anon28e5d57e0602

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 83 · function

```
UQuartzClockHandle::ResetTransport::__anon28e5d57e0602(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [Data]
83 Вызывает InClock->AddQuantizedCommand(Data)
```

<a id="sym-1181214"></a>

## UQuartzClockHandle::ResetTransportQuantized

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 86 · function

```
void UQuartzClockHandle::ResetTransportQuantized(const UObject * WorldContextObject,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle)
```

AST · строки 86–91

```
88 Записывает в ClockHandle значение this
89 Объявляет — Audio::FQuartzQuantizedRequestData Data(UQuartzSubsystem::CreateRequestDataForTransportReset(this, InQuantizationBoundary, InDelegate));
90 Вызывает RawHandle.SendCommandToClock([Data](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(Data); })
```

<a id="sym-1181215"></a>

## UQuartzClockHandle::ResetTransportQuantized::__anon28e5d57e0702

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 90 · function

```
UQuartzClockHandle::ResetTransportQuantized::__anon28e5d57e0702(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [Data]
90 Вызывает InClock->AddQuantizedCommand(Data)
```

<a id="sym-1181216"></a>

## UQuartzClockHandle::IsClockRunning

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 95 · function

```
bool UQuartzClockHandle::IsClockRunning(const UObject * WorldContextObject)
```

Возвращает результат RawHandle.IsClockRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает RawHandle.IsClockRunning()
```

<a id="sym-1181217"></a>

## UQuartzClockHandle::NotifyOnQuantizationBoundary

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 100 · function

```
void UQuartzClockHandle::NotifyOnQuantizationBoundary(const UObject * WorldContextObject,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,float OffsetInMilliseconds)
```

AST · строки 100–104

```
102 Объявляет — Audio::FQuartzQuantizedRequestData Data(UQuartzSubsystem::CreateRequestDataForQuantizedNotify(this, InQuantizationBoundary, InDelegate, OffsetInMilliseconds));
103 Вызывает RawHandle.SendCommandToClock([Data](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(Data); })
```

<a id="sym-1181218"></a>

## UQuartzClockHandle::NotifyOnQuantizationBoundary::__anon28e5d57e0802

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 103 · function

```
UQuartzClockHandle::NotifyOnQuantizationBoundary::__anon28e5d57e0802(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [Data]
103 Вызывает InClock->AddQuantizedCommand(Data)
```

<a id="sym-1181219"></a>

## UQuartzClockHandle::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 106 · function

```
float UQuartzClockHandle::GetDurationOfQuantizationTypeInSeconds(const UObject * WorldContextObject,const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

Возвращает результат RawHandle.GetDurationOfQuantizationTypeInSeconds с аргументами QuantizationType, Multiplier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает RawHandle.GetDurationOfQuantizationTypeInSeconds(QuantizationType, Multiplier)
```

<a id="sym-1181220"></a>

## UQuartzClockHandle::GetCurrentTimestamp

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 111 · function

```
FQuartzTransportTimeStamp UQuartzClockHandle::GetCurrentTimestamp(const UObject * WorldContextObject)
```

Возвращает результат RawHandle.GetCurrentClockTimestamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает RawHandle.GetCurrentClockTimestamp()
```

<a id="sym-1181221"></a>

## UQuartzClockHandle::GetEstimatedRunTime

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 116 · function

```
float UQuartzClockHandle::GetEstimatedRunTime(const UObject * WorldContextObject)
```

Возвращает результат RawHandle.GetEstimatedClockRunTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает RawHandle.GetEstimatedClockRunTimeSeconds()
```

<a id="sym-1181222"></a>

## UQuartzClockHandle::StartOtherClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 121 · function

```
void UQuartzClockHandle::StartOtherClock(const UObject * WorldContextObject,FName OtherClockName,FQuartzQuantizationBoundary InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

AST · строки 121–131

```
123 Если (OtherClockName == CurrentClockId)
125   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Clock: (%ls) is attempting to start itself on a quantization boundary.  Ignoring command", *CurrentClockId.ToString())
126   Завершает вызов без значения
129 Объявляет — Audio::FQuartzQuantizedRequestData Data(UQuartzSubsystem::CreateRequestDataForStartOtherClock(this, OtherClockName, InQuantizationBoundary, InDelegate));
130 Вызывает RawHandle.SendCommandToClock([Data](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(Data); })
```

<a id="sym-1181223"></a>

## UQuartzClockHandle::StartOtherClock::__anon28e5d57e0902

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 130 · function

```
UQuartzClockHandle::StartOtherClock::__anon28e5d57e0902(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [Data]
130 Вызывает InClock->AddQuantizedCommand(Data)
```

<a id="sym-1181224"></a>

## UQuartzClockHandle::SubscribeToQuantizationEvent

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 134 · function

```
void UQuartzClockHandle::SubscribeToQuantizationEvent(const UObject * WorldContextObject,EQuartzCommandQuantization InQuantizationBoundary,const FOnQuartzMetronomeEventBP & OnQuantizationEvent,UQuartzClockHandle * & ClockHandle)
```

AST · строки 134–148

```
136 Записывает в ClockHandle значение this
138 Если (InQuantizationBoundary == EQuartzCommandQuantization::None)
140   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Clock: (%ls) is attempting to subscribe to 'NONE' as a Quantization Boundary.  Ignoring request", *CurrentClockId.ToString())
141   Завершает вызов без значения
144 Вызывает AddMetronomeBpDelegate(InQuantizationBoundary, OnQuantizationEvent)
146 Объявляет — auto Subscriber = GetQuartzSubscriber();
147 Вызывает RawHandle.SendCommandToClock([Subscriber, InQuantizationBoundary](Audio::FQuartzClock* InClock) { InClock->SubscribeToTimeDivision(Subscriber, InQuantizationBoundary); })
```

<a id="sym-1181225"></a>

## UQuartzClockHandle::SubscribeToQuantizationEvent::__anon28e5d57e0a02

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 147 · function

```
UQuartzClockHandle::SubscribeToQuantizationEvent::__anon28e5d57e0a02(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [Subscriber, InQuantizationBoundary]
147 Вызывает InClock->SubscribeToTimeDivision(Subscriber, InQuantizationBoundary)
```

<a id="sym-1181226"></a>

## UQuartzClockHandle::SubscribeToAllQuantizationEvents

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 150 · function

```
void UQuartzClockHandle::SubscribeToAllQuantizationEvents(const UObject * WorldContextObject,const FOnQuartzMetronomeEventBP & OnQuantizationEvent,UQuartzClockHandle * & ClockHandle)
```

AST · строки 150–161

```
152 Записывает в ClockHandle значение this
154 Цикл — for (int32 i = 0; i < static_cast<int32>(EQuartzCommandQuantization::Count) - 1; ++i)
156   Вызывает AddMetronomeBpDelegate(static_cast<EQuartzCommandQuantization>(i), OnQuantizationEvent)
159 Объявляет — auto Subscriber = GetQuartzSubscriber();
160 Вызывает RawHandle.SendCommandToClock([Subscriber](Audio::FQuartzClock* InClock) { InClock->SubscribeToAllTimeDivisions(Subscriber); })
```

<a id="sym-1181227"></a>

## UQuartzClockHandle::SubscribeToAllQuantizationEvents::__anon28e5d57e0b02

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 160 · function

```
UQuartzClockHandle::SubscribeToAllQuantizationEvents::__anon28e5d57e0b02(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [Subscriber]
160 Вызывает InClock->SubscribeToAllTimeDivisions(Subscriber)
```

<a id="sym-1181228"></a>

## UQuartzClockHandle::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 163 · function

```
void UQuartzClockHandle::UnsubscribeFromTimeDivision(const UObject * WorldContextObject,EQuartzCommandQuantization InQuantizationBoundary,UQuartzClockHandle * & ClockHandle)
```

AST · строки 163–169

```
165 Записывает в ClockHandle значение this
167 Объявляет — auto Subscriber = GetQuartzSubscriber();
168 Вызывает RawHandle.SendCommandToClock([Subscriber, InQuantizationBoundary](Audio::FQuartzClock* InClock) { InClock->UnsubscribeFromTimeDivision(Subscriber, InQuantizationBoundary); })
```

<a id="sym-1181229"></a>

## UQuartzClockHandle::UnsubscribeFromTimeDivision::__anon28e5d57e0c02

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 168 · function

```
UQuartzClockHandle::UnsubscribeFromTimeDivision::__anon28e5d57e0c02(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [Subscriber, InQuantizationBoundary]
168 Вызывает InClock->UnsubscribeFromTimeDivision(Subscriber, InQuantizationBoundary)
```

<a id="sym-1181230"></a>

## UQuartzClockHandle::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 171 · function

```
void UQuartzClockHandle::UnsubscribeFromAllTimeDivisions(const UObject * WorldContextObject,UQuartzClockHandle * & ClockHandle)
```

AST · строки 171–177

```
173 Записывает в ClockHandle значение this
175 Объявляет — auto Subscriber = GetQuartzSubscriber();
176 Вызывает RawHandle.SendCommandToClock([Subscriber](Audio::FQuartzClock* InClock) { InClock->UnsubscribeFromAllTimeDivisions(Subscriber); })
```

<a id="sym-1181231"></a>

## UQuartzClockHandle::UnsubscribeFromAllTimeDivisions::__anon28e5d57e0d02

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 176 · function

```
UQuartzClockHandle::UnsubscribeFromAllTimeDivisions::__anon28e5d57e0d02(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [Subscriber]
176 Вызывает InClock->UnsubscribeFromAllTimeDivisions(Subscriber)
```

<a id="sym-1181232"></a>

## UQuartzClockHandle::SetMillisecondsPerTick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 180 · function

```
void UQuartzClockHandle::SetMillisecondsPerTick(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle,float MillisecondsPerTick)
```

AST · строки 180–192

```
182 Записывает в ClockHandle значение this
183 Если (MillisecondsPerTick < 0 || FMath::IsNearlyZero(MillisecondsPerTick))
185   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Ignoring invalid request on Clock: %ls: MillisecondsPerTick was %f", *this->CurrentClockId.ToString(), MillisecondsPerTick)
186   Завершает вызов без значения
189 Объявляет — Audio::FQuartzClockTickRate TickRate;
190 Вызывает TickRate.SetMillisecondsPerTick(MillisecondsPerTick)
191 Вызывает SetTickRateInternal(InQuantizationBoundary, InDelegate, TickRate)
```

<a id="sym-1181233"></a>

## UQuartzClockHandle::SetTicksPerSecond

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 194 · function

```
void UQuartzClockHandle::SetTicksPerSecond(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle,float TicksPerSecond)
```

AST · строки 194–206

```
196 Записывает в ClockHandle значение this
197 Если (TicksPerSecond < 0 || FMath::IsNearlyZero(TicksPerSecond))
199   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Ignoring invalid request on Clock: %ls: TicksPerSecond was %f", *this->CurrentClockId.ToString(), TicksPerSecond)
200   Завершает вызов без значения
203 Объявляет — Audio::FQuartzClockTickRate TickRate;
204 Вызывает TickRate.SetSecondsPerTick(1.f / TicksPerSecond)
205 Вызывает SetTickRateInternal(InQuantizationBoundary, InDelegate, TickRate)
```

<a id="sym-1181234"></a>

## UQuartzClockHandle::SetSecondsPerTick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 208 · function

```
void UQuartzClockHandle::SetSecondsPerTick(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle,float SecondsPerTick)
```

AST · строки 208–220

```
210 Записывает в ClockHandle значение this
211 Если (SecondsPerTick < 0 || FMath::IsNearlyZero(SecondsPerTick))
213   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Ignoring invalid request on Clock: %ls: SecondsPerTick was %f", *this->CurrentClockId.ToString(), SecondsPerTick)
214   Завершает вызов без значения
217 Объявляет — Audio::FQuartzClockTickRate TickRate;
218 Вызывает TickRate.SetSecondsPerTick(SecondsPerTick)
219 Вызывает SetTickRateInternal(InQuantizationBoundary, InDelegate, TickRate)
```

<a id="sym-1181235"></a>

## UQuartzClockHandle::SetThirtySecondNotesPerMinute

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 222 · function

```
void UQuartzClockHandle::SetThirtySecondNotesPerMinute(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle,float ThirtySecondsNotesPerMinute)
```

AST · строки 222–234

```
224 Записывает в ClockHandle значение this
225 Если (ThirtySecondsNotesPerMinute < 0 || FMath::IsNearlyZero(ThirtySecondsNotesPerMinute))
227   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Ignoring invalid request on Clock: %ls: ThirtySecondsNotesPerMinute was %f", *this->CurrentClockId.ToString(), ThirtySecondsNotesPerMinute)
228   Завершает вызов без значения
231 Объявляет — Audio::FQuartzClockTickRate TickRate;
232 Вызывает TickRate.SetThirtySecondNotesPerMinute(ThirtySecondsNotesPerMinute)
233 Вызывает SetTickRateInternal(InQuantizationBoundary, InDelegate, TickRate)
```

<a id="sym-1181236"></a>

## UQuartzClockHandle::SetBeatsPerMinute

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 236 · function

```
void UQuartzClockHandle::SetBeatsPerMinute(const UObject * WorldContextObject,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,UQuartzClockHandle * & ClockHandle,float BeatsPerMinute)
```

AST · строки 236–248

```
238 Записывает в ClockHandle значение this
239 Если (BeatsPerMinute < 0 || FMath::IsNearlyZero(BeatsPerMinute))
241   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Ignoring invalid request on Clock: %ls: BeatsPerMinute was %f", *this->CurrentClockId.ToString(), BeatsPerMinute)
242   Завершает вызов без значения
245 Объявляет — Audio::FQuartzClockTickRate TickRate;
246 Вызывает TickRate.SetBeatsPerMinute(BeatsPerMinute)
247 Вызывает SetTickRateInternal(InQuantizationBoundary, InDelegate, TickRate)
```

<a id="sym-1181237"></a>

## UQuartzClockHandle::SetTickRateInternal

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 250 · function

```
void UQuartzClockHandle::SetTickRateInternal(const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,const Audio::FQuartzClockTickRate & NewTickRate)
```

AST · строки 250–254

```
252 Объявляет — Audio::FQuartzQuantizedRequestData Data(UQuartzSubsystem::CreateRequestDataForTickRateChange(this, InDelegate, NewTickRate, InQuantizationBoundary));
253 Вызывает RawHandle.SendCommandToClock([Data](Audio::FQuartzClock* InClock) mutable { InClock->AddQuantizedCommand(Data); })
```

<a id="sym-1181238"></a>

## UQuartzClockHandle::SetTickRateInternal::__anon28e5d57e0e02

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 253 · function

```
UQuartzClockHandle::SetTickRateInternal::__anon28e5d57e0e02(Audio::FQuartzClock* InClock)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [Data]
253 Вызывает InClock->AddQuantizedCommand(Data)
```

<a id="sym-1181239"></a>

## UQuartzClockHandle::GetMillisecondsPerTick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 257 · function

```
float UQuartzClockHandle::GetMillisecondsPerTick(const UObject * WorldContextObject) const
```

AST · строки 257–267

```
259 Объявляет — Audio::FQuartzClockTickRate OutTickRate;
261 Если (GetCurrentTickRate(WorldContextObject, OutTickRate))
263   Возвращает OutTickRate.GetMillisecondsPerTick()
266 Возвращает 0.f
```

<a id="sym-1181240"></a>

## UQuartzClockHandle::GetTicksPerSecond

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 269 · function

```
float UQuartzClockHandle::GetTicksPerSecond(const UObject * WorldContextObject) const
```

AST · строки 269–284

```
271 Объявляет — Audio::FQuartzClockTickRate OutTickRate;
273 Если (GetCurrentTickRate(WorldContextObject, OutTickRate))
275   Объявляет — const float SecondsPerTick = OutTickRate.GetSecondsPerTick();
277   Если (!FMath::IsNearlyZero(SecondsPerTick))
279     Возвращает 1.f / SecondsPerTick
283 Возвращает 0.f
```

<a id="sym-1181241"></a>

## UQuartzClockHandle::GetSecondsPerTick

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 286 · function

```
float UQuartzClockHandle::GetSecondsPerTick(const UObject * WorldContextObject) const
```

AST · строки 286–296

```
288 Объявляет — Audio::FQuartzClockTickRate OutTickRate;
290 Если (GetCurrentTickRate(WorldContextObject, OutTickRate))
292   Возвращает OutTickRate.GetSecondsPerTick()
295 Возвращает 0.f
```

<a id="sym-1181242"></a>

## UQuartzClockHandle::GetThirtySecondNotesPerMinute

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 298 · function

```
float UQuartzClockHandle::GetThirtySecondNotesPerMinute(const UObject * WorldContextObject) const
```

AST · строки 298–308

```
300 Объявляет — Audio::FQuartzClockTickRate OutTickRate;
302 Если (GetCurrentTickRate(WorldContextObject, OutTickRate))
304   Возвращает OutTickRate.GetThirtySecondNotesPerMinute()
307 Возвращает 0.f
```

<a id="sym-1181243"></a>

## UQuartzClockHandle::GetBeatsPerMinute

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 310 · function

```
float UQuartzClockHandle::GetBeatsPerMinute(const UObject * WorldContextObject) const
```

AST · строки 310–320

```
312 Объявляет — Audio::FQuartzClockTickRate OutTickRate;
314 Если (GetCurrentTickRate(WorldContextObject, OutTickRate))
316   Возвращает OutTickRate.GetBeatsPerMinute()
319 Возвращает 0.f
```

<a id="sym-1181244"></a>

## UQuartzClockHandle::GetBeatProgressPercent

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 322 · function

```
float UQuartzClockHandle::GetBeatProgressPercent(EQuartzCommandQuantization QuantizationBoundary,float PhaseOffset,float MsOffset)
```

AST · строки 322–337

```
324 Если (RawHandle.IsValid() && QuantizationBoundary != EQuartzCommandQuantization::None)
326   Объявляет — constexpr float ToMilliseconds = 1000.f;
327   Объявляет — const float MsInQuantizationType = ToMilliseconds * RawHandle.GetDurationOfQuantizationTypeInSeconds(QuantizationBoundary, 1.f);
328   Если (!FMath::IsNearlyZero(MsInQuantizationType))
330     Обновляет PhaseOffset операцией += с MsOffset / MsInQuantizationType
333   Возвращает FMath::Wrap(PhaseOffset + RawHandle.GetBeatProgressPercent(QuantizationBoundary), 0.f, 1.f)
336 Возвращает 0.f
```

<a id="sym-1181245"></a>

## UQuartzClockHandle::SubscribeToClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 368 · function

```
UQuartzClockHandle * UQuartzClockHandle::SubscribeToClock(const UObject * WorldContextObject,FName ClockName,Audio::FQuartzClockProxy const * InHandlePtr)
```

AST · строки 368–378

```
370 Записывает в CurrentClockId значение ClockName
372 Если (InHandlePtr)
374   Записывает в RawHandle значение *InHandlePtr
377 Возвращает this
```

<a id="sym-1181246"></a>

## UQuartzClockHandle::GetCurrentTickRate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockHandle.cpp, строка 382 · function

```
bool UQuartzClockHandle::GetCurrentTickRate(const UObject * WorldContextObject,Audio::FQuartzClockTickRate & OutTickRate) const
```

AST · строки 382–392

```
384 Если (RawHandle.IsValid())
386   Записывает в OutTickRate значение RawHandle.GetTickRate()
387   Возвращает true
390 Записывает в OutTickRate значение {}
391 Возвращает false
```

<a id="sym-1181247"></a>

## Audio::FQuartzClockManager::FQuartzClockManager

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 10 · function

```
Audio::FQuartzClockManager::FQuartzClockManager(Audio::FMixerDevice * InOwner)
```

AST · строки 10–13

```
11 Инициализирует — : MixerDevice(InOwner)
12 Пустое тело функции.
```

<a id="sym-1181248"></a>

## Audio::FQuartzClockManager::~FQuartzClockManager

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 15 · function

```
Audio::FQuartzClockManager::~FQuartzClockManager()
```

AST · строки 15–18

```
17 Вызывает check(ActiveClocks.Num() == 0)
```

<a id="sym-1181249"></a>

## Audio::FQuartzClockManager::Update

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 20 · function

```
void Audio::FQuartzClockManager::Update(int32 NumFramesUntilNextUpdate)
```

AST с фрагментами · строки 20–31

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClockManager::Update)
24 Если (MixerDevice)
26   Вызывает check(MixerDevice->IsAudioRenderingThread())
29 Записывает в LastUpdateSizeInFrames значение NumFramesUntilNextUpdate
30 Вызывает TickClocks(NumFramesUntilNextUpdate)
```

<a id="sym-1181250"></a>

## Audio::FQuartzClockManager::LowResoultionUpdate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 33 · function

```
void Audio::FQuartzClockManager::LowResoultionUpdate(float DeltaTimeSeconds)
```

AST с фрагментами · строки 33–42

```
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClockManager::Update_LowRes)
36 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
38 Перебор — for (auto& Clock : ActiveClocks)
40   Вызывает Clock->LowResolutionTick(DeltaTimeSeconds)
```

<a id="sym-1181251"></a>

## Audio::FQuartzClockManager::UpdateClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 44 · function

```
void Audio::FQuartzClockManager::UpdateClock(FName InClockToAdvance,int32 NumFramesToAdvance)
```

AST · строки 44–53

```
46 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
47 Объявляет — TSharedPtr<FQuartzClock> ClockPtr = FindClock(InClockToAdvance);
49 Если (ClockPtr.IsValid())
51   Вызывает ClockPtr->Tick(NumFramesToAdvance)
```

<a id="sym-1181252"></a>

## Audio::FQuartzClockManager::GetOrCreateClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 55 · function

```
FQuartzClockProxy Audio::FQuartzClockManager::GetOrCreateClock(const FName & InClockName,const FQuartzClockSettings & InClockSettings,bool bOverrideTickRateIfClockExists)
```

AST · строки 55–78

```
57 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
60 Объявляет — FQuartzClockSettings NewSettings = InClockSettings;
63 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
65 Если (Clock)
67   Если (bOverrideTickRateIfClockExists && !Clock->DoesMatchSettings(NewSettings))
69     Вызывает UE_LOGF(LogAudioQuartz, Display, "Overriding Tick Rate on Clock: %ls", *Clock->GetName().ToString())
70     Вызывает Clock->ChangeTimeSignature(NewSettings.TimeSignature)
73   Возвращает FQuartzClockProxy(Clock)
77 Возвращает FQuartzClockProxy(ActiveClocks.Emplace_GetRef(MakeShared<FQuartzClock>(InClockName, NewSettings, this)))
```

<a id="sym-1181253"></a>

## Audio::FQuartzClockManager::GetClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 80 · function

```
FQuartzClockProxy Audio::FQuartzClockManager::GetClock(const FName & InClockName)
```

AST · строки 80–92

```
82 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
83 Объявляет — TSharedPtr<FQuartzClock> ClockPtr = FindClock(InClockName);
85 Если (ClockPtr)
87   Возвращает FQuartzClockProxy(ClockPtr)
90 Вызывает UE_LOGF(LogAudioQuartz, Warning, "Could not find Clock: %ls (returning empty handle)", *ClockPtr->GetName().ToString())
91 Возвращает {}
```

<a id="sym-1181254"></a>

## Audio::FQuartzClockManager::DoesClockExist

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 94 · function

```
bool Audio::FQuartzClockManager::DoesClockExist(const FName & InClockName)
```

AST · строки 94–98

```
96 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
97 Возвращает !!FindClock(InClockName)
```

<a id="sym-1181255"></a>

## Audio::FQuartzClockManager::IsClockRunning

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 100 · function

```
bool Audio::FQuartzClockManager::IsClockRunning(const FName & InClockName)
```

AST · строки 100–114

```
102 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
105 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
107 Если (Clock)
109   Возвращает Clock->IsRunning()
113 Возвращает false
```

<a id="sym-1181256"></a>

## Audio::FQuartzClockManager::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 116 · function

```
float Audio::FQuartzClockManager::GetDurationOfQuantizationTypeInSeconds(const FName & InClockName,const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

AST · строки 116–130

```
118 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
121 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
123 Если (Clock)
125   Возвращает Clock->GetDurationOfQuantizationTypeInSeconds(QuantizationType, Multiplier)
129 Возвращает INDEX_NONE
```

<a id="sym-1181257"></a>

## Audio::FQuartzClockManager::GetCurrentTimestamp

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 132 · function

```
FQuartzTransportTimeStamp Audio::FQuartzClockManager::GetCurrentTimestamp(const FName & InClockName)
```

AST · строки 132–146

```
134 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
137 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
139 Если (Clock)
141   Возвращает Clock->GetCurrentTimestamp()
145 Возвращает FQuartzTransportTimeStamp()
```

<a id="sym-1181258"></a>

## Audio::FQuartzClockManager::GetEstimatedRunTime

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 148 · function

```
float Audio::FQuartzClockManager::GetEstimatedRunTime(const FName & InClockName)
```

AST · строки 148–162

```
150 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
153 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
155 Если (Clock)
157   Возвращает Clock->GetEstimatedRunTime()
161 Возвращает INDEX_NONE
```

<a id="sym-1181259"></a>

## Audio::FQuartzClockManager::RemoveClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 164 · function

```
void Audio::FQuartzClockManager::RemoveClock(const FName & InName,bool bForceSynchronous)
```

AST · строки 164–188

```
166 Если (!bForceSynchronous && MixerDevice && !MixerDevice->IsAudioRenderingThread())
168   Вызывает MixerDevice->AudioRenderThreadCommand([this, InName]() { RemoveClock(InName); })
173   Завершает вызов без значения
177 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
178 Объявляет — int32 NumClocks = ActiveClocks.Num();
179 Цикл — for (int32 i = NumClocks - 1; i >= 0; --i)
181   Если (ActiveClocks[i]->GetName() == InName)
183     Вызывает UE_LOGF(LogAudioQuartz, Verbose, "Removing Clock: %ls", *InName.ToString())
184     Вызывает ActiveClocks.RemoveAtSwap(i)
```

<a id="sym-1181260"></a>

## Audio::FQuartzClockManager::RemoveClock::__anon9f789c6d0102

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 169 · function

```
Audio::FQuartzClockManager::RemoveClock::__anon9f789c6d0102()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this, InName]
170 Вызывает RemoveClock(InName)
```

<a id="sym-1181261"></a>

## Audio::FQuartzClockManager::GetTickRateForClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 190 · function

```
FQuartzClockTickRate Audio::FQuartzClockManager::GetTickRateForClock(const FName & InName)
```

AST · строки 190–202

```
192 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
194 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InName);
196 Если (Clock)
198   Возвращает Clock->GetTickRate()
201 Возвращает FQuartzClockTickRate()
```

<a id="sym-1181262"></a>

## Audio::FQuartzClockManager::SetTickRateForClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 204 · function

```
void Audio::FQuartzClockManager::SetTickRateForClock(const FQuartzClockTickRate & InNewTickRate,const FName & InName)
```

AST · строки 204–223

```
206 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
208   Вызывает MixerDevice->AudioRenderThreadCommand([this, InNewTickRate, InName]() { SetTickRateForClock(InNewTickRate, InName); })
213   Завершает вызов без значения
217 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
218 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InName);
219 Если (Clock)
221   Вызывает Clock->ChangeTickRate(InNewTickRate)
```

<a id="sym-1181263"></a>

## Audio::FQuartzClockManager::SetTickRateForClock::__anon9f789c6d0202

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 209 · function

```
Audio::FQuartzClockManager::SetTickRateForClock::__anon9f789c6d0202()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this, InNewTickRate, InName]
210 Вызывает SetTickRateForClock(InNewTickRate, InName)
```

<a id="sym-1181264"></a>

## Audio::FQuartzClockManager::ResumeClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 225 · function

```
void Audio::FQuartzClockManager::ResumeClock(const FName & InName,int32 NumFramesToDelayStart)
```

AST · строки 225–245

```
227 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
229   Вызывает MixerDevice->AudioRenderThreadCommand([this, InName]() { ResumeClock(InName); })
234   Завершает вызов без значения
238 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
239 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InName);
240 Если (Clock)
242   Вызывает Clock->AddToTickDelay(NumFramesToDelayStart)
243   Вызывает Clock->Resume()
```

<a id="sym-1181265"></a>

## Audio::FQuartzClockManager::ResumeClock::__anon9f789c6d0302

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 230 · function

```
Audio::FQuartzClockManager::ResumeClock::__anon9f789c6d0302()
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [this, InName]
231 Вызывает ResumeClock(InName)
```

<a id="sym-1181266"></a>

## Audio::FQuartzClockManager::StopClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 247 · function

```
void Audio::FQuartzClockManager::StopClock(const FName & InName,bool CancelPendingEvents)
```

AST · строки 247–266

```
249 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
251   Вызывает MixerDevice->AudioRenderThreadCommand([this, InName, CancelPendingEvents]() { StopClock(InName, CancelPendingEvents); })
256   Завершает вызов без значения
260 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
261 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InName);
262 Если (Clock)
264   Вызывает Clock->Stop(CancelPendingEvents)
```

<a id="sym-1181267"></a>

## Audio::FQuartzClockManager::StopClock::__anon9f789c6d0402

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 252 · function

```
Audio::FQuartzClockManager::StopClock::__anon9f789c6d0402()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this, InName, CancelPendingEvents]
253 Вызывает StopClock(InName, CancelPendingEvents)
```

<a id="sym-1181268"></a>

## Audio::FQuartzClockManager::PauseClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 268 · function

```
void Audio::FQuartzClockManager::PauseClock(const FName & InName)
```

AST · строки 268–287

```
270 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
272   Вызывает MixerDevice->AudioRenderThreadCommand([this, InName]() { PauseClock(InName); })
277   Завершает вызов без значения
281 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
282 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InName);
283 Если (Clock)
285   Вызывает Clock->Pause()
```

<a id="sym-1181269"></a>

## Audio::FQuartzClockManager::PauseClock::__anon9f789c6d0502

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 273 · function

```
Audio::FQuartzClockManager::PauseClock::__anon9f789c6d0502()
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [this, InName]
274 Вызывает PauseClock(InName)
```

<a id="sym-1181270"></a>

## Audio::FQuartzClockManager::Flush

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 289 · function

```
void Audio::FQuartzClockManager::Flush()
```

AST · строки 289–302

```
291 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
293 Объявляет — int32 NumClocks = ActiveClocks.Num();
295 Цикл — for (int32 i = NumClocks - 1; i >= 0; --i)
297   Если (!MixerDevice || !ActiveClocks[i]->IgnoresFlush())
299     Вызывает ActiveClocks.RemoveAtSwap(i)
```

<a id="sym-1181271"></a>

## Audio::FQuartzClockManager::Shutdown

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 304 · function

```
void Audio::FQuartzClockManager::Shutdown()
```

AST · строки 304–308

```
306 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
307 Вызывает ActiveClocks.Reset()
```

<a id="sym-1181272"></a>

## Audio::FQuartzClockManager::AddCommandToClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 310 · function

```
FQuartzQuantizedCommandHandle Audio::FQuartzClockManager::AddCommandToClock(FQuartzQuantizedCommandInitInfo & InQuantizationCommandInitInfo)
```

AST · строки 310–342

```
312 Если (!ensure(InQuantizationCommandInitInfo.QuantizedCommandPtr))
314   Возвращает {}
317 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
320 Если (!MixerDevice && InQuantizationCommandInitInfo.QuantizedCommandPtr->RequiresAudioDevice())
322   Вызывает InQuantizationCommandInitInfo.QuantizedCommandPtr->Cancel()
325 Иначе
325   Если (TSharedPtr<FQuartzClock> Clock = FindClock(InQuantizationCommandInitInfo.ClockName))
328     Вызывает InQuantizationCommandInitInfo.SetOwningClockPtr(Clock)
329     Вызывает InQuantizationCommandInitInfo.QuantizedCommandPtr->OnQueued(InQuantizationCommandInitInfo)
330     Вызывает Clock->AddQuantizedCommand(InQuantizationCommandInitInfo.QuantizationBoundary, InQuantizationCommandInitInfo.QuantizedCommandPtr)
333     Объявляет — FQuartzQuantizedCommandHandle Handle;
334     Записывает в Handle.OwningClockName значение InQuantizationCommandInitInfo.ClockName
335     Записывает в Handle.CommandPtr значение InQuantizationCommandInitInfo.QuantizedCommandPtr
336     Записывает в Handle.MixerDevice значение MixerDevice
338     Возвращает Handle
341 Возвращает {}
```

<a id="sym-1181273"></a>

## Audio::FQuartzClockManager::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 344 · function

```
void Audio::FQuartzClockManager::SubscribeToTimeDivision(FName InClockName,MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

AST · строки 344–363

```
346 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
348   Вызывает MixerDevice->AudioRenderThreadCommand([this, InClockName, InListenerQueue, InQuantizationBoundary]() { SubscribeToTimeDivision(InClockName, InListenerQueue, InQuantizationBoundary); })
353   Завершает вызов без значения
357 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
358 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
359 Если (Clock)
361   Вызывает Clock->SubscribeToTimeDivision(FQuartzGameThreadSubscriber(InListenerQueue), InQuantizationBoundary)
```

<a id="sym-1181274"></a>

## Audio::FQuartzClockManager::SubscribeToTimeDivision::__anon9f789c6d0602

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 349 · function

```
Audio::FQuartzClockManager::SubscribeToTimeDivision::__anon9f789c6d0602()
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [this, InClockName, InListenerQueue, InQuantizationBoundary]
350 Вызывает SubscribeToTimeDivision(InClockName, InListenerQueue, InQuantizationBoundary)
```

<a id="sym-1181275"></a>

## Audio::FQuartzClockManager::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 365 · function

```
void Audio::FQuartzClockManager::SubscribeToAllTimeDivisions(FName InClockName,MetronomeCommandQueuePtr InListenerQueue)
```

AST · строки 365–384

```
367 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
369   Вызывает MixerDevice->AudioRenderThreadCommand([this, InClockName, InListenerQueue]() { SubscribeToAllTimeDivisions(InClockName, InListenerQueue); })
374   Завершает вызов без значения
378 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
379 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
380 Если (Clock)
382   Вызывает Clock->SubscribeToAllTimeDivisions(FQuartzGameThreadSubscriber(InListenerQueue))
```

<a id="sym-1181276"></a>

## Audio::FQuartzClockManager::SubscribeToAllTimeDivisions::__anon9f789c6d0702

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 370 · function

```
Audio::FQuartzClockManager::SubscribeToAllTimeDivisions::__anon9f789c6d0702()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this, InClockName, InListenerQueue]
371 Вызывает SubscribeToAllTimeDivisions(InClockName, InListenerQueue)
```

<a id="sym-1181277"></a>

## Audio::FQuartzClockManager::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 386 · function

```
void Audio::FQuartzClockManager::UnsubscribeFromTimeDivision(FName InClockName,MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

AST · строки 386–405

```
388 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
390   Вызывает MixerDevice->AudioRenderThreadCommand([this, InClockName, InListenerQueue, InQuantizationBoundary]() { UnsubscribeFromTimeDivision(InClockName, InListenerQueue, InQuantizationBoundary); })
395   Завершает вызов без значения
399 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
400 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
401 Если (Clock)
403   Вызывает Clock->UnsubscribeFromTimeDivision(FQuartzGameThreadSubscriber(InListenerQueue), InQuantizationBoundary)
```

<a id="sym-1181278"></a>

## Audio::FQuartzClockManager::UnsubscribeFromTimeDivision::__anon9f789c6d0802

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 391 · function

```
Audio::FQuartzClockManager::UnsubscribeFromTimeDivision::__anon9f789c6d0802()
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — [this, InClockName, InListenerQueue, InQuantizationBoundary]
392 Вызывает UnsubscribeFromTimeDivision(InClockName, InListenerQueue, InQuantizationBoundary)
```

<a id="sym-1181279"></a>

## Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 407 · function

```
void Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions(FName InClockName,MetronomeCommandQueuePtr InListenerQueue)
```

AST · строки 407–426

```
409 Если (MixerDevice && !MixerDevice->IsAudioRenderingThread())
411   Вызывает MixerDevice->AudioRenderThreadCommand([this, InClockName, InListenerQueue]() { UnsubscribeFromAllTimeDivisions(InClockName, InListenerQueue); })
416   Завершает вызов без значения
420 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
421 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InClockName);
422 Если (Clock)
424   Вызывает Clock->UnsubscribeFromAllTimeDivisions(FQuartzGameThreadSubscriber(InListenerQueue))
```

<a id="sym-1181280"></a>

## Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions::__anon9f789c6d0902

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 412 · function

```
Audio::FQuartzClockManager::UnsubscribeFromAllTimeDivisions::__anon9f789c6d0902()
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [this, InClockName, InListenerQueue]
413 Вызывает UnsubscribeFromAllTimeDivisions(InClockName, InListenerQueue)
```

<a id="sym-1181281"></a>

## Audio::FQuartzClockManager::CancelCommandOnClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 428 · function

```
bool Audio::FQuartzClockManager::CancelCommandOnClock(FName InOwningClockName,TSharedPtr<IQuartzQuantizedCommand> InCommandPtr)
```

AST · строки 428–445

```
431 Если (MixerDevice)
433   Вызывает check(MixerDevice->IsAudioRenderingThread())
436 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
437 Объявляет — TSharedPtr<FQuartzClock> Clock = FindClock(InOwningClockName);
439 Если (Clock && InCommandPtr)
441   Возвращает Clock->CancelQuantizedCommand(InCommandPtr)
444 Возвращает false
```

<a id="sym-1181282"></a>

## Audio::FQuartzClockManager::HasClockBeenTickedThisUpdate

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 447 · function

```
bool Audio::FQuartzClockManager::HasClockBeenTickedThisUpdate(FName InClockName)
```

AST · строки 447–471

```
449 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
450 Объявляет — int32 NumClocks = ActiveClocks.Num();
452 Цикл — for (int32 i = 0; i < NumClocks; ++i)
454   Объявляет — TSharedPtr<FQuartzClock> ClockPtr = ActiveClocks[i];
455   Вызывает check(ClockPtr.IsValid())
457   Если (ClockPtr->GetName() == InClockName)
461     Если (i < LastClockTickedIndex.GetValue())
463       Возвращает true
466     Возвращает false
470 Возвращает false
```

<a id="sym-1181283"></a>

## Audio::FQuartzClockManager::GetMixerDevice

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 473 · function

```
FMixerDevice * Audio::FQuartzClockManager::GetMixerDevice() const
```

AST · строки 473–476

```
475 Возвращает MixerDevice
```

<a id="sym-1181284"></a>

## Audio::FQuartzClockManager::TickClocks

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 478 · function

```
void Audio::FQuartzClockManager::TickClocks(int32 NumFramesToTick)
```

AST · строки 478–501

```
480 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzClockManager::TickClocks)
481 Объявляет — int32 TotalNumPendingCommands = 0;
483 Если (MixerDevice)
486   Вызывает check(MixerDevice->IsAudioRenderingThread())
489 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
490 Перебор — for (auto& Clock : ActiveClocks)
492   Обновляет TotalNumPendingCommands операцией += с Clock->NumPendingEvents()
493   Вызывает Clock->Tick(NumFramesToTick)
494   Вызывает LastClockTickedIndex.Increment()
497 Вызывает TRACE_INT_VALUE(TEXT("QuartzClockManager::NumActiveClocks"), ActiveClocks.Num())
498 Вызывает TRACE_INT_VALUE(TEXT("QuartzClockManager::NumTotalPendingCommands"), TotalNumPendingCommands)
500 Вызывает LastClockTickedIndex.Reset()
```

<a id="sym-1181285"></a>

## Audio::FQuartzClockManager::FindClock

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerClockManager.cpp, строка 503 · function

```
TSharedPtr<FQuartzClock> Audio::FQuartzClockManager::FindClock(const FName & InName)
```

AST · строки 503–516

```
505 Объявляет — FScopeLock Lock(&ActiveClockCritSec);
506 Перебор — for (auto& Clock : ActiveClocks)
508   Если (Clock->GetName() == InName)
510     Возвращает Clock
515 Возвращает nullptr
```

<a id="sym-1181286"></a>

## Audio::FQuantizedPlayCommand::FQuantizedPlayCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 9 · function

```
Audio::FQuantizedPlayCommand::FQuantizedPlayCommand()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1181287"></a>

## Audio::FQuantizedPlayCommand::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 13 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedPlayCommand::GetDeepCopyOfDerivedObject() const
```

AST · строки 13–21

```
15 Объявляет — TSharedPtr<FQuantizedPlayCommand> NewCopy = MakeShared<FQuantizedPlayCommand>();
17 Записывает в NewCopy->OwningClockPtr значение OwningClockPtr
18 Записывает в NewCopy->SourceID значение SourceID
20 Возвращает NewCopy
```

<a id="sym-1181288"></a>

## Audio::FQuantizedPlayCommand::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 23 · function

```
void Audio::FQuantizedPlayCommand::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

AST · строки 23–44

```
25 Записывает в OwningClockPtr значение InCommandInitInfo.OwningClockPointer
26 Записывает в SourceID значение InCommandInitInfo.SourceID
27 Записывает в bIsCanceled значение false
30 Объявляет — FMixerSourceManager* SourceManager = OwningClockPtr->GetSourceManager();
31 Если (SourceManager)
33   Вызывает SourceManager->PauseSoundForQuantizationCommand(SourceID)
35 Иначе
38   Если (ensure(OwningClockPtr))
40     Вызывает OwningClockPtr->CancelQuantizedCommand(TSharedPtr<IQuartzQuantizedCommand>(this))
```

<a id="sym-1181289"></a>

## Audio::FQuantizedPlayCommand::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 48 · function

```
void Audio::FQuantizedPlayCommand::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

AST · строки 48–78

```
51 Вызывает check(OwningClockPtr && OwningClockPtr->GetSourceManager())
55 Если (bIsCanceled)
57   Вызывает CancelCustom()
58   Завершает вызов без значения
63 Если (OwningClockPtr)
65   Объявляет — FMixerSourceManager* SourceManager = OwningClockPtr->GetSourceManager();
66   Если (SourceManager)
68     Вызывает SourceManager->SetSubBufferDelayForSound(SourceID, InNumFramesLeft)
69     Вызывает SourceManager->UnPauseSoundForQuantizationCommand(SourceID)
71   Иначе
74     Вызывает OwningClockPtr->CancelQuantizedCommand(TSharedPtr<IQuartzQuantizedCommand>(this))
```

<a id="sym-1181290"></a>

## Audio::FQuantizedPlayCommand::CancelCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 80 · function

```
void Audio::FQuantizedPlayCommand::CancelCustom()
```

AST · строки 80–96

```
82 Записывает в bIsCanceled значение true
84 Если (OwningClockPtr)
86   Объявляет — FMixerSourceManager* SourceManager = OwningClockPtr->GetSourceManager();
87   Объявляет — FMixerDevice* MixerDevice = OwningClockPtr->GetMixerDevice();
89   Если (MixerDevice && SourceManager && MixerDevice->IsAudioRenderingThread())
92     Вызывает SourceManager->UnPauseSoundForQuantizationCommand(SourceID)
93     Вызывает SourceManager->CancelQuantizedSound(SourceID)
```

<a id="sym-1181291"></a>

## Audio::FQuantizedPlayCommand::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 99 · function

```
FName Audio::FQuantizedPlayCommand::GetCommandName() const
```

AST · строки 99–102

```
101 Возвращает PlayCommandName
```

<a id="sym-1181292"></a>

## Audio::FQuantizedPlayCommand::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 104 · function

```
int32 Audio::FQuantizedPlayCommand::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

AST · строки 104–115

```
114 Возвращает NumFramesUntilExec
```

<a id="sym-1181293"></a>

## Audio::FQuantizedQueueCommand::SetQueueCommand

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 117 · function

```
void Audio::FQuantizedQueueCommand::SetQueueCommand(const FAudioComponentCommandInfo & InAudioComponentData)
```

Выполняет присваивание AudioComponentData из InAudioComponentData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в AudioComponentData значение InAudioComponentData
```

<a id="sym-1181294"></a>

## Audio::FQuantizedQueueCommand::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 122 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedQueueCommand::GetDeepCopyOfDerivedObject() const
```

AST · строки 122–125

```
124 Возвращает MakeShared<FQuantizedQueueCommand>(*this)
```

<a id="sym-1181295"></a>

## Audio::FQuantizedQueueCommand::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 127 · function

```
void Audio::FQuantizedQueueCommand::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

Выполняет присваивание OwningClockPtr из InCommandInitInfo.OwningClockPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в OwningClockPtr значение InCommandInitInfo.OwningClockPointer
```

<a id="sym-1181296"></a>

## Audio::FQuantizedQueueCommand::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 132 · function

```
int32 Audio::FQuantizedQueueCommand::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

AST · строки 132–144

```
135 Объявляет — int32 NumFramesBeforeVoiceSlot = NumFramesUntilExec - static_cast<int32>(OwningClockPtr->GetTickRate().GetFramesPerDuration(AudioComponentData.AnticipatoryBoundary.Quantization));
138 Если (NumFramesBeforeVoiceSlot < 0)
140   Возвращает 0
143 Возвращает NumFramesBeforeVoiceSlot
```

<a id="sym-1181297"></a>

## Audio::FQuantizedQueueCommand::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 146 · function

```
void Audio::FQuantizedQueueCommand::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

AST · строки 146–155

```
148 Если (OwningClockPtr)
150   Объявляет — FName ClockName = OwningClockPtr->GetName();
151   Объявляет — Audio::FQuartzQueueCommandData CommandData(AudioComponentData, ClockName);
153   Вызывает AudioComponentData.Subscriber.PushEvent(CommandData)
```

<a id="sym-1181298"></a>

## Audio::FQuantizedQueueCommand::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 158 · function

```
FName Audio::FQuantizedQueueCommand::GetCommandName() const
```

AST · строки 158–161

```
160 Возвращает QueueCommandName
```

<a id="sym-1181299"></a>

## Audio::FQuantizedTickRateChange::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 163 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedTickRateChange::GetDeepCopyOfDerivedObject() const
```

AST · строки 163–171

```
165 Объявляет — TSharedPtr<FQuantizedTickRateChange> NewCopy = MakeShared<FQuantizedTickRateChange>();
167 Записывает в NewCopy->OwningClockPtr значение OwningClockPtr
168 Записывает в NewCopy->TickRate значение TickRate
170 Возвращает NewCopy
```

<a id="sym-1181300"></a>

## Audio::FQuantizedTickRateChange::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 173 · function

```
void Audio::FQuantizedTickRateChange::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

Выполняет присваивание OwningClockPtr из InCommandInitInfo.OwningClockPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в OwningClockPtr значение InCommandInitInfo.OwningClockPointer
```

<a id="sym-1181301"></a>

## Audio::FQuantizedTickRateChange::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 178 · function

```
void Audio::FQuantizedTickRateChange::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

Передаёт управление OwningClockPtr->ChangeTickRate с аргументами TickRate, InNumFramesLeft. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает OwningClockPtr->ChangeTickRate(TickRate, InNumFramesLeft)
```

<a id="sym-1181302"></a>

## Audio::FQuantizedTickRateChange::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 184 · function

```
FName Audio::FQuantizedTickRateChange::GetCommandName() const
```

AST · строки 184–187

```
186 Возвращает TickRateChangeCommandName
```

<a id="sym-1181303"></a>

## Audio::FQuantizedTransportReset::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 189 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedTransportReset::GetDeepCopyOfDerivedObject() const
```

AST · строки 189–196

```
191 Объявляет — TSharedPtr<FQuantizedTransportReset> NewCopy = MakeShared<FQuantizedTransportReset>();
193 Записывает в NewCopy->OwningClockPtr значение OwningClockPtr
195 Возвращает NewCopy
```

<a id="sym-1181304"></a>

## Audio::FQuantizedTransportReset::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 198 · function

```
void Audio::FQuantizedTransportReset::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

Выполняет присваивание OwningClockPtr из InCommandInitInfo.OwningClockPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в OwningClockPtr значение InCommandInitInfo.OwningClockPointer
```

<a id="sym-1181305"></a>

## Audio::FQuantizedTransportReset::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 203 · function

```
void Audio::FQuantizedTransportReset::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

AST · строки 203–209

```
207 Вызывает OwningClockPtr->ResetTransport(0)
208 Вызывает OwningClockPtr->AddToTickDelay(InNumFramesLeft)
```

<a id="sym-1181306"></a>

## Audio::FQuantizedTransportReset::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 212 · function

```
FName Audio::FQuantizedTransportReset::GetCommandName() const
```

AST · строки 212–215

```
214 Возвращает TransportResetCommandName
```

<a id="sym-1181307"></a>

## Audio::FQuantizedOtherClockStart::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 218 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedOtherClockStart::GetDeepCopyOfDerivedObject() const
```

AST · строки 218–226

```
220 Объявляет — TSharedPtr<FQuantizedOtherClockStart> NewCopy = MakeShared<FQuantizedOtherClockStart>();
222 Записывает в NewCopy->OwningClockPtr значение OwningClockPtr
223 Записывает в NewCopy->NameOfClockToStart значение NameOfClockToStart
225 Возвращает NewCopy
```

<a id="sym-1181308"></a>

## Audio::FQuantizedOtherClockStart::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 228 · function

```
void Audio::FQuantizedOtherClockStart::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

AST · строки 228–234

```
230 Записывает в OwningClockPtr значение InCommandInitInfo.OwningClockPointer
231 Вызывает check(OwningClockPtr.IsValid())
233 Записывает в NameOfClockToStart значение InCommandInitInfo.OtherClockName
```

<a id="sym-1181309"></a>

## Audio::FQuantizedOtherClockStart::OnFinalCallbackCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 236 · function

```
void Audio::FQuantizedOtherClockStart::OnFinalCallbackCustom(int32 InNumFramesLeft)
```

AST · строки 236–258

```
238 Если (!ensureMsgf(OwningClockPtr.IsValid(), TEXT("Quantized Other Clock Start is early exiting (invalid/missing Owning Clock Pointer)")))
240   Завершает вызов без значения
244 Объявляет — FQuartzClockManager* ClockManager = OwningClockPtr->GetClockManager();
246 Объявляет — bool bShouldStart = ClockManager && !ClockManager->IsClockRunning(NameOfClockToStart);
248 Если (bShouldStart)
251   Вызывает ClockManager->ResumeClock(NameOfClockToStart, InNumFramesLeft)
253   Если (ClockManager->HasClockBeenTickedThisUpdate(NameOfClockToStart))
255     Вызывает ClockManager->UpdateClock(NameOfClockToStart, ClockManager->GetLastUpdateSizeInFrames())
```

<a id="sym-1181310"></a>

## Audio::FQuantizedOtherClockStart::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 261 · function

```
FName Audio::FQuantizedOtherClockStart::GetCommandName() const
```

AST · строки 261–264

```
263 Возвращает StartOtherClockName
```

<a id="sym-1181311"></a>

## Audio::FQuantizedNotify::FQuantizedNotify

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 267 · function

```
Audio::FQuantizedNotify::FQuantizedNotify(float InMsOffset)
```

AST · строки 267–269

```
267 Инициализирует — : OffsetInMs(InMsOffset)
268 Пустое тело функции.
```

<a id="sym-1181312"></a>

## Audio::FQuantizedNotify::OverrideFramesUntilExec

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 271 · function

```
int32 Audio::FQuantizedNotify::OverrideFramesUntilExec(int32 NumFramesUntilExec)
```

AST · строки 271–275

```
273 Объявляет — constexpr float MsToSec = 1000.f;
274 Возвращает FMath::Max(0, NumFramesUntilExec + (OffsetInMs / MsToSec) * SampleRate)
```

<a id="sym-1181313"></a>

## Audio::FQuantizedNotify::OnQueuedCustom

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 277 · function

```
void Audio::FQuantizedNotify::OnQueuedCustom(const FQuartzQuantizedCommandInitInfo & InCommandInitInfo)
```

Выполняет присваивание SampleRate из InCommandInitInfo.SampleRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в SampleRate значение InCommandInitInfo.SampleRate
```

<a id="sym-1181314"></a>

## Audio::FQuantizedNotify::GetDeepCopyOfDerivedObject

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 282 · function

```
TSharedPtr<IQuartzQuantizedCommand> Audio::FQuantizedNotify::GetDeepCopyOfDerivedObject() const
```

AST · строки 282–285

```
284 Возвращает MakeShared<FQuantizedNotify>()
```

<a id="sym-1181315"></a>

## Audio::FQuantizedNotify::GetCommandName

Source/Runtime/AudioMixer/Private/Quartz/AudioMixerQuantizedCommands.cpp, строка 288 · function

```
FName Audio::FQuantizedNotify::GetCommandName() const
```

AST · строки 288–291

```
290 Возвращает FQuantizedNotifyName
```

<a id="sym-1181316"></a>

## Audio::FQuartzMetronome::FQuartzMetronome

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 8 · function

```
Audio::FQuartzMetronome::FQuartzMetronome(FName InClockName)
```

AST · строки 8–12

```
9 Инициализирует — : TimeSinceStart(0), ClockName(InClockName)
11 Вызывает SetTickRate(CurrentTickRate)
```

<a id="sym-1181317"></a>

## Audio::FQuartzMetronome::FQuartzMetronome

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 14 · function

```
Audio::FQuartzMetronome::FQuartzMetronome(const FQuartzTimeSignature & InTimeSignature,FName InClockName)
```

AST · строки 14–18

```
15 Инициализирует — : CurrentTimeSignature(InTimeSignature), TimeSinceStart(0), ClockName(InClockName)
17 Вызывает SetTickRate(CurrentTickRate)
```

<a id="sym-1181318"></a>

## Audio::FQuartzMetronome::~FQuartzMetronome

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 20 · function

```
Audio::FQuartzMetronome::~FQuartzMetronome()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1181319"></a>

## Audio::FQuartzMetronome::Tick

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 24 · function

```
void Audio::FQuartzMetronome::Tick(int32 InNumSamples,int32 FramesOfLatency)
```

AST · строки 24–93

```
26 Записывает в LastTickCpuCycles64 значение FPlatformTime::Cycles64()
29 Цикл — for (int i = 0; i < static_cast<int32>(EQuartzCommandQuantization::Count); ++i)
31   Объявляет — const EQuartzCommandQuantization DurationType = static_cast<EQuartzCommandQuantization>(i);
32   Объявляет — int32 EventFrame = FramesLeftInMusicalDuration[DurationType];
33   Обновляет FramesLeftInMusicalDuration[DurationType] операцией -= с InNumSamples
35   Если (FramesLeftInMusicalDuration[DurationType] < 0)
38     Если (!(DurationType == EQuartzCommandQuantization::Beat && PulseDurations.Num()))
40       Тело цикла — do
42         Вызывает PendingMetronomeEvents.Add(DurationType, EventFrame)
44         Обновляет EventFrame операцией += с MusicalDurationsInFrames[DurationType]
45         Обновляет FramesLeftInMusicalDuration[DurationType] операцией += с MusicalDurationsInFrames[DurationType]
40       Условие продолжения — (FramesLeftInMusicalDuration[DurationType] <= 0)
49     Иначе
52       Тело цикла — do
54         Вызывает PendingMetronomeEvents.Add(DurationType, EventFrame)
55         Если (++PulseDurationIndex == PulseDurations.Num())
57           Записывает в PulseDurationIndex значение 0
60         Обновляет EventFrame операцией += с MusicalDurationsInFrames[DurationType]
61         Обновляет FramesLeftInMusicalDuration[DurationType] операцией += с PulseDurations[PulseDurationIndex]
62         Записывает в MusicalDurationsInFrames[DurationType] значение PulseDurations[PulseDurationIndex]
52       Условие продолжения — (FramesLeftInMusicalDuration[DurationType] <= 0)
70 Если (PendingMetronomeEvents.HasPendingEvent(EQuartzCommandQuantization::Bar))
72   Операция — ++CurrentTimeStamp.Bars
73   Записывает в CurrentTimeStamp.Beat значение 1
75 Иначе
75   Если (PendingMetronomeEvents.HasPendingEvent(EQuartzCommandQuantization::Beat))
77     Операция — ++CurrentTimeStamp.Beat
80 Если (PulseDurations.Num())
82   Записывает в CurrentTimeStamp.BeatFraction значение 1.f - (FramesLeftInMusicalDuration[EQuartzCommandQuantization::Beat] / static_cast<float>(PulseDurations[PulseDurationIndex]))
84 Иначе
86   Записывает в CurrentTimeStamp.BeatFraction значение 1.f - (FramesLeftInMusicalDuration[EQuartzCommandQuantization::Beat] / static_cast<float>(MusicalDurationsInFrames[EQuartzCommandQuantization::Beat]))
89 Обновляет TimeSinceStart операцией += с double(InNumSamples) / CurrentTickRate.GetSampleRate()
90 Записывает в CurrentTimeStamp.Seconds значение TimeSinceStart
91 Вызывает FireEvents()
92 Вызывает PendingMetronomeEvents.Reset()
```

<a id="sym-1181320"></a>

## Audio::FQuartzMetronome::SetTickRate

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 95 · function

```
void Audio::FQuartzMetronome::SetTickRate(FQuartzClockTickRate InNewTickRate,int32 NumFramesLeft)
```

AST · строки 95–116

```
98 Объявляет — const bool bSameAsOldTickRate = FMath::IsNearlyEqual(InNewTickRate.GetFramesPerTick(), CurrentTickRate.GetFramesPerTick());
99 Объявляет — const bool bIsInitialized = (MusicalDurationsInFrames[0] > 0);
101 Если (bSameAsOldTickRate && bIsInitialized)
103   Завершает вызов без значения
107 Объявляет — const double Ratio = InNewTickRate.GetFramesPerTick() / CurrentTickRate.GetFramesPerTick();
109 Перебор — for (double& Value : FramesLeftInMusicalDuration.FramesInTimeValueInternal)
111   Записывает в Value значение NumFramesLeft + Ratio * (Value - NumFramesLeft)
114 Записывает в CurrentTickRate значение InNewTickRate
115 Вызывает RecalculateDurations()
```

<a id="sym-1181321"></a>

## Audio::FQuartzMetronome::SetSampleRate

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 118 · function

```
void Audio::FQuartzMetronome::SetSampleRate(float InNewSampleRate)
```

AST · строки 118–122

```
120 Вызывает CurrentTickRate.SetSampleRate(InNewSampleRate)
121 Вызывает RecalculateDurations()
```

<a id="sym-1181322"></a>

## Audio::FQuartzMetronome::SetTimeSignature

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 124 · function

```
void Audio::FQuartzMetronome::SetTimeSignature(const FQuartzTimeSignature & InNewTimeSignature)
```

AST · строки 124–128

```
126 Записывает в CurrentTimeSignature значение InNewTimeSignature
127 Вызывает RecalculateDurations()
```

<a id="sym-1181323"></a>

## Audio::FQuartzMetronome::GetFramesUntilBoundary

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 130 · function

```
double Audio::FQuartzMetronome::GetFramesUntilBoundary(FQuartzQuantizationBoundary InQuantizationBoundary) const
```

AST · строки 130–254

```
132 Если (!ensure(InQuantizationBoundary.Quantization != EQuartzCommandQuantization::None))
134   Возвращает 0
137 Если (InQuantizationBoundary.Multiplier < 1.0f)
139   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Quantization Boundary being clamped to 1.0 (from %f)", InQuantizationBoundary.Multiplier)
140   Записывает в InQuantizationBoundary.Multiplier значение 1.f
144 Объявляет — double FramesUntilBoundary = FramesLeftInMusicalDuration[InQuantizationBoundary.Quantization];
147 Объявляет — int32 NumDurationsLeft = static_cast<int32>(InQuantizationBoundary.Multiplier) - 1;
150 Объявляет — bool bIsSimpleCase = FMath::IsNearlyEqual(InQuantizationBoundary.Multiplier, 1.f);
153 Обновляет bIsSimpleCase операцией &= с (InQuantizationBoundary.CountingReferencePoint != EQuarztQuantizationReference::BarRelative)
155 Если (CurrentTimeStamp.IsZero() && !InQuantizationBoundary.bFireOnClockStart)
157   Записывает в FramesUntilBoundary значение MusicalDurationsInFrames[InQuantizationBoundary.Quantization]
159   Если (NumDurationsLeft == 0)
161     Возвращает FramesUntilBoundary
164 Иначе
164   Если (bIsSimpleCase || CurrentTimeStamp.IsZero())
166     Возвращает FramesUntilBoundary
170 Если (InQuantizationBoundary.CountingReferencePoint == EQuarztQuantizationReference::CurrentTimeRelative)
175 Иначе
175   Если (InQuantizationBoundary.CountingReferencePoint == EQuarztQuantizationReference::TransportRelative)
178     Объявляет — int32 CurrentCount = CountNumSubdivisionsSinceStart(InQuantizationBoundary.Quantization);
181     Если (CurrentCount >= InQuantizationBoundary.Multiplier)
183       Обновляет CurrentCount операцией %= с static_cast<int32>(InQuantizationBoundary.Multiplier)
186     Обновляет NumDurationsLeft операцией -= с CurrentCount
189   Иначе
189     Если (InQuantizationBoundary.CountingReferencePoint == EQuarztQuantizationReference::BarRelative)
191       Объявляет — const float NumSubdivisionsPerBar = CountNumSubdivisionsPerBar(InQuantizationBoundary.Quantization);
192       Объявляет — const float NumSubdivisionsAlreadyOccuredInCurrentBar = CountNumSubdivisionsSinceBarStart(InQuantizationBoundary.Quantization);
196       Если (NumSubdivisionsPerBar < 1.f && ensure(!FMath::IsNearlyZero(NumSubdivisionsPerBar)))
198         Объявляет — const float NumBarsPerSubdivision = 1.f / NumSubdivisionsPerBar;
199         Объявляет — const float NumBarsRemaining = NumBarsPerSubdivision - (NumSubdivisionsAlreadyOccuredInCurrentBar - 1.f);
201         Записывает в InQuantizationBoundary.Multiplier значение NumBarsRemaining
202         Записывает в InQuantizationBoundary.Quantization значение EQuartzCommandQuantization::Bar
204         Записывает в NumDurationsLeft значение static_cast<int32>(InQuantizationBoundary.Multiplier) - 1
206       Иначе
208         Записывает в NumDurationsLeft значение NumDurationsLeft % static_cast<int32>(NumSubdivisionsPerBar) - static_cast<int32>(NumSubdivisionsAlreadyOccuredInCurrentBar)
213       Если (NumDurationsLeft < 0)
215         Обновляет NumDurationsLeft операцией += с NumSubdivisionsPerBar
219 Объявляет — const double FractionalPortion = FMath::Fractional(InQuantizationBoundary.Multiplier);
222 Если ((InQuantizationBoundary.Quantization == EQuartzCommandQuantization::Beat) && PulseDurations.Num())
225   Объявляет — int32 TempPulseDurationIndex = (PulseDurationIndex < 0) ? 0 : PulseDurationIndex;
227   Цикл — for (int i = 0; i < NumDurationsLeft; ++i)
231     Если (++TempPulseDurationIndex == PulseDurations.Num())
233       Записывает в TempPulseDurationIndex значение 0
236     Обновляет FramesUntilBoundary операцией += с PulseDurations[TempPulseDurationIndex]
239   Если (++TempPulseDurationIndex == PulseDurations.Num())
241     Записывает в TempPulseDurationIndex значение 0
244   Обновляет FramesUntilBoundary операцией += с FractionalPortion * PulseDurations[TempPulseDurationIndex]
246 Иначе
248   Объявляет — const float Multiplier = NumDurationsLeft + FractionalPortion;
249   Объявляет — const float Duration = static_cast<float>(MusicalDurationsInFrames[InQuantizationBoundary.Quantization]);
250   Обновляет FramesUntilBoundary операцией += с Multiplier * Duration
253 Возвращает FramesUntilBoundary
```

<a id="sym-1181324"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsPerBar

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 256 · function

```
float Audio::FQuartzMetronome::CountNumSubdivisionsPerBar(EQuartzCommandQuantization InSubdivision) const
```

AST · строки 256–264

```
258 Если (InSubdivision == EQuartzCommandQuantization::Beat && PulseDurations.Num())
260   Возвращает static_cast<float>(PulseDurations.Num())
263 Возвращает static_cast<float>(MusicalDurationsInFrames[EQuartzCommandQuantization::Bar] / MusicalDurationsInFrames[InSubdivision])
```

<a id="sym-1181325"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsSinceBarStart

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 266 · function

```
float Audio::FQuartzMetronome::CountNumSubdivisionsSinceBarStart(EQuartzCommandQuantization InSubdivision) const
```

AST · строки 266–287

```
269 Если (InSubdivision == EQuartzCommandQuantization::Bar)
271   Возвращает 0.0f
275 Объявляет — float Count = 1.f;
276 Если ((InSubdivision == EQuartzCommandQuantization::Beat) && PulseDurations.Num())
278   Обновляет Count операцией += с static_cast<float>(PulseDurationIndex)
280 Иначе
282   Объявляет — const float BarProgress = 1.0f - (FramesLeftInMusicalDuration[EQuartzCommandQuantization::Bar] / static_cast<float>(MusicalDurationsInFrames[EQuartzCommandQuantization::Bar]));
283   Обновляет Count операцией += с (BarProgress * CountNumSubdivisionsPerBar(InSubdivision))
286 Возвращает Count
```

<a id="sym-1181326"></a>

## Audio::FQuartzMetronome::CountNumSubdivisionsSinceStart

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 289 · function

```
float Audio::FQuartzMetronome::CountNumSubdivisionsSinceStart(EQuartzCommandQuantization InSubdivision) const
```

AST · строки 289–295

```
291 Объявляет — const int32 NumPerBar = CountNumSubdivisionsPerBar(InSubdivision);
292 Объявляет — const int32 NumInThisBar = CountNumSubdivisionsSinceBarStart(InSubdivision);
294 Возвращает (CurrentTimeStamp.Bars - 1) * NumPerBar + NumInThisBar
```

<a id="sym-1181327"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::Reset

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 297 · function

```
void Audio::FQuartzMetronome::FFramesInTimeValue::Reset()
```

Границы Ctags · строки 297–303

```
299 Перебор — for (double& FrameCount : FramesInTimeValueInternal)
301   Записывает в FrameCount значение 0.0
```

<a id="sym-1181328"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 305 · function

```
double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](EQuartzCommandQuantization InTimeValue)
```

Границы Ctags · строки 305–308

```
307 Возвращает FramesInTimeValueInternal[static_cast<int32>(InTimeValue)]
```

<a id="sym-1181329"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 310 · function

```
const double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](EQuartzCommandQuantization InTimeValue) const
```

Границы Ctags · строки 310–313

```
312 Возвращает FramesInTimeValueInternal[static_cast<int32>(InTimeValue)]
```

<a id="sym-1181330"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 315 · function

```
double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](int32 Index)
```

Возвращает результат индексирования FramesInTimeValueInternal значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FramesInTimeValueInternal.

Границы Ctags · строки 315–318

```
317 Возвращает FramesInTimeValueInternal[Index]
```

<a id="sym-1181331"></a>

## Audio::FQuartzMetronome::FFramesInTimeValue::operator []

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 320 · function

```
const double & Audio::FQuartzMetronome::FFramesInTimeValue::operator [](int32 Index) const
```

Возвращает результат индексирования FramesInTimeValueInternal значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FramesInTimeValueInternal.

Границы Ctags · строки 320–323

```
322 Возвращает FramesInTimeValueInternal[Index]
```

<a id="sym-1181332"></a>

## Audio::FQuartzMetronome::FMetronomeEventEntry::Reset

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 325 · function

```
void Audio::FQuartzMetronome::FMetronomeEventEntry::Reset()
```

Передаёт управление EventFrames.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 325–328

```
327 Вызывает EventFrames.Reset()
```

<a id="sym-1181333"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::Reset

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 330 · function

```
void Audio::FQuartzMetronome::FPendingMetronomeEvents::Reset()
```

Границы Ctags · строки 330–336

```
332 Перебор — for (FMetronomeEventEntry& Entry : CurrentMetronomeEvents)
334   Вызывает Entry.Reset()
```

<a id="sym-1181334"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::HasPendingEvent

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 338 · function

```
bool Audio::FQuartzMetronome::FPendingMetronomeEvents::HasPendingEvent(const EQuartzCommandQuantization InDuration) const
```

Границы Ctags · строки 338–341

```
340 Возвращает CurrentMetronomeEvents[static_cast<int32>(InDuration)].EventFrames.Num() != 0
```

<a id="sym-1181335"></a>

## Audio::FQuartzMetronome::FPendingMetronomeEvents::Add

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 343 · function

```
void Audio::FQuartzMetronome::FPendingMetronomeEvents::Add(const EQuartzCommandQuantization InDuration,const int32 InFrame)
```

Границы Ctags · строки 343–347

```
346 Вызывает CurrentMetronomeEvents[static_cast<int32>(InDuration)].EventFrames.Add(InFrame)
```

<a id="sym-1181336"></a>

## Audio::FQuartzMetronome::CalculateDurationPhases

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 349 · function

```
void Audio::FQuartzMetronome::CalculateDurationPhases(float (& OutPhases)[static_cast<int32> (EQuartzCommandQuantization::Count)]) const
```

AST · строки 349–355

```
351 Цикл — for (int i = 0; i < static_cast<int32>(EQuartzCommandQuantization::Count); ++i)
353   Записывает в OutPhases[i] значение 1.f - FramesLeftInMusicalDuration[i] / static_cast<float>(MusicalDurationsInFrames[i])
```

<a id="sym-1181337"></a>

## Audio::FQuartzMetronome::SubscribeToTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 357 · function

```
void Audio::FQuartzMetronome::SubscribeToTimeDivision(MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

AST · строки 357–361

```
359 Вызывает MetronomeSubscriptionMatrix[(int32)InQuantizationBoundary].AddUnique(InListenerQueue)
360 Обновляет ListenerFlags операцией |= с 1 << (int32)InQuantizationBoundary
```

<a id="sym-1181338"></a>

## Audio::FQuartzMetronome::SubscribeToAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 363 · function

```
void Audio::FQuartzMetronome::SubscribeToAllTimeDivisions(MetronomeCommandQueuePtr InListenerQueue)
```

AST · строки 363–371

```
365 Объявляет — int32 i = 0;
366 Перебор — for (TArray<MetronomeCommandQueuePtr>& QuantizationBoundarySubscribers : MetronomeSubscriptionMatrix)
368   Вызывает QuantizationBoundarySubscribers.AddUnique(InListenerQueue)
369   Обновляет ListenerFlags операцией |= с (1 << i++)
```

<a id="sym-1181339"></a>

## Audio::FQuartzMetronome::UnsubscribeFromTimeDivision

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 373 · function

```
void Audio::FQuartzMetronome::UnsubscribeFromTimeDivision(MetronomeCommandQueuePtr InListenerQueue,EQuartzCommandQuantization InQuantizationBoundary)
```

AST · строки 373–381

```
375 Вызывает MetronomeSubscriptionMatrix[(int32)InQuantizationBoundary].RemoveSingleSwap(InListenerQueue)
377 Если (MetronomeSubscriptionMatrix[(int32)InQuantizationBoundary].Num() == 0)
379   Обновляет ListenerFlags операцией &= с ~(1 << (int32)InQuantizationBoundary)
```

<a id="sym-1181340"></a>

## Audio::FQuartzMetronome::UnsubscribeFromAllTimeDivisions

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 383 · function

```
void Audio::FQuartzMetronome::UnsubscribeFromAllTimeDivisions(MetronomeCommandQueuePtr InListenerQueue)
```

AST · строки 383–397

```
385 Объявляет — int32 i = 0;
386 Перебор — for (TArray<MetronomeCommandQueuePtr>& QuantizationBoundarySubscribers : MetronomeSubscriptionMatrix)
388   Вызывает QuantizationBoundarySubscribers.RemoveSingleSwap(InListenerQueue)
390   Если (QuantizationBoundarySubscribers.Num() == 0)
392     Обновляет ListenerFlags операцией &= с ~(1 << i)
395   Операция — ++i
```

<a id="sym-1181341"></a>

## Audio::FQuartzMetronome::ResetTransport

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 399 · function

```
void Audio::FQuartzMetronome::ResetTransport()
```

AST · строки 399–407

```
401 Вызывает CurrentTimeStamp.Reset()
403 Вызывает FramesLeftInMusicalDuration.Reset()
405 Записывает в TimeSinceStart значение 0.0
406 Записывает в PulseDurationIndex значение -1
```

<a id="sym-1181342"></a>

## Audio::FQuartzMetronome::RecalculateDurations

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 409 · function

```
void Audio::FQuartzMetronome::RecalculateDurations()
```

AST · строки 409–479

```
411 Вызывает PulseDurations.Reset()
414 Цикл — for (int32 i = 0; i < static_cast<int32>(EQuartzCommandQuantization::Count); ++i)
416   Записывает в MusicalDurationsInFrames[i] значение CurrentTickRate.GetFramesPerDuration(static_cast<EQuartzCommandQuantization>(i))
420 Объявляет — const double BarLength = CurrentTimeSignature.NumBeats * CurrentTickRate.GetFramesPerDuration(CurrentTimeSignature.BeatType);
421 Записывает в MusicalDurationsInFrames[EQuartzCommandQuantization::Bar] значение BarLength
424 Записывает в MusicalDurationsInFrames[EQuartzCommandQuantization::Beat] значение CurrentTickRate.GetFramesPerDuration(CurrentTimeSignature.BeatType)
427 Если (CurrentTimeSignature.OptionalPulseOverride.Num() != 0)
430   Объявляет — double LengthCounter = 0.0;
431   Объявляет — double StepLength = 0.0;
433   Перебор — for (const FQuartzPulseOverrideStep& PulseStep : CurrentTimeSignature.OptionalPulseOverride)
435     Цикл — for (int i = 0; i < PulseStep.NumberOfPulses; ++i)
437       Записывает в StepLength значение CurrentTickRate.GetFramesPerDuration(PulseStep.PulseDuration)
438       Обновляет LengthCounter операцией += с StepLength
440       Вызывает PulseDurations.Add(StepLength)
444   Если (LengthCounter > BarLength)
446     Вызывает UE_LOGF(LogAudioQuartz, Warning , "Pulse override array on Time Signature reperesents more than a bar. The provided list will be trunctaed to 1 Bar in length")
449     Завершает вызов без значения
453   Цикл с условием — while ((LengthCounter + StepLength) <= BarLength)
455     Вызывает PulseDurations.Add(StepLength)
456     Обновляет LengthCounter операцией += с StepLength
460   Объявляет — const double FirstValue = PulseDurations[0];
461   Объявляет — bool bBeatDurationsAreConstant = true;
463   Перебор — for (const double& Values : PulseDurations)
465     Если (!FMath::IsNearlyEqual(Values, FirstValue))
467       Записывает в bBeatDurationsAreConstant значение false
468       Выходит из ближайшего цикла или switch — break;
473   Если (bBeatDurationsAreConstant)
475     Записывает в MusicalDurationsInFrames[EQuartzCommandQuantization::Beat] значение FirstValue
476     Вызывает PulseDurations.Reset()
```

<a id="sym-1181343"></a>

## Audio::FQuartzMetronome::FireEvents

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 481 · function

```
void Audio::FQuartzMetronome::FireEvents()
```

AST · строки 481–514

```
483 Объявляет — FQuartzMetronomeDelegateData Data;
484 Записывает в Data.Bar значение (CurrentTimeStamp.Bars)
485 Записывает в Data.Beat значение (CurrentTimeStamp.Beat)
486 Записывает в Data.BeatFraction значение (CurrentTimeStamp.BeatFraction)
487 Записывает в Data.ClockName значение ClockName
490 Объявляет — int32 i = -1;
491 Перебор — for (TArray<MetronomeCommandQueuePtr>& QuantizationBoundarySubscribers : MetronomeSubscriptionMatrix)
493   Записывает в Data.Quantization значение static_cast<EQuartzCommandQuantization>(++i)
496   Если (PendingMetronomeEvents.HasPendingEvent(Data.Quantization))
499     Перебор — for (const MetronomeCommandQueuePtr& Subscriber : QuantizationBoundarySubscribers)
502       Перебор — for (const int32& MetronomeEventFrame : PendingMetronomeEvents.CurrentMetronomeEvents[i].EventFrames)
504         Записывает в Data.FrameOffset значение MetronomeEventFrame
505         Вызывает Subscriber->PushLambda<Quartz::IMetronomeEventListener>( [=](Quartz::IMetronomeEventListener& InListener) { InListener.OnMetronomeEvent(Data); })
```

<a id="sym-1181344"></a>

## Audio::FQuartzMetronome::FireEvents::__anon92bebbec0102

Source/Runtime/AudioMixer/Private/Quartz/QuartzMetronome.cpp, строка 507 · function

```
Audio::FQuartzMetronome::FireEvents::__anon92bebbec0102(Quartz::IMetronomeEventListener& InListener)
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — [=]
508 Вызывает InListener.OnMetronomeEvent(Data)
```

<a id="sym-1181345"></a>

## GetAudioMixerDevice

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 35 · function

```
Audio::FMixerDevice * GetAudioMixerDevice(const UWorld * InWorld)
```

AST · строки 35–49

```
37 Если (!InWorld || SimulateNoAudioDeviceCvar)
39   Возвращает nullptr
42 Объявляет — FAudioDevice* AudioDevicePtr = InWorld->GetAudioDeviceRaw();
43 Если (AudioDevicePtr)
45   Возвращает static_cast<Audio::FMixerDevice*>(AudioDevicePtr)
48 Возвращает nullptr
```

<a id="sym-1181346"></a>

## GetPersistentStateScopeLock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 51 · function

```
TUniquePtr<FScopeLock> GetPersistentStateScopeLock(const UWorld * InWorld)
```

AST · строки 51–59

```
53 Если (Audio::FMixerDevice* MixerDevicePtr = GetAudioMixerDevice(InWorld))
55   Возвращает MakeUnique<FScopeLock>(&MixerDevicePtr->QuartzPersistentStateCritSec)
58 Возвращает {}
```

<a id="sym-1181347"></a>

## UQuartzSubsystem::Initialize

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 62 · function

```
void UQuartzSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 62–79

```
64 Вызывает Super::Initialize(Collection)
65 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
67 Если (const UWorld* WorldPtr = GetWorld())
69   Если (Audio::FMixerDevice const* MixerDevice = static_cast<Audio::FMixerDevice*>(WorldPtr->GetAudioDeviceRaw()))
71     Записывает в ClockManagerDataPtr значение MixerDevice->QuartzSubsystemData
75 Если (!ClockManagerDataPtr)
77   Записывает в ClockManagerDataPtr значение MakeShared<Audio::FPersistentQuartzSubsystemData>()
```

<a id="sym-1181348"></a>

## UQuartzSubsystem::Deinitialize

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 81 · function

```
void UQuartzSubsystem::Deinitialize()
```

AST · строки 81–90

```
83 Вызывает Super::Deinitialize()
84 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
86 Если (Audio::FMixerDevice* MixerDevice = GetAudioMixerDevice(GetWorld()))
88   Записывает в MixerDevice->QuartzSubsystemData значение ClockManagerDataPtr
```

<a id="sym-1181349"></a>

## UQuartzSubsystem::BeginDestroy

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 92 · function

```
void UQuartzSubsystem::BeginDestroy()
```

AST · строки 92–101

```
94 Вызывает Super::BeginDestroy()
97 Если (ClockManagerDataPtr)
99   Вызывает ClockManagerDataPtr->SubsystemClockManager.Flush()
```

<a id="sym-1181350"></a>

## FQuartzTickableObjectsManager::Tick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 103 · function

```
void FQuartzTickableObjectsManager::Tick(float DeltaTime)
```

AST · строки 103–143

```
105 Объявляет — const int32 NumSubscribers = QuartzTickSubscribers.Num();
106 Если (MaxQuartzSubscribersToUpdatePerTickCvar <= 0 || NumSubscribers <= MaxQuartzSubscribersToUpdatePerTickCvar)
108   Объявляет — TArray<FQuartzTickableObject*> SubscribersCopy = QuartzTickSubscribers;
111   Перебор — for (FQuartzTickableObject* Entry : SubscribersCopy)
113     Если (Entry && Entry->QuartzIsTickable())
115       Вызывает Entry->QuartzTick(DeltaTime)
119   Записывает в UpdateIndex значение 0
121 Иначе
124   Цикл — for (int i = 0; i < MaxQuartzSubscribersToUpdatePerTickCvar; ++i)
126     Объявляет — FQuartzTickableObject* CurrentSubscriber = QuartzTickSubscribers[UpdateIndex];
127     Если (!ensure(CurrentSubscriber))
129       Переходит к следующей итерации — continue;
132     Если (CurrentSubscriber->QuartzIsTickable())
134       Вызывает CurrentSubscriber->QuartzTick(DeltaTime)
137     Если (++UpdateIndex == NumSubscribers)
139       Записывает в UpdateIndex значение 0
```

<a id="sym-1181351"></a>

## FQuartzTickableObjectsManager::IsTickable

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 145 · function

```
bool FQuartzTickableObjectsManager::IsTickable() const
```

AST · строки 145–167

```
147 Объявляет — const int32 NumSubscribers = QuartzTickSubscribers.Num();
148 Объявляет — const bool bHasTickSubscribers = NumSubscribers > 0;
149 Вызывает TRACE_INT_VALUE(TEXT("QuartzSubsystem::NumSubscribers"), NumSubscribers)
152 Если (!bHasTickSubscribers)
154   Возвращает false
158 Перебор — for (const FQuartzTickableObject * Entry : QuartzTickSubscribers)
160   Если (Entry && Entry->QuartzIsTickable())
162     Возвращает true
166 Возвращает false
```

<a id="sym-1181352"></a>

## FQuartzTickableObjectsManager::SubscribeToQuartzTick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 169 · function

```
void FQuartzTickableObjectsManager::SubscribeToQuartzTick(FQuartzTickableObject * InObjectToTick)
```

AST · строки 169–177

```
171 Если (!InObjectToTick)
173   Завершает вызов без значения
176 Вызывает QuartzTickSubscribers.AddUnique(InObjectToTick)
```

<a id="sym-1181353"></a>

## FQuartzTickableObjectsManager::UnsubscribeFromQuartzTick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 179 · function

```
void FQuartzTickableObjectsManager::UnsubscribeFromQuartzTick(FQuartzTickableObject * InObjectToTick)
```

AST · строки 179–187

```
181 Если (!InObjectToTick)
183   Завершает вызов без значения
186 Вызывает QuartzTickSubscribers.RemoveSingleSwap(InObjectToTick)
```

<a id="sym-1181354"></a>

## UQuartzSubsystem::DoesSupportWorldType

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 190 · function

```
bool UQuartzSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

AST · строки 190–193

```
192 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::EditorPreview
```

<a id="sym-1181355"></a>

## UQuartzSubsystem::Tick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 196 · function

```
void UQuartzSubsystem::Tick(float DeltaTime)
```

AST · строки 196–209

```
198 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
199 Вызывает Super::Tick(DeltaTime)
200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuartzSubsystem::Tick)
202 Вызывает check(TickableObjectManagerPtr)
203 Вызывает check(ClockManagerDataPtr)
204 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
206 Вызывает PruneStaleProxies()
207 Вызывает ClockManagerDataPtr->SubsystemClockManager.LowResoultionUpdate(DeltaTime)
208 Вызывает TickableObjectManagerPtr->Tick(DeltaTime)
```

<a id="sym-1181356"></a>

## UQuartzSubsystem::IsTickableWhenPaused

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 211 · function

```
bool UQuartzSubsystem::IsTickableWhenPaused() const
```

AST · строки 211–214

```
213 Возвращает bTickEvenWhenPaused
```

<a id="sym-1181357"></a>

## UQuartzSubsystem::IsTickable

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 216 · function

```
bool UQuartzSubsystem::IsTickable() const
```

AST · строки 216–230

```
218 Вызывает check(TickableObjectManagerPtr)
219 Вызывает check(ClockManagerDataPtr)
220 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
222 Объявляет — const int32 NumClocks = ClockManagerDataPtr->SubsystemClockManager.GetNumClocks();
223 Вызывает TRACE_INT_VALUE(TEXT("QuartzSubsystem::NumClocks"), NumClocks)
226 Объявляет — const bool bSubscribersNeedUpdate = TickableObjectManagerPtr->IsTickable();
227 Объявляет — const bool bIsManagingClocks = NumClocks > 0;
229 Возвращает bIsManagingClocks || bSubscribersNeedUpdate
```

<a id="sym-1181358"></a>

## UQuartzSubsystem::GetStatId

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 232 · function

```
TStatId UQuartzSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UQuartzSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UQuartzSubsystem, STATGROUP_Tickables)
```

<a id="sym-1181359"></a>

## UQuartzSubsystem::SubscribeToQuartzTick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 237 · function

```
void UQuartzSubsystem::SubscribeToQuartzTick(FQuartzTickableObject * InObjectToTick)
```

AST · строки 237–241

```
239 Вызывает check(TickableObjectManagerPtr.IsValid())
240 Вызывает TickableObjectManagerPtr->SubscribeToQuartzTick(InObjectToTick)
```

<a id="sym-1181360"></a>

## UQuartzSubsystem::UnsubscribeFromQuartzTick

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 244 · function

```
void UQuartzSubsystem::UnsubscribeFromQuartzTick(FQuartzTickableObject * InObjectToTick)
```

AST · строки 244–248

```
246 Вызывает check(TickableObjectManagerPtr.IsValid())
247 Вызывает TickableObjectManagerPtr->UnsubscribeFromQuartzTick(InObjectToTick)
```

<a id="sym-1181361"></a>

## UQuartzSubsystem::Get

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 251 · function

```
UQuartzSubsystem * UQuartzSubsystem::Get(const UWorld * const World)
```

AST · строки 251–259

```
253 Если (World)
255   Возвращает World->GetSubsystem<UQuartzSubsystem>()
258 Возвращает nullptr
```

<a id="sym-1181362"></a>

## UQuartzSubsystem::CreateRequestDataForSchedulePlaySound

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 262 · function

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForSchedulePlaySound(UQuartzClockHandle * InClockHandle,const FOnQuartzCommandEventBP & InDelegate,const FQuartzQuantizationBoundary & InQuantizationBoundary)
```

AST · строки 262–283

```
264 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo;
266 Если (!InClockHandle)
268   Возвращает {}
271 Записывает в CommandInitInfo.ClockName значение InClockHandle->GetClockName()
272 Записывает в CommandInitInfo.QuantizationBoundary значение InQuantizationBoundary
273 Записывает в CommandInitInfo.QuantizedCommandPtr значение MakeShared<Audio::FQuantizedPlayCommand>()
274 Вызывает CommandInitInfo.GameThreadSubscribers.Append(InQuantizationBoundary.GameThreadSubscribers)
275 Вызывает CommandInitInfo.GameThreadSubscribers.Add(InClockHandle->GetQuartzSubscriber())
277 Если (InDelegate.IsBound())
279   Записывает в CommandInitInfo.GameThreadDelegateID значение InClockHandle->AddCommandDelegate(InDelegate)
282 Возвращает CommandInitInfo
```

<a id="sym-1181363"></a>

## UQuartzSubsystem::IsQuartzEnabled

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 285 · function

```
bool UQuartzSubsystem::IsQuartzEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–288

```
287 Возвращает true
```

<a id="sym-1181364"></a>

## UQuartzSubsystem::CreateRequestDataForTickRateChange

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 291 · function

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForTickRateChange(UQuartzClockHandle * InClockHandle,const FOnQuartzCommandEventBP & InDelegate,const Audio::FQuartzClockTickRate & InNewTickRate,const FQuartzQuantizationBoundary & InQuantizationBoundary)
```

AST · строки 291–315

```
293 Если (!ensure(InClockHandle))
295   Возвращает { }
298 Объявляет — const TSharedPtr<Audio::FQuantizedTickRateChange> TickRateChangeCommandPtr = MakeShared<Audio::FQuantizedTickRateChange>();
299 Вызывает TickRateChangeCommandPtr->SetTickRate(InNewTickRate)
301 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo;
303 Записывает в CommandInitInfo.ClockName значение InClockHandle->GetClockName()
304 Записывает в CommandInitInfo.QuantizationBoundary значение InQuantizationBoundary
305 Записывает в CommandInitInfo.QuantizedCommandPtr значение TickRateChangeCommandPtr
306 Вызывает CommandInitInfo.GameThreadSubscribers.Append(InQuantizationBoundary.GameThreadSubscribers)
307 Вызывает CommandInitInfo.GameThreadSubscribers.Add(InClockHandle->GetQuartzSubscriber())
309 Если (InDelegate.IsBound())
311   Записывает в CommandInitInfo.GameThreadDelegateID значение InClockHandle->AddCommandDelegate(InDelegate)
314 Возвращает CommandInitInfo
```

<a id="sym-1181365"></a>

## UQuartzSubsystem::CreateRequestDataForTransportReset

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 317 · function

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForTransportReset(UQuartzClockHandle * InClockHandle,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

AST · строки 317–340

```
319 Если (!ensure(InClockHandle))
321   Возвращает { }
324 Объявляет — const TSharedPtr<Audio::FQuantizedTransportReset> TransportResetCommandPtr = MakeShared<Audio::FQuantizedTransportReset>();
326 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo;
328 Записывает в CommandInitInfo.ClockName значение InClockHandle->GetClockName()
329 Записывает в CommandInitInfo.QuantizationBoundary значение InQuantizationBoundary
330 Записывает в CommandInitInfo.QuantizedCommandPtr значение TransportResetCommandPtr
331 Вызывает CommandInitInfo.GameThreadSubscribers.Append(InQuantizationBoundary.GameThreadSubscribers)
332 Вызывает CommandInitInfo.GameThreadSubscribers.Add(InClockHandle->GetQuartzSubscriber())
334 Если (InDelegate.IsBound())
336   Записывает в CommandInitInfo.GameThreadDelegateID значение InClockHandle->AddCommandDelegate(InDelegate)
339 Возвращает CommandInitInfo
```

<a id="sym-1181366"></a>

## UQuartzSubsystem::CreateRequestDataForStartOtherClock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 342 · function

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForStartOtherClock(UQuartzClockHandle * InClockHandle,FName InClockToStart,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate)
```

AST · строки 342–366

```
344 Если (!ensure(InClockHandle))
346   Возвращает { }
349 Объявляет — const TSharedPtr<Audio::FQuantizedOtherClockStart> TransportResetCommandPtr = MakeShared<Audio::FQuantizedOtherClockStart>();
351 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo;
353 Записывает в CommandInitInfo.ClockName значение InClockHandle->GetClockName()
354 Записывает в CommandInitInfo.OtherClockName значение InClockToStart
355 Записывает в CommandInitInfo.QuantizationBoundary значение InQuantizationBoundary
356 Записывает в CommandInitInfo.QuantizedCommandPtr значение TransportResetCommandPtr
357 Вызывает CommandInitInfo.GameThreadSubscribers.Append(InQuantizationBoundary.GameThreadSubscribers)
358 Вызывает CommandInitInfo.GameThreadSubscribers.Add(InClockHandle->GetQuartzSubscriber())
360 Если (InDelegate.IsBound())
362   Записывает в CommandInitInfo.GameThreadDelegateID значение InClockHandle->AddCommandDelegate(InDelegate)
365 Возвращает CommandInitInfo
```

<a id="sym-1181367"></a>

## UQuartzSubsystem::CreateRequestDataForQuantizedNotify

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 368 · function

```
Audio::FQuartzQuantizedRequestData UQuartzSubsystem::CreateRequestDataForQuantizedNotify(UQuartzClockHandle * InClockHandle,const FQuartzQuantizationBoundary & InQuantizationBoundary,const FOnQuartzCommandEventBP & InDelegate,float InMsOffset)
```

AST · строки 368–391

```
370 Если (!ensure(InClockHandle))
372   Возвращает { }
375 Объявляет — const TSharedPtr<Audio::FQuantizedNotify> NotifyCommandPtr = MakeShared<Audio::FQuantizedNotify>(InMsOffset);
377 Объявляет — Audio::FQuartzQuantizedRequestData CommandInitInfo;
379 Записывает в CommandInitInfo.ClockName значение InClockHandle->GetClockName()
380 Записывает в CommandInitInfo.QuantizationBoundary значение InQuantizationBoundary
381 Записывает в CommandInitInfo.QuantizedCommandPtr значение NotifyCommandPtr
382 Вызывает CommandInitInfo.GameThreadSubscribers.Append(InQuantizationBoundary.GameThreadSubscribers)
383 Вызывает CommandInitInfo.GameThreadSubscribers.Add(InClockHandle->GetQuartzSubscriber())
385 Если (InDelegate.IsBound())
387   Записывает в CommandInitInfo.GameThreadDelegateID значение InClockHandle->AddCommandDelegate(InDelegate)
390 Возвращает CommandInitInfo
```

<a id="sym-1181368"></a>

## UQuartzSubsystem::GetClockManager

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 393 · function

```
Audio::FQuartzClockManager * UQuartzSubsystem::GetClockManager(const UObject * WorldContextObject,bool bUseAudioEngineClockManager)
```

AST · строки 393–411

```
396 Объявляет — Audio::FQuartzClockManager* ClockManager;
397 Объявляет — Audio::FMixerDevice* MixerDevice = GetAudioMixerDevice(WorldContextObject->GetWorld());
398 Если (!bUseAudioEngineClockManager || !MixerDevice)
400   Вызывает check(ClockManagerDataPtr)
401   Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
402   Записывает в ClockManager значение &ClockManagerDataPtr->SubsystemClockManager
404 Иначе
406   Записывает в ClockManager значение &MixerDevice->QuantizedEventClockManager
410 Возвращает ClockManager
```

<a id="sym-1181369"></a>

## UQuartzSubsystem::CreateNewClock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 413 · function

```
UQuartzClockHandle * UQuartzSubsystem::CreateNewClock(const UObject * WorldContextObject,FName ClockName,FQuartzClockSettings InSettings,bool bOverrideSettingsIfClockExists,bool bUseAudioEngineClockManager)
```

AST · строки 413–441

```
415 Если (ClockName.IsNone() || !WorldContextObject)
417   Возвращает nullptr
420 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject, bUseAudioEngineClockManager);
421 Вызывает check(ClockManager)
424 Если (InSettings.TimeSignature.NumBeats < 1)
426   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Clock: (%ls) is attempting to set a time signature with a Numerator < 1.  Clamping to 1 beat per bar", *ClockName.ToString())
427   Записывает в InSettings.TimeSignature.NumBeats значение 1
430 Объявляет — Audio::FQuartzClockProxy ClockProxy = ClockManager->GetOrCreateClock(ClockName, InSettings, bOverrideSettingsIfClockExists);
431 Объявляет — UQuartzClockHandle* ClockHandle = static_cast<UQuartzClockHandle*>(NewObject<UQuartzClockHandle>()->Init(WorldContextObject->GetWorld()));
432 Вызывает ClockHandle->SubscribeToClock(WorldContextObject, ClockName, &ClockProxy)
436 Вызывает check(ClockManagerDataPtr)
437 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
438 Вызывает ClockManagerDataPtr->ActiveAudioMixerClockProxies.Add(ClockProxy)
440 Возвращает ClockHandle
```

<a id="sym-1181370"></a>

## UQuartzSubsystem::DeleteClockByName

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 444 · function

```
void UQuartzSubsystem::DeleteClockByName(const UObject * WorldContextObject,FName ClockName)
```

AST · строки 444–465

```
447 Объявляет — bool bShouldDeleteSynchronous = false;
448 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject, /*bUseAudioEngineClockManager*/ true);
450 Если (ClockManager && !ClockManager->DoesClockExist(ClockName))
453   Записывает в ClockManager значение GetClockManager(WorldContextObject, /*bUseAudioEngineClockManager*/ false)
454   Записывает в bShouldDeleteSynchronous значение true
460 Если (ClockManager)
462   Вызывает ClockManager->RemoveClock(ClockName, bShouldDeleteSynchronous)
463   Вызывает PruneStaleProxies()
```

<a id="sym-1181371"></a>

## UQuartzSubsystem::DeleteClockByHandle

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 467 · function

```
void UQuartzSubsystem::DeleteClockByHandle(const UObject * WorldContextObject,UQuartzClockHandle * & InClockHandle)
```

AST · строки 467–473

```
469 Если (InClockHandle)
471   Вызывает DeleteClockByName(WorldContextObject, InClockHandle->GetClockName())
```

<a id="sym-1181372"></a>

## UQuartzSubsystem::GetHandleForClock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 475 · function

```
UQuartzClockHandle * UQuartzSubsystem::GetHandleForClock(const UObject * WorldContextObject,FName ClockName)
```

AST · строки 475–487

```
477 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject);
478 Если (!ClockManager || !ClockManager->DoesClockExist(ClockName))
480   Возвращает nullptr
483 Объявляет — Audio::FQuartzClockProxy ClockHandle = ClockManager->GetClock(ClockName);
485 Объявляет — UQuartzClockHandle* ClockHandlePtr = static_cast<UQuartzClockHandle*>(NewObject<UQuartzClockHandle>()->Init(WorldContextObject->GetWorld()));
486 Возвращает ClockHandlePtr->SubscribeToClock(WorldContextObject, ClockName, &ClockHandle)
```

<a id="sym-1181373"></a>

## UQuartzSubsystem::GetProxyForClock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 490 · function

```
Audio::FQuartzClockProxy UQuartzSubsystem::GetProxyForClock(FName ClockName) const
```

AST · строки 490–498

```
492 Если (Audio::FQuartzClockProxy const* ProxyPtr = FindProxyByName(ClockName))
494   Возвращает *ProxyPtr
497 Возвращает {}
```

<a id="sym-1181374"></a>

## UQuartzSubsystem::AddProxyForExternalClock

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 500 · function

```
void UQuartzSubsystem::AddProxyForExternalClock(const Audio::FQuartzClockProxy & InProxy)
```

AST · строки 500–508

```
503 Если (FindProxyByName(InProxy.GetClockName()))
505   Вызывает UE_LOGF(LogAudioQuartz, Warning, "Received request to add external Clock: (%ls) when a clock of that name already exists (Ignoring Request)", *InProxy.GetClockName().ToString())
506   Завершает вызов без значения
```

<a id="sym-1181375"></a>

## UQuartzSubsystem::DoesClockExist

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 511 · function

```
bool UQuartzSubsystem::DoesClockExist(const UObject * WorldContextObject,FName ClockName)
```

AST · строки 511–520

```
513 Объявляет — Audio::FQuartzClockProxy const* Proxy = FindProxyByName(ClockName);
514 Если (Proxy && Proxy->IsValid())
516   Возвращает Proxy->DoesClockExist()
519 Возвращает {}
```

<a id="sym-1181376"></a>

## UQuartzSubsystem::IsClockRunning

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 522 · function

```
bool UQuartzSubsystem::IsClockRunning(const UObject * WorldContextObject,FName ClockName)
```

AST · строки 522–531

```
524 Объявляет — Audio::FQuartzClockProxy const* Proxy = FindProxyByName(ClockName);
525 Если (Proxy && Proxy->IsValid())
527   Возвращает Proxy->IsClockRunning()
530 Возвращает {}
```

<a id="sym-1181377"></a>

## UQuartzSubsystem::GetDurationOfQuantizationTypeInSeconds

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 533 · function

```
float UQuartzSubsystem::GetDurationOfQuantizationTypeInSeconds(const UObject * WorldContextObject,FName ClockName,const EQuartzCommandQuantization & QuantizationType,float Multiplier)
```

AST · строки 533–542

```
535 Объявляет — Audio::FQuartzClockProxy const* Proxy = FindProxyByName(ClockName);
536 Если (Proxy && Proxy->IsValid())
538   Возвращает Proxy->GetDurationOfQuantizationTypeInSeconds(QuantizationType, Multiplier)
541 Возвращает {}
```

<a id="sym-1181378"></a>

## UQuartzSubsystem::GetCurrentClockTimestamp

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 544 · function

```
FQuartzTransportTimeStamp UQuartzSubsystem::GetCurrentClockTimestamp(const UObject * WorldContextObject,const FName & InClockName)
```

AST · строки 544–553

```
546 Объявляет — Audio::FQuartzClockProxy const* Proxy = FindProxyByName(InClockName);
547 Если (Proxy && Proxy->IsValid())
549   Возвращает Proxy->GetCurrentClockTimestamp()
552 Возвращает {}
```

<a id="sym-1181379"></a>

## UQuartzSubsystem::GetEstimatedClockRunTime

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 555 · function

```
float UQuartzSubsystem::GetEstimatedClockRunTime(const UObject * WorldContextObject,const FName & InClockName)
```

AST · строки 555–564

```
557 Объявляет — Audio::FQuartzClockProxy const* Proxy = FindProxyByName(InClockName);
558 Если (Proxy && Proxy->IsValid())
560   Возвращает Proxy->GetEstimatedClockRunTimeSeconds()
563 Возвращает {}
```

<a id="sym-1181380"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadAverageLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 567 · function

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadAverageLatency(const UObject * WorldContextObject)
```

AST · строки 567–575

```
569 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject);
570 Если (!ClockManager)
572   Возвращает { }
574 Возвращает ClockManager->GetLifetimeAverageLatency()
```

<a id="sym-1181381"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadMinLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 578 · function

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadMinLatency(const UObject * WorldContextObject)
```

AST · строки 578–586

```
580 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject);
581 Если (!ClockManager)
583   Возвращает { }
585 Возвращает ClockManager->GetMinLatency()
```

<a id="sym-1181382"></a>

## UQuartzSubsystem::GetGameThreadToAudioRenderThreadMaxLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 589 · function

```
float UQuartzSubsystem::GetGameThreadToAudioRenderThreadMaxLatency(const UObject * WorldContextObject)
```

AST · строки 589–597

```
591 Объявляет — Audio::FQuartzClockManager* ClockManager = GetClockManager(WorldContextObject);
592 Если (!ClockManager)
594   Возвращает { }
596 Возвращает ClockManager->GetMinLatency()
```

<a id="sym-1181383"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadAverageLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 600 · function

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadAverageLatency()
```

AST · строки 600–604

```
602 Вызывает check(TickableObjectManagerPtr.IsValid())
603 Возвращает TickableObjectManagerPtr->GetLifetimeAverageLatency()
```

<a id="sym-1181384"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadMinLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 607 · function

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadMinLatency()
```

AST · строки 607–611

```
609 Вызывает check(TickableObjectManagerPtr.IsValid())
610 Возвращает TickableObjectManagerPtr->GetMinLatency()
```

<a id="sym-1181385"></a>

## UQuartzSubsystem::GetAudioRenderThreadToGameThreadMaxLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 614 · function

```
float UQuartzSubsystem::GetAudioRenderThreadToGameThreadMaxLatency()
```

AST · строки 614–618

```
616 Вызывает check(TickableObjectManagerPtr.IsValid())
617 Возвращает TickableObjectManagerPtr->GetMaxLatency()
```

<a id="sym-1181386"></a>

## UQuartzSubsystem::GetRoundTripAverageLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 621 · function

```
float UQuartzSubsystem::GetRoundTripAverageLatency(const UObject * WorldContextObject)
```

AST · строки 621–625

```
624 Возвращает GetAudioRenderThreadToGameThreadAverageLatency() + GetGameThreadToAudioRenderThreadAverageLatency(WorldContextObject)
```

<a id="sym-1181387"></a>

## UQuartzSubsystem::GetRoundTripMinLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 628 · function

```
float UQuartzSubsystem::GetRoundTripMinLatency(const UObject * WorldContextObject)
```

AST · строки 628–631

```
630 Возвращает GetAudioRenderThreadToGameThreadMaxLatency() + GetGameThreadToAudioRenderThreadMaxLatency(WorldContextObject)
```

<a id="sym-1181388"></a>

## UQuartzSubsystem::GetRoundTripMaxLatency

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 634 · function

```
float UQuartzSubsystem::GetRoundTripMaxLatency(const UObject * WorldContextObject)
```

AST · строки 634–637

```
636 Возвращает GetAudioRenderThreadToGameThreadMinLatency() + GetGameThreadToAudioRenderThreadMinLatency(WorldContextObject)
```

<a id="sym-1181389"></a>

## UQuartzSubsystem::SetQuartzSubsystemTickableWhenPaused

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 639 · function

```
void UQuartzSubsystem::SetQuartzSubsystemTickableWhenPaused(const bool bInTickableWhenPaused)
```

Выполняет присваивание bTickEvenWhenPaused из bInTickableWhenPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–642

```
641 Записывает в bTickEvenWhenPaused значение bInTickableWhenPaused
```

<a id="sym-1181390"></a>

## UQuartzSubsystem::GetTickableObjectManager

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 644 · function

```
TWeakPtr<FQuartzTickableObjectsManager> UQuartzSubsystem::GetTickableObjectManager() const
```

AST · строки 644–647

```
646 Возвращает TickableObjectManagerPtr
```

<a id="sym-1181391"></a>

## UQuartzSubsystem::PruneStaleProxies

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 649 · function

```
void UQuartzSubsystem::PruneStaleProxies()
```

AST · строки 649–655

```
651 Вызывает check(ClockManagerDataPtr)
652 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
653 Вызывает PruneStaleProxiesInternal(ClockManagerDataPtr->ActiveExternalClockProxies)
654 Вызывает PruneStaleProxiesInternal(ClockManagerDataPtr->ActiveAudioMixerClockProxies)
```

<a id="sym-1181392"></a>

## UQuartzSubsystem::PruneStaleProxiesInternal

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 657 · function

```
void UQuartzSubsystem::PruneStaleProxiesInternal(TArray<Audio::FQuartzClockProxy> & ContainerToPrune)
```

AST · строки 657–666

```
659 Цикл — for(int32 i = 0; i < ContainerToPrune.Num(); ++i)
661   Если (ContainerToPrune[i].IsValid() == false)
663     Вызывает ContainerToPrune.RemoveAtSwap(i--, EAllowShrinking::No)
```

<a id="sym-1181393"></a>

## UQuartzSubsystem::FindProxyByName

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 668 · function

```
Audio::FQuartzClockProxy * UQuartzSubsystem::FindProxyByName(const FName & ClockName)
```

AST · строки 668–681

```
670 Вызывает check(ClockManagerDataPtr)
671 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
672 Объявляет — Audio::FQuartzClockProxy* Result = ClockManagerDataPtr->ActiveAudioMixerClockProxies.FindByKey(ClockName);
675 Если (!Result)
677   Записывает в Result значение ClockManagerDataPtr->ActiveExternalClockProxies.FindByKey(ClockName)
680 Возвращает Result
```

<a id="sym-1181394"></a>

## UQuartzSubsystem::FindProxyByName

Source/Runtime/AudioMixer/Private/Quartz/QuartzSubsystem.cpp, строка 683 · function

```
Audio::FQuartzClockProxy const * UQuartzSubsystem::FindProxyByName(const FName & ClockName) const
```

AST · строки 683–697

```
685 Вызывает check(ClockManagerDataPtr)
686 Объявляет — TUniquePtr<FScopeLock> Lock(GetPersistentStateScopeLock(GetWorld()));
688 Объявляет — Audio::FQuartzClockProxy const* Result = ClockManagerDataPtr->ActiveAudioMixerClockProxies.FindByKey(ClockName);
691 Если (!Result)
693   Записывает в Result значение ClockManagerDataPtr->ActiveExternalClockProxies.FindByKey(ClockName)
696 Возвращает Result
```

<a id="sym-1181395"></a>

## Audio::FSoundFileConvertFormat::CreateDefault

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 55 · function

```
FSoundFileConvertFormat Audio::FSoundFileConvertFormat::CreateDefault()
```

AST · строки 55–64

```
57 Объявляет — FSoundFileConvertFormat Default = FSoundFileConvertFormat();
58 Записывает в Default.Format значение Audio::ESoundFileFormat::WAV | Audio::ESoundFileFormat::PCM_SIGNED_16
59 Записывает в Default.SampleRate значение 48000
60 Записывает в Default.EncodingQuality значение 1.0
61 Записывает в Default.bPerformPeakNormalization значение false
63 Возвращает MoveTemp(Default)
```

<a id="sym-1181396"></a>

## Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 177 · prototype

```
Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181397"></a>

## Audio::FSoundFileChunkInfoWrapper::~FSoundFileChunkInfoWrapper

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 178 · prototype

```
Audio::FSoundFileChunkInfoWrapper::~FSoundFileChunkInfoWrapper()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181398"></a>

## Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 179 · prototype

```
Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper(const FSoundFileChunkInfoWrapper & Other)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1181399"></a>

## Audio::FSoundFileChunkInfoWrapper::operator =

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 180 · prototype

```
FSoundFileChunkInfoWrapper & Audio::FSoundFileChunkInfoWrapper::operator =(const FSoundFileChunkInfoWrapper & Other)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1181400"></a>

## Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 182 · function

```
Audio::FSoundFileChunkInfoWrapper::FSoundFileChunkInfoWrapper(FSoundFileChunkInfoWrapper && Other)
```

AST · строки 182–193

```
184 Если (Other.ChunkInfo.ChunkIdSize)
186   Вызывает FMemory::Memcpy(ChunkInfo.ChunkId, Other.ChunkInfo.ChunkId, sizeof(ChunkInfo.ChunkId))
188 Записывает в ChunkInfo.ChunkIdSize значение Other.ChunkInfo.ChunkIdSize
189 Записывает в ChunkInfo.DataLength значение Other.ChunkInfo.DataLength
190 Записывает в ChunkInfo.DataPtr значение Other.ChunkInfo.DataPtr
192 Записывает в ChunkData значение MoveTemp(Other.ChunkData)
```

<a id="sym-1181401"></a>

## Audio::FSoundFileChunkInfoWrapper::operator =

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 195 · function

```
FSoundFileChunkInfoWrapper & Audio::FSoundFileChunkInfoWrapper::operator =(FSoundFileChunkInfoWrapper && Other)
```

Границы Ctags · строки 195–208

```
197 Если (Other.ChunkInfo.ChunkIdSize)
199   Вызывает FMemory::Memcpy(ChunkInfo.ChunkId, Other.ChunkInfo.ChunkId, sizeof(ChunkInfo.ChunkId))
201 Записывает в ChunkInfo.ChunkIdSize значение Other.ChunkInfo.ChunkIdSize
202 Записывает в ChunkInfo.DataLength значение Other.ChunkInfo.DataLength
203 Записывает в ChunkInfo.DataPtr значение Other.ChunkInfo.DataPtr
205 Записывает в ChunkData значение MoveTemp(Other.ChunkData)
207 Возвращает *this
```

<a id="sym-1181402"></a>

## Audio::FSoundFileChunkInfoWrapper::AllocateChunkData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 210 · function

```
void Audio::FSoundFileChunkInfoWrapper::AllocateChunkData()
```

AST · строки 210–217

```
212 Если (ChunkInfo.DataLength > 0 && ensure(ChunkInfo.DataPtr == nullptr))
214   Записывает в ChunkData значение MakeUnique<uint8[]>(ChunkInfo.DataLength)
215   Записывает в ChunkInfo.DataPtr значение ChunkData.Get()
```

<a id="sym-1181403"></a>

## Audio::FSoundFileChunkInfoWrapper::GetPtr

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 219 · function

```
FSoundFileChunkInfo * Audio::FSoundFileChunkInfoWrapper::GetPtr()
```

Применяет унарный оператор & к ChunkInfo и возвращает результат.

AST · строки 219–222

```
221 Возвращает &ChunkInfo
```

<a id="sym-1181404"></a>

## Audio::FSoundFileChunkInfoWrapper::GetPtr

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 224 · function

```
const FSoundFileChunkInfo * Audio::FSoundFileChunkInfoWrapper::GetPtr() const
```

Применяет унарный оператор & к ChunkInfo и возвращает результат.

AST · строки 224–227

```
226 Возвращает &ChunkInfo
```

<a id="sym-1181405"></a>

## Audio::ISoundFile::~ISoundFile

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 241 · prototype

```
Audio::ISoundFile::~ISoundFile()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181406"></a>

## Audio::ISoundFile::GetState

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 242 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetState(ESoundFileState::Type & OutState) const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181407"></a>

## Audio::ISoundFile::GetError

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 243 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetError() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181408"></a>

## Audio::ISoundFile::GetId

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 244 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetId(uint32 & OutId) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181409"></a>

## Audio::ISoundFile::GetPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 245 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetPath(FName & OutPath) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181410"></a>

## Audio::ISoundFile::GetBulkData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 246 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetBulkData(TArray<uint8> ** OutData) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181411"></a>

## Audio::ISoundFile::GetDataSize

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 247 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetDataSize(int32 & DataSize) const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181412"></a>

## Audio::ISoundFile::GetDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 248 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetDescription(FSoundFileDescription & OutDescription) const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181413"></a>

## Audio::ISoundFile::GetChannelMap

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 249 · prototype

```
ESoundFileError::Type Audio::ISoundFile::GetChannelMap(TArray<ESoundFileChannelMap::Type> & OutChannelMap) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181414"></a>

## Audio::ISoundFile::IsStreamed

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 250 · prototype

```
ESoundFileError::Type Audio::ISoundFile::IsStreamed(bool & bOutIsStreamed) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181415"></a>

## Audio::ISoundFileReader::~ISoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 256 · prototype

```
Audio::ISoundFileReader::~ISoundFileReader()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181416"></a>

## Audio::ISoundFileReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 258 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::Init(TSharedPtr<ISoundFile> InSoundFileData,bool bIsStreamed)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181417"></a>

## Audio::ISoundFileReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 259 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::Init(const TArray<uint8> * InData)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181418"></a>

## Audio::ISoundFileReader::Release

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 260 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::Release()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181419"></a>

## Audio::ISoundFileReader::SeekFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 261 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::SeekFrames(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181420"></a>

## Audio::ISoundFileReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 262 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::ReadFrames(float * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181421"></a>

## Audio::ISoundFileReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 263 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::ReadFrames(double * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181422"></a>

## Audio::ISoundFileReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 264 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::ReadSamples(float * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181423"></a>

## Audio::ISoundFileReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 265 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::ReadSamples(double * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181424"></a>

## Audio::ISoundFileReader::GetDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 266 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::GetDescription(FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181425"></a>

## Audio::ISoundFileReader::GetOptionalChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 267 · prototype

```
ESoundFileError::Type Audio::ISoundFileReader::GetOptionalChunks(FSoundFileChunkArray & OutChunkInfoArray,const TSet<uint32> & ChunkIdsToSkip={})
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181426"></a>

## Audio::ISoundFileWriter::~ISoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 273 · prototype

```
Audio::ISoundFileWriter::~ISoundFileWriter()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181427"></a>

## Audio::ISoundFileWriter::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 275 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::Init(const FSoundFileDescription & FileDescription,const TArray<ESoundFileChannelMap::Type> & InChannelMap,double EncodingQuality)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181428"></a>

## Audio::ISoundFileWriter::Release

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 276 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::Release()
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181429"></a>

## Audio::ISoundFileWriter::SeekFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 277 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::SeekFrames(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181430"></a>

## Audio::ISoundFileWriter::WriteFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 278 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteFrames(const float * Data,SoundFileCount NumFrames,SoundFileCount & OutNumFramesWritten)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181431"></a>

## Audio::ISoundFileWriter::WriteFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 279 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteFrames(const double * Data,SoundFileCount NumFrames,SoundFileCount & OutNumFramesWritten)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181432"></a>

## Audio::ISoundFileWriter::WriteSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 280 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteSamples(const float * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSampleWritten)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181433"></a>

## Audio::ISoundFileWriter::WriteSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 281 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteSamples(const double * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSampleWritten)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181434"></a>

## Audio::ISoundFileWriter::GetData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 282 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::GetData(TArray<uint8> ** OutData)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181435"></a>

## Audio::ISoundFileWriter::WriteOptionalChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 283 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteOptionalChunks(const FSoundFileChunkArray & ChunkInfoArray)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181436"></a>

## Audio::ISoundFileWriter::WriteByteArrayChunk

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 284 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteByteArrayChunk(TArray<uint8> & InSoundFileChunk)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181437"></a>

## Audio::ISoundFileWriter::WriteCueCommandData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFile.h, строка 285 · prototype

```
ESoundFileError::Type Audio::ISoundFileWriter::WriteCueCommandData(FSoundFileCues & InSoundFileData)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181438"></a>

## Audio::SoundFileUtils::CopyOptionalWavChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 21 · prototype

```
void Audio::SoundFileUtils::CopyOptionalWavChunks(TSharedPtr<ISoundFileReader> & InSoundDataReader,const int32 InInputFormat,TSharedPtr<ISoundFileWriter> & InSoundFileWriter,const int32 InOutputFormat,const TSet<uint32> & ChunkIdsToSkip={})
```

[Разбор связанной реализации](symbols-1182.md#sym-1181443)

<a id="sym-1181439"></a>

## Audio::SoundFileUtils::InitSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 23 · function

```
bool Audio::SoundFileUtils::InitSoundFileIOManager()
```

Возвращает результат Audio::SoundFileIOManagerInit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Audio::SoundFileIOManagerInit()
```

<a id="sym-1181440"></a>

## Audio::SoundFileUtils::ShutdownSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 28 · function

```
bool Audio::SoundFileUtils::ShutdownSoundFileIOManager()
```

Возвращает результат Audio::SoundFileIOManagerShutdown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Audio::SoundFileIOManagerShutdown()
```

<a id="sym-1181441"></a>

## Audio::SoundFileUtils::GetNumSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 33 · function

```
uint32 Audio::SoundFileUtils::GetNumSamples(const TArray<uint8> & InAudioData)
```

AST · строки 33–51

```
35 Объявляет — FSoundFileIOManager SoundIOManager;
36 Объявляет — TSharedPtr<ISoundFileReader> InputSoundDataReader = SoundIOManager.CreateSoundDataReader();
38 Объявляет — ESoundFileError::Type Error = InputSoundDataReader->Init(&InAudioData);
39 Если (Error != ESoundFileError::Type::NONE)
41   Возвращает 0
44 Объявляет — TArray<ESoundFileChannelMap::Type> ChannelMap;
46 Объявляет — FSoundFileDescription InputDescription;
47 Вызывает InputSoundDataReader->GetDescription(InputDescription, ChannelMap)
48 Вызывает InputSoundDataReader->Release()
50 Возвращает InputDescription.NumFrames * InputDescription.NumChannels
```

<a id="sym-1181442"></a>

## Audio::SoundFileUtils::ConvertAudioToWav

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 53 · function

```
bool Audio::SoundFileUtils::ConvertAudioToWav(const TArray<uint8> & InAudioData,TArray<uint8> & OutWaveData)
```

AST · строки 53–205

```
55 Объявляет — const FSoundFileConvertFormat ConvertFormat = FSoundFileConvertFormat::CreateDefault();
57 Объявляет — FSoundFileIOManager SoundIOManager;
58 Объявляет — TSharedPtr<ISoundFileReader> InputSoundDataReader = SoundIOManager.CreateSoundDataReader();
60 Объявляет — ESoundFileError::Type Error = InputSoundDataReader->Init(&InAudioData);
61 Если (Error != ESoundFileError::Type::NONE)
63   Возвращает false
66 Объявляет — TArray<ESoundFileChannelMap::Type> ChannelMap;
68 Объявляет — FSoundFileDescription InputDescription;
69 Вызывает InputSoundDataReader->GetDescription(InputDescription, ChannelMap)
71 Объявляет — FSoundFileDescription NewSoundFileDescription;
72 Записывает в NewSoundFileDescription.NumChannels значение InputDescription.NumChannels
73 Записывает в NewSoundFileDescription.NumFrames значение InputDescription.NumFrames
74 Записывает в NewSoundFileDescription.FormatFlags значение ConvertFormat.Format
75 Записывает в NewSoundFileDescription.SampleRate значение InputDescription.SampleRate
76 Записывает в NewSoundFileDescription.NumSections значение InputDescription.NumSections
77 Записывает в NewSoundFileDescription.bIsSeekable значение InputDescription.bIsSeekable
79 Объявляет — TSharedPtr<ISoundFileWriter> SoundFileWriter = SoundIOManager.CreateSoundFileWriter();
80 Записывает в Error значение SoundFileWriter->Init(NewSoundFileDescription, ChannelMap, ConvertFormat.EncodingQuality)
81 Если (Error != ESoundFileError::Type::NONE)
83   Возвращает false
87 Вызывает CopyOptionalWavChunks(InputSoundDataReader, InputDescription.FormatFlags, SoundFileWriter, NewSoundFileDescription.FormatFlags)
90 Объявляет — SoundFileCount ProcessBufferSamples = static_cast<SoundFileCount>(1024) * NewSoundFileDescription.NumChannels;
91 Объявляет — TArray<float> ProcessBuffer;
92 Вызывает ProcessBuffer.Init(0.0f, ProcessBufferSamples)
95 Объявляет — float MaxValue = 0.0f;
96 Объявляет — SoundFileCount InputSamplesRead = 0;
97 Объявляет — bool bPerformPeakNormalization = ConvertFormat.bPerformPeakNormalization;
98 Если (bPerformPeakNormalization)
100   Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
101   Вызывает check(Error == ESoundFileError::Type::NONE)
103   Цикл с условием — while (InputSamplesRead)
105     Цикл — for (SoundFileCount Sample = 0; Sample < InputSamplesRead; ++Sample)
107       Если (ProcessBuffer[Sample] > FMath::Abs(MaxValue))
109         Записывает в MaxValue значение ProcessBuffer[Sample]
113     Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
114     Вызывает check(Error == ESoundFileError::Type::NONE)
118   Если (MaxValue == 0.0)
120     Записывает в bPerformPeakNormalization значение false
124   Объявляет — SoundFileCount OutOffset;
125   Вызывает InputSoundDataReader->SeekFrames(0, ESoundFileSeekMode::FROM_START, OutOffset)
128 Объявляет — bool SamplesProcessed = true;
131 Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
132 Вызывает check(Error == ESoundFileError::Type::NONE)
135 Если (bPerformPeakNormalization)
137   Цикл — for (int32 Sample = 0; Sample < InputSamplesRead; ++Sample)
139     Записывает в ProcessBuffer[Sample] значение FMath::Clamp(ProcessBuffer[Sample] / MaxValue, -1.0f, 1.0f)
142 Иначе
144   Цикл — for (int32 Sample = 0; Sample < InputSamplesRead; ++Sample)
146     Записывает в ProcessBuffer[Sample] значение FMath::Clamp(ProcessBuffer[Sample], -1.0f, 1.0f)
150 Объявляет — SoundFileCount SamplesWritten = 0;
151 Объявляет — SoundFileCount TotalSamplesRead = InputSamplesRead;
153 Цикл с условием — while (InputSamplesRead == ProcessBuffer.Num())
155   Записывает в Error значение SoundFileWriter->WriteSamples((const float*)ProcessBuffer.GetData(), InputSamplesRead, SamplesWritten)
156   Вызывает check(Error == ESoundFileError::Type::NONE)
157   Вызывает check(SamplesWritten == InputSamplesRead)
160   Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
161   Вызывает check(Error == ESoundFileError::Type::NONE)
164   Если (bPerformPeakNormalization)
166     Цикл — for (int32 Sample = 0; Sample < InputSamplesRead; ++Sample)
168       Записывает в ProcessBuffer[Sample] значение FMath::Clamp(ProcessBuffer[Sample] / MaxValue, -1.0f, 1.0f)
171   Иначе
173     Цикл — for (int32 Sample = 0; Sample < InputSamplesRead; ++Sample)
175       Записывает в ProcessBuffer[Sample] значение FMath::Clamp(ProcessBuffer[Sample], -1.0f, 1.0f)
179   Обновляет TotalSamplesRead операцией += с InputSamplesRead
181   Если (TotalSamplesRead > static_cast<SoundFileCount>(INT32_MAX))
183     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while converting audio to wav, file too large... skipping")
185     Возвращает false
190 Записывает в Error значение SoundFileWriter->WriteSamples((const float*)ProcessBuffer.GetData(), InputSamplesRead, SamplesWritten)
191 Вызывает check(Error == ESoundFileError::Type::NONE)
194 Вызывает InputSoundDataReader->Release()
195 Вызывает SoundFileWriter->Release()
198 Объявляет — TArray<uint8>* Data = nullptr;
199 Вызывает SoundFileWriter->GetData(&Data)
201 Вызывает OutWaveData.Init(0, Data->Num())
202 Вызывает FMemory::Memcpy(OutWaveData.GetData(), (const void*)&(*Data)[0], OutWaveData.Num())
204 Возвращает true
```

<a id="sym-1181443"></a>

## Audio::SoundFileUtils::CopyOptionalWavChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 207 · function

```
void Audio::SoundFileUtils::CopyOptionalWavChunks(TSharedPtr<ISoundFileReader> & InSoundDataReader,const int32 InInputFormat,TSharedPtr<ISoundFileWriter> & InSoundFileWriter,const int32 InOutputFormat,const TSet<uint32> & ChunkIdsToSkip)
```

AST · строки 207–229

```
210 Если ((InInputFormat & ESoundFileFormat::WAV) && (InOutputFormat & ESoundFileFormat::WAV))
213   Объявляет — FSoundFileChunkArray OptionalChunks;
214   Объявляет — ESoundFileError::Type Error = InSoundDataReader->GetOptionalChunks(OptionalChunks, ChunkIdsToSkip);
215   Если (Error != ESoundFileError::Type::NONE)
217     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while reading optional chunk data...skipping")
219   Иначе
222     Записывает в Error значение InSoundFileWriter->WriteOptionalChunks(OptionalChunks)
223     Если (Error != ESoundFileError::Type::NONE)
225       Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while writing optional chunk data...skipping")
```

<a id="sym-1181444"></a>

## Audio::SoundFileUtils::WriteUInt32ToByteArray

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 231 · function

```
void Audio::SoundFileUtils::WriteUInt32ToByteArray(TArray<uint8> & InOutByteArray,int32 & InOutIndex,const uint32 InValue)
```

AST · строки 231–239

```
233 Вызывает check(InOutByteArray.Num() >= InOutIndex + 4)
235 Записывает в InOutByteArray[InOutIndex++] значение (uint8)(InValue >> 0)
236 Записывает в InOutByteArray[InOutIndex++] значение (uint8)(InValue >> 8)
237 Записывает в InOutByteArray[InOutIndex++] значение (uint8)(InValue >> 16)
238 Записывает в InOutByteArray[InOutIndex++] значение (uint8)(InValue >> 24)
```

<a id="sym-1181445"></a>

## Audio::SoundFileUtils::CreateCueAndSampleChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIO.cpp, строка 241 · function

```
bool Audio::SoundFileUtils::CreateCueAndSampleChunks(const TArray<uint8> & InAudioData,TArray<uint8> & OutWaveData,const TArray<FWaveCue> & InWaveCues,const TArray<FWaveSampleLoop> & InSampleLoops)
```

AST · строки 241–581

```
243 Объявляет — const FSoundFileConvertFormat ConvertFormat = FSoundFileConvertFormat::CreateDefault();
245 Объявляет — FSoundFileIOManager SoundIOManager;
246 Объявляет — TSharedPtr<ISoundFileReader> InputSoundDataReader = SoundIOManager.CreateSoundDataReader();
247 Вызывает check(InputSoundDataReader)
249 Объявляет — ESoundFileError::Type Error = InputSoundDataReader->Init(&InAudioData);
250 Если (Error != ESoundFileError::Type::NONE)
252   Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while initializing InputSoundDataReader... returning false")
254   Возвращает false
257 Объявляет — TArray<ESoundFileChannelMap::Type> ChannelMap;
259 Объявляет — FSoundFileDescription InputDescription;
260 Вызывает InputSoundDataReader->GetDescription(InputDescription, ChannelMap)
262 Объявляет — FSoundFileDescription NewSoundFileDescription;
263 Записывает в NewSoundFileDescription.NumChannels значение InputDescription.NumChannels
264 Записывает в NewSoundFileDescription.NumFrames значение InputDescription.NumFrames
265 Записывает в NewSoundFileDescription.FormatFlags значение ConvertFormat.Format
266 Записывает в NewSoundFileDescription.SampleRate значение InputDescription.SampleRate
267 Записывает в NewSoundFileDescription.NumSections значение InputDescription.NumSections
268 Записывает в NewSoundFileDescription.bIsSeekable значение InputDescription.bIsSeekable
270 Объявляет — TSharedPtr<ISoundFileWriter> SoundFileWriter = SoundIOManager.CreateSoundFileWriter();
271 Вызывает check(SoundFileWriter)
273 Записывает в Error значение SoundFileWriter->Init(NewSoundFileDescription, ChannelMap, ConvertFormat.EncodingQuality)
274 Если (Error != ESoundFileError::Type::NONE)
276   Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while initializing SoundFileWriter... returning false")
278   Возвращает false
282 Объявляет — TSet<uint32> ChunkIdsToSkip;
283 Вызывает ChunkIdsToSkip.Reserve(3)
285 Если (!InWaveCues.IsEmpty())
287   Вызывает ChunkIdsToSkip.Add(FWaveModInfo::GetChunkId("cue "))
288   Вызывает ChunkIdsToSkip.Add(FWaveModInfo::GetChunkId("LIST"))
289   Вызывает ChunkIdsToSkip.Add(FWaveModInfo::GetChunkId("labl"))
292 Если (!InSampleLoops.IsEmpty())
294   Вызывает ChunkIdsToSkip.Add(FWaveModInfo::GetChunkId("smpl"))
298 Вызывает CopyOptionalWavChunks(InputSoundDataReader, InputDescription.FormatFlags, SoundFileWriter, NewSoundFileDescription.FormatFlags, ChunkIdsToSkip)
300 Если (!InWaveCues.IsEmpty())
302   Объявляет — FSoundFileCues Cues;
305   Записывает в Cues.CueCount значение InWaveCues.Num() <= 100 ? InWaveCues.Num() : 100
307   Цикл — for (uint32 Index = 0; Index < Cues.CueCount; ++Index)
309     Объявляет — const FWaveCue& WaveCue = InWaveCues[Index];
311     Объявляет — FSoundFileCuePoint CuePoint;
313     Записывает в CuePoint.CueId значение WaveCue.CuePointID
314     Записывает в CuePoint.ChunkId значение FWaveModInfo::GetChunkId("data")
315     Записывает в CuePoint.Position значение WaveCue.Position
316     Записывает в CuePoint.ChunkStart значение 0
317     Записывает в CuePoint.BlockStart значение 0
318     Записывает в CuePoint.SampleOffset значение WaveCue.Position
321     Вызывает FCStringAnsi::Strncpy(CuePoint.Name, TCHAR_TO_ANSI(*WaveCue.Label), sizeof(CuePoint.Name) - 1)
323     Записывает в Cues.CuePoints[Index] значение CuePoint
326   Записывает в Error значение SoundFileWriter->WriteCueCommandData(Cues)
327   Если (Error != ESoundFileError::Type::NONE)
329     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while writing cue data... returning false")
331     Возвращает false
334   Объявляет — TArray<uint8> ListChunkData;
335   Объявляет — int32 ChunkDataByteIndex = 0;
336   Объявляет — int32 ListChunkSize = sizeof(FRiffListChunk);
338   Объявляет — TMap<uint32, FRiffLabelChunk> LabelChunks;
340   Перебор — for (const FWaveCue& WaveCue : InWaveCues)
343     Объявляет — const uint32 LabelSize = WaveCue.Label.GetCharArray().Num() > 0 ? WaveCue.Label.GetCharArray().Num() : 2;
345     Объявляет — FRiffLabelChunk LabelChunk;
346     Записывает в LabelChunk.ChunkID значение FWaveModInfo::GetChunkId("labl")
347     Записывает в LabelChunk.ChunkDataSize значение sizeof(FRiffLabelChunk::CuePointID) + LabelSize
348     Записывает в LabelChunk.CuePointID значение WaveCue.CuePointID
350     Вызывает LabelChunks.Emplace(WaveCue.CuePointID, LabelChunk)
352     Обновляет ListChunkSize операцией += с LabelChunk.ChunkDataSize + sizeof(FRiffLabelChunk::ChunkID) + sizeof(FRiffLabelChunk::ChunkDataSize)
356     Если (LabelSize % 2 != 0)
358       Операция — ListChunkSize++
362   Вызывает ListChunkData.AddZeroed(ListChunkSize)
367   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'L'
368   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'I'
369   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'S'
370   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'T'
375   Вызывает WriteUInt32ToByteArray(ListChunkData, ChunkDataByteIndex, ListChunkSize - sizeof(FRiffCueChunk::ChunkID) - sizeof(FRiffCueChunk::ChunkDataSize))
381   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'a'
382   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'd'
383   Записывает в ListChunkData[ChunkDataByteIndex++] значение 't'
384   Записывает в ListChunkData[ChunkDataByteIndex++] значение 'l'
386   Перебор — for (const FWaveCue& WaveCue : InWaveCues)
388     Объявляет — FRiffLabelChunk& LabelChunk = LabelChunks[WaveCue.CuePointID];
390     Вызывает WriteUInt32ToByteArray(ListChunkData, ChunkDataByteIndex, LabelChunk.ChunkID)
391     Вызывает WriteUInt32ToByteArray(ListChunkData, ChunkDataByteIndex, LabelChunk.ChunkDataSize)
392     Вызывает WriteUInt32ToByteArray(ListChunkData, ChunkDataByteIndex, LabelChunk.CuePointID)
394     Объявляет — TArray<TCHAR> Label = WaveCue.Label.GetCharArray();
398     Если (Label.IsEmpty())
400       Вызывает Label.Append({'\0', '\0'})
403     Цикл — for (int32 Index = 0; Index < Label.Num(); Index++)
405       Записывает в ListChunkData[ChunkDataByteIndex++] значение static_cast<uint8>(Label[Index])
410     Если (Label.Num() % 2 != 0)
412       Записывает в ListChunkData[ChunkDataByteIndex++] значение '\0'
416   Записывает в Error значение SoundFileWriter->WriteByteArrayChunk(ListChunkData)
417   Если (Error != ESoundFileError::Type::NONE)
419     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while writing list chunk data... returning false")
421     Возвращает false
425 Если (!InSampleLoops.IsEmpty())
427   Объявляет — TArray<uint8> SampleChunkData;
428   Объявляет — int32 ChunkDataByteIndex = 0;
429   Объявляет — int32 SizeOfSampleChunk = sizeof(FRiffSampleChunk) + sizeof(FRiffSampleLoopChunk) * InSampleLoops.Num();
430   Вызывает SampleChunkData.AddZeroed(SizeOfSampleChunk)
435   Записывает в SampleChunkData[ChunkDataByteIndex++] значение 's'
436   Записывает в SampleChunkData[ChunkDataByteIndex++] значение 'm'
437   Записывает в SampleChunkData[ChunkDataByteIndex++] значение 'p'
438   Записывает в SampleChunkData[ChunkDataByteIndex++] значение 'l'
443   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SizeOfSampleChunk - sizeof(FRiffSampleChunk::ChunkID) - sizeof(FRiffSampleChunk::ChunkDataSize))
449   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
454   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
459   Если (NewSoundFileDescription.SampleRate <= 0)
461     Вызывает UE_LOGF(LogAudioMixer, Error, "Invalid sample rate (%d) in audio data; cannot write smpl chunk", NewSoundFileDescription.SampleRate)
462     Возвращает false
464   Объявляет — const int32 SamplePeriod = 1000000000 / NewSoundFileDescription.SampleRate;
465   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SamplePeriod)
470   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
475   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
480   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
485   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
490   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, InSampleLoops.Num())
495   Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, 0)
500   Перебор — for (const FWaveSampleLoop& SampleLoop : InSampleLoops)
502     Объявляет — FRiffSampleLoopChunk SampleLoopChunk;
503     Записывает в SampleLoopChunk.LoopID значение SampleLoop.LoopID
504     Записывает в SampleLoopChunk.LoopType значение 0
505     Записывает в SampleLoopChunk.StartFrame значение SampleLoop.StartFrame
506     Записывает в SampleLoopChunk.EndFrame значение SampleLoop.EndFrame
507     Записывает в SampleLoopChunk.Fraction значение 0
508     Записывает в SampleLoopChunk.NumPlayTimes значение 0
510     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.LoopID)
511     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.LoopType)
512     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.StartFrame)
513     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.EndFrame)
514     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.Fraction)
515     Вызывает WriteUInt32ToByteArray(SampleChunkData, ChunkDataByteIndex, SampleLoopChunk.NumPlayTimes)
518   Записывает в Error значение SoundFileWriter->WriteByteArrayChunk(SampleChunkData)
519   Если (Error != ESoundFileError::Type::NONE)
521     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while writing sample chunk data... returning false")
523     Возвращает false
528 Объявляет — SoundFileCount InputSamplesRead = 0;
529 Объявляет — SoundFileCount ProcessBufferSamples = static_cast<SoundFileCount>(1024) * NewSoundFileDescription.NumChannels;
530 Объявляет — TArray<float> ProcessBuffer;
531 Вызывает ProcessBuffer.Init(0.0f, ProcessBufferSamples)
534 Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
535 Если (Error != ESoundFileError::Type::NONE)
537   Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while ReadingSamples... returning false")
539   Возвращает false
542 Объявляет — SoundFileCount SamplesWritten = 0;
544 Цикл с условием — while (InputSamplesRead == ProcessBuffer.Num())
546   Записывает в Error значение SoundFileWriter->WriteSamples((const float*)ProcessBuffer.GetData(), InputSamplesRead, SamplesWritten)
547   Вызывает check(Error == ESoundFileError::Type::NONE)
548   Вызывает check(SamplesWritten == InputSamplesRead)
551   Записывает в Error значение InputSoundDataReader->ReadSamples(ProcessBuffer.GetData(), ProcessBufferSamples, InputSamplesRead)
552   Если (Error != ESoundFileError::Type::NONE)
554     Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while ReadingSamples... returning false")
556     Возвращает false
559   Цикл — for (int32 Sample = 0; Sample < InputSamplesRead; ++Sample)
561     Записывает в ProcessBuffer[Sample] значение FMath::Clamp(ProcessBuffer[Sample], -1.0f, 1.0f)
566 Записывает в Error значение SoundFileWriter->WriteSamples((const float*)ProcessBuffer.GetData(), InputSamplesRead, SamplesWritten)
567 Вызывает check(Error == ESoundFileError::Type::NONE)
570 Вызывает InputSoundDataReader->Release()
571 Вызывает SoundFileWriter->Release()
574 Объявляет — TArray<uint8>* Data = nullptr;
575 Вызывает SoundFileWriter->GetData(&Data)
577 Вызывает OutWaveData.Init(0, Data->Num())
578 Вызывает FMemory::Memcpy(OutWaveData.GetData(), (const void*)&(*Data)[0], OutWaveData.Num())
580 Возвращает true
```

<a id="sym-1181446"></a>

## Audio::ESoundFileError::ToString

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOEnums.h, строка 33 · function

```
const TCHAR * Audio::ESoundFileError::ToString(ESoundFileError::Type SoundFileError)
```

AST · строки 33–55

```
35 Выбор ветви — switch (SoundFileError)
37   Ветка Type::NONE
37     Возвращает TEXT("NONE")
38   Ветка Type::INVALID_SOUND_FILE
38     Возвращает TEXT("INVALID_SOUND_FILE")
39   Ветка Type::INVALID_SOUND_FILE_HANDLE
39     Возвращает TEXT("INVALID_SOUND_FILE_HANDLE")
40   Ветка Type::BAD_ENCODING_QUALITY
40     Возвращает TEXT("BAD_ENCODING_QUALITY")
41   Ветка Type::FAILED_TO_LOAD_BYTE_DATA
41     Возвращает TEXT("FAILED_TO_LOAD_BYTE_DATA")
42   Ветка Type::ALREADY_OPENED
42     Возвращает TEXT("ALREADY_OPENED")
43   Ветка Type::ALREADY_HAS_DATA
43     Возвращает TEXT("ALREADY_HAS_DATA")
44   Ветка Type::INVALID_DATA
44     Возвращает TEXT("INVALID_DATA")
45   Ветка Type::FILE_DOESNT_EXIST
45     Возвращает TEXT("FILE_DOESNT_EXIST")
46   Ветка Type::INVALID_INPUT_FORMAT
46     Возвращает TEXT("INVALID_INPUT_FORMAT")
47   Ветка Type::INVALID_CHANNEL_MAP
47     Возвращает TEXT("INVALID_CHANNEL_MAP")
48   Ветка Type::FAILED_TO_OPEN
48     Возвращает TEXT("FAILED_TO_OPEN")
49   Ветка Type::FAILED_TO_SEEK
49     Возвращает TEXT("FAILED_TO_SEEK")
50   Ветка Type::ALREADY_INITIALIZED
50     Возвращает TEXT("ALREADY_INITIALIZED")
51   Ветка Type::LOADING
51     Возвращает TEXT("LOADING")
52   Ветка Type::INVALID_STATE
52     Возвращает TEXT("INVALID_STATE")
53   Ветка default
53   Ветка Type::UNKNOWN
53     Возвращает TEXT("UNKNOWN")
```

<a id="sym-1181447"></a>

## Audio::ESoundFileFormat::ToStringMajor

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOEnums.h, строка 121 · function

```
const TCHAR * Audio::ESoundFileFormat::ToStringMajor(int32 FormatFlags)
```

AST · строки 121–131

```
123 Выбор ветви — switch (FormatFlags & ESoundFileFormat::MAJOR_FORMAT_MASK)
125   Ветка ESoundFileFormat::WAV
125     Возвращает TEXT("WAV")
126   Ветка ESoundFileFormat::AIFF
126     Возвращает TEXT("AIFF")
127   Ветка ESoundFileFormat::FLAC
127     Возвращает TEXT("FLAC")
128   Ветка ESoundFileFormat::OGG
128     Возвращает TEXT("OGG")
129   Ветка default
129     Возвращает TEXT("INVALID")
```

<a id="sym-1181448"></a>

## Audio::ESoundFileFormat::ToStringMinor

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOEnums.h, строка 133 · function

```
const TCHAR * Audio::ESoundFileFormat::ToStringMinor(int32 FormatFlags)
```

AST · строки 133–159

```
135 Выбор ветви — switch (FormatFlags & ESoundFileFormat::MINOR_FORMAT_MASK)
137   Ветка ESoundFileFormat::PCM_SIGNED_8
137     Возвращает TEXT("PCM_SIGNED_8")
138   Ветка ESoundFileFormat::PCM_SIGNED_16
138     Возвращает TEXT("PCM_SIGNED_16")
139   Ветка ESoundFileFormat::PCM_SIGNED_24
139     Возвращает TEXT("PCM_SIGNED_24")
140   Ветка ESoundFileFormat::PCM_SIGNED_32
140     Возвращает TEXT("PCM_SIGNED_32")
141   Ветка ESoundFileFormat::PCM_UNSIGNED_8
141     Возвращает TEXT("PCM_UNSIGNED_8")
142   Ветка ESoundFileFormat::PCM_FLOAT
142     Возвращает TEXT("PCM_FLOAT")
143   Ветка ESoundFileFormat::PCM_DOUBLE
143     Возвращает TEXT("PCM_DOUBLE")
144   Ветка ESoundFileFormat::MU_LAW
144     Возвращает TEXT("MU_LAW")
145   Ветка ESoundFileFormat::A_LAW
145     Возвращает TEXT("A_LAW")
146   Ветка ESoundFileFormat::IMA_ADPCM
146     Возвращает TEXT("IMA_ADPCM")
147   Ветка ESoundFileFormat::MS_ADPCM
147     Возвращает TEXT("MS_ADPCM")
148   Ветка ESoundFileFormat::GSM_610
148     Возвращает TEXT("GSM_610")
149   Ветка ESoundFileFormat::G721_32
149     Возвращает TEXT("G721_32")
150   Ветка ESoundFileFormat::G723_24
150     Возвращает TEXT("G723_24")
151   Ветка ESoundFileFormat::G723_40
151     Возвращает TEXT("G723_40")
152   Ветка ESoundFileFormat::DWVW_12
152     Возвращает TEXT("DWVW_12")
153   Ветка ESoundFileFormat::DMVW_16
153     Возвращает TEXT("DMVW_16")
154   Ветка ESoundFileFormat::DMVW_24
154     Возвращает TEXT("DMVW_24")
155   Ветка ESoundFileFormat::DMVW_N
155     Возвращает TEXT("DMVW_N")
156   Ветка ESoundFileFormat::VORBIS
156     Возвращает TEXT("VORBIS")
157   Ветка default
157     Возвращает TEXT("INVALID")
```

<a id="sym-1181449"></a>

## Audio::ESoundFileChannelMap::ToString

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOEnums.h, строка 197 · function

```
const TCHAR * Audio::ESoundFileChannelMap::ToString(ESoundFileChannelMap::Type ChannelMap)
```

AST · строки 197–226

```
199 Выбор ветви — switch (ChannelMap)
201   Ветка Type::INVALID
201     Возвращает TEXT("INVALID")
202   Ветка Type::MONO
202     Возвращает TEXT("MONO")
203   Ветка Type::LEFT
203     Возвращает TEXT("LEFT")
204   Ветка Type::RIGHT
204     Возвращает TEXT("RIGHT")
205   Ветка Type::CENTER
205     Возвращает TEXT("CENTER")
206   Ветка Type::FRONT_LEFT
206     Возвращает TEXT("FRONT_LEFT")
207   Ветка Type::FRONT_RIGHT
207     Возвращает TEXT("FRONT_RIGHT")
208   Ветка Type::FRONT_CENTER
208     Возвращает TEXT("FRONT_CENTER")
209   Ветка Type::BACK_CENTER
209     Возвращает TEXT("BACK_CENTER")
210   Ветка Type::BACK_LEFT
210     Возвращает TEXT("BACK_LEFT")
211   Ветка Type::BACK_RIGHT
211     Возвращает TEXT("BACK_RIGHT")
212   Ветка Type::LFE
212     Возвращает TEXT("LFE")
213   Ветка Type::LEFT_CENTER
213     Возвращает TEXT("LEFT_CENTER")
214   Ветка Type::RIGHT_CENTER
214     Возвращает TEXT("RIGHT_CENTER")
215   Ветка Type::SIDE_LEFT
215     Возвращает TEXT("SIDE_LEFT")
216   Ветка Type::SIDE_RIGHT
216     Возвращает TEXT("SIDE_RIGHT")
217   Ветка Type::TOP_CENTER
217     Возвращает TEXT("TOP_CENTER")
218   Ветка Type::TOP_FRONT_LEFT
218     Возвращает TEXT("TOP_FRONT_LEFT")
219   Ветка Type::TOP_FRONT_RIGHT
219     Возвращает TEXT("TOP_FRONT_RIGHT")
220   Ветка Type::TOP_FRONT_CENTER
220     Возвращает TEXT("TOP_FRONT_CENTER")
221   Ветка Type::TOP_BACK_LEFT
221     Возвращает TEXT("TOP_BACK_LEFT")
222   Ветка Type::TOP_BACK_RIGHT
222     Возвращает TEXT("TOP_BACK_RIGHT")
223   Ветка Type::TOP_BACK_CENTER
223     Возвращает TEXT("TOP_BACK_CENTER")
224   Ветка default
224     Возвращает TEXT("UNKNOWN")
```

<a id="sym-1181450"></a>

## Audio::FSoundFileIOManager::FSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 11 · function

```
Audio::FSoundFileIOManager::FSoundFileIOManager()
```

AST · строки 11–14

```
13 Записывает в Impl значение TUniquePtr<FSoundFileIOManagerImpl>(new FSoundFileIOManagerImpl())
```

<a id="sym-1181451"></a>

## Audio::FSoundFileIOManager::~FSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 16 · function

```
Audio::FSoundFileIOManager::~FSoundFileIOManager()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1181452"></a>

## Audio::FSoundFileIOManager::CreateSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 21 · function

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManager::CreateSoundFileReader()
```

AST · строки 21–29

```
23 Если (Impl.IsValid())
25   Возвращает Impl->CreateSoundFileReader()
28 Возвращает nullptr
```

<a id="sym-1181453"></a>

## Audio::FSoundFileIOManager::CreateSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 31 · function

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManager::CreateSoundDataReader()
```

AST · строки 31–39

```
33 Если (Impl.IsValid())
35   Возвращает Impl->CreateSoundDataReader()
38 Возвращает nullptr
```

<a id="sym-1181454"></a>

## Audio::FSoundFileIOManager::CreateSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 41 · function

```
TSharedPtr<ISoundFileWriter> Audio::FSoundFileIOManager::CreateSoundFileWriter()
```

AST · строки 41–49

```
43 Если (Impl.IsValid())
45   Возвращает Impl->CreateSoundFileWriter()
48 Возвращает nullptr
```

<a id="sym-1181455"></a>

## Audio::FSoundFileIOManager::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 51 · function

```
bool Audio::FSoundFileIOManager::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

AST · строки 51–59

```
53 Если (Impl.IsValid())
55   Возвращает Impl->GetSoundFileDescription(FilePath, OutputDescription, OutChannelMap)
58 Возвращает false
```

<a id="sym-1181456"></a>

## Audio::FSoundFileIOManager::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 61 · function

```
bool Audio::FSoundFileIOManager::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription)
```

AST · строки 61–69

```
63 Если (Impl.IsValid())
65   Возвращает Impl->GetSoundFileDescription(FilePath, OutputDescription)
68 Возвращает false
```

<a id="sym-1181457"></a>

## Audio::FSoundFileIOManager::GetFileExtensionForFormatFlags

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 71 · function

```
bool Audio::FSoundFileIOManager::GetFileExtensionForFormatFlags(int32 FormatFlags,FString & OutExtension)
```

AST · строки 71–79

```
73 Если (Impl.IsValid())
75   Возвращает Impl->GetFileExtensionForFormatFlags(FormatFlags, OutExtension)
78 Возвращает false
```

<a id="sym-1181458"></a>

## Audio::FSoundFileIOManager::GetSoundFileInfoFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 81 · function

```
ESoundFileError::Type Audio::FSoundFileIOManager::GetSoundFileInfoFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap)
```

AST · строки 81–89

```
83 Если (Impl.IsValid())
85   Возвращает Impl->GetSoundFileInfoFromPath(FilePath, Description, ChannelMap)
88 Возвращает ESoundFileError::Type::UNKNOWN
```

<a id="sym-1181459"></a>

## Audio::FSoundFileIOManager::LoadSoundFileFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.cpp, строка 91 · function

```
ESoundFileError::Type Audio::FSoundFileIOManager::LoadSoundFileFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap,TArray<uint8> & BulkData)
```

AST · строки 91–99

```
93 Если (Impl.IsValid())
95   Возвращает Impl->LoadSoundFileFromPath(FilePath, Description, ChannelMap, BulkData)
98 Возвращает ESoundFileError::Type::UNKNOWN
```

<a id="sym-1181460"></a>

## Audio::FSoundFileIOManager::FSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 15 · prototype

```
Audio::FSoundFileIOManager::FSoundFileIOManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181450)

<a id="sym-1181461"></a>

## Audio::FSoundFileIOManager::~FSoundFileIOManager

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 16 · prototype

```
Audio::FSoundFileIOManager::~FSoundFileIOManager()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181451)

<a id="sym-1181462"></a>

## Audio::FSoundFileIOManager::CreateSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 18 · prototype

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManager::CreateSoundFileReader()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181452)

<a id="sym-1181463"></a>

## Audio::FSoundFileIOManager::CreateSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 19 · prototype

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManager::CreateSoundDataReader()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181453)

<a id="sym-1181464"></a>

## Audio::FSoundFileIOManager::CreateSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 20 · prototype

```
TSharedPtr<ISoundFileWriter> Audio::FSoundFileIOManager::CreateSoundFileWriter()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181454)

<a id="sym-1181465"></a>

## Audio::FSoundFileIOManager::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 22 · prototype

```
bool Audio::FSoundFileIOManager::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181455)

<a id="sym-1181466"></a>

## Audio::FSoundFileIOManager::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 23 · prototype

```
bool Audio::FSoundFileIOManager::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181456)

<a id="sym-1181467"></a>

## Audio::FSoundFileIOManager::GetFileExtensionForFormatFlags

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 24 · prototype

```
bool Audio::FSoundFileIOManager::GetFileExtensionForFormatFlags(int32 FormatFlags,FString & OutExtension)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181457)

<a id="sym-1181468"></a>

## Audio::FSoundFileIOManager::GetSoundFileInfoFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 25 · prototype

```
ESoundFileError::Type Audio::FSoundFileIOManager::GetSoundFileInfoFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181458)

<a id="sym-1181469"></a>

## Audio::FSoundFileIOManager::LoadSoundFileFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 26 · prototype

```
ESoundFileError::Type Audio::FSoundFileIOManager::LoadSoundFileFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap,TArray<uint8> & BulkData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181459)

<a id="sym-1181470"></a>

## Audio::SoundFileIOManagerInit

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 32 · prototype

```
bool Audio::SoundFileIOManagerInit()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181550)

<a id="sym-1181471"></a>

## Audio::SoundFileIOManagerShutdown

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManager.h, строка 33 · prototype

```
bool Audio::SoundFileIOManagerShutdown()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181551)

<a id="sym-1181472"></a>

## Audio::GetSoundFileDllHandle

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 100 · function

```
void * Audio::GetSoundFileDllHandle()
```

AST · строки 100–130

```
102 Объявляет — void* DllHandle = nullptr;
103 Ветка препроцессора — #if WITH_SNDFILE_IO
104   Ветка препроцессора — #if PLATFORM_WINDOWS
105     Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
106       Объявляет — const FString PlatformPath = "Win64/arm64/";
107       Ветка препроцессора — #else
108         Объявляет — const FString PlatformPath = "Win64/";
110     Объявляет — const FString DllName = "libsndfile-1.dll";
111     Ветка препроцессора — #elif PLATFORM_MAC //PLATFORM_WINDOWS
112       Объявляет — const FString PlatformPath = "Mac/";
113       Объявляет — const FString DllName = "libsndfile.1.dylib";
114       Ветка препроцессора — #elif PLATFORM_LINUX //PLATFORM_MAC
115         Объявляет — const FString PlatformPath = "Linux/";
116         Объявляет — const FString DllName = ("libsndfile.so.1");
117         Ветка препроцессора — #else //PLATFORM_LINUX
118           Операция — #pragma message ("Platform not supported");
119           Объявляет — const FString PlatformPath;
120           Объявляет — const FString DllName;
123   Объявляет — const FString Path = FPaths::EngineDir() / FString("Binaries/ThirdParty/libsndfile/") / PlatformPath;
124   Вызывает FPlatformProcess::PushDllDirectory(*Path)
125   Записывает в DllHandle значение FPlatformProcess::GetDllHandle(*(Path + DllName))
126   Вызывает FPlatformProcess::PopDllDirectory(*Path)
129 Возвращает DllHandle
```

<a id="sym-1181473"></a>

## Audio::LoadSoundFileLib

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 132 · function

```
bool Audio::LoadSoundFileLib()
```

AST · строки 132–193

```
134 Записывает в SoundFileDllHandle значение GetSoundFileDllHandle()
135 Если (!SoundFileDllHandle)
137   Вызывает UE_LOGF(LogAudioMixer, Display, "Failed to load Sound File dll")
138   Возвращает false
141 Объявляет — bool bSuccess = true;
143 Объявляет — void* LambdaDLLHandle = SoundFileDllHandle;
146 Объявляет — auto GetSoundFileDllExport = [&LambdaDLLHandle](const TCHAR* FuncName, bool& bInSuccess) -> void* { if (bInSuccess) { void* FuncPtr = FPlatformProcess::GetDllExport(LambdaDLLHandle, FuncName); if (FuncPtr == nullptr) { bInSuccess = false; UE_LOGF(LogAudioMixer, Warning, "Failed to locate the expected DLL import function '%ls' in the SoundFile DLL.", FuncName); FPlatformProcess::FreeDllHandle(LambdaDLLHandle); LambdaDLLHandle = nullptr; } return FuncPtr; } else { return nullptr; } };
166 Записывает в SoundFileOpen значение (SoundFileOpenFuncPtr)GetSoundFileDllExport(TEXT("sf_open"), bSuccess)
167 Записывает в SoundFileOpenVirtual значение (SoundFileOpenVirtualFuncPtr)GetSoundFileDllExport(TEXT("sf_open_virtual"), bSuccess)
168 Записывает в SoundFileClose значение (SoundFileCloseFuncPtr)GetSoundFileDllExport(TEXT("sf_close"), bSuccess)
169 Записывает в SoundFileError значение (SoundFileErrorFuncPtr)GetSoundFileDllExport(TEXT("sf_error"), bSuccess)
170 Записывает в SoundFileStrError значение (SoundFileStrErrorFuncPtr)GetSoundFileDllExport(TEXT("sf_strerror"), bSuccess)
171 Записывает в SoundFileErrorNumber значение (SoundFileErrorNumberFuncPtr)GetSoundFileDllExport(TEXT("sf_error_number"), bSuccess)
172 Записывает в SoundFileCommand значение (SoundFileCommandFuncPtr)GetSoundFileDllExport(TEXT("sf_command"), bSuccess)
173 Записывает в SoundFileFormatCheck значение (SoundFileFormatCheckFuncPtr)GetSoundFileDllExport(TEXT("sf_format_check"), bSuccess)
174 Записывает в SoundFileSeek значение (SoundFileSeekFuncPtr)GetSoundFileDllExport(TEXT("sf_seek"), bSuccess)
175 Записывает в SoundFileGetVersion значение (SoundFileGetVersionFuncPtr)GetSoundFileDllExport(TEXT("sf_version_string"), bSuccess)
176 Записывает в SoundFileReadFramesFloat значение (SoundFileReadFramesFloatFuncPtr)GetSoundFileDllExport(TEXT("sf_readf_float"), bSuccess)
177 Записывает в SoundFileReadFramesDouble значение (SoundFileReadFramesDoubleFuncPtr)GetSoundFileDllExport(TEXT("sf_readf_double"), bSuccess)
178 Записывает в SoundFileWriteFramesFloat значение (SoundFileWriteFramesFloatFuncPtr)GetSoundFileDllExport(TEXT("sf_writef_float"), bSuccess)
179 Записывает в SoundFileWriteFramesDouble значение (SoundFileWriteFramesDoubleFuncPtr)GetSoundFileDllExport(TEXT("sf_writef_double"), bSuccess)
180 Записывает в SoundFileReadSamplesFloat значение (SoundFileReadSamplesFloatFuncPtr)GetSoundFileDllExport(TEXT("sf_read_float"), bSuccess)
181 Записывает в SoundFileReadSamplesDouble значение (SoundFileReadSamplesDoubleFuncPtr)GetSoundFileDllExport(TEXT("sf_read_double"), bSuccess)
182 Записывает в SoundFileWriteSamplesFloat значение (SoundFileWriteSamplesFloatFuncPtr)GetSoundFileDllExport(TEXT("sf_write_float"), bSuccess)
183 Записывает в SoundFileWriteSamplesDouble значение (SoundFileWriteSamplesDoubleFuncPtr)GetSoundFileDllExport(TEXT("sf_write_double"), bSuccess)
184 Записывает в SoundFileGetChunkSize значение (SoundFileGetChunkSizeFuncPtr)GetSoundFileDllExport(TEXT("sf_get_chunk_size"), bSuccess)
185 Записывает в SoundFileGetChunkData значение (SoundFileGetChunkDataFuncPtr)GetSoundFileDllExport(TEXT("sf_get_chunk_data"), bSuccess)
186 Записывает в SoundFileGetChunkIterator значение (SoundFileGetChunkIteratorFuncPtr)GetSoundFileDllExport(TEXT("sf_get_chunk_iterator"), bSuccess)
187 Записывает в SoundFileNextChunkIterator значение (SoundFileNextChunkIteratorFuncPtr)GetSoundFileDllExport(TEXT("sf_next_chunk_iterator"), bSuccess)
188 Записывает в SoundFileSetChunk значение (SoundFileSetChunkFuncPtr)GetSoundFileDllExport(TEXT("sf_set_chunk"), bSuccess)
191 Вызывает check(bSuccess)
192 Возвращает bSuccess
```

<a id="sym-1181474"></a>

## Audio::LoadSoundFileLib::__anonffd9d0370102

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 147 · function

```
void * Audio::LoadSoundFileLib::__anonffd9d0370102(const TCHAR* FuncName, bool& bInSuccess)
```

Лямбда AST · строки 147–164

```
146 Захват лямбды — [&LambdaDLLHandle]
148 Если (bInSuccess)
150   Объявляет — void* FuncPtr = FPlatformProcess::GetDllExport(LambdaDLLHandle, FuncName);
151   Если (FuncPtr == nullptr)
153     Записывает в bInSuccess значение false
154     Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to locate the expected DLL import function '%ls' in the SoundFile DLL.", FuncName)
155     Вызывает FPlatformProcess::FreeDllHandle(LambdaDLLHandle)
156     Записывает в LambdaDLLHandle значение nullptr
158   Возвращает FuncPtr
160 Иначе
162   Возвращает nullptr
```

<a id="sym-1181475"></a>

## Audio::ShutdownSoundFileLib

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 195 · function

```
bool Audio::ShutdownSoundFileLib()
```

AST · строки 195–226

```
197 Если (SoundFileDllHandle)
199   Вызывает FPlatformProcess::FreeDllHandle(SoundFileDllHandle)
200   Записывает в SoundFileDllHandle значение nullptr
201   Записывает в SoundFileOpen значение nullptr
202   Записывает в SoundFileOpenVirtual значение nullptr
203   Записывает в SoundFileClose значение nullptr
204   Записывает в SoundFileError значение nullptr
205   Записывает в SoundFileStrError значение nullptr
206   Записывает в SoundFileErrorNumber значение nullptr
207   Записывает в SoundFileCommand значение nullptr
208   Записывает в SoundFileFormatCheck значение nullptr
209   Записывает в SoundFileSeek значение nullptr
210   Записывает в SoundFileGetVersion значение nullptr
211   Записывает в SoundFileReadFramesFloat значение nullptr
212   Записывает в SoundFileReadFramesDouble значение nullptr
213   Записывает в SoundFileWriteFramesFloat значение nullptr
214   Записывает в SoundFileWriteFramesDouble значение nullptr
215   Записывает в SoundFileReadSamplesFloat значение nullptr
216   Записывает в SoundFileReadSamplesDouble значение nullptr
217   Записывает в SoundFileWriteSamplesFloat значение nullptr
218   Записывает в SoundFileWriteSamplesDouble значение nullptr
219   Записывает в SoundFileGetChunkSize значение nullptr
220   Записывает в SoundFileGetChunkData значение nullptr
221   Записывает в SoundFileGetChunkIterator значение nullptr
222   Записывает в SoundFileNextChunkIterator значение nullptr
223   Записывает в SoundFileSetChunk значение nullptr
225 Возвращает true
```

<a id="sym-1181476"></a>

## Audio::ISoundFileParser::~ISoundFileParser

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 234 · function

```
Audio::ISoundFileParser::~ISoundFileParser()
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-1181477"></a>

## Audio::ISoundFileParser::GetLengthBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 236 · prototype

```
ESoundFileError::Type Audio::ISoundFileParser::GetLengthBytes(SoundFileCount & OutLength) const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181478"></a>

## Audio::ISoundFileParser::SeekBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 237 · prototype

```
ESoundFileError::Type Audio::ISoundFileParser::SeekBytes(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181479"></a>

## Audio::ISoundFileParser::ReadBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 238 · prototype

```
ESoundFileError::Type Audio::ISoundFileParser::ReadBytes(void * DataPtr,SoundFileCount NumBytes,SoundFileCount & NumBytesRead)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181480"></a>

## Audio::ISoundFileParser::WriteBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 239 · prototype

```
ESoundFileError::Type Audio::ISoundFileParser::WriteBytes(const void * DataPtr,SoundFileCount NumBytes,SoundFileCount & NumBytesWritten)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181481"></a>

## Audio::ISoundFileParser::GetOffsetBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 240 · prototype

```
ESoundFileError::Type Audio::ISoundFileParser::GetOffsetBytes(SoundFileCount & OutOffset) const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1181482"></a>

## Audio::GetDefaultMappingsForChannelNumber

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 246 · function

```
void Audio::GetDefaultMappingsForChannelNumber(int32 NumChannels,TArray<ESoundFileChannelMap::Type> & ChannelMap)
```

AST · строки 246–315

```
248 Вызывает check(ChannelMap.Num() == NumChannels)
250 Выбор ветви — switch (NumChannels)
252   Ветка 1
253     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::MONO
254     Выходит из ближайшего цикла или switch — break;
256   Ветка 2
257     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
258     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
259     Выходит из ближайшего цикла или switch — break;
261   Ветка 3
262     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
263     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
264     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::LFE
265     Выходит из ближайшего цикла или switch — break;
267   Ветка 4
268     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
269     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
270     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::BACK_LEFT
271     Записывает в ChannelMap[3] значение ESoundFileChannelMap::Type::BACK_RIGHT
272     Выходит из ближайшего цикла или switch — break;
274   Ветка 5
275     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
276     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
277     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::CENTER
278     Записывает в ChannelMap[3] значение ESoundFileChannelMap::Type::SIDE_LEFT
279     Записывает в ChannelMap[4] значение ESoundFileChannelMap::Type::SIDE_RIGHT
280     Выходит из ближайшего цикла или switch — break;
282   Ветка 6
283     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
284     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
285     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::CENTER
286     Записывает в ChannelMap[3] значение ESoundFileChannelMap::Type::LFE
287     Записывает в ChannelMap[4] значение ESoundFileChannelMap::Type::SIDE_LEFT
288     Записывает в ChannelMap[5] значение ESoundFileChannelMap::Type::SIDE_RIGHT
289     Выходит из ближайшего цикла или switch — break;
291   Ветка 7
292     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
293     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
294     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::CENTER
295     Записывает в ChannelMap[3] значение ESoundFileChannelMap::Type::LFE
296     Записывает в ChannelMap[4] значение ESoundFileChannelMap::Type::SIDE_LEFT
297     Записывает в ChannelMap[5] значение ESoundFileChannelMap::Type::SIDE_RIGHT
298     Записывает в ChannelMap[6] значение ESoundFileChannelMap::Type::BACK_CENTER
299     Выходит из ближайшего цикла или switch — break;
301   Ветка 8
302     Записывает в ChannelMap[0] значение ESoundFileChannelMap::Type::LEFT
303     Записывает в ChannelMap[1] значение ESoundFileChannelMap::Type::RIGHT
304     Записывает в ChannelMap[2] значение ESoundFileChannelMap::Type::CENTER
305     Записывает в ChannelMap[3] значение ESoundFileChannelMap::Type::LFE
306     Записывает в ChannelMap[4] значение ESoundFileChannelMap::Type::BACK_LEFT
307     Записывает в ChannelMap[5] значение ESoundFileChannelMap::Type::BACK_RIGHT
308     Записывает в ChannelMap[6] значение ESoundFileChannelMap::Type::SIDE_LEFT
309     Записывает в ChannelMap[7] значение ESoundFileChannelMap::Type::SIDE_RIGHT
310     Выходит из ближайшего цикла или switch — break;
312   Ветка default
313     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1181483"></a>

## Audio::GetSoundDesriptionInternal

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 317 · function

```
ESoundFileError::Type Audio::GetSoundDesriptionInternal(LibSoundFileHandle ** OutFileHandle,const FString & FilePath,FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

AST · строки 317–390

```
319 Записывает в *OutFileHandle значение nullptr
322 Если (!FPaths::FileExists(FilePath))
324   Вызывает UE_LOGF(LogAudioMixer, Error, "Sound file %ls doesn't exist.", *FilePath)
325   Возвращает ESoundFileError::Type::FILE_DOESNT_EXIST
329 Если (SoundFileOpen != nullptr)
331   Записывает в *OutFileHandle значение SoundFileOpen(TCHAR_TO_ANSI(*FilePath), ESoundFileOpenMode::READING, &OutputDescription)
333 Иначе
335   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileOpen.")
336   Записывает в *OutFileHandle значение nullptr
339 Если (!*OutFileHandle)
341   Если (!SoundFileStrError)
343     Возвращает ESoundFileError::Type::INVALID_DATA
346   Объявляет — FString StrError = FString(SoundFileStrError(nullptr));
347   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to open sound file %ls: %ls", *FilePath, *StrError)
348   Возвращает ESoundFileError::Type::FAILED_TO_OPEN
352 Объявляет — int32 NumChannels = OutputDescription.NumChannels;
353 Вызывает OutChannelMap.Init(ESoundFileChannelMap::Type::INVALID, NumChannels)
355 Объявляет — int32 Result = 0;
356 Если (SoundFileCommand)
358   Записывает в Result значение SoundFileCommand(*OutFileHandle, GET_CHANNEL_MAP_INFO, (int32*)OutChannelMap.GetData(), sizeof(int32)*NumChannels)
360 Иначе
362   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile wasn't properly loaded with symbols for SoundFileCommand.")
366 Если (Result == 0)
368   Вызывает GetDefaultMappingsForChannelNumber(NumChannels, OutChannelMap)
370 Иначе
373   Объявляет — bool bIsInvalid = false;
374   Перебор — for (ESoundFileChannelMap::Type ChannelType : OutChannelMap)
376     Если (ChannelType == ESoundFileChannelMap::Type::INVALID)
378       Записывает в bIsInvalid значение true
379       Выходит из ближайшего цикла или switch — break;
383   Если (bIsInvalid)
385     Вызывает GetDefaultMappingsForChannelNumber(NumChannels, OutChannelMap)
389 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181484"></a>

## Audio::GetOptionalChunksInternal

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 392 · function

```
ESoundFileError::Type Audio::GetOptionalChunksInternal(LibSoundFileHandle * FileHandle,FSoundFileChunkArray & OutChunkInfoArray,const TSet<uint32> & ChunkIdsToSkip={})
```

AST · строки 392–451

```
395 Если (SoundFileGetChunkIterator != nullptr && SoundFileGetChunkSize != nullptr && SoundFileGetChunkData != nullptr && SoundFileNextChunkIterator != nullptr)
398   Объявляет — const TArray<uint32>& OptionalChunkIds = FWaveModInfo::GetOptionalWaveChunkIds();
400   Перебор — for (const uint32 Id : OptionalChunkIds)
402     Если (ChunkIdsToSkip.Contains(Id))
404       Переходит к следующей итерации — continue;
406     Объявляет — FSoundFileChunkInfo ChunkLookup;
408     Записывает в *reinterpret_cast<uint32*>(ChunkLookup.ChunkId) значение Id
409     Записывает в ChunkLookup.ChunkId[4] значение 0
411     Записывает в ChunkLookup.ChunkIdSize значение 5
416     Объявляет — LibSoundFileChunkIterator* ChunkItr = SoundFileGetChunkIterator(FileHandle, &ChunkLookup);
417     Цикл с условием — while (ChunkItr)
419       Объявляет — FSoundFileChunkInfoWrapper ChunkInfo;
422       Объявляет — int32 Result = SoundFileGetChunkSize(ChunkItr, ChunkInfo.GetPtr());
423       Если (Result == 0 && ChunkInfo.GetPtr()->DataLength > 0)
425         Вызывает ChunkInfo.AllocateChunkData()
428         Записывает в Result значение SoundFileGetChunkData(ChunkItr, ChunkInfo.GetPtr())
430         Если (Result == 0)
432           Вызывает OutChunkInfoArray.Add(MoveTemp(ChunkInfo))
434         Иначе
436           Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile unable to read invalid chunk: %ls", *FString((ANSICHAR*)ChunkLookup.ChunkId))
437           Возвращает ESoundFileError::Type::INVALID_CHUNK
441       Записывает в ChunkItr значение SoundFileNextChunkIterator(ChunkItr)
445 Иначе
447   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile wasn't properly loaded with symbols for accessing wav chunk data.")
450 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181485"></a>

## Audio::WriteOptionalChunksInternal

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 453 · function

```
ESoundFileError::Type Audio::WriteOptionalChunksInternal(LibSoundFileHandle * FileHandle,const FSoundFileChunkArray & ChunkInfoArray)
```

AST · строки 453–482

```
456 Если (SoundFileSetChunk != nullptr && SoundFileCommand != nullptr)
458   Перебор — for (const FSoundFileChunkInfoWrapper& ChunkInfo : ChunkInfoArray)
461     Объявляет — int32 Result = SoundFileSetChunk(FileHandle, ChunkInfo.GetPtr());
462     Если (Result)
464       Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to write chunk data; Result = %d", Result)
465       Возвращает ESoundFileError::Type::INVALID_STATE
467     Иначе
469       Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "Wrote ChunkId: %ls, chunk DataLength: %d", *FString((ANSICHAR*)ChunkInfo.GetPtr()->ChunkId), ChunkInfo.GetPtr()->DataLength)
472       Вызывает SoundFileCommand(FileHandle, UPDATE_HEADER_NOW, nullptr, 0)
476 Иначе
478   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile wasn't properly loaded with symbols for accessing wav chunk data.")
481 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181486"></a>

## Audio::WriteByteArrayChunkInternal

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 484 · function

```
ESoundFileError::Type Audio::WriteByteArrayChunkInternal(LibSoundFileHandle * FileHandle,TArray<uint8> & InSoundFileChunk)
```

AST с фрагментами · строки 484–535

```
487 Если (SoundFileCommand != nullptr && SoundFileSetChunk != nullptr)
489   Операция — check(InSoundFileChunk.Num() > 8) uint8* SoundFileChunk = InSoundFileChunk.GetData()
491   Вызывает check(SoundFileChunk)
493   Объявляет — FSoundFileChunkArray ChunkInfoArray;
494   Объявляет — FSoundFileChunkInfo ChunkInfo;
496   Записывает в ChunkInfo.ChunkId[0] значение InSoundFileChunk[0]
497   Записывает в ChunkInfo.ChunkId[1] значение InSoundFileChunk[1]
498   Записывает в ChunkInfo.ChunkId[2] значение InSoundFileChunk[2]
499   Записывает в ChunkInfo.ChunkId[3] значение InSoundFileChunk[3]
500   Записывает в ChunkInfo.ChunkIdSize значение sizeof(uint32)
502   Записывает в ChunkInfo.DataLength значение ((uint32)InSoundFileChunk[4] << 0) | ((uint32)InSoundFileChunk[5] << 8) | ((uint32)InSoundFileChunk[6] << 16)| ((uint32)InSoundFileChunk[7] << 24)
508   Записывает в ChunkInfo.DataPtr значение SoundFileChunk + 8
511   Объявляет — int32 Result = SoundFileSetChunk(FileHandle, &ChunkInfo);
512   Если (Result)
514     Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to write chunk data; Result = %d", Result)
516     Возвращает ESoundFileError::Type::INVALID_STATE
518   Иначе
520     Объявляет — int32 DataLength = ChunkInfo.DataLength;
521     Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "Wrote ChunkId: %ls, chunk DataLength: %d", *FString((ANSICHAR*)&ChunkInfo.ChunkId), DataLength)
524     Вызывает SoundFileCommand(FileHandle, UPDATE_HEADER_NOW, nullptr, 0)
527 Иначе
529   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile wasn't properly loaded with symbols for accessing wav data.")
531   Возвращает ESoundFileError::Type::INVALID_STATE
534 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181487"></a>

## Audio::WriteCommandDataInternal

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 538 · function

```
ESoundFileError::Type Audio::WriteCommandDataInternal(LibSoundFileHandle * FileHandle,const int32 Command,void * InSoundFileData,size_t InSoundFileDataLength)
```

AST · строки 538–568

```
541 Если (SoundFileCommand != nullptr)
543   Вызывает check(InSoundFileData)
545   Если (SoundFileCommand(FileHandle, Command, InSoundFileData, sizeof(FSoundFileCues)))
547     Объявляет — int32 DataLength = 0;
548     Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "SoundFileCommand Completed... Updating Header Now")
551     Вызывает SoundFileCommand(FileHandle, UPDATE_HEADER_NOW, nullptr, 0)
553   Иначе
555     Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to write command data; Result = %s", SoundFileStrError(FileHandle))
557     Возвращает ESoundFileError::Type::INVALID_STATE
560 Иначе
562   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile wasn't properly loaded with symbols for accessing wav data.")
564   Возвращает ESoundFileError::Type::INVALID_STATE
567 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181488"></a>

## Audio::OnSoundFileGetLengthBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 570 · function

```
SoundFileCount Audio::OnSoundFileGetLengthBytes(void * UserData)
```

AST · строки 570–575

```
572 Объявляет — SoundFileCount Length = 0;
573 Вызывает ((ISoundFileParser*)UserData)->GetLengthBytes(Length)
574 Возвращает Length
```

<a id="sym-1181489"></a>

## Audio::OnSoundFileSeekBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 577 · function

```
SoundFileCount Audio::OnSoundFileSeekBytes(SoundFileCount Offset,int32 Mode,void * UserData)
```

AST · строки 577–582

```
579 Объявляет — SoundFileCount OutOffset = 0;
580 Вызывает ((ISoundFileParser*)UserData)->SeekBytes(Offset, (ESoundFileSeekMode::Type)Mode, OutOffset)
581 Возвращает OutOffset
```

<a id="sym-1181490"></a>

## Audio::OnSoundFileReadBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 584 · function

```
SoundFileCount Audio::OnSoundFileReadBytes(void * DataPtr,SoundFileCount ByteCount,void * UserData)
```

AST · строки 584–589

```
586 Объявляет — SoundFileCount OutBytesRead = 0;
587 Вызывает ((ISoundFileParser*)UserData)->ReadBytes(DataPtr, ByteCount, OutBytesRead)
588 Возвращает OutBytesRead
```

<a id="sym-1181491"></a>

## Audio::OnSoundFileWriteBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 591 · function

```
SoundFileCount Audio::OnSoundFileWriteBytes(const void * DataPtr,SoundFileCount ByteCount,void * UserData)
```

AST · строки 591–596

```
593 Объявляет — SoundFileCount OutBytesWritten = 0;
594 Вызывает ((ISoundFileParser*)UserData)->WriteBytes(DataPtr, ByteCount, OutBytesWritten)
595 Возвращает OutBytesWritten
```

<a id="sym-1181492"></a>

## Audio::OnSoundFileTell

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 598 · function

```
SoundFileCount Audio::OnSoundFileTell(void * UserData)
```

AST · строки 598–603

```
600 Объявляет — SoundFileCount OutOffset = 0;
601 Вызывает ((ISoundFileParser*)UserData)->GetOffsetBytes(OutOffset)
602 Возвращает OutOffset
```

<a id="sym-1181493"></a>

## Audio::FSoundFileReader::FSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 611 · function

```
Audio::FSoundFileReader::FSoundFileReader()
```

AST · строки 611–617

```
612 Инициализирует — : CurrentIndexBytes(0) , FileHandle(nullptr) , State(ESoundFileState::UNINITIALIZED) , CurrentError(static_cast<int32>(ESoundFileError::Type::NONE))
616 Пустое тело функции.
```

<a id="sym-1181494"></a>

## Audio::FSoundFileReader::~FSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 619 · function

```
Audio::FSoundFileReader::~FSoundFileReader()
```

AST · строки 619–623

```
621 Вызывает Release()
622 Вызывает check(FileHandle == nullptr)
```

<a id="sym-1181495"></a>

## Audio::FSoundFileReader::GetLengthBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 625 · function

```
ESoundFileError::Type Audio::FSoundFileReader::GetLengthBytes(SoundFileCount & OutLength) const
```

AST · строки 625–640

```
627 Если (!SoundFileData.IsValid())
629   Возвращает ESoundFileError::Type::INVALID_DATA
632 Объявляет — int32 DataSize;
633 Объявляет — ESoundFileError::Type Error = SoundFileData->GetDataSize(DataSize);
634 Если (Error == ESoundFileError::Type::NONE)
636   Записывает в OutLength значение DataSize
637   Возвращает ESoundFileError::Type::NONE
639 Возвращает Error
```

<a id="sym-1181496"></a>

## Audio::FSoundFileReader::SeekBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 642 · function

```
ESoundFileError::Type Audio::FSoundFileReader::SeekBytes(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 642–696

```
644 Если (!SoundFileData.IsValid())
646   Возвращает ESoundFileError::Type::INVALID_DATA
649 Объявляет — int32 DataSize;
650 Объявляет — ESoundFileError::Type Error = SoundFileData->GetDataSize(DataSize);
651 Если (Error != ESoundFileError::Type::NONE)
653   Возвращает Error
656 Объявляет — SoundFileCount MaxBytes = DataSize;
657 Если (MaxBytes == 0)
659   Записывает в OutOffset значение 0
660   Записывает в CurrentIndexBytes значение 0
661   Возвращает ESoundFileError::Type::NONE
664 Выбор ветви — switch (SeekMode)
666   Ветка ESoundFileSeekMode::FROM_START
667     Записывает в CurrentIndexBytes значение Offset
668     Выходит из ближайшего цикла или switch — break;
670   Ветка ESoundFileSeekMode::FROM_CURRENT
671     Обновляет CurrentIndexBytes операцией += с Offset
672     Выходит из ближайшего цикла или switch — break;
674   Ветка ESoundFileSeekMode::FROM_END
675     Записывает в CurrentIndexBytes значение MaxBytes + Offset
676     Выходит из ближайшего цикла или switch — break;
678   Ветка default
679     Вызывает checkf(false, TEXT("Uknown seek mode!"))
680     Выходит из ближайшего цикла или switch — break;
684 Цикл с условием — while (CurrentIndexBytes < 0)
686   Обновляет CurrentIndexBytes операцией += с MaxBytes
689 Цикл с условием — while (CurrentIndexBytes > MaxBytes)
691   Обновляет CurrentIndexBytes операцией -= с MaxBytes
694 Записывает в OutOffset значение CurrentIndexBytes
695 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181497"></a>

## Audio::FSoundFileReader::ReadBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 698 · function

```
ESoundFileError::Type Audio::FSoundFileReader::ReadBytes(void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesRead)
```

AST · строки 698–735

```
700 Если (!SoundFileData.IsValid())
702   Возвращает ESoundFileError::Type::INVALID_DATA
705 Объявляет — SoundFileCount EndByte = CurrentIndexBytes + NumBytes;
707 Объявляет — int32 DataSize;
708 Объявляет — ESoundFileError::Type Error = SoundFileData->GetDataSize(DataSize);
709 Если (Error != ESoundFileError::Type::NONE)
711   Возвращает Error
713 Объявляет — SoundFileCount MaxBytes = DataSize;
714 Если (EndByte >= MaxBytes)
716   Записывает в NumBytes значение MaxBytes - CurrentIndexBytes
719 Если (NumBytes > 0)
721   Объявляет — TArray<uint8>* BulkData = nullptr;
722   Записывает в Error значение SoundFileData->GetBulkData(&BulkData)
723   Если (Error != ESoundFileError::Type::NONE)
725     Возвращает Error
728   Вызывает check(BulkData != nullptr)
730   Вызывает FMemory::Memcpy(DataPtr, (const void*)&(*BulkData)[CurrentIndexBytes], NumBytes)
731   Обновляет CurrentIndexBytes операцией += с NumBytes
733 Записывает в OutNumBytesRead значение NumBytes
734 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181498"></a>

## Audio::FSoundFileReader::WriteBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 737 · function

```
ESoundFileError::Type Audio::FSoundFileReader::WriteBytes(const void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesWritten)
```

AST · строки 737–742

```
740 Вызывает check(false)
741 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181499"></a>

## Audio::FSoundFileReader::GetOffsetBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 744 · function

```
ESoundFileError::Type Audio::FSoundFileReader::GetOffsetBytes(SoundFileCount & OutOffset) const
```

AST · строки 744–748

```
746 Записывает в OutOffset значение CurrentIndexBytes
747 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181500"></a>

## Audio::FSoundFileReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 750 · function

```
ESoundFileError::Type Audio::FSoundFileReader::Init(TSharedPtr<ISoundFile> InSoundFileData,bool bIsStreamed)
```

AST · строки 750–760

```
752 Если (bIsStreamed)
754   Возвращает InitStreamed(InSoundFileData)
756 Иначе
758   Возвращает InitLoaded(InSoundFileData)
```

<a id="sym-1181501"></a>

## Audio::FSoundFileReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 762 · function

```
ESoundFileError::Type Audio::FSoundFileReader::Init(const TArray<uint8> * InData)
```

AST · строки 762–765

```
764 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181502"></a>

## Audio::FSoundFileReader::Release

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 767 · function

```
ESoundFileError::Type Audio::FSoundFileReader::Release()
```

AST · строки 767–782

```
769 Если (!SoundFileClose)
771   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileClose")
772   Записывает в FileHandle значение nullptr
773   Возвращает ESoundFileError::Type::INVALID_STATE
776 Если (FileHandle)
778   Вызывает SoundFileClose(FileHandle)
779   Записывает в FileHandle значение nullptr
781 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181503"></a>

## Audio::FSoundFileReader::GetDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 784 · function

```
ESoundFileError::Type Audio::FSoundFileReader::GetDescription(FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

AST · строки 784–790

```
786 Вызывает SoundFileData->GetDescription(OutputDescription)
787 Вызывает SoundFileData->GetChannelMap(OutChannelMap)
789 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181504"></a>

## Audio::FSoundFileReader::SeekFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 792 · function

```
ESoundFileError::Type Audio::FSoundFileReader::SeekFrames(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 792–813

```
794 Если (!SoundFileSeek)
796   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileSeek")
797   Возвращает ESoundFileError::Type::INVALID_STATE
800 Объявляет — SoundFileCount Pos = SoundFileSeek(FileHandle, Offset, (int32)SeekMode);
801 Если (Pos == -1)
803   Если (!SoundFileStrError)
805     Возвращает SetError(ESoundFileError::Type::INVALID_STATE)
808   Объявляет — FString StrErr = SoundFileStrError(FileHandle);
809   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to seek file: %ls", *StrErr)
810   Возвращает SetError(ESoundFileError::Type::FAILED_TO_SEEK)
812 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181505"></a>

## Audio::FSoundFileReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 815 · function

```
ESoundFileError::Type Audio::FSoundFileReader::ReadFrames(float * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

AST · строки 815–825

```
817 Если (!SoundFileReadFramesFloat)
819   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadFramesFloat")
820   Возвращает ESoundFileError::Type::INVALID_STATE
823 Записывает в OutNumFramesRead значение SoundFileReadFramesFloat(FileHandle, DataPtr, NumFrames)
824 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181506"></a>

## Audio::FSoundFileReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 827 · function

```
ESoundFileError::Type Audio::FSoundFileReader::ReadFrames(double * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

AST · строки 827–837

```
829 Если (!SoundFileReadFramesDouble)
831   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadFramesDouble")
832   Возвращает ESoundFileError::Type::INVALID_STATE
835 Записывает в OutNumFramesRead значение SoundFileReadFramesDouble(FileHandle, DataPtr, NumFrames)
836 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181507"></a>

## Audio::FSoundFileReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 839 · function

```
ESoundFileError::Type Audio::FSoundFileReader::ReadSamples(float * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

AST · строки 839–849

```
841 Если (!SoundFileReadSamplesFloat)
843   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadSamplesFloat")
844   Возвращает ESoundFileError::Type::INVALID_STATE
847 Записывает в OutNumSamplesRead значение SoundFileReadSamplesFloat(FileHandle, DataPtr, NumSamples)
848 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181508"></a>

## Audio::FSoundFileReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 851 · function

```
ESoundFileError::Type Audio::FSoundFileReader::ReadSamples(double * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

AST · строки 851–861

```
853 Если (!SoundFileReadSamplesDouble)
855   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadSamplesDouble")
856   Возвращает ESoundFileError::Type::INVALID_STATE
859 Записывает в OutNumSamplesRead значение SoundFileReadSamplesDouble(FileHandle, DataPtr, NumSamples)
860 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181509"></a>

## Audio::FSoundFileReader::GetOptionalChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 863 · function

```
ESoundFileError::Type Audio::FSoundFileReader::GetOptionalChunks(FSoundFileChunkArray & OutChunkInfoArray,const TSet<uint32> & ChunkIdsToSkip={})
```

Возвращает результат GetOptionalChunksInternal с аргументами FileHandle, OutChunkInfoArray, ChunkIdsToSkip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает GetOptionalChunksInternal(FileHandle, OutChunkInfoArray, ChunkIdsToSkip)
```

<a id="sym-1181510"></a>

## Audio::FSoundFileReader::InitLoaded

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 870 · function

```
ESoundFileError::Type Audio::FSoundFileReader::InitLoaded(TSharedPtr<ISoundFile> InSoundFileData)
```

AST · строки 870–954

```
872 Если (!(State.GetValue() == ESoundFileState::UNINITIALIZED || State.GetValue() == ESoundFileState::LOADING))
874   Возвращает SetError(ESoundFileError::Type::ALREADY_INITIALIZED)
877 Вызывает check(InSoundFileData.IsValid())
878 Вызывает check(FileHandle == nullptr)
881 Записывает в SoundFileData значение InSoundFileData
882 Вызывает check(SoundFileData.IsValid())
884 Объявляет — bool bIsStreamed;
885 Объявляет — ESoundFileError::Type Error = SoundFileData->IsStreamed(bIsStreamed);
886 Если (Error != ESoundFileError::Type::NONE)
888   Возвращает Error
891 Если (bIsStreamed)
893   Возвращает ESoundFileError::Type::INVALID_DATA
896 Объявляет — ESoundFileState::Type SoundFileState;
897 Записывает в Error значение SoundFileData->GetState(SoundFileState)
898 Если (Error != ESoundFileError::Type::NONE)
900   Возвращает Error
903 Если (SoundFileState != ESoundFileState::LOADED)
905   Возвращает ESoundFileError::Type::INVALID_STATE
909 Объявляет — FVirtualSoundFileCallbackInfo VirtualSoundFileInfo;
910 Записывает в VirtualSoundFileInfo.VirtualSoundFileGetLength значение OnSoundFileGetLengthBytes
911 Записывает в VirtualSoundFileInfo.VirtualSoundFileSeek значение OnSoundFileSeekBytes
912 Записывает в VirtualSoundFileInfo.VirtualSoundFileRead значение OnSoundFileReadBytes
913 Записывает в VirtualSoundFileInfo.VirtualSoundFileWrite значение OnSoundFileWriteBytes
914 Записывает в VirtualSoundFileInfo.VirtualSoundFileTell значение OnSoundFileTell
916 Объявляет — FSoundFileDescription Description;
917 Вызывает SoundFileData->GetDescription(Description)
919 Если (!SoundFileFormatCheck)
921   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileFormatCheck")
922   Возвращает SetError(ESoundFileError::Type::INVALID_STATE)
925 Если (!SoundFileFormatCheck(&Description))
927   Возвращает SetError(ESoundFileError::Type::INVALID_INPUT_FORMAT)
930 Если (!SoundFileOpenVirtual)
932   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileOpenVirtual")
933   Записывает в FileHandle значение nullptr
935 Иначе
937   Записывает в FileHandle значение SoundFileOpenVirtual(&VirtualSoundFileInfo, ESoundFileOpenMode::READING, &Description, (void*)this)
940 Если (!FileHandle)
942   Если (!SoundFileStrError)
944     Возвращает SetError(ESoundFileError::Type::INVALID_DATA)
947   Объявляет — FString StrErr = SoundFileStrError(nullptr);
948   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to intitialize sound file: %ls", *StrErr)
949   Возвращает SetError(ESoundFileError::Type::FAILED_TO_OPEN)
952 Вызывает State.Set(ESoundFileState::INITIALIZED)
953 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181511"></a>

## Audio::FSoundFileReader::InitStreamed

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 956 · function

```
ESoundFileError::Type Audio::FSoundFileReader::InitStreamed(TSharedPtr<ISoundFile> InSoundFileData)
```

AST · строки 956–1016

```
958 Если (!(State.GetValue() == ESoundFileState::UNINITIALIZED || State.GetValue() == ESoundFileState::LOADING))
960   Возвращает SetError(ESoundFileError::Type::ALREADY_INITIALIZED)
963 Вызывает check(InSoundFileData.IsValid())
964 Вызывает check(FileHandle == nullptr)
967 Записывает в SoundFileData значение InSoundFileData
968 Вызывает check(SoundFileData.IsValid())
970 Объявляет — bool bIsStreamed;
971 Объявляет — ESoundFileError::Type Error = SoundFileData->IsStreamed(bIsStreamed);
972 Если (Error != ESoundFileError::Type::NONE)
974   Возвращает Error
977 Если (!bIsStreamed)
979   Возвращает ESoundFileError::Type::INVALID_DATA
982 Объявляет — ESoundFileState::Type SoundFileState;
983 Записывает в Error значение SoundFileData->GetState(SoundFileState)
984 Если (Error != ESoundFileError::Type::NONE)
986   Возвращает Error
989 Если (SoundFileState != ESoundFileState::STREAMING)
991   Возвращает ESoundFileError::Type::INVALID_STATE
994 Объявляет — FName NamePath;
995 Записывает в Error значение SoundFileData->GetPath(NamePath)
996 Если (Error != ESoundFileError::Type::NONE)
998   Возвращает Error
1001 Объявляет — FString FilePath = NamePath.GetPlainNameString();
1003 Объявляет — FSoundFileDescription Description;
1004 Объявляет — TArray<ESoundFileChannelMap::Type> ChannelMap;
1005 Записывает в Error значение GetSoundDesriptionInternal(&FileHandle, FilePath, Description, ChannelMap)
1006 Если (Error == ESoundFileError::Type::NONE)
1009   Вызывает State.Set(ESoundFileState::STREAMING)
1010   Возвращает ESoundFileError::Type::NONE
1012 Иначе
1014   Возвращает SetError(Error)
```

<a id="sym-1181512"></a>

## Audio::FSoundFileReader::SetError

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1018 · function

```
ESoundFileError::Type Audio::FSoundFileReader::SetError(ESoundFileError::Type InError)
```

AST · строки 1018–1026

```
1020 Если (InError != ESoundFileError::Type::NONE)
1022   Вызывает State.Set(ESoundFileState::HAS_ERROR)
1024 Вызывает CurrentError.Set(static_cast<int32>(InError))
1025 Возвращает InError
```

<a id="sym-1181513"></a>

## Audio::FSoundDataReader::FSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1042 · function

```
Audio::FSoundDataReader::FSoundDataReader()
```

AST · строки 1042–1048

```
1043 Инициализирует — : CurrentIndexBytes(0) , State(ESoundFileState::UNINITIALIZED) , CurrentError(static_cast<int32>(ESoundFileError::Type::NONE)) , ChannelMap()
1047 Пустое тело функции.
```

<a id="sym-1181514"></a>

## Audio::FSoundDataReader::~FSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1050 · function

```
Audio::FSoundDataReader::~FSoundDataReader()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1053

```
1052 Вызывает Release()
```

<a id="sym-1181515"></a>

## Audio::FSoundDataReader::GetLengthBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1055 · function

```
ESoundFileError::Type Audio::FSoundDataReader::GetLengthBytes(SoundFileCount & OutLength) const
```

AST · строки 1055–1065

```
1057 Если (SoundData == nullptr)
1059   Возвращает ESoundFileError::Type::INVALID_DATA
1062 Записывает в OutLength значение SoundData->GetAllocatedSize()
1064 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181516"></a>

## Audio::FSoundDataReader::SeekBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1067 · function

```
ESoundFileError::Type Audio::FSoundDataReader::SeekBytes(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 1067–1116

```
1069 Если (SoundData == nullptr)
1071   Возвращает ESoundFileError::Type::INVALID_DATA
1074 Объявляет — int32 DataSize = SoundData->GetAllocatedSize();
1076 Объявляет — SoundFileCount MaxBytes = DataSize;
1077 Если (MaxBytes == 0)
1079   Записывает в OutOffset значение 0
1080   Записывает в CurrentIndexBytes значение 0
1081   Возвращает ESoundFileError::Type::NONE
1084 Выбор ветви — switch (SeekMode)
1086   Ветка ESoundFileSeekMode::FROM_START
1087     Записывает в CurrentIndexBytes значение Offset
1088     Выходит из ближайшего цикла или switch — break;
1090   Ветка ESoundFileSeekMode::FROM_CURRENT
1091     Обновляет CurrentIndexBytes операцией += с Offset
1092     Выходит из ближайшего цикла или switch — break;
1094   Ветка ESoundFileSeekMode::FROM_END
1095     Записывает в CurrentIndexBytes значение MaxBytes + Offset
1096     Выходит из ближайшего цикла или switch — break;
1098   Ветка default
1099     Вызывает checkf(false, TEXT("Uknown seek mode!"))
1100     Выходит из ближайшего цикла или switch — break;
1104 Цикл с условием — while (CurrentIndexBytes < 0)
1106   Обновляет CurrentIndexBytes операцией += с MaxBytes
1109 Цикл с условием — while (CurrentIndexBytes > MaxBytes)
1111   Обновляет CurrentIndexBytes операцией -= с MaxBytes
1114 Записывает в OutOffset значение CurrentIndexBytes
1115 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181517"></a>

## Audio::FSoundDataReader::ReadBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1118 · function

```
ESoundFileError::Type Audio::FSoundDataReader::ReadBytes(void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesRead)
```

AST · строки 1118–1142

```
1120 Если (SoundData == nullptr)
1122   Возвращает ESoundFileError::Type::INVALID_DATA
1125 Объявляет — SoundFileCount EndByte = CurrentIndexBytes + NumBytes;
1127 Объявляет — int32 DataSize = SoundData->GetAllocatedSize();
1129 Объявляет — SoundFileCount MaxBytes = DataSize;
1130 Если (EndByte >= MaxBytes)
1132   Записывает в NumBytes значение MaxBytes - CurrentIndexBytes
1135 Если (NumBytes > 0)
1137   Вызывает FMemory::Memcpy(DataPtr, (const void*)&(*SoundData)[CurrentIndexBytes], NumBytes)
1138   Обновляет CurrentIndexBytes операцией += с NumBytes
1140 Записывает в OutNumBytesRead значение NumBytes
1141 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181518"></a>

## Audio::FSoundDataReader::WriteBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1144 · function

```
ESoundFileError::Type Audio::FSoundDataReader::WriteBytes(const void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesWritten)
```

AST · строки 1144–1149

```
1147 Вызывает check(false)
1148 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181519"></a>

## Audio::FSoundDataReader::GetOffsetBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1151 · function

```
ESoundFileError::Type Audio::FSoundDataReader::GetOffsetBytes(SoundFileCount & OutOffset) const
```

AST · строки 1151–1155

```
1153 Записывает в OutOffset значение CurrentIndexBytes
1154 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181520"></a>

## Audio::FSoundDataReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1157 · function

```
ESoundFileError::Type Audio::FSoundDataReader::Init(TSharedPtr<ISoundFile> InSoundFileData,bool bIsStreamed)
```

AST · строки 1157–1160

```
1159 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181521"></a>

## Audio::FSoundDataReader::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1162 · function

```
ESoundFileError::Type Audio::FSoundDataReader::Init(const TArray<uint8> * InData)
```

AST · строки 1162–1237

```
1164 Записывает в SoundData значение InData
1167 Объявляет — FVirtualSoundFileCallbackInfo VirtualSoundFileInfo;
1168 Записывает в VirtualSoundFileInfo.VirtualSoundFileGetLength значение OnSoundFileGetLengthBytes
1169 Записывает в VirtualSoundFileInfo.VirtualSoundFileSeek значение OnSoundFileSeekBytes
1170 Записывает в VirtualSoundFileInfo.VirtualSoundFileRead значение OnSoundFileReadBytes
1171 Записывает в VirtualSoundFileInfo.VirtualSoundFileWrite значение OnSoundFileWriteBytes
1172 Записывает в VirtualSoundFileInfo.VirtualSoundFileTell значение OnSoundFileTell
1174 Если (SoundFileOpenVirtual)
1176   Записывает в FileHandle значение SoundFileOpenVirtual(&VirtualSoundFileInfo, ESoundFileOpenMode::READING, &Description, (void*)this)
1178 Иначе
1180   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileOpenVirtual.")
1181   Записывает в FileHandle значение nullptr
1184 Если (!FileHandle)
1186   Если (!SoundFileStrError)
1188     Возвращает SetError(ESoundFileError::Type::INVALID_DATA)
1191   Объявляет — FString StrErr = SoundFileStrError(nullptr);
1192   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to initialize sound file: %ls", *StrErr)
1193   Возвращает SetError(ESoundFileError::Type::FAILED_TO_OPEN)
1197 Объявляет — int32 NumChannels = Description.NumChannels;
1198 Вызывает ChannelMap.Init(ESoundFileChannelMap::Type::INVALID, NumChannels)
1200 Объявляет — int32 Result = 0;
1201 Если (SoundFileCommand)
1203   Записывает в Result значение SoundFileCommand(FileHandle, GET_CHANNEL_MAP_INFO, (int32*)ChannelMap.GetData(), sizeof(int32)*NumChannels)
1205 Иначе
1207   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileCommand.")
1211 Если (Result == 0)
1213   Вызывает GetDefaultMappingsForChannelNumber(NumChannels, ChannelMap)
1215 Иначе
1218   Объявляет — bool bIsInvalid = false;
1219   Перебор — for (ESoundFileChannelMap::Type ChannelType : ChannelMap)
1221     Если (ChannelType == ESoundFileChannelMap::Type::INVALID)
1223       Записывает в bIsInvalid значение true
1224       Выходит из ближайшего цикла или switch — break;
1228   Если (bIsInvalid)
1230     Вызывает GetDefaultMappingsForChannelNumber(NumChannels, ChannelMap)
1234 Вызывает State.Set(ESoundFileState::INITIALIZED)
1236 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181522"></a>

## Audio::FSoundDataReader::Release

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1239 · function

```
ESoundFileError::Type Audio::FSoundDataReader::Release()
```

AST · строки 1239–1244

```
1241 Записывает в SoundData значение nullptr
1243 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181523"></a>

## Audio::FSoundDataReader::GetDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1246 · function

```
ESoundFileError::Type Audio::FSoundDataReader::GetDescription(FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

AST · строки 1246–1252

```
1248 Записывает в OutputDescription значение Description
1249 Записывает в OutChannelMap значение ChannelMap
1251 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181524"></a>

## Audio::FSoundDataReader::SeekFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1255 · function

```
ESoundFileError::Type Audio::FSoundDataReader::SeekFrames(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 1255–1276

```
1257 Если (!SoundFileSeek)
1259   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load.")
1260   Возвращает ESoundFileError::Type::INVALID_STATE
1263 Объявляет — SoundFileCount Pos = SoundFileSeek(FileHandle, Offset, (int32)SeekMode);
1264 Если (Pos == -1)
1266   Если (!SoundFileStrError)
1268     Возвращает SetError(ESoundFileError::Type::INVALID_DATA)
1271   Объявляет — FString StrErr = SoundFileStrError(FileHandle);
1272   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to seek file: %ls", *StrErr)
1273   Возвращает SetError(ESoundFileError::Type::FAILED_TO_SEEK)
1275 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181525"></a>

## Audio::FSoundDataReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1278 · function

```
ESoundFileError::Type Audio::FSoundDataReader::ReadFrames(float * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

AST · строки 1278–1288

```
1280 Если (!SoundFileReadFramesFloat)
1282   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadFramesFloat")
1283   Возвращает ESoundFileError::Type::INVALID_STATE
1286 Записывает в OutNumFramesRead значение SoundFileReadFramesFloat(FileHandle, DataPtr, NumFrames)
1287 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181526"></a>

## Audio::FSoundDataReader::ReadFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1290 · function

```
ESoundFileError::Type Audio::FSoundDataReader::ReadFrames(double * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesRead)
```

AST · строки 1290–1300

```
1292 Если (!SoundFileReadFramesDouble)
1294   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadFramesDouble")
1295   Возвращает ESoundFileError::Type::INVALID_STATE
1298 Записывает в OutNumFramesRead значение SoundFileReadFramesDouble(FileHandle, DataPtr, NumFrames)
1299 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181527"></a>

## Audio::FSoundDataReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1302 · function

```
ESoundFileError::Type Audio::FSoundDataReader::ReadSamples(float * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

AST · строки 1302–1312

```
1304 Если (!SoundFileReadSamplesFloat)
1306   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadSamplesFloat")
1307   Возвращает ESoundFileError::Type::INVALID_STATE
1310 Записывает в OutNumSamplesRead значение SoundFileReadSamplesFloat(FileHandle, DataPtr, NumSamples)
1311 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181528"></a>

## Audio::FSoundDataReader::ReadSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1314 · function

```
ESoundFileError::Type Audio::FSoundDataReader::ReadSamples(double * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSamplesRead)
```

AST · строки 1314–1324

```
1316 Если (!SoundFileReadSamplesDouble)
1318   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileReadSamplesDouble")
1319   Возвращает ESoundFileError::Type::INVALID_STATE
1322 Записывает в OutNumSamplesRead значение SoundFileReadSamplesDouble(FileHandle, DataPtr, NumSamples)
1323 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181529"></a>

## Audio::FSoundDataReader::GetOptionalChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1326 · function

```
ESoundFileError::Type Audio::FSoundDataReader::GetOptionalChunks(FSoundFileChunkArray & OutChunkInfoArray,const TSet<uint32> & ChunkIdsToSkip={})
```

Возвращает результат GetOptionalChunksInternal с аргументами FileHandle, OutChunkInfoArray, ChunkIdsToSkip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1326–1329

```
1328 Возвращает GetOptionalChunksInternal(FileHandle, OutChunkInfoArray, ChunkIdsToSkip)
```

<a id="sym-1181530"></a>

## Audio::FSoundDataReader::SetError

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1333 · function

```
ESoundFileError::Type Audio::FSoundDataReader::SetError(ESoundFileError::Type InError)
```

AST · строки 1333–1341

```
1335 Если (InError != ESoundFileError::Type::NONE)
1337   Вызывает State.Set(ESoundFileState::HAS_ERROR)
1339 Вызывает CurrentError.Set(static_cast<int32>(InError))
1340 Возвращает InError
```

<a id="sym-1181531"></a>

## Audio::FSoundFileWriter::FSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1360 · function

```
Audio::FSoundFileWriter::FSoundFileWriter()
```

AST · строки 1360–1368

```
1361 Инициализирует — : CurrentIndexBytes(0) , FileHandle(nullptr) , EncodingQuality(0.0) , State(ESoundFileState::UNINITIALIZED) , CurrentError(static_cast<int32>(ESoundFileError::Type::NONE))
1366 Пустое тело функции.
```

<a id="sym-1181532"></a>

## Audio::FSoundFileWriter::~FSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1370 · function

```
Audio::FSoundFileWriter::~FSoundFileWriter()
```

AST · строки 1370–1373

```
1371 Пустое тело функции.
```

<a id="sym-1181533"></a>

## Audio::FSoundFileWriter::GetLengthBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1375 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::GetLengthBytes(SoundFileCount & OutLength) const
```

AST · строки 1375–1379

```
1377 Записывает в OutLength значение BulkData.Num()
1378 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181534"></a>

## Audio::FSoundFileWriter::SeekBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1381 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::SeekBytes(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 1381–1413

```
1383 Объявляет — int32 DataSize = BulkData.Num();
1385 Если (DataSize == 0)
1387   Записывает в OutOffset значение 0
1388   Записывает в CurrentIndexBytes значение 0
1389   Возвращает ESoundFileError::Type::NONE
1392 Выбор ветви — switch (SeekMode)
1394   Ветка ESoundFileSeekMode::FROM_START
1395     Записывает в CurrentIndexBytes значение Offset
1396     Выходит из ближайшего цикла или switch — break;
1398   Ветка ESoundFileSeekMode::FROM_CURRENT
1399     Обновляет CurrentIndexBytes операцией += с Offset
1400     Выходит из ближайшего цикла или switch — break;
1402   Ветка ESoundFileSeekMode::FROM_END
1403     Записывает в CurrentIndexBytes значение DataSize + Offset
1404     Выходит из ближайшего цикла или switch — break;
1406   Ветка default
1407     Вызывает checkf(false, TEXT("Uknown seek mode!"))
1408     Выходит из ближайшего цикла или switch — break;
1411 Записывает в OutOffset значение CurrentIndexBytes
1412 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181535"></a>

## Audio::FSoundFileWriter::ReadBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1415 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::ReadBytes(void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesRead)
```

AST · строки 1415–1420

```
1418 Вызывает check(false)
1419 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181536"></a>

## Audio::FSoundFileWriter::WriteBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1422 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteBytes(const void * DataPtr,SoundFileCount NumBytes,SoundFileCount & OutNumBytesWritten)
```

AST · строки 1422–1453

```
1424 Объявляет — const uint8* InDataBytes = (const uint8*)DataPtr;
1426 Объявляет — SoundFileCount BulkDataLength = BulkData.Num();
1429 Объявляет — int64 NumExtraBytesNeeded = (CurrentIndexBytes + NumBytes) - BulkDataLength;
1431 Если (BulkData.Num() + NumExtraBytesNeeded > INT32_MAX)
1433   Вызывает UE_LOGF(LogAudioMixer, Error, "Error encountered while writing bytes, file too large... skipping")
1435   Возвращает ESoundFileError::Type::INVALID_DATA
1438 Если (NumExtraBytesNeeded > 0)
1440   Вызывает check(BulkData.Num() + NumExtraBytesNeeded <= INT32_MAX)
1441   Вызывает BulkData.AddUninitialized(NumExtraBytesNeeded)
1445 Объявляет — uint8* BulkDataPtr = BulkData.GetData();
1446 Вызывает FMemory::Memcpy(&BulkDataPtr[CurrentIndexBytes], InDataBytes, NumBytes)
1449 Обновляет CurrentIndexBytes операцией += с NumBytes
1450 Записывает в OutNumBytesWritten значение NumBytes
1452 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181537"></a>

## Audio::FSoundFileWriter::GetOffsetBytes

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1455 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::GetOffsetBytes(SoundFileCount & OutOffset) const
```

AST · строки 1455–1459

```
1457 Записывает в OutOffset значение CurrentIndexBytes
1458 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181538"></a>

## Audio::FSoundFileWriter::Init

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1461 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::Init(const FSoundFileDescription & InDescription,const TArray<ESoundFileChannelMap::Type> & InChannelMap,double InEncodingQuality)
```

AST · строки 1461–1578

```
1463 Вызывает State.Set(ESoundFileState::INITIALIZED)
1465 Вызывает BulkData.Reset()
1466 Записывает в Description значение InDescription
1467 Записывает в ChannelMap значение InChannelMap
1468 Записывает в EncodingQuality значение InEncodingQuality
1470 Если (!SoundFileFormatCheck)
1472   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileFormatCheck")
1473   Возвращает SetError(ESoundFileError::Type::INVALID_STATE)
1477 Если (!SoundFileFormatCheck(&InDescription))
1479   Вызывает UE_LOGF(LogAudioMixer, Error, "Sound file input format (%ls - %ls) is invalid.", ESoundFileFormat::ToStringMajor(InDescription.FormatFlags), ESoundFileFormat::ToStringMinor(InDescription.FormatFlags))
1485   Возвращает SetError(ESoundFileError::Type::INVALID_INPUT_FORMAT)
1489 Если (InChannelMap.Num() != InDescription.NumChannels)
1491   Вызывает UE_LOGF(LogAudioMixer, Error, "Channel map didn't match the input NumChannels")
1492   Возвращает SetError(ESoundFileError::Type::INVALID_CHANNEL_MAP)
1495 Объявляет — FVirtualSoundFileCallbackInfo VirtualSoundFileInfo;
1496 Записывает в VirtualSoundFileInfo.VirtualSoundFileGetLength значение OnSoundFileGetLengthBytes
1497 Записывает в VirtualSoundFileInfo.VirtualSoundFileSeek значение OnSoundFileSeekBytes
1498 Записывает в VirtualSoundFileInfo.VirtualSoundFileRead значение OnSoundFileReadBytes
1499 Записывает в VirtualSoundFileInfo.VirtualSoundFileWrite значение OnSoundFileWriteBytes
1500 Записывает в VirtualSoundFileInfo.VirtualSoundFileTell значение OnSoundFileTell
1502 Если (SoundFileOpenVirtual)
1504   Записывает в FileHandle значение SoundFileOpenVirtual(&VirtualSoundFileInfo, ESoundFileOpenMode::WRITING, &Description, (void*)this)
1506 Иначе
1508   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileOpenVirtual")
1509   Записывает в FileHandle значение nullptr
1512 Если (!FileHandle)
1514   Если (!SoundFileStrError)
1516     Возвращает SetError(ESoundFileError::Type::INVALID_DATA)
1519   Объявляет — FString StrErr = FString(SoundFileStrError(nullptr));
1520   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to open empty sound file: %ls", *StrErr)
1521   Возвращает SetError(ESoundFileError::Type::FAILED_TO_OPEN)
1524 Объявляет — int32 Result = 0;
1525 Если (SoundFileCommand)
1527   Записывает в Result значение SoundFileCommand(FileHandle, SET_CHANNEL_MAP_INFO, (int32*)InChannelMap.GetData(), sizeof(int32)*Description.NumChannels)
1529 Иначе
1531   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileCommand")
1534 Если (Result != 1)
1536   Если (!SoundFileStrError)
1538     Возвращает ESoundFileError::Type::INVALID_DATA
1543   Объявляет — FString StrErr = SoundFileStrError(nullptr);
1544   Если (StrErr != TEXT("No Error."))
1546     Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to set the channel map on empty file for writing: %ls", *StrErr)
1547     Возвращает SetError(ESoundFileError::Type::INVALID_CHANNEL_MAP)
1551 Если ((Description.FormatFlags & ESoundFileFormat::MAJOR_FORMAT_MASK) == ESoundFileFormat::OGG)
1553   Объявляет — int32 Result2 = 0;
1554   Если (SoundFileCommand)
1556     Записывает в Result2 значение SoundFileCommand(FileHandle, SET_ENCODING_QUALITY, &EncodingQuality, sizeof(double))
1558   Иначе
1560     Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileCommand")
1563   Если (Result2 != 1)
1565     Если (!SoundFileStrError)
1567       Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileStrError")
1568       Возвращает ESoundFileError::Type::INVALID_DATA
1571     Объявляет — FString StrErr = SoundFileStrError(FileHandle);
1572     Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to set encoding quality: %ls", *StrErr)
1573     Возвращает SetError(ESoundFileError::Type::BAD_ENCODING_QUALITY)
1577 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181539"></a>

## Audio::FSoundFileWriter::Release

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1580 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::Release()
```

AST · строки 1580–1596

```
1582 Если (!SoundFileClose)
1584   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileClose")
1585   Записывает в FileHandle значение nullptr
1586   Возвращает ESoundFileError::Type::INVALID_STATE
1589 Если (FileHandle)
1591   Объявляет — int32 Result = SoundFileClose(FileHandle);
1592   Вызывает check(Result == 0)
1593   Записывает в FileHandle значение nullptr
1595 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181540"></a>

## Audio::FSoundFileWriter::SeekFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1598 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::SeekFrames(SoundFileCount Offset,ESoundFileSeekMode::Type SeekMode,SoundFileCount & OutOffset)
```

AST · строки 1598–1619

```
1600 Если (!SoundFileSeek)
1602   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileSeek")
1603   Возвращает ESoundFileError::Type::INVALID_STATE
1606 Объявляет — SoundFileCount Pos = SoundFileSeek(FileHandle, Offset, (int32)SeekMode);
1607 Если (Pos == -1)
1609   Если (!SoundFileStrError)
1611     Возвращает ESoundFileError::Type::INVALID_DATA
1614   Объявляет — FString StrErr = SoundFileStrError(FileHandle);
1615   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to seek file: %ls", *StrErr)
1616   Возвращает SetError(ESoundFileError::Type::FAILED_TO_SEEK)
1618 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181541"></a>

## Audio::FSoundFileWriter::WriteFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1621 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteFrames(const float * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesWritten)
```

AST · строки 1621–1631

```
1623 Если (!SoundFileWriteFramesFloat)
1625   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileWriteFramesFloat")
1626   Возвращает ESoundFileError::Type::INVALID_STATE
1629 Записывает в OutNumFramesWritten значение SoundFileWriteFramesFloat(FileHandle, DataPtr, NumFrames)
1630 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181542"></a>

## Audio::FSoundFileWriter::WriteFrames

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1633 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteFrames(const double * DataPtr,SoundFileCount NumFrames,SoundFileCount & OutNumFramesWritten)
```

AST · строки 1633–1643

```
1635 Если (!SoundFileWriteFramesDouble)
1637   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileWriteFramesDouble")
1638   Возвращает ESoundFileError::Type::INVALID_STATE
1641 Записывает в OutNumFramesWritten значение SoundFileWriteFramesDouble(FileHandle, DataPtr, NumFrames)
1642 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181543"></a>

## Audio::FSoundFileWriter::WriteSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1645 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteSamples(const float * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSampleWritten)
```

AST · строки 1645–1655

```
1647 Если (!SoundFileWriteSamplesFloat)
1649   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileWriteSamplesFloat")
1650   Возвращает ESoundFileError::Type::INVALID_STATE
1653 Записывает в OutNumSampleWritten значение SoundFileWriteSamplesFloat(FileHandle, DataPtr, NumSamples)
1654 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181544"></a>

## Audio::FSoundFileWriter::WriteSamples

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1657 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteSamples(const double * DataPtr,SoundFileCount NumSamples,SoundFileCount & OutNumSampleWritten)
```

AST · строки 1657–1667

```
1659 Если (!SoundFileWriteSamplesDouble)
1661   Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileWriteSamplesDouble")
1662   Возвращает ESoundFileError::Type::INVALID_STATE
1665 Записывает в OutNumSampleWritten значение SoundFileWriteSamplesDouble(FileHandle, DataPtr, NumSamples)
1666 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181545"></a>

## Audio::FSoundFileWriter::GetData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1669 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::GetData(TArray<uint8> ** OutBulkData)
```

AST · строки 1669–1673

```
1671 Записывает в *OutBulkData значение &BulkData
1672 Возвращает ESoundFileError::Type::NONE
```

<a id="sym-1181546"></a>

## Audio::FSoundFileWriter::WriteOptionalChunks

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1675 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteOptionalChunks(const FSoundFileChunkArray & ChunkInfoArray)
```

Возвращает результат WriteOptionalChunksInternal с аргументами FileHandle, ChunkInfoArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1675–1678

```
1677 Возвращает WriteOptionalChunksInternal(FileHandle, ChunkInfoArray)
```

<a id="sym-1181547"></a>

## Audio::FSoundFileWriter::WriteByteArrayChunk

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1680 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteByteArrayChunk(TArray<uint8> & InSoundFileChunk)
```

Возвращает результат WriteByteArrayChunkInternal с аргументами FileHandle, InSoundFileChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает WriteByteArrayChunkInternal(FileHandle, InSoundFileChunk)
```

<a id="sym-1181548"></a>

## Audio::FSoundFileWriter::WriteCueCommandData

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1685 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::WriteCueCommandData(FSoundFileCues & InSoundFileData)
```

AST · строки 1685–1688

```
1687 Возвращает WriteCommandDataInternal(FileHandle, SET_CUE, &InSoundFileData, sizeof(InSoundFileData))
```

<a id="sym-1181549"></a>

## Audio::FSoundFileWriter::SetError

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1692 · function

```
ESoundFileError::Type Audio::FSoundFileWriter::SetError(ESoundFileError::Type InError)
```

AST · строки 1692–1700

```
1694 Если (InError != ESoundFileError::Type::NONE)
1696   Вызывает State.Set(ESoundFileState::HAS_ERROR)
1698 Вызывает CurrentError.Set(static_cast<int32>(InError))
1699 Возвращает InError
```

<a id="sym-1181550"></a>

## Audio::SoundFileIOManagerInit

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1714 · function

```
bool Audio::SoundFileIOManagerInit()
```

Возвращает результат LoadSoundFileLib без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1714–1717

```
1716 Возвращает LoadSoundFileLib()
```

<a id="sym-1181551"></a>

## Audio::SoundFileIOManagerShutdown

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1719 · function

```
bool Audio::SoundFileIOManagerShutdown()
```

Возвращает результат ShutdownSoundFileLib без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1719–1722

```
1721 Возвращает ShutdownSoundFileLib()
```

<a id="sym-1181552"></a>

## Audio::FSoundFileIOManagerImpl::FSoundFileIOManagerImpl

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1725 · function

```
Audio::FSoundFileIOManagerImpl::FSoundFileIOManagerImpl()
```

AST · строки 1725–1728

```
1726 Пустое тело функции.
```

<a id="sym-1181553"></a>

## Audio::FSoundFileIOManagerImpl::~FSoundFileIOManagerImpl

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1730 · function

```
Audio::FSoundFileIOManagerImpl::~FSoundFileIOManagerImpl()
```

AST · строки 1730–1733

```
1731 Пустое тело функции.
```

<a id="sym-1181554"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1735 · function

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManagerImpl::CreateSoundFileReader()
```

AST · строки 1735–1738

```
1737 Возвращает TSharedPtr<ISoundFileReader>(new FSoundFileReader())
```

<a id="sym-1181555"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1740 · function

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManagerImpl::CreateSoundDataReader()
```

AST · строки 1740–1743

```
1742 Возвращает TSharedPtr<ISoundFileReader>(new FSoundDataReader())
```

<a id="sym-1181556"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1745 · function

```
TSharedPtr<ISoundFileWriter> Audio::FSoundFileIOManagerImpl::CreateSoundFileWriter()
```

AST · строки 1745–1748

```
1747 Возвращает TSharedPtr<ISoundFileWriter>(new FSoundFileWriter())
```

<a id="sym-1181557"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1750 · function

```
bool Audio::FSoundFileIOManagerImpl::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

AST · строки 1750–1768

```
1752 Объявляет — LibSoundFileHandle* FileHandle = nullptr;
1753 Объявляет — ESoundFileError::Type Error = GetSoundDesriptionInternal(&FileHandle, FilePath, OutputDescription, OutChannelMap);
1754 Если (Error == ESoundFileError::Type::NONE)
1756   Вызывает check(FileHandle != nullptr)
1758   Если (!SoundFileClose)
1760     Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileClose")
1761     Возвращает false
1764   Вызывает SoundFileClose(FileHandle)
1765   Возвращает true
1767 Возвращает false
```

<a id="sym-1181558"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1770 · function

```
bool Audio::FSoundFileIOManagerImpl::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription)
```

AST · строки 1770–1774

```
1772 Объявляет — TArray<ESoundFileChannelMap::Type> OutChannelMap;
1773 Возвращает GetSoundFileDescription(FilePath, OutputDescription, OutChannelMap)
```

<a id="sym-1181559"></a>

## Audio::FSoundFileIOManagerImpl::GetFileExtensionForFormatFlags

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1776 · function

```
bool Audio::FSoundFileIOManagerImpl::GetFileExtensionForFormatFlags(int32 FormatFlags,FString & OutExtension)
```

AST · строки 1776–1800

```
1778 Если (FormatFlags & ESoundFileFormat::OGG)
1780   Записывает в OutExtension значение TEXT("ogg")
1782 Иначе
1782   Если (FormatFlags & ESoundFileFormat::WAV)
1784     Записывает в OutExtension значение TEXT("wav")
1786   Иначе
1786     Если (FormatFlags & ESoundFileFormat::AIFF)
1788       Записывает в OutExtension значение TEXT("aiff")
1790     Иначе
1790       Если (FormatFlags & ESoundFileFormat::FLAC)
1792         Записывает в OutExtension значение TEXT("flac")
1794       Иначе
1796         Возвращает false
1799 Возвращает true
```

<a id="sym-1181560"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileInfoFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1802 · function

```
ESoundFileError::Type Audio::FSoundFileIOManagerImpl::GetSoundFileInfoFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap)
```

AST · строки 1802–1818

```
1805 Объявляет — LibSoundFileHandle* FileHandle = nullptr;
1806 Объявляет — ESoundFileError::Type Error = GetSoundDesriptionInternal(&FileHandle, FilePath, Description, ChannelMap);
1807 Если (FileHandle)
1809   Если (!SoundFileClose)
1811     Вызывает UE_LOGF(LogAudioMixer, Error, "LibSoundFile failed to load symbols for SoundFileClose")
1812     Возвращает Error
1815   Вызывает SoundFileClose(FileHandle)
1817 Возвращает Error
```

<a id="sym-1181561"></a>

## Audio::FSoundFileIOManagerImpl::LoadSoundFileFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.cpp, строка 1820 · function

```
ESoundFileError::Type Audio::FSoundFileIOManagerImpl::LoadSoundFileFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap,TArray<uint8> & BulkData)
```

AST · строки 1820–1837

```
1822 Объявляет — ESoundFileError::Type Error = GetSoundFileInfoFromPath(FilePath, Description, ChannelMap);
1823 Если (Error != ESoundFileError::Type::NONE)
1825   Возвращает Error
1829 Если (FFileHelper::LoadFileToArray(BulkData, *FilePath))
1831   Возвращает ESoundFileError::Type::NONE
1833 Иначе
1835   Возвращает ESoundFileError::Type::FAILED_TO_LOAD_BYTE_DATA
```

<a id="sym-1181562"></a>

## Audio::FSoundFileIOManagerImpl::FSoundFileIOManagerImpl

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 15 · prototype

```
Audio::FSoundFileIOManagerImpl::FSoundFileIOManagerImpl()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181552)

<a id="sym-1181563"></a>

## Audio::FSoundFileIOManagerImpl::~FSoundFileIOManagerImpl

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 16 · prototype

```
Audio::FSoundFileIOManagerImpl::~FSoundFileIOManagerImpl()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181553)

<a id="sym-1181564"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundFileReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 18 · prototype

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManagerImpl::CreateSoundFileReader()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181554)

<a id="sym-1181565"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundDataReader

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 19 · prototype

```
TSharedPtr<ISoundFileReader> Audio::FSoundFileIOManagerImpl::CreateSoundDataReader()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181555)

<a id="sym-1181566"></a>

## Audio::FSoundFileIOManagerImpl::CreateSoundFileWriter

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 20 · prototype

```
TSharedPtr<ISoundFileWriter> Audio::FSoundFileIOManagerImpl::CreateSoundFileWriter()
```

[Разбор связанной реализации](symbols-1182.md#sym-1181556)

<a id="sym-1181567"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 22 · prototype

```
bool Audio::FSoundFileIOManagerImpl::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription,TArray<ESoundFileChannelMap::Type> & OutChannelMap)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181557)

<a id="sym-1181568"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileDescription

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 23 · prototype

```
bool Audio::FSoundFileIOManagerImpl::GetSoundFileDescription(const FString & FilePath,FSoundFileDescription & OutputDescription)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181558)

<a id="sym-1181569"></a>

## Audio::FSoundFileIOManagerImpl::GetFileExtensionForFormatFlags

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 24 · prototype

```
bool Audio::FSoundFileIOManagerImpl::GetFileExtensionForFormatFlags(int32 FormatFlags,FString & OutExtension)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181559)

<a id="sym-1181570"></a>

## Audio::FSoundFileIOManagerImpl::GetSoundFileInfoFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 25 · prototype

```
ESoundFileError::Type Audio::FSoundFileIOManagerImpl::GetSoundFileInfoFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181560)

<a id="sym-1181571"></a>

## Audio::FSoundFileIOManagerImpl::LoadSoundFileFromPath

Source/Runtime/AudioMixer/Private/SoundFileIO/SoundFileIOManagerImpl.h, строка 26 · prototype

```
ESoundFileError::Type Audio::FSoundFileIOManagerImpl::LoadSoundFileFromPath(const FString & FilePath,FSoundFileDescription & Description,TArray<ESoundFileChannelMap::Type> & ChannelMap,TArray<uint8> & BulkData)
```

[Разбор связанной реализации](symbols-1182.md#sym-1181561)

<a id="sym-1181572"></a>

## Audio::FDecodingSoundSource::FDecodingSoundSource

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 14 · function

```
Audio::FDecodingSoundSource::FDecodingSoundSource(FAudioDevice * AudioDevice,const FSourceDecodeInit & InitData)
```

AST · строки 14–33

```
15 Инициализирует — : Handle(InitData.Handle) , AudioDeviceID(0) , SoundWave(InitData.SoundWave) , MixerBuffer(nullptr) , SampleRate(INDEX_NONE) , SeekTime(InitData.SeekTime) , bForceSyncDecode(InitData.bForceSyncDecode)
23 Вызывает SourceInfo.VolumeParam.Init()
24 Вызывает SourceInfo.VolumeParam.SetValue(InitData.VolumeScale)
25 Записывает в SourceInfo.PitchScale значение InitData.PitchScale
27 Если (nullptr != AudioDevice)
29   Записывает в AudioDeviceID значение AudioDevice->DeviceID
32 Записывает в MixerBuffer значение FMixerBuffer::Init(AudioDevice, InitData.SoundWave, true)
```

<a id="sym-1181573"></a>

## Audio::FDecodingSoundSource::~FDecodingSoundSource

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 35 · function

```
Audio::FDecodingSoundSource::~FDecodingSoundSource()
```

AST · строки 35–44

```
37 Объявляет — FScopeLock Lock(&MixerSourceBufferCritSec);
39 Если (MixerSourceBuffer.IsValid())
41   Вызывает MixerSourceBuffer->OnEndGenerate()
42   Вызывает MixerSourceBuffer.Reset()
```

<a id="sym-1181574"></a>

## Audio::FDecodingSoundSource::PreInit

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 46 · function

```
bool Audio::FDecodingSoundSource::PreInit(int32 InSampleRate)
```

AST · строки 46–82

```
48 Записывает в SampleRate значение InSampleRate
50 Ветка препроцессора — #if AUDIO_SOURCE_DECODER_DEBUG
51   Вызывает SineTone[0].Init(InSampleRate, 220.0f, 0.5f)
52   Вызывает SineTone[1].Init(InSampleRate, 440.0f, 0.5f)
55 Если (!SoundWave || !MixerBuffer)
57   Возвращает false
60 Объявляет — const ELoopingMode LoopingMode = SoundWave->bLooping ? ELoopingMode::LOOP_Forever : ELoopingMode::LOOP_Never;
61 Объявляет — const bool bIsSeeking = SeekTime > 0.0f;
63 Объявляет — bool bIsValid = false;
65 Объявляет — FScopeLock Lock(&MixerSourceBufferCritSec);
67 Объявляет — FMixerSourceBufferInitArgs Args;
68 Записывает в Args.AudioDeviceID значение AudioDeviceID
69 Записывает в Args.SampleRate значение InSampleRate
70 Записывает в Args.Buffer значение MixerBuffer
71 Записывает в Args.SoundWave значение SoundWave
72 Записывает в Args.LoopingMode значение LoopingMode
73 Записывает в Args.bIsSeeking значение bIsSeeking
74 Записывает в Args.bForceSyncDecode значение bForceSyncDecode
75 Записывает в Args.StartTime значение SeekTime
76 Записывает в MixerSourceBuffer значение FMixerSourceBuffer::Create(Args)
78 Записывает в bIsValid значение MixerSourceBuffer.IsValid()
81 Возвращает bIsValid
```

<a id="sym-1181575"></a>

## Audio::FDecodingSoundSource::IsReadyToInit

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 84 · function

```
bool Audio::FDecodingSoundSource::IsReadyToInit()
```

AST · строки 84–128

```
86 Объявляет — FScopeLock Lock(&MixerSourceBufferCritSec);
87 Если (!MixerSourceBuffer.IsValid())
89   Возвращает false
92 Если (MixerBuffer && MixerBuffer->IsRealTimeSourceReady())
95   Если (MixerSourceBuffer->IsAsyncTaskInProgress())
98     Возвращает MixerSourceBuffer->IsAsyncTaskDone()
100   Иначе
103     Объявляет — const EBufferType::Type BufferType = MixerBuffer->GetType();
104     Если ((BufferType == EBufferType::PCMRealTime || BufferType == EBufferType::Streaming) && SoundWave)
107       Если (SeekTime > 0.0f || !SoundWave->CachedRealtimeFirstBuffer)
110         Если (SeekTime > 0.0f)
112           Вызывает MixerBuffer->Seek(SeekTime)
115         Объявляет — ICompressedAudioInfo* CompressedAudioInfo = MixerBuffer->GetDecompressionState(false);
117         Вызывает MixerSourceBuffer->ReadMoreRealtimeData(CompressedAudioInfo, 0, EBufferReadMode::Asynchronous)
120         Возвращает false
125   Возвращает true
127 Возвращает false
```

<a id="sym-1181576"></a>

## Audio::FDecodingSoundSource::Init

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 130 · function

```
void Audio::FDecodingSoundSource::Init()
```

AST · строки 130–164

```
132 Если (MixerBuffer->GetNumChannels() > 0 && MixerBuffer->GetNumChannels() <= 2)
134   Объявляет — FScopeLock Lock(&MixerSourceBufferCritSec);
135   Если (MixerSourceBuffer.IsValid())
139     Объявляет — ICompressedAudioInfo* Decoder = MixerBuffer->GetDecompressionState(false);
140     Вызывает MixerSourceBuffer->SetDecoder(Decoder)
142     Если (!MixerSourceBuffer->IsAsyncTaskInProgress())
144       Вызывает MixerSourceBuffer->ReadMoreRealtimeData(Decoder, 0, EBufferReadMode::Asynchronous)
147     Записывает в SourceInfo.NumSourceChannels значение MixerBuffer->GetNumChannels()
148     Записывает в SourceInfo.TotalNumFrames значение MixerBuffer->GetNumFrames()
150     Вызывает SourceInfo.CurrentFrameValues.AddZeroed(SourceInfo.NumSourceChannels)
151     Вызывает SourceInfo.NextFrameValues.AddZeroed(SourceInfo.NumSourceChannels)
153     Записывает в SourceInfo.BasePitchScale значение MixerBuffer->GetSampleRate() / SampleRate
155     Вызывает SourceInfo.PitchParam.Init()
156     Вызывает SourceInfo.PitchParam.SetValue(SourceInfo.BasePitchScale * SourceInfo.PitchScale)
158     Вызывает MixerSourceBuffer->Init()
159     Вызывает MixerSourceBuffer->OnBeginGenerate()
161     Записывает в bInitialized значение true
```

<a id="sym-1181577"></a>

## Audio::FDecodingSoundSource::SetPitchScale

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 166 · function

```
void Audio::FDecodingSoundSource::SetPitchScale(float InPitchScale,uint32 NumFrames)
```

AST · строки 166–170

```
168 Вызывает SourceInfo.PitchParam.SetValue(SourceInfo.BasePitchScale * InPitchScale, NumFrames)
169 Записывает в SourceInfo.PitchResetFrame значение SourceInfo.NumFramesGenerated + NumFrames
```

<a id="sym-1181578"></a>

## Audio::FDecodingSoundSource::SetVolumeScale

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 172 · function

```
void Audio::FDecodingSoundSource::SetVolumeScale(float InVolumeScale,uint32 NumFrames)
```

AST · строки 172–176

```
174 Вызывает SourceInfo.VolumeParam.SetValue(InVolumeScale, NumFrames)
175 Записывает в SourceInfo.VolumeResetFrame значение SourceInfo.NumFramesGenerated + NumFrames
```

<a id="sym-1181579"></a>

## Audio::FDecodingSoundSource::SetForceSyncDecode

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 178 · function

```
void Audio::FDecodingSoundSource::SetForceSyncDecode(bool bShouldForceSyncDecode)
```

Выполняет присваивание bForceSyncDecode из bShouldForceSyncDecode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в bForceSyncDecode значение bShouldForceSyncDecode
```

<a id="sym-1181580"></a>

## Audio::FDecodingSoundSource::ReadFrame

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 183 · function

```
void Audio::FDecodingSoundSource::ReadFrame()
```

AST · строки 183–280

```
185 Если (!MixerSourceBuffer.IsValid())
187   Записывает в SourceInfo.bIsLastBuffer значение true
188   Завершает вызов без значения
191 Объявляет — TSharedPtr<FMixerSourceBuffer, ESPMode::ThreadSafe>MixerSourceBufferLocal = MixerSourceBuffer;
193 Объявляет — bool bNextFrameOutOfRange = (SourceInfo.CurrentFrameIndex + FMath::CeilToInt(SourceInfo.CurrentFrameAlpha)) >= SourceInfo.CurrentAudioChunkNumFrames;
194 Объявляет — bool bCurrentFrameOutOfRange = SourceInfo.CurrentFrameIndex >= SourceInfo.CurrentAudioChunkNumFrames;
196 Объявляет — bool bReadCurrentFrame = true;
198 Цикл с условием — while (bNextFrameOutOfRange || bCurrentFrameOutOfRange)
200   Если (bNextFrameOutOfRange && !bCurrentFrameOutOfRange)
202     Записывает в bReadCurrentFrame значение false
204     Объявляет — const float* AudioData = SourceInfo.CurrentPCMBuffer->GetData();
206     Если (!AudioData)
208       Записывает в SourceInfo.bIsLastBuffer значение true
209       Завершает вызов без значения
212     Объявляет — const int32 CurrentSampleIndex = SourceInfo.CurrentFrameIndex * SourceInfo.NumSourceChannels;
214     Цикл — for (int32 Channel = 0; Channel < SourceInfo.NumSourceChannels; ++Channel)
216       Записывает в SourceInfo.CurrentFrameValues[Channel] значение AudioData[CurrentSampleIndex + Channel]
219     Вызывает MixerSourceBufferLocal->OnBufferEnd()
222   Объявляет — auto const NumBuffersQueued = MixerSourceBufferLocal->GetNumBuffersQueued();
223   Если (MixerSourceBufferLocal->GetNumBuffersQueued() > 0 && (SourceInfo.NumSourceChannels > 0))
225     Вызывает check(MixerSourceBufferLocal.IsValid())
226     Записывает в SourceInfo.CurrentPCMBuffer значение MixerSourceBufferLocal->GetNextBuffer()
227     Если (!SourceInfo.CurrentPCMBuffer)
229       Записывает в SourceInfo.bIsLastBuffer значение true
230       Завершает вызов без значения
233     Записывает в SourceInfo.CurrentAudioChunkNumFrames значение SourceInfo.CurrentPCMBuffer->Num() / SourceInfo.NumSourceChannels
235     Если (bReadCurrentFrame)
237       Записывает в SourceInfo.CurrentFrameIndex значение FMath::Max(SourceInfo.CurrentFrameIndex - SourceInfo.CurrentAudioChunkNumFrames, 0)
239     Иначе
241       Записывает в SourceInfo.CurrentFrameIndex значение INDEX_NONE
244   Иначе
246     Записывает в SourceInfo.bIsLastBuffer значение true
247     Завершает вызов без значения
250   Записывает в bNextFrameOutOfRange значение (SourceInfo.CurrentFrameIndex + 1) >= SourceInfo.CurrentAudioChunkNumFrames
251   Записывает в bCurrentFrameOutOfRange значение SourceInfo.CurrentFrameIndex >= SourceInfo.CurrentAudioChunkNumFrames
254 Объявляет — const float* AudioData = SourceInfo.CurrentPCMBuffer->GetData();
256 Если (!AudioData)
258   Записывает в SourceInfo.bIsLastBuffer значение true
259   Завершает вызов без значения
262 Объявляет — const int32 NextSampleIndex = (SourceInfo.CurrentFrameIndex + 1) * SourceInfo.NumSourceChannels;
264 Если (bReadCurrentFrame)
266   Объявляет — const int32 CurrentSampleIndex = SourceInfo.CurrentFrameIndex * SourceInfo.NumSourceChannels;
267   Цикл — for (int32 Channel = 0; Channel < SourceInfo.NumSourceChannels; ++Channel)
269     Записывает в SourceInfo.CurrentFrameValues[Channel] значение AudioData[CurrentSampleIndex + Channel]
270     Записывает в SourceInfo.NextFrameValues[Channel] значение AudioData[NextSampleIndex + Channel]
273 Иначе
275   Цикл — for (int32 Channel = 0; Channel < SourceInfo.NumSourceChannels; ++Channel)
277     Записывает в SourceInfo.NextFrameValues[Channel] значение AudioData[NextSampleIndex + Channel]
```

<a id="sym-1181581"></a>

## Audio::FDecodingSoundSource::GetAudioBufferInternal

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 282 · function

```
void Audio::FDecodingSoundSource::GetAudioBufferInternal(const int32 InNumFrames,const int32 InNumChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 282–366

```
284 Ветка препроцессора — #if AUDIO_SOURCE_DECODER_DEBUG
285   Объявляет — int32 SampleIndex = 0;
286   Объявляет — float* OutAudioBufferPtr = OutAudioBuffer.GetData();
287   Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; ++FrameIndex)
289     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InNumChannels; ++ChannelIndex)
291       Записывает в OutAudioBufferPtr[SampleIndex++] значение SineTone[ChannelIndex].ProcessAudio()
294   Ветка препроцессора — #else
295     Объявляет — int32 SampleIndex = 0;
296     Объявляет — float* OutAudioBufferPtr = OutAudioBuffer.GetData();
297     Объявляет — float* CurrentFrameValuesPtr = SourceInfo.CurrentFrameValues.GetData();
298     Объявляет — float* NextFrameValuesPtr = SourceInfo.NextFrameValues.GetData();
300     Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; ++FrameIndex)
302       Если (SourceInfo.bIsLastBuffer)
304         Выходит из ближайшего цикла или switch — break;
307       Объявляет — bool bReadFrame = !SourceInfo.bHasStarted;
308       Записывает в SourceInfo.bHasStarted значение true
310       Цикл с условием — while (SourceInfo.CurrentFrameAlpha >= 1.0f)
312         Записывает в bReadFrame значение true
313         Операция — SourceInfo.CurrentFrameIndex++
314         Операция — SourceInfo.NumFramesRead++
315         Обновляет SourceInfo.CurrentFrameAlpha операцией -= с 1.0f
319       Если (!MixerSourceBuffer.IsValid())
321         Записывает в bReadFrame значение false
322         Записывает в SourceInfo.bIsLastBuffer значение true
323         Выходит из ближайшего цикла или switch — break;
327       Объявляет — const float CurrentAlpha = SourceInfo.CurrentFrameAlpha;
328       Объявляет — const float CurrentVolumeScale = SourceInfo.VolumeParam.Update();
330       Объявляет — const float CurrentPitchScale = SourceInfo.PitchParam.Update();
331       Обновляет SourceInfo.CurrentFrameAlpha операцией += с CurrentPitchScale
333       Если (bReadFrame)
335         Вызывает ReadFrame()
336         Если (SourceInfo.bIsLastBuffer)
338           Выходит из ближайшего цикла или switch — break;
343       Цикл — for (int32 Channel = 0; Channel < SourceInfo.NumSourceChannels; ++Channel)
345         Объявляет — const float CurrFrameValue = CurrentFrameValuesPtr[Channel];
346         Объявляет — const float NextFrameValue = NextFrameValuesPtr[Channel];
348         Записывает в OutAudioBufferPtr[SampleIndex++] значение CurrentVolumeScale * FMath::Lerp(CurrFrameValue, NextFrameValue, CurrentAlpha)
351       Операция — SourceInfo.NumFramesGenerated++
353       Если (SourceInfo.NumFramesGenerated >= SourceInfo.PitchResetFrame)
355         Записывает в SourceInfo.PitchResetFrame значение INDEX_NONE
356         Вызывает SourceInfo.PitchParam.Reset()
359       Если (SourceInfo.NumFramesGenerated >= SourceInfo.VolumeResetFrame)
361         Записывает в SourceInfo.VolumeResetFrame значение INDEX_NONE
362         Вызывает SourceInfo.VolumeParam.Reset()
```

<a id="sym-1181582"></a>

## Audio::FDecodingSoundSource::GetAudioBuffer

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 368 · function

```
bool Audio::FDecodingSoundSource::GetAudioBuffer(const int32 InNumFrames,const int32 InNumChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 368–430

```
370 Объявляет — FScopeTryLock Lock(&MixerSourceBufferCritSec);
372 Если (!bInitialized || !Lock.IsLocked())
374   Возвращает false
377 Вызывает OutAudioBuffer.Reset()
378 Вызывает OutAudioBuffer.AddZeroed(InNumFrames * InNumChannels)
380 Если (SourceInfo.bIsLastBuffer)
382   Возвращает false
385 Если (InNumChannels == SourceInfo.NumSourceChannels)
387   Вызывает GetAudioBufferInternal(InNumFrames, InNumChannels, OutAudioBuffer)
389 Иначе
392   Вызывает ScratchBuffer.Reset()
393   Вызывает ScratchBuffer.AddZeroed(InNumFrames * SourceInfo.NumSourceChannels)
395   Вызывает GetAudioBufferInternal(InNumFrames, InNumChannels, ScratchBuffer)
397   Объявляет — float* BufferPtr = OutAudioBuffer.GetData();
398   Объявляет — float* ScratchBufferPtr = ScratchBuffer.GetData();
400   Объявляет — int32 OutputSampleIndex = 0;
401   Объявляет — int32 InputSampleIndex = 0;
404   Если (InNumChannels == 2 && SourceInfo.NumSourceChannels == 1)
406     Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; ++FrameIndex, ++InputSampleIndex)
408       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InNumChannels; ++ChannelIndex)
410         Записывает в BufferPtr[OutputSampleIndex++] значение 0.5f * ScratchBufferPtr[InputSampleIndex]
415   Иначе
417     Вызывает check(InNumChannels == 1 && SourceInfo.NumSourceChannels == 2)
419     Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; ++FrameIndex, ++InputSampleIndex)
421       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InNumChannels; ++ChannelIndex)
423         Записывает в BufferPtr[OutputSampleIndex++] значение 0.5f * (ScratchBufferPtr[InputSampleIndex] + ScratchBufferPtr[InputSampleIndex + 1])
429 Возвращает true
```

<a id="sym-1181583"></a>

## Audio::FSoundSourceDecoder::FSoundSourceDecoder

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 432 · function

```
Audio::FSoundSourceDecoder::FSoundSourceDecoder()
```

AST · строки 432–437

```
433 Инициализирует — : AudioThreadId(0) , AudioDevice(nullptr) , SampleRate(0)
436 Пустое тело функции.
```

<a id="sym-1181584"></a>

## Audio::FSoundSourceDecoder::~FSoundSourceDecoder

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 439 · function

```
Audio::FSoundSourceDecoder::~FSoundSourceDecoder()
```

AST · строки 439–442

```
440 Пустое тело функции.
```

<a id="sym-1181585"></a>

## Audio::FSoundSourceDecoder::AddReferencedObjects

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 444 · function

```
void Audio::FSoundSourceDecoder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 444–464

```
446 Перебор — for (auto& Entry : PrecachingSources)
448   Объявляет — FSourceDecodeInit& DecodingSoundInitPtr = Entry.Value;
449   Вызывает Collector.AddReferencedObject(DecodingSoundInitPtr.SoundWave)
452 Перебор — for (auto& Entry : InitializingDecodingSources)
454   Объявляет — FDecodingSoundSourcePtr DecodingSoundSourcePtr = Entry.Value;
455   Вызывает Collector.AddReferencedObject(DecodingSoundSourcePtr->GetSoundWavePtr())
458 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
459 Перебор — for (auto& Entry : DecodingSources)
461   Объявляет — FDecodingSoundSourcePtr DecodingSoundSourcePtr = Entry.Value;
462   Вызывает Collector.AddReferencedObject(DecodingSoundSourcePtr->GetSoundWavePtr())
```

<a id="sym-1181586"></a>

## Audio::FSoundSourceDecoder::Init

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 466 · function

```
void Audio::FSoundSourceDecoder::Init(FAudioDevice * InAudioDevice,int32 InSampleRate)
```

AST · строки 466–470

```
468 Записывает в AudioDevice значение InAudioDevice
469 Записывает в SampleRate значение InSampleRate
```

<a id="sym-1181587"></a>

## Audio::FSoundSourceDecoder::CreateSourceHandle

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 472 · function

```
FDecodingSoundSourceHandle Audio::FSoundSourceDecoder::CreateSourceHandle(USoundWave * InSoundWave)
```

AST · строки 472–482

```
475 Объявляет — static int32 SoundWaveDecodingHandles = 0;
478 Объявляет — FDecodingSoundSourceHandle Handle;
479 Записывает в Handle.Id значение SoundWaveDecodingHandles++
480 Записывает в Handle.SoundWaveName значение InSoundWave->GetFName()
481 Возвращает Handle
```

<a id="sym-1181588"></a>

## Audio::FSoundSourceDecoder::EnqueueDecoderCommand

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 484 · function

```
void Audio::FSoundSourceDecoder::EnqueueDecoderCommand(TFunction<void ()> Command)
```

Передаёт управление CommandQueue.Enqueue с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает CommandQueue.Enqueue(Command)
```

<a id="sym-1181589"></a>

## Audio::FSoundSourceDecoder::PumpDecoderCommandQueue

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 489 · function

```
void Audio::FSoundSourceDecoder::PumpDecoderCommandQueue()
```

AST · строки 489–496

```
491 Объявляет — TFunction<void()> Command;
492 Цикл с условием — while (CommandQueue.Dequeue(Command))
494   Вызывает Command()
```

<a id="sym-1181590"></a>

## Audio::FSoundSourceDecoder::InitDecodingSourceInternal

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 498 · function

```
bool Audio::FSoundSourceDecoder::InitDecodingSourceInternal(const FSourceDecodeInit & InitData)
```

AST · строки 498–522

```
500 Объявляет — FDecodingSoundSourcePtr DecodingSoundWaveDataPtr = FDecodingSoundSourcePtr(new FDecodingSoundSource(AudioDevice, InitData));
502 Если (DecodingSoundWaveDataPtr->PreInit(SampleRate))
504   Вызывает DecodingSoundWaveDataPtr->SetForceSyncDecode(InitData.bForceSyncDecode)
505   Вызывает InitializingDecodingSources.Add(InitData.Handle.Id, DecodingSoundWaveDataPtr)
508   Вызывает EnqueueDecoderCommand([this, InitData, DecodingSoundWaveDataPtr]() { FScopeLock Lock(&DecodingSourcesCritSec); DecodingSources.Add(InitData.Handle.Id, DecodingSoundWaveDataPtr); UE_LOGF(LogAudioMixer, Verbose, "Decoding SoundWave '%ls' (Num Decoding: %d)", *InitData.Handle.SoundWaveName.ToString(), DecodingSources.Num()); })
517   Возвращает true
520 Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to initialize sound wave %ls.", InitData.SoundWave ? *InitData.SoundWave->GetName() : TEXT("Unset"))
521 Возвращает false
```

<a id="sym-1181591"></a>

## Audio::FSoundSourceDecoder::InitDecodingSourceInternal::__anonf1de43ab0102

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 509 · function

```
Audio::FSoundSourceDecoder::InitDecodingSourceInternal::__anonf1de43ab0102()
```

Лямбда AST · строки 509–515

```
508 Захват лямбды — [this, InitData, DecodingSoundWaveDataPtr]
510 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
511 Вызывает DecodingSources.Add(InitData.Handle.Id, DecodingSoundWaveDataPtr)
513 Вызывает UE_LOGF(LogAudioMixer, Verbose, "Decoding SoundWave '%ls' (Num Decoding: %d)", *InitData.Handle.SoundWaveName.ToString(), DecodingSources.Num())
```

<a id="sym-1181592"></a>

## Audio::FSoundSourceDecoder::InitDecodingSource

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 524 · function

```
bool Audio::FSoundSourceDecoder::InitDecodingSource(const FSourceDecodeInit & InitData)
```

AST · строки 524–572

```
526 Вызывает check(IsInAudioThread())
528 Если (InitData.SoundWave == nullptr)
530   Вызывает UE_LOGF(LogAudioMixer, Error, "Cannot Decode NULL SoundWave")
531   Возвращает false
534 Если (InitData.SoundWave->NumChannels == 0)
536   Вызывает UE_LOGF(LogAudioMixer, Error, "Cannot Decode invalid or corrupt sound wave %ls. NumChannels = 0", *InitData.SoundWave->GetName())
537   Возвращает false
540 Если (InitData.SoundWave->NumChannels <= 0 || InitData.SoundWave->NumChannels > 2)
542   Вызывает UE_LOGF(LogAudioMixer, Error, "Only supporting 1 or 2 channel decodes in sound source decoder.")
543   Возвращает false
547 Если (InitData.SoundWave->bIsSourceBus || InitData.SoundWave->bProcedural)
549   Вызывает UE_LOGF(LogAudioMixer, Warning, "Sound wave decoder does not support buses or procedural sounds.")
550   Возвращает false
554 Объявляет — const ESoundWavePrecacheState PrecacheState = InitData.SoundWave->GetPrecacheState();
555 Если (PrecacheState == ESoundWavePrecacheState::InProgress)
557   Если (!PrecachingSources.Contains(InitData.Handle.Id))
559     Вызывает PrecachingSources.Add(InitData.Handle.Id, InitData)
561   Возвращает true
563 Иначе
565   Если (PrecacheState == ESoundWavePrecacheState::NotStarted)
567     Вызывает AudioDevice->Precache(InitData.SoundWave, true, false, false)
569   Вызывает check(InitData.SoundWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
570   Возвращает InitDecodingSourceInternal(InitData)
```

<a id="sym-1181593"></a>

## Audio::FSoundSourceDecoder::RemoveDecodingSource

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 574 · function

```
void Audio::FSoundSourceDecoder::RemoveDecodingSource(const FDecodingSoundSourceHandle & Handle)
```

AST · строки 574–578

```
576 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
577 Вызывает DecodingSources.Remove(Handle.Id)
```

<a id="sym-1181594"></a>

## Audio::FSoundSourceDecoder::Reset

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 580 · function

```
void Audio::FSoundSourceDecoder::Reset()
```

AST · строки 580–589

```
582 Вызывает PumpDecoderCommandQueue()
584 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
586 Вызывает DecodingSources.Reset()
587 Вызывает InitializingDecodingSources.Reset()
588 Вызывает PrecachingSources.Reset()
```

<a id="sym-1181595"></a>

## Audio::FSoundSourceDecoder::SetSourcePitchScale

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 591 · function

```
void Audio::FSoundSourceDecoder::SetSourcePitchScale(const FDecodingSoundSourceHandle & Handle,float InPitchScale)
```

AST · строки 591–594

```
592 Пустое тело функции.
```

<a id="sym-1181596"></a>

## Audio::FSoundSourceDecoder::SetSourceVolumeScale

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 596 · function

```
void Audio::FSoundSourceDecoder::SetSourceVolumeScale(const FDecodingSoundSourceHandle & InHandle,float InVolumeScale)
```

AST · строки 596–605

```
598 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
599 Объявляет — FDecodingSoundSourcePtr* DecodingSoundWaveDataPtr = DecodingSources.Find(InHandle.Id);
600 Если (!DecodingSoundWaveDataPtr)
602   Завершает вызов без значения
604 Вызывает (*DecodingSoundWaveDataPtr)->SetVolumeScale(InVolumeScale)
```

<a id="sym-1181597"></a>

## Audio::FSoundSourceDecoder::Update

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 607 · function

```
void Audio::FSoundSourceDecoder::Update()
```

AST · строки 607–651

```
609 Вызывает check(IsInAudioThread())
611 Объявляет — TArray<int32> TempIds;
613 Перебор — for (auto& Entry : PrecachingSources)
615   Объявляет — int32 Id = Entry.Key;
616   Объявляет — FSourceDecodeInit& InitData = Entry.Value;
617   Если (InitData.SoundWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
619     Вызывает InitDecodingSourceInternal(InitData)
620     Вызывает TempIds.Add(Id)
625 Перебор — for (int32 Id : TempIds)
627   Вызывает PrecachingSources.Remove(Id)
630 Вызывает TempIds.Reset()
631 Перебор — for (auto& Entry : InitializingDecodingSources)
633   Объявляет — int32 Id = Entry.Key;
634   Объявляет — FDecodingSoundSourcePtr DecodingSoundSourcePtr = Entry.Value;
636   Если (DecodingSoundSourcePtr->IsReadyToInit())
638     Вызывает DecodingSoundSourcePtr->Init()
641     Вызывает TempIds.Add(Id)
646 Перебор — for (int32 Id : TempIds)
648   Вызывает InitializingDecodingSources.Remove(Id)
```

<a id="sym-1181598"></a>

## Audio::FSoundSourceDecoder::UpdateRenderThread

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 653 · function

```
void Audio::FSoundSourceDecoder::UpdateRenderThread()
```

Передаёт управление PumpDecoderCommandQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает PumpDecoderCommandQueue()
```

<a id="sym-1181599"></a>

## Audio::FSoundSourceDecoder::IsFinished

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 658 · function

```
bool Audio::FSoundSourceDecoder::IsFinished(const FDecodingSoundSourceHandle & InHandle) const
```

AST · строки 658–669

```
660 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
662 Объявляет — const FDecodingSoundSourcePtr* DecodingSoundWaveDataPtr = DecodingSources.Find(InHandle.Id);
663 Если (!DecodingSoundWaveDataPtr || !DecodingSoundWaveDataPtr->IsValid())
665   Возвращает true
668 Возвращает (*DecodingSoundWaveDataPtr)->IsFinished()
```

<a id="sym-1181600"></a>

## Audio::FSoundSourceDecoder::IsInitialized

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 671 · function

```
bool Audio::FSoundSourceDecoder::IsInitialized(const FDecodingSoundSourceHandle & InHandle) const
```

AST · строки 671–682

```
673 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
675 Объявляет — const FDecodingSoundSourcePtr* DecodingSoundWaveDataPtr = DecodingSources.Find(InHandle.Id);
676 Если (!DecodingSoundWaveDataPtr)
678   Возвращает true
681 Возвращает (*DecodingSoundWaveDataPtr)->IsInitialized()
```

<a id="sym-1181601"></a>

## Audio::FSoundSourceDecoder::GetSourceBuffer

Source/Runtime/AudioMixer/Private/SoundWaveDecoder.cpp, строка 685 · function

```
bool Audio::FSoundSourceDecoder::GetSourceBuffer(const FDecodingSoundSourceHandle & InHandle,const int32 NumOutFrames,const int32 NumOutChannels,FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 685–698

```
687 Вызывает check(InHandle.Id != INDEX_NONE)
688 Объявляет — FScopeLock Lock(&DecodingSourcesCritSec);
690 Объявляет — FDecodingSoundSourcePtr DecodingSoundWaveDataPtr = DecodingSources.FindRef(InHandle.Id);
691 Если (DecodingSoundWaveDataPtr.IsValid())
693   Вызывает DecodingSoundWaveDataPtr->GetAudioBuffer(NumOutFrames, NumOutChannels, OutAudioBuffer)
694   Возвращает true
697 Возвращает false
```

<a id="sym-1181602"></a>

## Audio::FAudioBusKey::FAudioBusKey

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 27 · function

```
Audio::FAudioBusKey::FAudioBusKey()
```

AST · строки 27–30

```
28 Инициализирует — : InstanceId(InstanceIdCounter++)
29 Пустое тело функции.
```

<a id="sym-1181603"></a>

## Audio::FAudioBusKey::FAudioBusKey

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 33 · function

```
Audio::FAudioBusKey::FAudioBusKey(uint32 InObjectId)
```

AST · строки 33–36

```
34 Инициализирует — : ObjectId(InObjectId)
35 Пустое тело функции.
```

<a id="sym-1181604"></a>

## Audio::FAudioBusKey::IsValid

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 38 · function

```
const bool Audio::FAudioBusKey::IsValid() const
```

AST · строки 38–41

```
40 Возвращает ObjectId != INDEX_NONE || InstanceId != INDEX_NONE
```

<a id="sym-1181605"></a>

## Audio::GetTypeHash

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 43 · function

```
uint32 Audio::GetTypeHash(const FAudioBusKey & Key)
```

Возвращает результат HashCombineFast с аргументами Key.ObjectId, Key.InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает HashCombineFast(Key.ObjectId, Key.InstanceId)
```

<a id="sym-1181606"></a>

## Audio::operator ==

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 48 · function

```
bool Audio::operator ==(const FAudioBusKey & InLHS,const FAudioBusKey & InRHS)
```

AST · строки 48–51

```
50 Возвращает (InLHS.ObjectId == InRHS.ObjectId) && (InLHS.InstanceId == InRHS.InstanceId)
```

<a id="sym-1181607"></a>

## Audio::operator !=

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 53 · function

```
bool Audio::operator !=(const FAudioBusKey & InLHS,const FAudioBusKey & InRHS)
```

AST · строки 53–56

```
55 Возвращает !(InLHS == InRHS)
```

<a id="sym-1181608"></a>

## UAudioBusSubsystem::UAudioBusSubsystem

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 73 · prototype

```
UAudioBusSubsystem::UAudioBusSubsystem()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179719)

<a id="sym-1181609"></a>

## UAudioBusSubsystem::~UAudioBusSubsystem

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 74 · prototype

```
UAudioBusSubsystem::~UAudioBusSubsystem()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181610"></a>

## UAudioBusSubsystem::ShouldCreateSubsystem

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 77 · prototype

```
bool UAudioBusSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179720)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-1181611"></a>

## UAudioBusSubsystem::Initialize

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 78 · prototype

```
void UAudioBusSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179721)

<a id="sym-1181612"></a>

## UAudioBusSubsystem::Deinitialize

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 79 · prototype

```
void UAudioBusSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179722)

<a id="sym-1181613"></a>

## UAudioBusSubsystem::StartAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 84 · prototype

```
void UAudioBusSubsystem::StartAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InNumChannels,bool bInIsAutomatic)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179723)

Комментарий исходника

```
Audio bus API from FMixerDevice
```

<a id="sym-1181614"></a>

## UAudioBusSubsystem::StartAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 86 · prototype

```
void UAudioBusSubsystem::StartAudioBus(Audio::FAudioBusKey InAudioBusKey,const FString & InAudioBusName,int32 InNumChannels,bool bInIsAutomatic)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179724)

<a id="sym-1181615"></a>

## UAudioBusSubsystem::StopAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 87 · prototype

```
void UAudioBusSubsystem::StopAudioBus(Audio::FAudioBusKey InAudioBusKey)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179727)

<a id="sym-1181616"></a>

## UAudioBusSubsystem::IsAudioBusActive

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 88 · prototype

```
bool UAudioBusSubsystem::IsAudioBusActive(Audio::FAudioBusKey InAudioBusKey) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179730)

<a id="sym-1181617"></a>

## UAudioBusSubsystem::AddPatchInputForAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 90 · prototype

```
Audio::FPatchInput UAudioBusSubsystem::AddPatchInputForAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InFrames,int32 InChannels,float InGain=1.f)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179731)

<a id="sym-1181618"></a>

## UAudioBusSubsystem::AddPatchOutputForAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 91 · prototype

```
Audio::FPatchOutputStrongPtr UAudioBusSubsystem::AddPatchOutputForAudioBus(Audio::FAudioBusKey InAudioBusKey,int32 InFrames,int32 InChannels,float InGain=1.f)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179732)

<a id="sym-1181619"></a>

## UAudioBusSubsystem::AddPatchInputForSoundAndAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 93 · prototype

```
Audio::FPatchInput UAudioBusSubsystem::AddPatchInputForSoundAndAudioBus(uint64 SoundInstanceID,Audio::FAudioBusKey AudioBusKey,int32 InFrames,int32 NumChannels,float InGain=1.f)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179733)

<a id="sym-1181620"></a>

## UAudioBusSubsystem::AddPatchOutputForSoundAndAudioBus

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 94 · prototype

```
Audio::FPatchOutputStrongPtr UAudioBusSubsystem::AddPatchOutputForSoundAndAudioBus(uint64 SoundInstanceID,Audio::FAudioBusKey AudioBusKey,int32 InFrames,int32 NumChannels,float InGain=1.f)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179734)

<a id="sym-1181621"></a>

## UAudioBusSubsystem::ConnectPatches

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 95 · prototype

```
void UAudioBusSubsystem::ConnectPatches(uint64 SoundInstanceID)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179736)

<a id="sym-1181622"></a>

## UAudioBusSubsystem::RemoveSound

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 96 · prototype

```
void UAudioBusSubsystem::RemoveSound(uint64 SoundInstanceID)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179737)

<a id="sym-1181623"></a>

## UAudioBusSubsystem::InitDefaultAudioBuses

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 98 · prototype

```
void UAudioBusSubsystem::InitDefaultAudioBuses()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179739)

<a id="sym-1181624"></a>

## UAudioBusSubsystem::ShutdownDefaultAudioBuses

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 99 · prototype

```
void UAudioBusSubsystem::ShutdownDefaultAudioBuses()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179740)

<a id="sym-1181625"></a>

## UAudioBusSubsystem::AddPendingConnection

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 127 · prototype

```
void UAudioBusSubsystem::AddPendingConnection(uint64 SoundInstanceID,FPendingConnection && PendingConnection)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179735)

<a id="sym-1181626"></a>

## UAudioBusSubsystem::ExtractPendingConnectionsIfReady

Source/Runtime/AudioMixer/Public/AudioBusSubsystem.h, строка 134 · prototype

```
TArray<FPendingConnection> UAudioBusSubsystem::ExtractPendingConnectionsIfReady(uint64 SoundInstanceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1181627"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAudioDefaultDeviceChanged,EAudioDeviceChangedRole,AudioDeviceRole,FString,DeviceId)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDefaultDeviceChanged,EAudioDeviceChangedRole,AudioDeviceRole,FString,DeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1181628"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 39 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAudioDeviceStateChanged,FString,DeviceId,EAudioDeviceChangedState,NewState)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDeviceStateChanged,FString,DeviceId,EAudioDeviceChangedState,NewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1181629"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 40 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAudioDeviceChange,FString,DeviceId)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDeviceChange,FString,DeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1181630"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 42 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioDefaultDeviceChangedNative,EAudioDeviceChangedRole,FString)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDefaultDeviceChangedNative,EAudioDeviceChangedRole,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1181631"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 43 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioDeviceStateChangedNative,FString,EAudioDeviceChangedState)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDeviceStateChangedNative,FString,EAudioDeviceChangedState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1181632"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioDeviceChangeNative,FString)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioDeviceChangeNative,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1181633"></a>

## UAudioDeviceNotificationSubsystem::~UAudioDeviceNotificationSubsystem

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 57 · prototype

```
UAudioDeviceNotificationSubsystem::~UAudioDeviceNotificationSubsystem()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181634"></a>

## UAudioDeviceNotificationSubsystem::Get

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 59 · function

```
UAudioDeviceNotificationSubsystem * UAudioDeviceNotificationSubsystem::Get()
```

AST · строки 59–59

```
59 Возвращает GEngine->GetEngineSubsystem<UAudioDeviceNotificationSubsystem>()
```

<a id="sym-1181635"></a>

## UAudioDeviceNotificationSubsystem::Initialize

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 62 · prototype

```
void UAudioDeviceNotificationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179741)

Комментарий исходника

```
~ Begin UEngineSubsystem Interface
```

<a id="sym-1181636"></a>

## UAudioDeviceNotificationSubsystem::Deinitialize

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 63 · prototype

```
void UAudioDeviceNotificationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179742)

<a id="sym-1181637"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 67 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDefaultCaptureDeviceChanged(const Audio::EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179743)

Комментарий исходника

```
~ Begin IAudioMixerDeviceChangedListener Interface
```

<a id="sym-1181638"></a>

## UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 68 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDefaultRenderDeviceChanged(const Audio::EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179745)

<a id="sym-1181639"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceAdded

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 69 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179747)

<a id="sym-1181640"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceRemoved

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 70 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179749)

<a id="sym-1181641"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceStateChanged

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 71 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDeviceStateChanged(const FString & DeviceId,const Audio::EAudioDeviceState InState,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179751)

<a id="sym-1181642"></a>

## UAudioDeviceNotificationSubsystem::OnDeviceSwitched

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 74 · prototype

```
void UAudioDeviceNotificationSubsystem::OnDeviceSwitched(const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179753)

<a id="sym-1181643"></a>

## UAudioDeviceNotificationSubsystem::GetDeviceChangedRole

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 114 · prototype

```
EAudioDeviceChangedRole UAudioDeviceNotificationSubsystem::GetDeviceChangedRole(Audio::EAudioDeviceRole InRole) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179755)

<a id="sym-1181644"></a>

## UAudioDeviceNotificationSubsystem::GetDeviceChangedState

Source/Runtime/AudioMixer/Public/AudioDeviceNotificationSubsystem.h, строка 115 · prototype

```
EAudioDeviceChangedState UAudioDeviceNotificationSubsystem::GetDeviceChangedState(Audio::EAudioDeviceState InState) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179756)

<a id="sym-1181645"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 23 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnSoundLoadComplete,const class USoundWave *,LoadedSoundWave,const bool,WasCancelled)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSoundLoadComplete,const class USoundWave *,LoadedSoundWave,const bool,WasCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1181646"></a>

## DataFormatAsString

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 54 · prototype

```
FString DataFormatAsString(EAudioMixerStreamDataFormatType type)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179759)

<a id="sym-1181647"></a>

## ToString

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 83 · function

```
const TCHAR * ToString(EAudioMixerChannelType InType)
```

AST · строки 83–110

```
85 Выбор ветви — switch (InType)
87   Ветка EAudioMixerChannelType::FrontLeft
87     Возвращает TEXT("FrontLeft")
88   Ветка EAudioMixerChannelType::FrontRight
88     Возвращает TEXT("FrontRight")
89   Ветка EAudioMixerChannelType::FrontCenter
89     Возвращает TEXT("FrontCenter")
90   Ветка EAudioMixerChannelType::LowFrequency
90     Возвращает TEXT("LowFrequency")
91   Ветка EAudioMixerChannelType::BackLeft
91     Возвращает TEXT("BackLeft")
92   Ветка EAudioMixerChannelType::BackRight
92     Возвращает TEXT("BackRight")
93   Ветка EAudioMixerChannelType::FrontLeftOfCenter
93     Возвращает TEXT("FrontLeftOfCenter")
94   Ветка EAudioMixerChannelType::FrontRightOfCenter
94     Возвращает TEXT("FrontRightOfCenter")
95   Ветка EAudioMixerChannelType::BackCenter
95     Возвращает TEXT("BackCenter")
96   Ветка EAudioMixerChannelType::SideLeft
96     Возвращает TEXT("SideLeft")
97   Ветка EAudioMixerChannelType::SideRight
97     Возвращает TEXT("SideRight")
98   Ветка EAudioMixerChannelType::TopCenter
98     Возвращает TEXT("TopCenter")
99   Ветка EAudioMixerChannelType::TopFrontLeft
99     Возвращает TEXT("TopFrontLeft")
100   Ветка EAudioMixerChannelType::TopFrontCenter
100     Возвращает TEXT("TopFrontCenter")
101   Ветка EAudioMixerChannelType::TopFrontRight
101     Возвращает TEXT("TopFrontRight")
102   Ветка EAudioMixerChannelType::TopBackLeft
102     Возвращает TEXT("TopBackLeft")
103   Ветка EAudioMixerChannelType::TopBackCenter
103     Возвращает TEXT("TopBackCenter")
104   Ветка EAudioMixerChannelType::TopBackRight
104     Возвращает TEXT("TopBackRight")
105   Ветка EAudioMixerChannelType::Unknown
105     Возвращает TEXT("Unknown")
107   Ветка default
108     Возвращает TEXT("UNSUPPORTED")
```

<a id="sym-1181648"></a>

## FSwapAudioOutputResult::FSwapAudioOutputResult

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 129 · prototype

```
GENERATED_USTRUCT_BODY () FSwapAudioOutputResult::FSwapAudioOutputResult()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181649"></a>

## FAudioOutputDeviceInfo::FAudioOutputDeviceInfo

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 152 · function

```
GENERATED_USTRUCT_BODY () FAudioOutputDeviceInfo::FAudioOutputDeviceInfo()
```

AST · строки 152–160

```
153 Инициализирует — : Name("") , DeviceId("") , NumChannels(0) , SampleRate(0) , Format(EAudioMixerStreamDataFormatType::Unknown) , bIsSystemDefault(true) , bIsCurrentDevice(false)
160 Пустое тело функции.
```

<a id="sym-1181650"></a>

## FAudioOutputDeviceInfo::FAudioOutputDeviceInfo

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 162 · prototype

```
FAudioOutputDeviceInfo::FAudioOutputDeviceInfo(const Audio::FAudioPlatformDeviceInfo & InDeviceInfo)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179757)

<a id="sym-1181651"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 200 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnAudioOutputDevicesObtained,const TArray<FAudioOutputDeviceInfo> &,AvailableDevices)
```

Явное объявление · строки 200–200

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioOutputDevicesObtained,const TArray<FAudioOutputDeviceInfo> &,AvailableDevices). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1181652"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 205 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnMainAudioOutputDeviceObtained,const FString &,CurrentDevice)
```

Явное объявление · строки 205–205

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMainAudioOutputDeviceObtained,const FString &,CurrentDevice). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1181653"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 210 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnCompletedDeviceSwap,const FSwapAudioOutputResult &,SwapResult)
```

Явное объявление · строки 210–210

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCompletedDeviceSwap,const FSwapAudioOutputResult &,SwapResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1181654"></a>

## UAudioMixerBlueprintLibrary::Conv_AudioOutputDeviceInfoToString

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 224 · prototype

```
FString UAudioMixerBlueprintLibrary::Conv_AudioOutputDeviceInfoToString(const FAudioOutputDeviceInfo & Info)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179758)

Комментарий исходника

```
Returns the device info in a human readable format
@param info - The audio device data to print
@return The data in a string format
```

<a id="sym-1181655"></a>

## UAudioMixerBlueprintLibrary::AddMasterSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 228 · prototype

```
void UAudioMixerBlueprintLibrary::AddMasterSubmixEffect(const UObject * WorldContextObject,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179760)

Комментарий исходника

```
Adds a submix effect preset to the master submix.
```

<a id="sym-1181656"></a>

## UAudioMixerBlueprintLibrary::RemoveMasterSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 232 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveMasterSubmixEffect(const UObject * WorldContextObject,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179761)

Комментарий исходника

```
Removes a submix effect preset from the master submix.
```

<a id="sym-1181657"></a>

## UAudioMixerBlueprintLibrary::ClearMasterSubmixEffects

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 236 · prototype

```
void UAudioMixerBlueprintLibrary::ClearMasterSubmixEffects(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179762)

Комментарий исходника

```
Clears all master submix effects.
```

<a id="sym-1181658"></a>

## UAudioMixerBlueprintLibrary::AddSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 240 · prototype

```
int32 UAudioMixerBlueprintLibrary::AddSubmixEffect(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179763)

Комментарий исходника

```
Adds a submix effect preset to the given submix at the end of its submix effect chain. Returns the number of submix effects.
```

<a id="sym-1181659"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectPreset

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 244 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectPreset(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179764)

<a id="sym-1181660"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 248 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffect(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179765)

Комментарий исходника

```
Removes all instances of a submix effect preset from the given submix.
```

<a id="sym-1181661"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectPresetAtIndex

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 252 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectPresetAtIndex(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,int32 SubmixChainIndex)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179766)

<a id="sym-1181662"></a>

## UAudioMixerBlueprintLibrary::RemoveSubmixEffectAtIndex

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 256 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveSubmixEffectAtIndex(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,int32 SubmixChainIndex)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179767)

Комментарий исходника

```
Removes the submix effect at the given submix chain index, if there is a submix effect at that index.
```

<a id="sym-1181663"></a>

## UAudioMixerBlueprintLibrary::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 260 · prototype

```
void UAudioMixerBlueprintLibrary::ReplaceSoundEffectSubmix(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179768)

<a id="sym-1181664"></a>

## UAudioMixerBlueprintLibrary::ReplaceSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 264 · prototype

```
void UAudioMixerBlueprintLibrary::ReplaceSubmixEffect(const UObject * WorldContextObject,USoundSubmix * InSoundSubmix,int32 SubmixChainIndex,USoundEffectSubmixPreset * SubmixEffectPreset)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179769)

Комментарий исходника

```
Replaces the submix effect at the given submix chain index, adds the effect if there is none at that index.
```

<a id="sym-1181665"></a>

## UAudioMixerBlueprintLibrary::ClearSubmixEffects

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 268 · prototype

```
void UAudioMixerBlueprintLibrary::ClearSubmixEffects(const UObject * WorldContextObject,USoundSubmix * SoundSubmix)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179770)

Комментарий исходника

```
Clears all submix effects on the given submix.
```

<a id="sym-1181666"></a>

## UAudioMixerBlueprintLibrary::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 272 · prototype

```
void UAudioMixerBlueprintLibrary::SetSubmixEffectChainOverride(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,TArray<USoundEffectSubmixPreset * > SubmixEffectPresetChain,float FadeTimeSec)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179771)

Комментарий исходника

```
Sets a submix effect chain override on the given submix. The effect chain will cross fade from the base effect chain or current override to the new override.
```

<a id="sym-1181667"></a>

## UAudioMixerBlueprintLibrary::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 276 · prototype

```
void UAudioMixerBlueprintLibrary::ClearSubmixEffectChainOverride(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,float FadeTimeSec)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179772)

Комментарий исходника

```
Clears all submix effect overrides on the given submix and returns it to the default effect chain.
```

<a id="sym-1181668"></a>

## UAudioMixerBlueprintLibrary::StartRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 280 · prototype

```
void UAudioMixerBlueprintLibrary::StartRecordingOutput(const UObject * WorldContextObject,float ExpectedDuration,USoundSubmix * SubmixToRecord=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179773)

Комментарий исходника

```
Start recording audio. By leaving the Submix To Record field blank, you can record the master output of the game.
```

<a id="sym-1181669"></a>

## UAudioMixerBlueprintLibrary::StopRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 284 · prototype

```
USoundWave * UAudioMixerBlueprintLibrary::StopRecordingOutput(const UObject * WorldContextObject,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundSubmix * SubmixToRecord=nullptr,USoundWave * ExistingSoundWaveToOverwrite=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179774)

Комментарий исходника

```
Stop recording audio. Path can be absolute, or relative (to the /Saved/BouncedWavFiles folder). By leaving the Submix To Record field blank, you can record the master output of the game.
```

<a id="sym-1181670"></a>

## UAudioMixerBlueprintLibrary::PauseRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 288 · prototype

```
void UAudioMixerBlueprintLibrary::PauseRecordingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToPause=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179776)

Комментарий исходника

```
Pause recording audio, without finalizing the recording to disk. By leaving the Submix To Record field blank, you can record the master output of the game.
```

<a id="sym-1181671"></a>

## UAudioMixerBlueprintLibrary::ResumeRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 292 · prototype

```
void UAudioMixerBlueprintLibrary::ResumeRecordingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToPause=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179777)

Комментарий исходника

```
Resume recording audio after pausing. By leaving the Submix To Pause field blank, you can record the master output of the game.
```

<a id="sym-1181672"></a>

## UAudioMixerBlueprintLibrary::StartAnalyzingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 296 · prototype

```
void UAudioMixerBlueprintLibrary::StartAnalyzingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToAnalyze=nullptr,EFFTSize FFTSize=EFFTSize::DefaultSize,EFFTPeakInterpolationMethod InterpolationMethod=EFFTPeakInterpolationMethod::Linear,EFFTWindowType WindowType=EFFTWindowType::Hann,float HopSize=0,EAudioSpectrumType SpectrumType=EAudioSpectrumType::MagnitudeSpectrum)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179778)

Комментарий исходника

```
Start spectrum analysis of the audio output. By leaving the Submix To Analyze blank, you can analyze the master output of the game.
```

<a id="sym-1181673"></a>

## UAudioMixerBlueprintLibrary::StopAnalyzingOutput

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 300 · prototype

```
void UAudioMixerBlueprintLibrary::StopAnalyzingOutput(const UObject * WorldContextObject,USoundSubmix * SubmixToStopAnalyzing=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179779)

Комментарий исходника

```
Stop spectrum analysis.
```

<a id="sym-1181674"></a>

## UAudioMixerBlueprintLibrary::MakeMusicalSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 311 · prototype

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakeMusicalSpectralAnalysisBandSettings(int32 InNumSemitones=60,EMusicalNoteName InStartingMusicalNote=EMusicalNoteName::C,int32 InStartingOctave=2,int32 InAttackTimeMsec=10,int32 InReleaseTimeMsec=10)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179780)

Комментарий исходника

```
Make an array of musically spaced bands with ascending frequency.

 @param InNumSemitones - The number of semitones to represent.
 @param InStartingMuiscalNote - The name of the first note in the array.
 @param InStartingOctave - The octave of the first note in the array.
 @param InAttackTimeMsec - The attack time (in milliseconds) to apply to each band's envelope tracker.
 @param InReleaseTimeMsec - The release time (in milliseconds) to apply to each band's envelope tracker.
```

<a id="sym-1181675"></a>

## UAudioMixerBlueprintLibrary::MakeFullSpectrumSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 322 · prototype

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakeFullSpectrumSpectralAnalysisBandSettings(int32 InNumBands=30,float InMinimumFrequency=40.f,float InMaximumFrequency=16000.f,int32 InAttackTimeMsec=10,int32 InReleaseTimeMsec=10)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179781)

Комментарий исходника

```
Make an array of logarithmically spaced bands. 

 @param InNumBands - The number of bands to used to represent the spectrum.
 @param InMinimumFrequency - The center frequency of the first band.
 @param InMaximumFrequency - The center frequency of the last band.
 @param InAttackTimeMsec - The attack time (in milliseconds) to apply to each band's envelope tracker.
 @param InReleaseTimeMsec - The release time (in milliseconds) to apply to each band's envelope tracker.
```

<a id="sym-1181676"></a>

## UAudioMixerBlueprintLibrary::MakePresetSpectralAnalysisBandSettings

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 332 · prototype

```
TArray<FSoundSubmixSpectralAnalysisBandSettings> UAudioMixerBlueprintLibrary::MakePresetSpectralAnalysisBandSettings(EAudioSpectrumBandPresetType InBandPresetType,int32 InNumBands=10,int32 InAttackTimeMsec=10,int32 InReleaseTimeMsec=10)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179782)

Комментарий исходника

```
Make an array of bands which span the frequency range of a given EAudioSpectrumBandPresetType. 

 @param InBandPresetType - The type audio content which the bands encompass.
 @param InNumBands - The number of bands used to represent the spectrum.
 @param InAttackTimeMsec - The attack time (in milliseconds) to apply to each band's envelope tracker.
 @param InReleaseTimeMsec - The release time (in milliseconds) to apply to each band's envelope tracker.
```

<a id="sym-1181677"></a>

## UAudioMixerBlueprintLibrary::GetMagnitudeForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 336 · prototype

```
void UAudioMixerBlueprintLibrary::GetMagnitudeForFrequencies(const UObject * WorldContextObject,const TArray<float> & Frequencies,TArray<float> & Magnitudes,USoundSubmix * SubmixToAnalyze=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179783)

Комментарий исходника

```
Retrieve the magnitudes for the given frequencies.
```

<a id="sym-1181678"></a>

## UAudioMixerBlueprintLibrary::GetPhaseForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 340 · prototype

```
void UAudioMixerBlueprintLibrary::GetPhaseForFrequencies(const UObject * WorldContextObject,const TArray<float> & Frequencies,TArray<float> & Phases,USoundSubmix * SubmixToAnalyze=nullptr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179784)

Комментарий исходника

```
Retrieve the phases for the given frequencies.
```

<a id="sym-1181679"></a>

## UAudioMixerBlueprintLibrary::AddSourceEffectToPresetChain

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 344 · prototype

```
void UAudioMixerBlueprintLibrary::AddSourceEffectToPresetChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,FSourceEffectChainEntry Entry)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179785)

Комментарий исходника

```
Adds source effect entry to preset chain. Only effects the instance of the preset chain
```

<a id="sym-1181680"></a>

## UAudioMixerBlueprintLibrary::RemoveSourceEffectFromPresetChain

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 348 · prototype

```
void UAudioMixerBlueprintLibrary::RemoveSourceEffectFromPresetChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179786)

Комментарий исходника

```
Removes source effect entry from preset chain. Only affects the instance of preset chain.
```

<a id="sym-1181681"></a>

## UAudioMixerBlueprintLibrary::SetBypassSourceEffectChainEntry

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 352 · prototype

```
void UAudioMixerBlueprintLibrary::SetBypassSourceEffectChainEntry(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain,int32 EntryIndex,bool bBypassed)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179787)

Комментарий исходника

```
Set whether or not to bypass the effect at the source effect chain index.
```

<a id="sym-1181682"></a>

## UAudioMixerBlueprintLibrary::GetNumberOfEntriesInSourceEffectChain

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 356 · prototype

```
int32 UAudioMixerBlueprintLibrary::GetNumberOfEntriesInSourceEffectChain(const UObject * WorldContextObject,USoundEffectSourcePresetChain * PresetChain)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179788)

Комментарий исходника

```
Returns the number of effect chain entries in the given source effect chain.
```

<a id="sym-1181683"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundForPlayback

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 360 · prototype

```
void UAudioMixerBlueprintLibrary::PrimeSoundForPlayback(USoundWave * SoundWave,const FOnSoundLoadComplete OnLoadCompletion)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179789)

Комментарий исходника

```
Begin loading a sound into the cache so that it can be played immediately.
```

<a id="sym-1181684"></a>

## UAudioMixerBlueprintLibrary::PrimeSoundCueForPlayback

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 364 · prototype

```
void UAudioMixerBlueprintLibrary::PrimeSoundCueForPlayback(USoundCue * SoundCue)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179792)

Комментарий исходника

```
Begin loading any sounds referenced by a sound cue into the cache so that it can be played immediately.
```

<a id="sym-1181685"></a>

## UAudioMixerBlueprintLibrary::TrimAudioCache

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 368 · prototype

```
float UAudioMixerBlueprintLibrary::TrimAudioCache(float InMegabytesToFree)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179793)

Комментарий исходника

```
Trim memory used by the audio cache. Returns the number of megabytes freed.
```

<a id="sym-1181686"></a>

## UAudioMixerBlueprintLibrary::StartAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 372 · prototype

```
void UAudioMixerBlueprintLibrary::StartAudioBus(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179794)

Комментарий исходника

```
Starts the given audio bus.
```

<a id="sym-1181687"></a>

## UAudioMixerBlueprintLibrary::StopAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 376 · prototype

```
void UAudioMixerBlueprintLibrary::StopAudioBus(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179795)

Комментарий исходника

```
Stops the given audio bus.
```

<a id="sym-1181688"></a>

## UAudioMixerBlueprintLibrary::IsAudioBusActive

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 380 · prototype

```
bool UAudioMixerBlueprintLibrary::IsAudioBusActive(const UObject * WorldContextObject,UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179796)

Комментарий исходника

```
Queries if the given audio bus is active (and audio can be mixed to it).
```

<a id="sym-1181689"></a>

## UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 384 · prototype

```
void UAudioMixerBlueprintLibrary::RegisterAudioBusToSubmix(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179797)

Комментарий исходника

```
Registers an audio bus to a submix so the submix output can be routed to the audiobus.
```

<a id="sym-1181690"></a>

## UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 388 · prototype

```
void UAudioMixerBlueprintLibrary::UnregisterAudioBusFromSubmix(const UObject * WorldContextObject,USoundSubmix * SoundSubmix,UAudioBus * AudioBus)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179799)

Комментарий исходника

```
Unregisters an audio bus that could have been registered to a submix.
```

<a id="sym-1181691"></a>

## UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 395 · prototype

```
void UAudioMixerBlueprintLibrary::GetAvailableAudioOutputDevices(const UObject * WorldContextObject,const FOnAudioOutputDevicesObtained & OnObtainDevicesEvent)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179801)

Комментарий исходника

```
Gets information about all audio output devices available in the system
@param OnObtainDevicesEvent - the event to fire when the audio endpoint devices have been retrieved
```

<a id="sym-1181692"></a>

## UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 402 · prototype

```
void UAudioMixerBlueprintLibrary::GetCurrentAudioOutputDeviceName(const UObject * WorldContextObject,const FOnMainAudioOutputDeviceObtained & OnObtainCurrentDeviceEvent)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179805)

Комментарий исходника

```
Gets information about the currently used audio output device
@param OnObtainCurrentDeviceEvent - the event to fire when the audio endpoint devices have been retrieved
```

<a id="sym-1181693"></a>

## UAudioMixerBlueprintLibrary::SwapAudioOutputDevice

Source/Runtime/AudioMixer/Public/AudioMixerBlueprintLibrary.h, строка 410 · prototype

```
void UAudioMixerBlueprintLibrary::SwapAudioOutputDevice(const UObject * WorldContextObject,const FString & NewDeviceId,const FOnCompletedDeviceSwap & OnCompletedDeviceSwap)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179808)

Комментарий исходника

```
Hotswaps to the requested audio output device
@param NewDeviceId - the device Id to swap to
@param OnCompletedDeviceSwap - the event to fire when the audio endpoint devices have been retrieved
```

<a id="sym-1181694"></a>

## Audio::FSendFilterSettings::FSendFilterSettings

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 30 · prototype

```
Audio::FSendFilterSettings::FSendFilterSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1181695"></a>

## Audio::FSendFilterSettings::FSendFilterSettings

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 31 · function

```
Audio::FSendFilterSettings::FSendFilterSettings(bool bInEnableLPF,bool bInEnableHPF,float InLpfCutoff,float InHpfCutoff)
```

AST · строки 31–36

```
32 Инициализирует — : LpfCutoff(InLpfCutoff), HpfCutoff(InHpfCutoff)
34 Записывает в bEnableLPF значение bInEnableLPF
35 Записывает в bEnableHPF значение bInEnableHPF
```

<a id="sym-1181696"></a>

## Audio::FSendFilterSettings::IsFiltering

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 38 · function

```
bool Audio::FSendFilterSettings::IsFiltering() const
```

AST · строки 38–38

```
38 Возвращает bEnableLPF || bEnableHPF
```

<a id="sym-1181697"></a>

## Audio::FSendFilterSettings::HasChanged

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 42 · function

```
bool Audio::FSendFilterSettings::HasChanged(const FSendFilterSettings & Other) const
```

AST · строки 42–48

```
44 Возвращает bEnableLPF != Other.bEnableLPF || bEnableHPF != Other.bEnableHPF || (bEnableLPF && !FMath::IsNearlyEqual(LpfCutoff, Other.LpfCutoff)) || (bEnableHPF && !FMath::IsNearlyEqual(HpfCutoff, Other.HpfCutoff))
```

<a id="sym-1181698"></a>

## Audio::FMixerAudioBus::FMixerAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 72 · prototype

```
Audio::FMixerAudioBus::FMixerAudioBus(FMixerSourceManager * SourceManager,bool bInIsAutomatic,int32 InNumChannels,const FAudioBusKey InBusKey)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179855)

Комментарий исходника

```
Creates an audio bus.
SourceManager		The owning source manager object.
bInIsAutomatic	Whether or not this audio bus was created automatically via source buses.
InNumChannels	The number of channels of the source bus.
InBusKey         The unique key used to identify this bus.
```

<a id="sym-1181699"></a>

## Audio::FMixerAudioBus::~FMixerAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 74 · prototype

```
Audio::FMixerAudioBus::~FMixerAudioBus()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179856)

<a id="sym-1181700"></a>

## Audio::FMixerAudioBus::AddNewPatchOutput

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 77 · prototype

```
void Audio::FMixerAudioBus::AddNewPatchOutput(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179869)

Комментарий исходника

```
Allow anybody to add a pre-existing patch output object to the audio bus
```

<a id="sym-1181701"></a>

## Audio::FMixerAudioBus::AddNewPatchInput

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 80 · prototype

```
void Audio::FMixerAudioBus::AddNewPatchInput(const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179870)

Комментарий исходника

```
Allow anybody to write audio into this audio bus from any thread.
```

<a id="sym-1181702"></a>

## Audio::FMixerAudioBus::RemovePatchInput

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 83 · prototype

```
void Audio::FMixerAudioBus::RemovePatchInput(const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179871)

Комментарий исходника

```
Allow anybody to write audio into this audio bus from any thread.
```

<a id="sym-1181703"></a>

## Audio::FMixerAudioBus::SetAutomatic

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 88 · function

```
void Audio::FMixerAudioBus::SetAutomatic(bool bInIsAutomatic)
```

Выполняет присваивание bIsAutomatic из bInIsAutomatic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в bIsAutomatic значение bInIsAutomatic
```

<a id="sym-1181704"></a>

## Audio::FMixerAudioBus::IsAutomatic

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 91 · function

```
bool Audio::FMixerAudioBus::IsAutomatic() const
```

AST · строки 91–91

```
91 Возвращает bIsAutomatic
```

<a id="sym-1181705"></a>

## Audio::FMixerAudioBus::GetNumChannels

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 94 · function

```
int32 Audio::FMixerAudioBus::GetNumChannels() const
```

AST · строки 94–94

```
94 Возвращает NumChannels
```

<a id="sym-1181706"></a>

## Audio::FMixerAudioBus::Update

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 97 · prototype

```
void Audio::FMixerAudioBus::Update()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179858)

Комментарий исходника

```
Update the mixer bus after a render block
```

<a id="sym-1181707"></a>

## Audio::FMixerAudioBus::AddInstanceId

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 100 · prototype

```
void Audio::FMixerAudioBus::AddInstanceId(const int32 InSourceInstanceId,const uint32 WaveInstancePlayOrder,int32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179859)

Комментарий исходника

```
Adds a source id for instances of this bus
```

<a id="sym-1181708"></a>

## Audio::FMixerAudioBus::RemoveInstanceId

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 103 · prototype

```
bool Audio::FMixerAudioBus::RemoveInstanceId(const int32 InSourceId,const uint32 WaveInstancePlayOrder)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179860)

Комментарий исходника

```
Removes the source id from this bus. Returns true if there are no more instances or sends.
```

<a id="sym-1181709"></a>

## Audio::FMixerAudioBus::AddSend

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 106 · prototype

```
void Audio::FMixerAudioBus::AddSend(EBusSendType BusSendType,const FAudioBusSend & InBusSend)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179861)

Комментарий исходника

```
Adds a bus send to the bus
```

<a id="sym-1181710"></a>

## Audio::FMixerAudioBus::RemoveSend

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 109 · prototype

```
bool Audio::FMixerAudioBus::RemoveSend(EBusSendType BusSendType,const int32 InSourceId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179862)

Комментарий исходника

```
Removes the source instance from this bus's send list
```

<a id="sym-1181711"></a>

## Audio::FMixerAudioBus::GetCurrentBusBuffer

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 112 · prototype

```
const float * Audio::FMixerAudioBus::GetCurrentBusBuffer() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179867)

Комментарий исходника

```
Gets the current mixed bus buffer
```

<a id="sym-1181712"></a>

## Audio::FMixerAudioBus::GetPreviousBusBuffer

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 115 · prototype

```
const float * Audio::FMixerAudioBus::GetPreviousBusBuffer() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179868)

Комментарий исходника

```
Gets the previous mixed bus buffer
```

<a id="sym-1181713"></a>

## Audio::FMixerAudioBus::MixBuffer

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 118 · prototype

```
void Audio::FMixerAudioBus::MixBuffer()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179863)

Комментарий исходника

```
Compute the mixed buffer
```

<a id="sym-1181714"></a>

## Audio::FMixerAudioBus::CopyCurrentBuffer

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 121 · prototype

```
void Audio::FMixerAudioBus::CopyCurrentBuffer(Audio::FAlignedFloatBuffer & InChannelMap,int32 InNumOutputChannels,FAlignedFloatBuffer & OutBuffer,int32 NumOutputFrames) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179865)

Комментарий исходника

```
Copies the current internal buffer to a provided output buffer. Only supports mono or stereo input/output formats.
```

<a id="sym-1181715"></a>

## Audio::FMixerAudioBus::CopyCurrentBuffer

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 122 · prototype

```
void Audio::FMixerAudioBus::CopyCurrentBuffer(int32 InNumOutputChannels,FAlignedFloatBuffer & OutBuffer,int32 NumOutputFrames) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179866)

<a id="sym-1181716"></a>

## Audio::FMixerAudioBus::SetNumOutputChannels

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 125 · prototype

```
void Audio::FMixerAudioBus::SetNumOutputChannels(int32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179857)

Комментарий исходника

```
If this bus was constructed before
```

<a id="sym-1181717"></a>

## Audio::FMixerAudioBus::DoRenderStep

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 128 · prototype

```
void Audio::FMixerAudioBus::DoRenderStep()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179872)

Комментарий исходника

```
IAudioMixerRenderStep interface
```

<a id="sym-1181718"></a>

## Audio::FMixerAudioBus::GetRenderStepName

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 129 · prototype

```
const TCHAR * Audio::FMixerAudioBus::GetRenderStepName()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179873)

<a id="sym-1181719"></a>

## Audio::FMixerAudioBus::StartEnvelopeFollower

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 132 · prototype

```
bool Audio::FMixerAudioBus::StartEnvelopeFollower(const float InAttackTime,const float InReleaseTime,const float InSampleRate)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179874)

<a id="sym-1181720"></a>

## Audio::FMixerAudioBus::StopEnvelopeFollower

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 133 · prototype

```
bool Audio::FMixerAudioBus::StopEnvelopeFollower()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179875)

<a id="sym-1181721"></a>

## Audio::FMixerAudioBus::ProcessEnvelopeFollower

Source/Runtime/AudioMixer/Public/AudioMixerBus.h, строка 134 · prototype

```
void Audio::FMixerAudioBus::ProcessEnvelopeFollower(const float * InBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179876)

<a id="sym-1181722"></a>

## Audio::FAudioThreadTimingData::FAudioThreadTimingData

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 72 · function

```
Audio::FAudioThreadTimingData::FAudioThreadTimingData()
```

AST · строки 72–77

```
73 Инициализирует — : StartTime(0.0) , AudioThreadTime(0.0) , AudioRenderThreadTime(0.0) , AudioThreadTimeJitterDelta(0.05)
77 Пустое тело функции.
```

<a id="sym-1181723"></a>

## Audio::FAudioClockTimingData::GetInterpolatedAudioClock

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 87 · prototype

```
double Audio::FAudioClockTimingData::GetInterpolatedAudioClock(const double InAudioClock,const double InAudioClockDelta) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180117)

Комментарий исходника

```
Interpolates the given clock based on the amount of platform time that has passed since last update
```

<a id="sym-1181724"></a>

## Audio::FSubmixMap::Add

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 110 · prototype

```
void Audio::FSubmixMap::Add(const FObjectId InObjectId,FMixerSubmixPtr InMixerSubmix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1181725"></a>

## Audio::FSubmixMap::Iterate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 111 · prototype

```
void Audio::FSubmixMap::Iterate(FIterFunc InFunction)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179890)

<a id="sym-1181726"></a>

## Audio::FSubmixMap::FindRef

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 112 · prototype

```
FMixerSubmixPtr Audio::FSubmixMap::FindRef(FObjectId InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1181727"></a>

## Audio::FSubmixMap::Remove

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 113 · prototype

```
int32 Audio::FSubmixMap::Remove(const FObjectId InObjectId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1181728"></a>

## Audio::FSubmixMap::Reset

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 114 · prototype

```
void Audio::FSubmixMap::Reset()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179893)

<a id="sym-1181729"></a>

## Audio::FSubmixMap::GetKeys

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 115 · prototype

```
TSet<FSubmixMap::FObjectId> Audio::FSubmixMap::GetKeys() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179894)

<a id="sym-1181730"></a>

## Audio::FMixerDevice::FMixerDevice

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 128 · prototype

```
Audio::FMixerDevice::FMixerDevice(IAudioMixerPlatformInterface * InAudioMixerPlatform)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179905)

<a id="sym-1181731"></a>

## Audio::FMixerDevice::~FMixerDevice

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 129 · prototype

```
Audio::FMixerDevice::~FMixerDevice()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179906)

<a id="sym-1181732"></a>

## Audio::FMixerDevice::UpdateDeviceDeltaTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 132 · prototype

```
void Audio::FMixerDevice::UpdateDeviceDeltaTime()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179955)

Комментарий исходника

```
~ Begin FAudioDevice
```

<a id="sym-1181733"></a>

## Audio::FMixerDevice::GetAudioDeviceList

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 133 · prototype

```
void Audio::FMixerDevice::GetAudioDeviceList(TArray<FString> & OutAudioDeviceNames) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179956)

<a id="sym-1181734"></a>

## Audio::FMixerDevice::InitializeHardware

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 134 · prototype

```
bool Audio::FMixerDevice::InitializeHardware()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179957)

<a id="sym-1181735"></a>

## Audio::FMixerDevice::FadeIn

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 135 · prototype

```
void Audio::FMixerDevice::FadeIn()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179958)

<a id="sym-1181736"></a>

## Audio::FMixerDevice::FadeOut

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 136 · prototype

```
void Audio::FMixerDevice::FadeOut()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179959)

<a id="sym-1181737"></a>

## Audio::FMixerDevice::TeardownHardware

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 137 · prototype

```
void Audio::FMixerDevice::TeardownHardware()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179960)

<a id="sym-1181738"></a>

## Audio::FMixerDevice::UpdateHardwareTiming

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 138 · prototype

```
void Audio::FMixerDevice::UpdateHardwareTiming()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179961)

<a id="sym-1181739"></a>

## Audio::FMixerDevice::UpdateGameThread

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 139 · prototype

```
void Audio::FMixerDevice::UpdateGameThread()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179962)

<a id="sym-1181740"></a>

## Audio::FMixerDevice::UpdateHardware

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 140 · prototype

```
void Audio::FMixerDevice::UpdateHardware()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179963)

<a id="sym-1181741"></a>

## Audio::FMixerDevice::GetAudioTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 141 · prototype

```
double Audio::FMixerDevice::GetAudioTime() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179965)

<a id="sym-1181742"></a>

## Audio::FMixerDevice::GetInterpolatedAudioClock

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 142 · prototype

```
double Audio::FMixerDevice::GetInterpolatedAudioClock() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179966)

<a id="sym-1181743"></a>

## Audio::FMixerDevice::CreateEffectsManager

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 143 · prototype

```
FAudioEffectsManager * Audio::FMixerDevice::CreateEffectsManager()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179967)

<a id="sym-1181744"></a>

## Audio::FMixerDevice::CreateSoundSource

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 144 · prototype

```
FSoundSource * Audio::FMixerDevice::CreateSoundSource()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179968)

<a id="sym-1181745"></a>

## Audio::FMixerDevice::HasCompressedAudioInfoClass

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 145 · prototype

```
bool Audio::FMixerDevice::HasCompressedAudioInfoClass(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179969)

<a id="sym-1181746"></a>

## Audio::FMixerDevice::ValidateAPICall

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 146 · prototype

```
bool Audio::FMixerDevice::ValidateAPICall(const TCHAR * Function,uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179970)

<a id="sym-1181747"></a>

## Audio::FMixerDevice::Exec

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 148 · prototype

```
bool Audio::FMixerDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179971)

<a id="sym-1181748"></a>

## Audio::FMixerDevice::CountBytes

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 150 · prototype

```
void Audio::FMixerDevice::CountBytes(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179972)

<a id="sym-1181749"></a>

## Audio::FMixerDevice::IsExernalBackgroundSoundActive

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 151 · prototype

```
bool Audio::FMixerDevice::IsExernalBackgroundSoundActive()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179973)

<a id="sym-1181750"></a>

## Audio::FMixerDevice::ResumeContext

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 152 · prototype

```
void Audio::FMixerDevice::ResumeContext()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179974)

<a id="sym-1181751"></a>

## Audio::FMixerDevice::SuspendContext

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 153 · prototype

```
void Audio::FMixerDevice::SuspendContext()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179975)

<a id="sym-1181752"></a>

## Audio::FMixerDevice::EnableDebugAudioOutput

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 154 · prototype

```
void Audio::FMixerDevice::EnableDebugAudioOutput()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179976)

<a id="sym-1181753"></a>

## Audio::FMixerDevice::GetPlatformSettings

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 155 · prototype

```
FAudioPlatformSettings Audio::FMixerDevice::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179987)

<a id="sym-1181754"></a>

## Audio::FMixerDevice::RegisterSoundSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 156 · prototype

```
void Audio::FMixerDevice::RegisterSoundSubmix(USoundSubmixBase * SoundSubmix,bool bInit=true)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180054)

<a id="sym-1181755"></a>

## Audio::FMixerDevice::UnregisterSoundSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 157 · prototype

```
void Audio::FMixerDevice::UnregisterSoundSubmix(const USoundSubmixBase * SoundSubmix,const bool bReparentChildren)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180058)

<a id="sym-1181756"></a>

## Audio::FMixerDevice::GetNumActiveSources

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 159 · prototype

```
int32 Audio::FMixerDevice::GetNumActiveSources() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180070)

<a id="sym-1181757"></a>

## Audio::FMixerDevice::UpdateSourceEffectChain

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 162 · prototype

```
void Audio::FMixerDevice::UpdateSourceEffectChain(const uint32 SourceEffectChainId,const TArray<FSourceEffectChainEntry> & SourceEffectChain,const bool bPlayEffectChainTails)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180018)

Комментарий исходника

```
Updates the source effect chain (using unique object id).
```

<a id="sym-1181758"></a>

## Audio::FMixerDevice::GetCurrentSourceEffectChain

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 163 · prototype

```
bool Audio::FMixerDevice::GetCurrentSourceEffectChain(const uint32 SourceEffectChainId,TArray<FSourceEffectChainEntry> & OutCurrentSourceEffectChainEntries)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180045)

<a id="sym-1181759"></a>

## Audio::FMixerDevice::UpdateSubmixProperties

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 166 · prototype

```
void Audio::FMixerDevice::UpdateSubmixProperties(USoundSubmixBase * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180020)

Комментарий исходника

```
Submix dry/wet settings
```

<a id="sym-1181760"></a>

## Audio::FMixerDevice::SetSubmixWetDryLevel

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 167 · prototype

```
void Audio::FMixerDevice::SetSubmixWetDryLevel(USoundSubmix * InSoundSubmix,float InOutputVolume,float InWetLevel,float InDryLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180022)

<a id="sym-1181761"></a>

## Audio::FMixerDevice::SetSubmixOutputVolume

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 168 · prototype

```
void Audio::FMixerDevice::SetSubmixOutputVolume(USoundSubmix * InSoundSubmix,float InOutputVolume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180025)

<a id="sym-1181762"></a>

## Audio::FMixerDevice::SetSubmixWetLevel

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 169 · prototype

```
void Audio::FMixerDevice::SetSubmixWetLevel(USoundSubmix * InSoundSubmix,float InWetLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180028)

<a id="sym-1181763"></a>

## Audio::FMixerDevice::SetSubmixDryLevel

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 170 · prototype

```
void Audio::FMixerDevice::SetSubmixDryLevel(USoundSubmix * InSoundSubmix,float InDryLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180031)

<a id="sym-1181764"></a>

## Audio::FMixerDevice::SetSubmixAutoDisable

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 173 · prototype

```
void Audio::FMixerDevice::SetSubmixAutoDisable(USoundSubmix * InSoundSubmix,bool bInAutoDisable)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180034)

Комментарий исходника

```
Submix auto-disable setteings
```

<a id="sym-1181765"></a>

## Audio::FMixerDevice::SetSubmixAutoDisableTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 174 · prototype

```
void Audio::FMixerDevice::SetSubmixAutoDisableTime(USoundSubmix * InSoundSubmix,float InDisableTime)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180037)

<a id="sym-1181766"></a>

## Audio::FMixerDevice::UpdateSubmixModulationSettings

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 177 · prototype

```
void Audio::FMixerDevice::UpdateSubmixModulationSettings(USoundSubmix * InSoundSubmix,const TSet<TObjectPtr<USoundModulatorBase>> & InOutputModulation,const TSet<TObjectPtr<USoundModulatorBase>> & InWetLevelModulation,const TSet<TObjectPtr<USoundModulatorBase>> & InDryLevelModulation)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180040)

Комментарий исходника

```
Submix Modulation Settings
```

<a id="sym-1181767"></a>

## Audio::FMixerDevice::SetSubmixModulationBaseLevels

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 178 · prototype

```
void Audio::FMixerDevice::SetSubmixModulationBaseLevels(USoundSubmix * InSoundSubmix,float InVolumeModBase,float InWetModBase,float InDryModBase)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180042)

<a id="sym-1181768"></a>

## Audio::FMixerDevice::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 181 · prototype

```
void Audio::FMixerDevice::SetSubmixEffectChainOverride(USoundSubmix * InSoundSubmix,const TArray<FSoundEffectSubmixPtr> & InSubmixEffectPresetChain,float InFadeTimeSec)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180014)

Комментарий исходника

```
Submix effect chain override settings
```

<a id="sym-1181769"></a>

## Audio::FMixerDevice::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 182 · prototype

```
void Audio::FMixerDevice::ClearSubmixEffectChainOverride(USoundSubmix * InSoundSubmix,float InFadeTimeSec)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180016)

<a id="sym-1181770"></a>

## Audio::FMixerDevice::StartRecording

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 185 · prototype

```
void Audio::FMixerDevice::StartRecording(USoundSubmix * InSubmix,float ExpectedRecordingDuration)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180073)

Комментарий исходника

```
Submix recording callbacks:
```

<a id="sym-1181771"></a>

## Audio::FMixerDevice::StopRecording

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 186 · prototype

```
Audio::FAlignedFloatBuffer & Audio::FMixerDevice::StopRecording(USoundSubmix * InSubmix,float & OutNumChannels,float & OutSampleRate)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180075)

<a id="sym-1181772"></a>

## Audio::FMixerDevice::PauseRecording

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 188 · prototype

```
void Audio::FMixerDevice::PauseRecording(USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180076)

<a id="sym-1181773"></a>

## Audio::FMixerDevice::ResumeRecording

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 189 · prototype

```
void Audio::FMixerDevice::ResumeRecording(USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180078)

<a id="sym-1181774"></a>

## Audio::FMixerDevice::StartEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 192 · prototype

```
void Audio::FMixerDevice::StartEnvelopeFollowing(USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180080)

Комментарий исходника

```
Submix envelope following
```

<a id="sym-1181775"></a>

## Audio::FMixerDevice::StopEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 193 · prototype

```
void Audio::FMixerDevice::StopEnvelopeFollowing(USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180082)

<a id="sym-1181776"></a>

## Audio::FMixerDevice::AddEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 194 · prototype

```
void Audio::FMixerDevice::AddEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180084)

<a id="sym-1181777"></a>

## Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 195 · prototype

```
void Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180086)

<a id="sym-1181778"></a>

## Audio::FMixerDevice::StartSpectrumAnalysis

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 198 · prototype

```
void Audio::FMixerDevice::StartSpectrumAnalysis(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180088)

Комментарий исходника

```
Submix Spectrum Analysis
```

<a id="sym-1181779"></a>

## Audio::FMixerDevice::StopSpectrumAnalysis

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 199 · prototype

```
void Audio::FMixerDevice::StopSpectrumAnalysis(USoundSubmix * InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180090)

<a id="sym-1181780"></a>

## Audio::FMixerDevice::GetMagnitudesForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 200 · prototype

```
void Audio::FMixerDevice::GetMagnitudesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutMagnitudes)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180092)

<a id="sym-1181781"></a>

## Audio::FMixerDevice::GetPhasesForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 201 · prototype

```
void Audio::FMixerDevice::GetPhasesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutPhases)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180093)

<a id="sym-1181782"></a>

## Audio::FMixerDevice::AddSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 202 · prototype

```
void Audio::FMixerDevice::AddSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerDelegateSettings & InDelegateSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180094)

<a id="sym-1181783"></a>

## Audio::FMixerDevice::RemoveSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 203 · prototype

```
void Audio::FMixerDevice::RemoveSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180096)

<a id="sym-1181784"></a>

## Audio::FMixerDevice::RegisterSubmixBufferListener

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 206 · prototype

```
void Audio::FMixerDevice::RegisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> InSubmixBufferListener,USoundSubmix & InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180099)

Комментарий исходника

```
Submix buffer listener callbacks
```

<a id="sym-1181785"></a>

## Audio::FMixerDevice::UnregisterSubmixBufferListener

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 210 · prototype

```
void Audio::FMixerDevice::UnregisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> InSubmixBufferListener,USoundSubmix & InSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180101)

Комментарий исходника

```
This is optional, and should only be used to manually unregister before the ISubmixBufferListener is getting destroyed
(do not call this in the destructor of ISubmixBufferListener or derived classes)
```

<a id="sym-1181786"></a>

## Audio::FMixerDevice::AddPatchForSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 212 · prototype

```
FPatchOutputStrongPtr Audio::FMixerDevice::AddPatchForSubmix(uint32 InObjectId,float InPatchGain)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180105)

<a id="sym-1181787"></a>

## Audio::FMixerDevice::FlushExtended

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 214 · prototype

```
void Audio::FMixerDevice::FlushExtended(UWorld * WorldToFlush,bool bClearActivatedReverb)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180103)

<a id="sym-1181788"></a>

## Audio::FMixerDevice::FlushAudioRenderingCommands

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 215 · prototype

```
void Audio::FMixerDevice::FlushAudioRenderingCommands(bool bPumpSynchronously=false,bool bRenderThreadStopped=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180050)

<a id="sym-1181789"></a>

## Audio::FMixerDevice::IsNonRealtime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 218 · prototype

```
bool Audio::FMixerDevice::IsNonRealtime() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179952)

Комментарий исходника

```
Audio Device Properties
```

<a id="sym-1181790"></a>

## Audio::FMixerDevice::OnProcessAudioStream

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 223 · prototype

```
bool Audio::FMixerDevice::OnProcessAudioStream(FAlignedFloatBuffer & OutputBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179977)

Комментарий исходника

```
~ Begin IAudioMixer
```

<a id="sym-1181791"></a>

## Audio::FMixerDevice::OnAudioStreamShutdown

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 224 · prototype

```
void Audio::FMixerDevice::OnAudioStreamShutdown()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179979)

<a id="sym-1181792"></a>

## Audio::FMixerDevice::AddReferencedObjects

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 228 · prototype

```
void Audio::FMixerDevice::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179946)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-1181793"></a>

## Audio::FMixerDevice::GetReferencerName

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 229 · function

```
FString Audio::FMixerDevice::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "Audio::FMixerDevice". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает TEXT("Audio::FMixerDevice")
```

<a id="sym-1181794"></a>

## Audio::FMixerDevice::FindSubmixInstanceByObjectId

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 235 · prototype

```
FMixerSubmixPtr Audio::FMixerDevice::FindSubmixInstanceByObjectId(uint32 InObjectId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180062)

<a id="sym-1181795"></a>

## Audio::FMixerDevice::GetSubmixInstance

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 237 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetSubmixInstance(const USoundSubmixBase * SoundSubmix) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180063)

<a id="sym-1181796"></a>

## Audio::FMixerDevice::GetFactoryForSubmixInstance

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 242 · prototype

```
ISoundfieldFactory * Audio::FMixerDevice::GetFactoryForSubmixInstance(USoundSubmix * SoundSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180064)

Комментарий исходника

```
If SoundSubmix is a soundfield submix, this will return the factory used to encode
source audio to it's soundfield format.
Otherwise, returns nullptr.
```

<a id="sym-1181797"></a>

## Audio::FMixerDevice::GetFactoryForSubmixInstance

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 243 · prototype

```
ISoundfieldFactory * Audio::FMixerDevice::GetFactoryForSubmixInstance(FMixerSubmixWeakPtr & SoundSubmixPtr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180065)

<a id="sym-1181798"></a>

## Audio::FMixerDevice::CheckAudioThread

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 246 · prototype

```
void Audio::FMixerDevice::CheckAudioThread() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179947)

Комментарий исходника

```
Functions which check the thread it's called on and helps make sure functions are called from correct threads
```

<a id="sym-1181799"></a>

## Audio::FMixerDevice::CheckAudioRenderingThread

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 247 · prototype

```
void Audio::FMixerDevice::CheckAudioRenderingThread() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179950)

<a id="sym-1181800"></a>

## Audio::FMixerDevice::IsAudioRenderingThread

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 248 · prototype

```
bool Audio::FMixerDevice::IsAudioRenderingThread() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179951)

<a id="sym-1181801"></a>

## Audio::FMixerDevice::GetMixerSourceVoice

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 251 · prototype

```
FMixerSourceVoice * Audio::FMixerDevice::GetMixerSourceVoice()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180066)

Комментарий исходника

```
Public Functions
```

<a id="sym-1181802"></a>

## Audio::FMixerDevice::ReleaseMixerSourceVoice

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 252 · prototype

```
void Audio::FMixerDevice::ReleaseMixerSourceVoice(FMixerSourceVoice * InSourceVoice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180067)

<a id="sym-1181803"></a>

## Audio::FMixerDevice::GetNumSources

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 253 · prototype

```
int32 Audio::FMixerDevice::GetNumSources() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180068)

<a id="sym-1181804"></a>

## Audio::FMixerDevice::GetAudioLinkFactory

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 256 · prototype

```
IAudioLinkFactory * Audio::FMixerDevice::GetAudioLinkFactory() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180069)

Комментарий исходника

```
AudioLink
```

<a id="sym-1181805"></a>

## Audio::FMixerDevice::GetPlatformDeviceInfo

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 258 · function

```
const FAudioPlatformDeviceInfo & Audio::FMixerDevice::GetPlatformDeviceInfo() const
```

Границы Ctags · строки 258–258

```
258 Возвращает PlatformInfo
```

<a id="sym-1181806"></a>

## Audio::FMixerDevice::GetNumDeviceChannels

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 260 · function

```
int32 Audio::FMixerDevice::GetNumDeviceChannels() const
```

AST · строки 260–260

```
260 Возвращает PlatformInfo.NumChannels
```

<a id="sym-1181807"></a>

## Audio::FMixerDevice::GetNumDirectOutChannels

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 261 · function

```
int32 Audio::FMixerDevice::GetNumDirectOutChannels() const
```

AST · строки 261–261

```
261 Возвращает PlatformInfo.NumDirectOutChannels
```

<a id="sym-1181808"></a>

## Audio::FMixerDevice::GetNumOutputFrames

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 263 · function

```
int32 Audio::FMixerDevice::GetNumOutputFrames() const
```

AST · строки 263–263

```
263 Возвращает PlatformSettings.CallbackBufferFrameSize
```

<a id="sym-1181809"></a>

## Audio::FMixerDevice::GetNumOutputBuffers

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 265 · function

```
int32 Audio::FMixerDevice::GetNumOutputBuffers() const
```

AST · строки 265–265

```
265 Возвращает PlatformSettings.NumBuffers
```

<a id="sym-1181810"></a>

## Audio::FMixerDevice::GetAudioMixerPlatform

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 268 · function

```
IAudioMixerPlatformInterface * Audio::FMixerDevice::GetAudioMixerPlatform() const
```

AST · строки 268–268

```
268 Возвращает AudioMixerPlatform
```

<a id="sym-1181811"></a>

## Audio::FMixerDevice::Get3DChannelMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 271 · prototype

```
void Audio::FMixerDevice::Get3DChannelMap(const int32 InSubmixNumChannels,const FWaveInstance * InWaveInstance,const float EmitterAzimuth,const float NonSpatiliazedFactor,const TMap<EAudioMixerChannel::Type,float> * InOmniMap,float InDefaultOmniValue,Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180071)

Комментарий исходника

```
Builds a 3D channel map for a spatialized source.
```

<a id="sym-1181812"></a>

## Audio::FMixerDevice::Get2DChannelMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 274 · prototype

```
void Audio::FMixerDevice::Get2DChannelMap(bool bIsVorbis,const int32 NumSourceChannels,const bool bIsCenterChannelOnly,Audio::FAlignedFloatBuffer & OutChannelMap) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179879)

Комментарий исходника

```
Builds a channel gain matrix for a non-spatialized source. The non-static variation of this function queries AudioMixerDevice->NumOutputChannels directly which may not be thread safe.
```

<a id="sym-1181813"></a>

## Audio::FMixerDevice::Get2DChannelMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 275 · prototype

```
void Audio::FMixerDevice::Get2DChannelMap(bool bIsVorbis,const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly,Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179880)

<a id="sym-1181814"></a>

## Audio::FMixerDevice::GetDeviceSampleRate

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 277 · prototype

```
int32 Audio::FMixerDevice::GetDeviceSampleRate() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180106)

<a id="sym-1181815"></a>

## Audio::FMixerDevice::GetDeviceOutputChannels

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 278 · prototype

```
int32 Audio::FMixerDevice::GetDeviceOutputChannels() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180107)

<a id="sym-1181816"></a>

## Audio::FMixerDevice::GetSourceManager

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 280 · prototype

```
FMixerSourceManager * Audio::FMixerDevice::GetSourceManager()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180108)

<a id="sym-1181817"></a>

## Audio::FMixerDevice::GetSourceManager

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 281 · prototype

```
const FMixerSourceManager * Audio::FMixerDevice::GetSourceManager() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180109)

<a id="sym-1181818"></a>

## Audio::FMixerDevice::GetMainSubmixObject

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 283 · prototype

```
USoundSubmix & Audio::FMixerDevice::GetMainSubmixObject() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180098)

<a id="sym-1181819"></a>

## Audio::FMixerDevice::GetBaseDefaultSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 285 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetBaseDefaultSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179990)

<a id="sym-1181820"></a>

## Audio::FMixerDevice::GetMainSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 286 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMainSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179989)

<a id="sym-1181821"></a>

## Audio::FMixerDevice::GetReverbSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 287 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetReverbSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179991)

<a id="sym-1181822"></a>

## Audio::FMixerDevice::GetEQSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 288 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetEQSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179992)

<a id="sym-1181823"></a>

## Audio::FMixerDevice::AddMasterSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 291 · prototype

```
void Audio::FMixerDevice::AddMasterSubmixEffect(FSoundEffectSubmixPtr SoundEffect)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179997)

Комментарий исходника

```
Renamed Main submix: these functions will be deprecated in a future release
```

<a id="sym-1181824"></a>

## Audio::FMixerDevice::RemoveMasterSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 292 · prototype

```
void Audio::FMixerDevice::RemoveMasterSubmixEffect(uint32 SubmixEffectId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1180000)

<a id="sym-1181825"></a>

## Audio::FMixerDevice::ClearMasterSubmixEffects

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 293 · prototype

```
void Audio::FMixerDevice::ClearMasterSubmixEffects()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180001)

<a id="sym-1181826"></a>

## Audio::FMixerDevice::GetMasterSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 294 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179988)

<a id="sym-1181827"></a>

## Audio::FMixerDevice::GetMasterReverbSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 295 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterReverbSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179993)

<a id="sym-1181828"></a>

## Audio::FMixerDevice::GetMasterEQSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 296 · prototype

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetMasterEQSubmix()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179994)

<a id="sym-1181829"></a>

## Audio::FMixerDevice::AddMainSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 299 · prototype

```
void Audio::FMixerDevice::AddMainSubmixEffect(FSoundEffectSubmixPtr SoundEffect)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179995)

Комментарий исходника

```
Add submix effect to main submix
```

<a id="sym-1181830"></a>

## Audio::FMixerDevice::RemoveMainSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 302 · prototype

```
void Audio::FMixerDevice::RemoveMainSubmixEffect(uint32 SubmixEffectId)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179998)

Комментарий исходника

```
Remove submix effect from main submix
```

<a id="sym-1181831"></a>

## Audio::FMixerDevice::ClearMainSubmixEffects

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 305 · prototype

```
void Audio::FMixerDevice::ClearMainSubmixEffects()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180002)

Комментарий исходника

```
Clear all submix effects from main submix
```

<a id="sym-1181832"></a>

## Audio::FMixerDevice::AddSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 308 · prototype

```
int32 Audio::FMixerDevice::AddSubmixEffect(USoundSubmix * InSoundSubmix,FSoundEffectSubmixPtr SoundEffect)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180004)

Комментарий исходника

```
Add submix effect to given submix
```

<a id="sym-1181833"></a>

## Audio::FMixerDevice::RemoveSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 311 · prototype

```
void Audio::FMixerDevice::RemoveSubmixEffect(USoundSubmix * InSoundSubmix,uint32 SubmixEffectId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180006)

Комментарий исходника

```
Remove submix effect to given submix
```

<a id="sym-1181834"></a>

## Audio::FMixerDevice::RemoveSubmixEffectAtIndex

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 314 · prototype

```
void Audio::FMixerDevice::RemoveSubmixEffectAtIndex(USoundSubmix * InSoundSubmix,int32 SubmixChainIndex)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180008)

Комментарий исходника

```
Remove submix effect at the given submix chain index
```

<a id="sym-1181835"></a>

## Audio::FMixerDevice::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 317 · prototype

```
void Audio::FMixerDevice::ReplaceSoundEffectSubmix(USoundSubmix * InSoundSubmix,int32 InSubmixChainIndex,FSoundEffectSubmixPtr SoundEffect)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180010)

Комментарий исходника

```
Replace the submix effect of the given submix at the submix chain index with the new submix effect id and submix instance
```

<a id="sym-1181836"></a>

## Audio::FMixerDevice::ClearSubmixEffects

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 320 · prototype

```
void Audio::FMixerDevice::ClearSubmixEffects(USoundSubmix * InSoundSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180012)

Комментарий исходника

```
Clear all submix effects from given submix
```

<a id="sym-1181837"></a>

## Audio::FMixerDevice::GetChannelArray

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 323 · prototype

```
const TArray<EAudioMixerChannel::Type> & Audio::FMixerDevice::GetChannelArray() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179885)

Комментарий исходника

```
Returns the channel array for the given submix channel type
```

<a id="sym-1181838"></a>

## Audio::FMixerDevice::GetListenerTransforms

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 326 · prototype

```
const TArray<FTransform> * Audio::FMixerDevice::GetListenerTransforms()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180072)

Комментарий исходника

```
Retrieves the listener transforms
```

<a id="sym-1181839"></a>

## Audio::FMixerDevice::GetDefaultChannelPositions

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 329 · prototype

```
const FChannelPositionInfo * Audio::FMixerDevice::GetDefaultChannelPositions() const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179886)

Комментарий исходника

```
Retrieves spherical locations of channels for a given submix format
```

<a id="sym-1181840"></a>

## Audio::FMixerDevice::GetAudioThreadTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 332 · function

```
double Audio::FMixerDevice::GetAudioThreadTime() const
```

AST · строки 332–332

```
332 Возвращает AudioThreadTimingData.AudioThreadTime
```

<a id="sym-1181841"></a>

## Audio::FMixerDevice::GetAudioRenderThreadTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 333 · function

```
double Audio::FMixerDevice::GetAudioRenderThreadTime() const
```

AST · строки 333–333

```
333 Возвращает AudioThreadTimingData.AudioRenderThreadTime
```

<a id="sym-1181842"></a>

## Audio::FMixerDevice::GetAudioClockDelta

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 334 · function

```
double Audio::FMixerDevice::GetAudioClockDelta() const
```

AST · строки 334–334

```
334 Возвращает AudioClockDelta
```

<a id="sym-1181843"></a>

## Audio::FMixerDevice::GetMonoChannelUpmixMethod

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 336 · function

```
EMonoChannelUpmixMethod Audio::FMixerDevice::GetMonoChannelUpmixMethod() const
```

AST · строки 336–336

```
336 Возвращает MonoChannelUpmixMethod
```

<a id="sym-1181844"></a>

## Audio::FMixerDevice::GetDefaultPositionMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 338 · prototype

```
TArray<Audio::FChannelPositionInfo> * Audio::FMixerDevice::GetDefaultPositionMap(int32 NumChannels)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179953)

<a id="sym-1181845"></a>

## Audio::FMixerDevice::IsEndpointSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 340 · prototype

```
bool Audio::FMixerDevice::IsEndpointSubmix(const USoundSubmixBase * InSubmix)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179954)

<a id="sym-1181846"></a>

## Audio::FMixerDevice::MakePatch

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 342 · prototype

```
FPatchOutputStrongPtr Audio::FMixerDevice::MakePatch(int32 InFrames,int32 InChannels,float InGain) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180104)

<a id="sym-1181847"></a>

## Audio::FMixerDevice::AudioRenderThreadCommand

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 356 · prototype

```
void Audio::FMixerDevice::AudioRenderThreadCommand(TFunction<void ()> Command)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180046)

Комментарий исходника

```
Pushes the command to a audio render thread command queue to be executed on render thread
```

<a id="sym-1181848"></a>

## Audio::FMixerDevice::GameThreadMPSCCommand

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 359 · prototype

```
void Audio::FMixerDevice::GameThreadMPSCCommand(TFunction<void ()> InCommand)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180047)

Комментарий исходника

```
Pushes the command to a MPSC queue to be executed on the game thread
```

<a id="sym-1181849"></a>

## Audio::FMixerDevice::DrawSubmixes

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 362 · prototype

```
void Audio::FMixerDevice::DrawSubmixes(FOutputDevice & InOutput,const TArray<FString> & InArgs) const
```

[Разбор связанной реализации](symbols-1180.md#sym-1179898)

Комментарий исходника

```
Debug Commands
```

<a id="sym-1181850"></a>

## Audio::FMixerDevice::UpdateSubmixDebugVolumes

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 365 · prototype

```
void Audio::FMixerDevice::UpdateSubmixDebugVolumes()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179901)

<a id="sym-1181851"></a>

## Audio::FMixerDevice::UseRenderScheduler

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 368 · function

```
bool Audio::FMixerDevice::UseRenderScheduler() const
```

AST · строки 368–371

```
370 Возвращает bUseRenderScheduler
```

<a id="sym-1181852"></a>

## Audio::FMixerDevice::GetRenderScheduler

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 373 · function

```
FAudioRenderScheduler & Audio::FMixerDevice::GetRenderScheduler() const
```

Границы Ctags · строки 373–376

```
375 Возвращает *RenderScheduler
```

<a id="sym-1181853"></a>

## Audio::FMixerDevice::CreateGeneratorSource

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 379 · prototype

```
Audio::FMixerDevice::CreateGeneratorSource(ISoundGeneratorRef InGenerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1181854"></a>

## Audio::FMixerDevice::InitSoundSubmixes

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 382 · prototype

```
void Audio::FMixerDevice::InitSoundSubmixes()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179984)

<a id="sym-1181855"></a>

## Audio::FMixerDevice::OnListenerUpdated

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 384 · prototype

```
void Audio::FMixerDevice::OnListenerUpdated(const TArray<FListener> & InListeners)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179948)

<a id="sym-1181856"></a>

## Audio::FMixerDevice::ResetAudioRenderingThreadId

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 390 · prototype

```
void Audio::FMixerDevice::ResetAudioRenderingThreadId()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179949)

Комментарий исходника

```
Resets the thread ID used for audio rendering
```

<a id="sym-1181857"></a>

## Audio::FMixerDevice::RebuildSubmixLinks

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 392 · prototype

```
void Audio::FMixerDevice::RebuildSubmixLinks(const USoundSubmixBase & SoundSubmix,FMixerSubmixPtr & SubmixInstance)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179986)

<a id="sym-1181858"></a>

## Audio::FMixerDevice::InitializeChannelMaps

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 394 · prototype

```
void Audio::FMixerDevice::InitializeChannelMaps()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179882)

<a id="sym-1181859"></a>

## Audio::FMixerDevice::GetChannelMapCacheId

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 395 · prototype

```
int32 Audio::FMixerDevice::GetChannelMapCacheId(const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179878)

<a id="sym-1181860"></a>

## Audio::FMixerDevice::CacheChannelMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 396 · prototype

```
void Audio::FMixerDevice::CacheChannelMap(const int32 NumSourceChannels,const int32 NumOutputChannels,const bool bIsCenterChannelOnly)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179881)

<a id="sym-1181861"></a>

## Audio::FMixerDevice::InitializeChannelAzimuthMap

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 397 · prototype

```
void Audio::FMixerDevice::InitializeChannelAzimuthMap(const int32 NumChannels)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179883)

<a id="sym-1181862"></a>

## Audio::FMixerDevice::WhiteNoiseTest

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 399 · prototype

```
void Audio::FMixerDevice::WhiteNoiseTest(FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180111)

<a id="sym-1181863"></a>

## Audio::FMixerDevice::SineOscTest

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 400 · prototype

```
void Audio::FMixerDevice::SineOscTest(FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180112)

<a id="sym-1181864"></a>

## Audio::FMixerDevice::IsMainAudioDevice

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 402 · prototype

```
bool Audio::FMixerDevice::IsMainAudioDevice() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180110)

<a id="sym-1181865"></a>

## Audio::FMixerDevice::LoadRequiredSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 404 · prototype

```
void Audio::FMixerDevice::LoadRequiredSubmix(ERequiredSubmixes InType,const FString & InDefaultName,bool bInDefaultMuteWhenBackgrounded,FSoftObjectPath & InOutObjectPath)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179980)

<a id="sym-1181866"></a>

## Audio::FMixerDevice::LoadPluginSoundSubmixes

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 405 · prototype

```
void Audio::FMixerDevice::LoadPluginSoundSubmixes()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179981)

<a id="sym-1181867"></a>

## Audio::FMixerDevice::LoadSoundSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 406 · prototype

```
void Audio::FMixerDevice::LoadSoundSubmix(USoundSubmixBase & SoundSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180056)

<a id="sym-1181868"></a>

## Audio::FMixerDevice::InitSoundfieldAndEndpointDataForSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 408 · prototype

```
void Audio::FMixerDevice::InitSoundfieldAndEndpointDataForSubmix(const USoundSubmixBase & InSoundSubmix,FMixerSubmixPtr MixerSubmix,bool bAllowReInit)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180057)

<a id="sym-1181869"></a>

## Audio::FMixerDevice::UnloadSoundSubmix

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 410 · prototype

```
void Audio::FMixerDevice::UnloadSoundSubmix(const USoundSubmixBase & SoundSubmix,const bool bReparentChildren)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180060)

<a id="sym-1181870"></a>

## Audio::FMixerDevice::IsRequiredSubmixType

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 412 · prototype

```
bool Audio::FMixerDevice::IsRequiredSubmixType(const USoundSubmixBase * InSubmix) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180051)

<a id="sym-1181871"></a>

## Audio::FMixerDevice::GetRequiredSubmixInstance

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 413 · prototype

```
FMixerSubmixPtr Audio::FMixerDevice::GetRequiredSubmixInstance(uint32 InSubmixId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180052)

<a id="sym-1181872"></a>

## Audio::FMixerDevice::GetRequiredSubmixInstance

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 414 · prototype

```
FMixerSubmixPtr Audio::FMixerDevice::GetRequiredSubmixInstance(const USoundSubmixBase * InSubmix) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180053)

<a id="sym-1181873"></a>

## Audio::FMixerDevice::PumpCommandQueue

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 417 · prototype

```
void Audio::FMixerDevice::PumpCommandQueue()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180048)

Комментарий исходника

```
Pumps the audio render thread command queue
```

<a id="sym-1181874"></a>

## Audio::FMixerDevice::PumpGameThreadCommandQueue

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 418 · prototype

```
void Audio::FMixerDevice::PumpGameThreadCommandQueue()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180049)

<a id="sym-1181875"></a>

## Audio::FMixerDevice::UpdateAudioClock

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 421 · prototype

```
void Audio::FMixerDevice::UpdateAudioClock()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179978)

Комментарий исходника

```
Updates the audio clock and the associated timing data
```

<a id="sym-1181876"></a>

## Audio::FMixerDevice::OnTraceStarted

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 424 · prototype

```
void Audio::FMixerDevice::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179907)

<a id="sym-1181877"></a>

## Audio::FMixerDevice::OnTraceStopped

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 425 · prototype

```
void Audio::FMixerDevice::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179908)

<a id="sym-1181878"></a>

## Audio::FMixerDevice::InitializeMainSubmixTruePeakEnvelopeFollower

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 427 · prototype

```
void Audio::FMixerDevice::InitializeMainSubmixTruePeakEnvelopeFollower(int32 InSampleRate,int32 InNumChannels,int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179912)

<a id="sym-1181879"></a>

## Audio::FMixerDevice::InitializeMainSubmixLKFSAnalyzer

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 428 · prototype

```
void Audio::FMixerDevice::InitializeMainSubmixLKFSAnalyzer(int32 InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179913)

<a id="sym-1181880"></a>

## Audio::FMixerDevice::SendMainSubmixLoadedMessage

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 430 · prototype

```
void Audio::FMixerDevice::SendMainSubmixLoadedMessage()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179914)

<a id="sym-1181881"></a>

## Audio::FMixerDevice::SendMainSubmixAlivePingMessage

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 431 · prototype

```
void Audio::FMixerDevice::SendMainSubmixAlivePingMessage()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179915)

<a id="sym-1181882"></a>

## Audio::FMixerDevice::UpdateAndSendMainSubmixTruePeakMaxValueMessage

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 433 · prototype

```
void Audio::FMixerDevice::UpdateAndSendMainSubmixTruePeakMaxValueMessage(const FAlignedFloatBuffer & InMainSubmixAudioBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179916)

<a id="sym-1181883"></a>

## Audio::FMixerDevice::UpdateAndSendMainSubmixLKFSValuesMessage

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 434 · prototype

```
void Audio::FMixerDevice::UpdateAndSendMainSubmixLKFSValuesMessage(const FAlignedFloatBuffer & InMainSubmixAudioBuffer)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179917)

<a id="sym-1181884"></a>

## Audio::FMixerDevice::SendSubmixesAlivePing

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 436 · prototype

```
void Audio::FMixerDevice::SendSubmixesAlivePing()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179918)

<a id="sym-1181885"></a>

## Audio::FMixerDevice::UpdateSubmixesAlivePingTime

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 437 · prototype

```
void Audio::FMixerDevice::UpdateSubmixesAlivePingTime()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179921)

<a id="sym-1181886"></a>

## Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 438 · prototype

```
void Audio::FMixerDevice::SendSubmixesSendLevelTraceMessages()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179922)

<a id="sym-1181887"></a>

## Audio::FMixerDevice::RegisterSubmixEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 440 · prototype

```
void Audio::FMixerDevice::RegisterSubmixEnvelopeFollowerCVars()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179925)

<a id="sym-1181888"></a>

## Audio::FMixerDevice::UnregisterSubmixEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 441 · prototype

```
void Audio::FMixerDevice::UnregisterSubmixEnvelopeFollowerCVars()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179926)

<a id="sym-1181889"></a>

## Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 443 · prototype

```
void Audio::FMixerDevice::OnStartSubmixEnvelopeFollowerCVarChanged(IConsoleVariable * InStartSubmixEnvelopeFollowerCVar)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179927)

<a id="sym-1181890"></a>

## Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 444 · prototype

```
void Audio::FMixerDevice::OnStopSubmixEnvelopeFollowerCVarChanged(IConsoleVariable * InStopSubmixEnvelopeFollowerCVar)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179931)

<a id="sym-1181891"></a>

## Audio::FMixerDevice::StartSubmixEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 446 · prototype

```
void Audio::FMixerDevice::StartSubmixEnvelopeFollowing(const FMixerSubmixPtr & InSubmix)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179935)

<a id="sym-1181892"></a>

## Audio::FMixerDevice::StopSubmixEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 447 · prototype

```
void Audio::FMixerDevice::StopSubmixEnvelopeFollowing(const FMixerSubmixPtr & InSubmix)
```

[Разбор связанной реализации](symbols-1180.md#sym-1179936)

<a id="sym-1181893"></a>

## Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 449 · prototype

```
void Audio::FMixerDevice::AutomaticallyStartSubmixEnvelopeFollowers()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179937)

<a id="sym-1181894"></a>

## Audio::FMixerDevice::RegisterResetMainSubmixAnalyzersCmd

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 451 · prototype

```
void Audio::FMixerDevice::RegisterResetMainSubmixAnalyzersCmd()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179941)

<a id="sym-1181895"></a>

## Audio::FMixerDevice::UnregisterResetMainSubmixAnalyzersCmd

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 452 · prototype

```
void Audio::FMixerDevice::UnregisterResetMainSubmixAnalyzersCmd()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179942)

<a id="sym-1181896"></a>

## Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 454 · prototype

```
void Audio::FMixerDevice::OnResetMainSubmixAnalyzersCmdInvoked()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179943)

<a id="sym-1181897"></a>

## Audio::FMixerDevice::ResetMainSubmixAnalyzers

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 456 · prototype

```
void Audio::FMixerDevice::ResetMainSubmixAnalyzers()
```

[Разбор связанной реализации](symbols-1180.md#sym-1179945)

<a id="sym-1181898"></a>

## Audio::FMixerDevice::CreateSynchronizedAudioTaskQueue

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 570 · prototype

```
void Audio::FMixerDevice::CreateSynchronizedAudioTaskQueue(AudioTaskQueueId QueueId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180113)

<a id="sym-1181899"></a>

## Audio::FMixerDevice::DestroySynchronizedAudioTaskQueue

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 573 · prototype

```
void Audio::FMixerDevice::DestroySynchronizedAudioTaskQueue(AudioTaskQueueId QueueId,bool RunCurrentQueue=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180114)

<a id="sym-1181900"></a>

## Audio::FMixerDevice::KickQueuedTasks

Source/Runtime/AudioMixer/Public/AudioMixerDevice.h, строка 576 · prototype

```
int Audio::FMixerDevice::KickQueuedTasks(AudioTaskQueueId QueueId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180115)

<a id="sym-1181901"></a>

## Audio::FSubmixVoiceData::FSubmixVoiceData

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 79 · function

```
Audio::FSubmixVoiceData::FSubmixVoiceData()
```

AST · строки 79–83

```
80 Инициализирует — : SendLevel(1.0f) , SubmixSendStage(EMixerSourceSubmixSendStage::PostDistanceAttenuation)
82 Пустое тело функции.
```

<a id="sym-1181902"></a>

## Audio::FChildSubmixInfo::FChildSubmixInfo

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 101 · function

```
Audio::FChildSubmixInfo::FChildSubmixInfo()
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-1181903"></a>

## Audio::FChildSubmixInfo::FChildSubmixInfo

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 104 · function

```
Audio::FChildSubmixInfo::FChildSubmixInfo(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> SubmixWeakPtr)
```

AST · строки 104–107

```
105 Инициализирует — : SubmixPtr(SubmixWeakPtr)
106 Пустое тело функции.
```

<a id="sym-1181904"></a>

## Audio::FChildSubmixInfo::UE_NONCOPYABLE

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 109 · prototype

```
Audio::FChildSubmixInfo::UE_NONCOPYABLE(FChildSubmixInfo)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1181905"></a>

## Audio::FMixerSubmix::FMixerSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 115 · prototype

```
Audio::FMixerSubmix::FMixerSubmix(FMixerDevice * InMixerDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180837)

<a id="sym-1181906"></a>

## Audio::FMixerSubmix::~FMixerSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 116 · prototype

```
Audio::FMixerSubmix::~FMixerSubmix()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180838)

<a id="sym-1181907"></a>

## Audio::FMixerSubmix::Init

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 119 · prototype

```
void Audio::FMixerSubmix::Init(const USoundSubmixBase * InSoundSubmix,bool bAllowReInit=true)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180839)

Комментарий исходника

```
Initialize the submix object with the USoundSubmix ptr. Sets up child and parent connects.
```

<a id="sym-1181908"></a>

## Audio::FMixerSubmix::GetId

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 122 · function

```
uint32 Audio::FMixerSubmix::GetId() const
```

AST · строки 122–122

```
122 Возвращает Id
```

<a id="sym-1181909"></a>

## Audio::FMixerSubmix::GetName

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 125 · function

```
const FString & Audio::FMixerSubmix::GetName() const
```

Границы Ctags · строки 125–125

```
125 Возвращает SubmixName
```

<a id="sym-1181910"></a>

## Audio::FMixerSubmix::GetPathName

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 129 · function

```
const FString & Audio::FMixerSubmix::GetPathName() const
```

Границы Ctags · строки 129–129

```
129 Возвращает SubmixPathName
```

<a id="sym-1181911"></a>

## Audio::FMixerSubmix::SetParentSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 133 · prototype

```
void Audio::FMixerSubmix::SetParentSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> Submix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180844)

Комментарий исходника

```
Sets the parent submix to the given submix
```

<a id="sym-1181912"></a>

## Audio::FMixerSubmix::AddChildSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 136 · prototype

```
void Audio::FMixerSubmix::AddChildSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> Submix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180847)

Комментарий исходника

```
Adds the given submix to this submix's children
```

<a id="sym-1181913"></a>

## Audio::FMixerSubmix::RemoveChildSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 139 · prototype

```
void Audio::FMixerSubmix::RemoveChildSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> SubmixWeakPtr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180849)

Комментарий исходника

```
Removes the given submix from this submix's children
```

<a id="sym-1181914"></a>

## Audio::FMixerSubmix::RegisterAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 142 · prototype

```
void Audio::FMixerSubmix::RegisterAudioBus(const Audio::FAudioBusKey & InAudioBusKey,Audio::FPatchInput && InPatchInput)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180851)

Комментарий исходника

```
Registers the given audiobus to this submix
```

<a id="sym-1181915"></a>

## Audio::FMixerSubmix::UnregisterAudioBus

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 145 · prototype

```
void Audio::FMixerSubmix::UnregisterAudioBus(const Audio::FAudioBusKey & InAudioBusKey)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180853)

Комментарий исходника

```
Unregisters a registered audiobus from this submix (if any)
```

<a id="sym-1181916"></a>

## Audio::FMixerSubmix::UpdateDebugVolume

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 148 · prototype

```
void Audio::FMixerSubmix::UpdateDebugVolume()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180901)

Комментарий исходника

```
Updates the cached debug volume from the audio debugger (must be called on the AudioThread)
```

<a id="sym-1181917"></a>

## Audio::FMixerSubmix::GetDebugVolume

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 151 · function

```
float Audio::FMixerSubmix::GetDebugVolume() const
```

Возвращает результат DebugVolume.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает DebugVolume.load(std::memory_order_relaxed)
```

<a id="sym-1181918"></a>

## Audio::FMixerSubmix::SetOutputVolume

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 154 · prototype

```
void Audio::FMixerSubmix::SetOutputVolume(float InOutputLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180940)

Комментарий исходника

```
Sets the output level of the submix in linear gain
```

<a id="sym-1181919"></a>

## Audio::FMixerSubmix::SetDryLevel

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 157 · prototype

```
void Audio::FMixerSubmix::SetDryLevel(float InDryLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180941)

Комментарий исходника

```
Sets the static output volume of the submix in linear gain
```

<a id="sym-1181920"></a>

## Audio::FMixerSubmix::SetWetLevel

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 160 · prototype

```
void Audio::FMixerSubmix::SetWetLevel(float InWetLevel)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180942)

Комментарий исходника

```
Sets the wet level of the submix in linear gain
```

<a id="sym-1181921"></a>

## Audio::FMixerSubmix::UpdateModulationSettings

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 163 · prototype

```
void Audio::FMixerSubmix::UpdateModulationSettings(const TSet<TObjectPtr<USoundModulatorBase>> & InOutputModulators,const TSet<TObjectPtr<USoundModulatorBase>> & InWetLevelModulators,const TSet<TObjectPtr<USoundModulatorBase>> & InDryLevelModulators)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180943)

Комментарий исходника

```
Update modulation settings of the submix
```

<a id="sym-1181922"></a>

## Audio::FMixerSubmix::SetModulationBaseLevels

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 166 · prototype

```
void Audio::FMixerSubmix::SetModulationBaseLevels(float InVolumeModBaseDb,float InWetModeBaseDb,float InDryModBaseDb)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180944)

Комментарий исходника

```
Update modulation settings of the submix with Decibel values
```

<a id="sym-1181923"></a>

## Audio::FMixerSubmix::GetOutputVolumeModulationValueThreadSafe

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 169 · prototype

```
float Audio::FMixerSubmix::GetOutputVolumeModulationValueThreadSafe() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180945)

Комментарий исходника

```
Returns the cached output volume modulation value
```

<a id="sym-1181924"></a>

## Audio::FMixerSubmix::GetWetVolumeModulationValueThreadSafe

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 172 · prototype

```
float Audio::FMixerSubmix::GetWetVolumeModulationValueThreadSafe() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180946)

Комментарий исходника

```
Returns the cached wet level modulation value
```

<a id="sym-1181925"></a>

## Audio::FMixerSubmix::GetSubmixChannels

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 175 · prototype

```
int32 Audio::FMixerSubmix::GetSubmixChannels() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180855)

Комментарий исходника

```
Gets the submix channels channels
```

<a id="sym-1181926"></a>

## Audio::FMixerSubmix::GetParentSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 178 · prototype

```
TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> Audio::FMixerSubmix::GetParentSubmix()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180856)

Комментарий исходника

```
Gets this submix's parent submix
```

<a id="sym-1181927"></a>

## Audio::FMixerSubmix::GetNumSourceVoices

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 181 · prototype

```
int32 Audio::FMixerSubmix::GetNumSourceVoices() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180857)

Комментарий исходника

```
Returns the number of source voices currently a part of this submix.
```

<a id="sym-1181928"></a>

## Audio::FMixerSubmix::GetNumEffects

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 184 · prototype

```
int32 Audio::FMixerSubmix::GetNumEffects() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180858)

Комментарий исходника

```
Returns the number of wet effects in this submix.
```

<a id="sym-1181929"></a>

## Audio::FMixerSubmix::GetSizeOfSubmixChain

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 187 · prototype

```
int32 Audio::FMixerSubmix::GetSizeOfSubmixChain() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180859)

Комментарий исходника

```
Returns the size of the submix chain.
```

<a id="sym-1181930"></a>

## Audio::FMixerSubmix::AddOrSetSourceVoice

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 190 · prototype

```
void Audio::FMixerSubmix::AddOrSetSourceVoice(FMixerSourceVoice * InSourceVoice,const float SendLevel,EMixerSourceSubmixSendStage InSubmixSendStage)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180860)

<a id="sym-1181931"></a>

## Audio::FMixerSubmix::AddOrSetSourceById

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 193 · prototype

```
void Audio::FMixerSubmix::AddOrSetSourceById(const int32 InSourceId,const float SendLevel,EMixerSourceSubmixSendStage InSubmixSendStage)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180861)

Комментарий исходника

```
Add (if not already added) or sets the amount of the source voice's send amount
```

<a id="sym-1181932"></a>

## Audio::FMixerSubmix::AddPatch

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 195 · prototype

```
FPatchOutputStrongPtr Audio::FMixerSubmix::AddPatch(float InGain)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180862)

<a id="sym-1181933"></a>

## Audio::FMixerSubmix::RemoveSourceVoice

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 198 · prototype

```
void Audio::FMixerSubmix::RemoveSourceVoice(FMixerSourceVoice * InSourceVoice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180863)

<a id="sym-1181934"></a>

## Audio::FMixerSubmix::RemoveSourceById

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 201 · prototype

```
void Audio::FMixerSubmix::RemoveSourceById(const int32 InSourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180864)

Комментарий исходника

```
Removes the given source voice from the submix.
```

<a id="sym-1181935"></a>

## Audio::FMixerSubmix::AddSoundEffectSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 204 · prototype

```
void Audio::FMixerSubmix::AddSoundEffectSubmix(FSoundEffectSubmixPtr InSoundEffectSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180865)

Комментарий исходника

```
Appends the effect submix to the effect submix chain.
```

<a id="sym-1181936"></a>

## Audio::FMixerSubmix::RemoveSoundEffectSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 207 · prototype

```
void Audio::FMixerSubmix::RemoveSoundEffectSubmix(uint32 SubmixPresetId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180866)

Комментарий исходника

```
Removes the submix effect from the effect submix chain.
```

<a id="sym-1181937"></a>

## Audio::FMixerSubmix::RemoveSoundEffectSubmixAtIndex

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 210 · prototype

```
void Audio::FMixerSubmix::RemoveSoundEffectSubmixAtIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180867)

Комментарий исходника

```
Removes the submix effect from the effect submix chain at the given submix index.
```

<a id="sym-1181938"></a>

## Audio::FMixerSubmix::ClearSoundEffectSubmixes

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 213 · prototype

```
void Audio::FMixerSubmix::ClearSoundEffectSubmixes()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180868)

Комментарий исходника

```
Clears all submix effects from the effect submix chain.
```

<a id="sym-1181939"></a>

## Audio::FMixerSubmix::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 216 · prototype

```
void Audio::FMixerSubmix::SetSubmixEffectChainOverride(const TArray<FSoundEffectSubmixPtr> & InSubmixEffectPresetChain,float InFadeTimeSec)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180871)

Комментарий исходника

```
Sets a submix effect chain override with the given fade time in seconds.
```

<a id="sym-1181940"></a>

## Audio::FMixerSubmix::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 219 · prototype

```
void Audio::FMixerSubmix::ClearSubmixEffectChainOverride(float InFadeTimeSec)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180872)

Комментарий исходника

```
Clears any submix effect chain overrides in the given fade time in seconds.
```

<a id="sym-1181941"></a>

## Audio::FMixerSubmix::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 222 · prototype

```
void Audio::FMixerSubmix::ReplaceSoundEffectSubmix(int32 InIndex,FSoundEffectSubmixPtr InEffectInstance)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180873)

Комментарий исходника

```
Swaps effect for provided submix at the given index.  Fails if effect at index doesn't exist
```

<a id="sym-1181942"></a>

## Audio::FMixerSubmix::SetBackgroundMuted

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 225 · prototype

```
void Audio::FMixerSubmix::SetBackgroundMuted(bool bInMuted)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180874)

Комментарий исходника

```
Whether or not this submix instance is muted.
```

<a id="sym-1181943"></a>

## Audio::FMixerSubmix::IsOwnerValid

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 230 · prototype

```
bool Audio::FMixerSubmix::IsOwnerValid() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180896)

Комментарий исходника

```
Checks to see if submix is valid.  Submix can be considered invalid if the OwningSubmix
pointer is stale.
```

<a id="sym-1181944"></a>

## Audio::FMixerSubmix::IsValid

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 233 · prototype

```
bool Audio::FMixerSubmix::IsValid() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180897)

<a id="sym-1181945"></a>

## Audio::FMixerSubmix::ProcessAudio

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 236 · prototype

```
void Audio::FMixerSubmix::ProcessAudio(FAlignedFloatBuffer & OutAudio)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180902)

Комментарий исходника

```
Function which processes audio.
```

<a id="sym-1181946"></a>

## Audio::FMixerSubmix::ProcessAudio

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 237 · prototype

```
void Audio::FMixerSubmix::ProcessAudio(ISoundfieldAudioPacket & OutputAudio)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180910)

<a id="sym-1181947"></a>

## Audio::FMixerSubmix::SendAudioToSubmixBufferListeners

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 239 · prototype

```
void Audio::FMixerSubmix::SendAudioToSubmixBufferListeners(FAlignedFloatBuffer & OutAudioBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180903)

<a id="sym-1181948"></a>

## Audio::FMixerSubmix::ProcessAudioAndSendToEndpoint

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 243 · prototype

```
void Audio::FMixerSubmix::ProcessAudioAndSendToEndpoint()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180911)

Комментарий исходника

```
This should be called if this submix doesn't send it's audio to a parent submix,
but rather an external endpoint.
```

<a id="sym-1181949"></a>

## Audio::FMixerSubmix::GetSampleRate

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 246 · prototype

```
int32 Audio::FMixerSubmix::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180912)

Комментарий исходника

```
Returns the device sample rate this submix is rendering to
```

<a id="sym-1181950"></a>

## Audio::FMixerSubmix::GetNumOutputChannels

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 249 · prototype

```
int32 Audio::FMixerSubmix::GetNumOutputChannels() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180913)

Комментарий исходника

```
Returns the output channels this submix is rendering to
```

<a id="sym-1181951"></a>

## Audio::FMixerSubmix::GetNumChainEffects

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 252 · prototype

```
int32 Audio::FMixerSubmix::GetNumChainEffects()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180914)

Комментарий исходника

```
Returns the number of effects in this submix's effect chain
```

<a id="sym-1181952"></a>

## Audio::FMixerSubmix::GetSubmixEffect

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 255 · prototype

```
FSoundEffectSubmixPtr Audio::FMixerSubmix::GetSubmixEffect(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180915)

Комментарий исходника

```
Returns the submix effect at the given effect chain index
```

<a id="sym-1181953"></a>

## Audio::FMixerSubmix::SetSoundfieldFactory

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 258 · prototype

```
void Audio::FMixerSubmix::SetSoundfieldFactory(ISoundfieldFactory * InSoundfieldFactory)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180916)

Комментарий исходника

```
This must be called on the entire submix graph before calling SetupSoundfieldStreams.
```

<a id="sym-1181954"></a>

## Audio::FMixerSubmix::SetupSoundfieldStreams

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 261 · prototype

```
void Audio::FMixerSubmix::SetupSoundfieldStreams(const USoundfieldEncodingSettingsBase * SoundfieldSettings,TArray<USoundfieldEffectBase * > & Processors,ISoundfieldFactory * InSoundfieldFactory)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180917)

Комментарий исходника

```
updates settings, potentially creating or removing ambisonics streams based on what types of submixes this submix is connected to.
```

<a id="sym-1181955"></a>

## Audio::FMixerSubmix::TeardownSoundfieldStreams

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 262 · prototype

```
void Audio::FMixerSubmix::TeardownSoundfieldStreams()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180918)

<a id="sym-1181956"></a>

## Audio::FMixerSubmix::SetupEndpoint

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 264 · prototype

```
void Audio::FMixerSubmix::SetupEndpoint(IAudioEndpointFactory * InFactory,const UAudioEndpointSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180919)

<a id="sym-1181957"></a>

## Audio::FMixerSubmix::SetupEndpoint

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 265 · prototype

```
void Audio::FMixerSubmix::SetupEndpoint(ISoundfieldEndpointFactory * InFactory,const USoundfieldEndpointSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180920)

<a id="sym-1181958"></a>

## Audio::FMixerSubmix::UpdateEndpointSettings

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 267 · prototype

```
void Audio::FMixerSubmix::UpdateEndpointSettings(TUniquePtr<IAudioEndpointSettingsProxy> && InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180921)

<a id="sym-1181959"></a>

## Audio::FMixerSubmix::UpdateEndpointSettings

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 268 · prototype

```
void Audio::FMixerSubmix::UpdateEndpointSettings(TUniquePtr<ISoundfieldEndpointSettingsProxy> && InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180922)

<a id="sym-1181960"></a>

## Audio::FMixerSubmix::OnStartRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 271 · prototype

```
void Audio::FMixerSubmix::OnStartRecordingOutput(float ExpectedDuration)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180923)

Комментарий исходника

```
This is called by the corresponding USoundSubmix when StartRecordingOutput is called.
```

<a id="sym-1181961"></a>

## Audio::FMixerSubmix::OnStopRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 274 · prototype

```
FAlignedFloatBuffer & Audio::FMixerSubmix::OnStopRecordingOutput(float & OutNumChannels,float & OutSampleRate)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180924)

Комментарий исходника

```
This is called by the corresponding USoundSubmix when StopRecordingOutput is called.
```

<a id="sym-1181962"></a>

## Audio::FMixerSubmix::PauseRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 277 · prototype

```
void Audio::FMixerSubmix::PauseRecordingOutput()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180925)

Комментарий исходника

```
This is called by the corresponding USoundSubmix when PauseRecording is called.
```

<a id="sym-1181963"></a>

## Audio::FMixerSubmix::ResumeRecordingOutput

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 280 · prototype

```
void Audio::FMixerSubmix::ResumeRecordingOutput()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180926)

Комментарий исходника

```
This is called by the corresponding USoundSubmix when ResumeRecording is called.
```

<a id="sym-1181964"></a>

## Audio::FMixerSubmix::RegisterBufferListener

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 283 · prototype

```
void Audio::FMixerSubmix::RegisterBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> BufferListener)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180927)

Комментарий исходника

```
Register buffer listener with this submix
```

<a id="sym-1181965"></a>

## Audio::FMixerSubmix::UnregisterBufferListener

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 286 · prototype

```
void Audio::FMixerSubmix::UnregisterBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> BufferListener)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180928)

Комментарий исходника

```
Unregister buffer listener with this submix
```

<a id="sym-1181966"></a>

## Audio::FMixerSubmix::StartEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 289 · prototype

```
void Audio::FMixerSubmix::StartEnvelopeFollowing(int32 AttackTime,int32 ReleaseTime)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180929)

Комментарий исходника

```
Starts envelope following with the given attack time and release time
```

<a id="sym-1181967"></a>

## Audio::FMixerSubmix::StopEnvelopeFollowing

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 292 · prototype

```
void Audio::FMixerSubmix::StopEnvelopeFollowing()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180930)

Комментарий исходника

```
Stops envelope following the submix
```

<a id="sym-1181968"></a>

## Audio::FMixerSubmix::AddEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 295 · prototype

```
void Audio::FMixerSubmix::AddEnvelopeFollowerDelegate(const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180931)

Комментарий исходника

```
Adds an envelope follower delegate
```

<a id="sym-1181969"></a>

## Audio::FMixerSubmix::RemoveEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 298 · prototype

```
void Audio::FMixerSubmix::RemoveEnvelopeFollowerDelegate(const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180932)

Комментарий исходника

```
Removes an existing envelope follower delegate
```

<a id="sym-1181970"></a>

## Audio::FMixerSubmix::StartSpectrumAnalysis

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 301 · prototype

```
void Audio::FMixerSubmix::StartSpectrumAnalysis(const FSoundSpectrumAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180936)

Комментарий исходника

```
Initializes a new FFT analyzer for this submix and immediately begins feeding audio to it.
```

<a id="sym-1181971"></a>

## Audio::FMixerSubmix::StopSpectrumAnalysis

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 304 · prototype

```
void Audio::FMixerSubmix::StopSpectrumAnalysis()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180937)

Комментарий исходника

```
Terminates whatever FFT Analyzer is being used for this submix.
```

<a id="sym-1181972"></a>

## Audio::FMixerSubmix::AddSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 307 · prototype

```
void Audio::FMixerSubmix::AddSpectralAnalysisDelegate(const FSoundSpectrumAnalyzerDelegateSettings & InDelegateSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180933)

Комментарий исходника

```
Adds an spectral analysis delegate
```

<a id="sym-1181973"></a>

## Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 310 · prototype

```
void Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate(const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180934)

Комментарий исходника

```
Removes an existing spectral analysis delegate
```

<a id="sym-1181974"></a>

## Audio::FMixerSubmix::GetMagnitudeForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 314 · prototype

```
void Audio::FMixerSubmix::GetMagnitudeForFrequencies(const TArray<float> & InFrequencies,TArray<float> & OutMagnitudes)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180938)

Комментарий исходника

```
Gets the most recent magnitude values for each corresponding value in InFrequencies (in Hz).
This requires StartSpectrumAnalysis to be called first.
```

<a id="sym-1181975"></a>

## Audio::FMixerSubmix::GetPhaseForFrequencies

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 318 · prototype

```
void Audio::FMixerSubmix::GetPhaseForFrequencies(const TArray<float> & InFrequencies,TArray<float> & OutPhases)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180939)

Комментарий исходника

```
Gets the most recent phase values for each corresponding value in InFrequencies (in Hz).
This requires StartSpectrumAnalysis to be called first.
```

<a id="sym-1181976"></a>

## Audio::FMixerSubmix::BroadcastDelegates

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 321 · prototype

```
void Audio::FMixerSubmix::BroadcastDelegates()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180947)

Комментарий исходника

```
Broadcast the envelope and submix delegates on the game thread
```

<a id="sym-1181977"></a>

## Audio::FMixerSubmix::IsSoundfieldSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 324 · prototype

```
bool Audio::FMixerSubmix::IsSoundfieldSubmix() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180884)

Комментарий исходника

```
returns true if this submix is encoded to a soundfield.
```

<a id="sym-1181978"></a>

## Audio::FMixerSubmix::IsDefaultEndpointSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 327 · prototype

```
bool Audio::FMixerSubmix::IsDefaultEndpointSubmix() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180885)

Комментарий исходника

```
returns true if this submix sends it's audio to the default endpoint.
```

<a id="sym-1181979"></a>

## Audio::FMixerSubmix::IsExternalEndpointSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 330 · prototype

```
bool Audio::FMixerSubmix::IsExternalEndpointSubmix() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180886)

Комментарий исходника

```
Returns true if this submix sends its audio to an IAudioEndpoint.
```

<a id="sym-1181980"></a>

## Audio::FMixerSubmix::IsSoundfieldEndpointSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 333 · prototype

```
bool Audio::FMixerSubmix::IsSoundfieldEndpointSubmix() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180887)

Комментарий исходника

```
returns true if this submix sends its audio to an ISoundfieldEndpoint.
```

<a id="sym-1181981"></a>

## Audio::FMixerSubmix::IsDummyEndpointSubmix

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 336 · prototype

```
bool Audio::FMixerSubmix::IsDummyEndpointSubmix() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180888)

Комментарий исходника

```
Returns true if this is an endpoint type that should no-op for this platform
```

<a id="sym-1181982"></a>

## Audio::FMixerSubmix::IsRenderingAudio

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 339 · prototype

```
bool Audio::FMixerSubmix::IsRenderingAudio() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180898)

Комментарий исходника

```
Returns true if the submix is currently rendering audio. The current rendering time is passed in.
```

<a id="sym-1181983"></a>

## Audio::FMixerSubmix::SetAutoDisable

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 342 · prototype

```
void Audio::FMixerSubmix::SetAutoDisable(bool bInAutoDisable)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180899)

Комментарий исходника

```
Set whether or not this submix is told to auto disable.
```

<a id="sym-1181984"></a>

## Audio::FMixerSubmix::SetAutoDisableTime

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 345 · prototype

```
void Audio::FMixerSubmix::SetAutoDisableTime(float InAutoDisableTime)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180900)

Комментарий исходника

```
Sets the auto-disable time
```

<a id="sym-1181985"></a>

## Audio::FMixerSubmix::GetKeyForSubmixEncoding

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 349 · prototype

```
FSoundfieldEncodingKey Audio::FMixerSubmix::GetKeyForSubmixEncoding()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180948)

Комментарий исходника

```
Get a unique key for this submix's format and settings.
If another submix has an identical format and settings it will have an equivalent key.
```

<a id="sym-1181986"></a>

## Audio::FMixerSubmix::GetSoundfieldFactory

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 351 · prototype

```
ISoundfieldFactory * Audio::FMixerSubmix::GetSoundfieldFactory()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180949)

<a id="sym-1181987"></a>

## Audio::FMixerSubmix::GetSoundfieldSettings

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 353 · prototype

```
ISoundfieldEncodingSettingsProxy & Audio::FMixerSubmix::GetSoundfieldSettings()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180890)

<a id="sym-1181988"></a>

## Audio::FMixerSubmix::GetInitializationParamsForSoundfieldStream

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 355 · prototype

```
FAudioPluginInitializationParams Audio::FMixerSubmix::GetInitializationParamsForSoundfieldStream()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180891)

<a id="sym-1181989"></a>

## Audio::FMixerSubmix::GetDefaultPositionalDataForAudioDevice

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 357 · prototype

```
FSoundfieldSpeakerPositionalData Audio::FMixerSubmix::GetDefaultPositionalDataForAudioDevice()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180892)

<a id="sym-1181990"></a>

## Audio::FMixerSubmix::GetParent

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 359 · function

```
TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> Audio::FMixerSubmix::GetParent() const
```

AST · строки 359–359

```
359 Возвращает ParentSubmix
```

<a id="sym-1181991"></a>

## Audio::FMixerSubmix::GetChildren

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 360 · function

```
const TMap<uint32,FChildSubmixInfo> & Audio::FMixerSubmix::GetChildren() const
```

Границы Ctags · строки 360–360

```
360 Возвращает ChildSubmixes
```

<a id="sym-1181992"></a>

## Audio::FMixerSubmix::InitInternal

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 364 · prototype

```
void Audio::FMixerSubmix::InitInternal()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180841)

Комментарий исходника

```
Initialize the submix internal
```

<a id="sym-1181993"></a>

## Audio::FMixerSubmix::DownmixBuffer

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 367 · prototype

```
void Audio::FMixerSubmix::DownmixBuffer(const int32 InChannels,const FAlignedFloatBuffer & InBuffer,const int32 OutChannels,FAlignedFloatBuffer & OutNewBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180843)

Комментарий исходника

```
Down mix the given buffer to the desired down mix channel count
```

<a id="sym-1181994"></a>

## Audio::FMixerSubmix::MixBufferDownToMono

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 369 · prototype

```
void Audio::FMixerSubmix::MixBufferDownToMono(const FAlignedFloatBuffer & InBuffer,int32 NumInputChannels,FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180876)

<a id="sym-1181995"></a>

## Audio::FMixerSubmix::SetupSoundfieldEncodersForChildren

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 371 · prototype

```
void Audio::FMixerSubmix::SetupSoundfieldEncodersForChildren()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180877)

<a id="sym-1181996"></a>

## Audio::FMixerSubmix::SetupSoundfieldEncodingForChild

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 372 · prototype

```
void Audio::FMixerSubmix::SetupSoundfieldEncodingForChild(FChildSubmixInfo & InChild)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180878)

<a id="sym-1181997"></a>

## Audio::FMixerSubmix::SetupSoundfieldStreamForParent

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 375 · prototype

```
void Audio::FMixerSubmix::SetupSoundfieldStreamForParent()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180879)

Комментарий исходника

```
Check to see if we need to decode from ambisonics for parent
```

<a id="sym-1181998"></a>

## Audio::FMixerSubmix::SetUpSoundfieldPositionalData

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 378 · prototype

```
void Audio::FMixerSubmix::SetUpSoundfieldPositionalData(const TSharedPtr<Audio::FMixerSubmix,ESPMode::ThreadSafe> & InParentSubmix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180880)

Комментарий исходника

```
This sets up the ambisonics positional data for speakers, based on what new format we need to convert to.
```

<a id="sym-1181999"></a>

## Audio::FMixerSubmix::MixInSource

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 381 · prototype

```
void Audio::FMixerSubmix::MixInSource(const ISoundfieldAudioPacket & InAudio,const ISoundfieldEncodingSettingsProxy & InSettings,ISoundfieldAudioPacket & PacketToSumTo)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180881)

Комментарий исходника

```
Encode a source and sum it into the mixed soundfield.
```

<a id="sym-1182000"></a>

## Audio::FMixerSubmix::UpdateListenerRotation

Source/Runtime/AudioMixer/Public/AudioMixerSubmix.h, строка 383 · prototype

```
void Audio::FMixerSubmix::UpdateListenerRotation(const FQuat & InRotation)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180882)

