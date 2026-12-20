# Записи 99001–100000

[По модулям](README.md) · [Предыдущий том](symbols-0099.md) · [Следующий том](symbols-0101.md)

<a id="sym-99001"></a>

## UReverbVolumeComponent::UReverbVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 58 · function

```
UReverbVolumeComponent::UReverbVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–63

```
59 Инициализирует — : Super(ObjectInitializer)
61 Записывает в PayloadType значение AudioGameplay::EComponentPayload::AGCP_Listener
62 Записывает в bAutoActivate значение true
```

<a id="sym-99002"></a>

## UReverbVolumeComponent::SetReverbSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 65 · function

```
void UReverbVolumeComponent::SetReverbSettings(const FReverbSettings & NewReverbSettings)
```

AST · строки 65–71

```
67 Записывает в ReverbSettings значение NewReverbSettings
70 Вызывает NotifyDataChanged()
```

<a id="sym-99003"></a>

## UReverbVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 73 · function

```
TSharedPtr<FProxyVolumeMutator> UReverbVolumeComponent::FactoryMutator() const
```

AST · строки 73–76

```
75 Возвращает MakeShared<FProxyMutator_Reverb>()
```

<a id="sym-99004"></a>

## UReverbVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 78 · function

```
void UReverbVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 78–82

```
80 Объявляет — TSharedPtr<FProxyMutator_Reverb> ReverbMutator = StaticCastSharedPtr<FProxyMutator_Reverb>(Mutator);
81 Записывает в ReverbMutator->ReverbSettings значение ReverbSettings
```

<a id="sym-99005"></a>

## FProxyMutator_SubmixOverride::FProxyMutator_SubmixOverride

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 14 · function

```
FProxyMutator_SubmixOverride::FProxyMutator_SubmixOverride()
```

Выполняет присваивание MutatorName из MutatorSubmixOverrideName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в MutatorName значение MutatorSubmixOverrideName
```

<a id="sym-99006"></a>

## FProxyMutator_SubmixOverride::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 19 · function

```
void FProxyMutator_SubmixOverride::Apply(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 19–59

```
21 Вызывает check(IsInAudioThread())
23 Объявляет — FAudioDeviceHandle AudioDeviceHandle = FAudioDeviceManager::Get()->GetAudioDevice(Listener.GetOwningDeviceId());
24 Если (AudioDeviceHandle.IsValid())
26   Объявляет — FSoundEffectSubmixInitData InitData;
27   Записывает в InitData.DeviceID значение AudioDeviceHandle.GetDeviceID()
28   Записывает в InitData.SampleRate значение AudioDeviceHandle->GetSampleRate()
29   Объявляет — TArray<FSoundEffectSubmixPtr> SubmixEffectPresetChainOverride;
31   Перебор — for (const FAudioVolumeSubmixOverrideSettings& OverrideSettings : SubmixOverrideSettings)
33     Если (OverrideSettings.Submix && OverrideSettings.SubmixEffectChain.Num() > 0)
35       Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "SubmixOverride Apply - Submix: %ls, Priority: %d, VolumeID: %08x, EffectChain: %d effects, CrossfadeTime: %.3f", *OverrideSettings.Submix->GetName(), Priority, VolumeID, OverrideSettings.SubmixEffectChain.Num(), OverrideSettings.CrossfadeTime)
39       Перебор — for (USoundEffectSubmixPreset* SubmixEffectPreset : OverrideSettings.SubmixEffectChain)
41         Если (SubmixEffectPreset)
43           Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "  Effect: %ls", *SubmixEffectPreset->GetName())
45           Записывает в InitData.PresetSettings значение nullptr
46           Записывает в InitData.ParentPresetUniqueId значение SubmixEffectPreset->GetUniqueID()
48           Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
49           Вызывает SoundEffectSubmix->SetEnabled(true)
50           Вызывает SubmixEffectPresetChainOverride.Add(SoundEffectSubmix)
54       Вызывает AudioDeviceHandle->SetSubmixEffectChainOverride(OverrideSettings.Submix, SubmixEffectPresetChainOverride, OverrideSettings.CrossfadeTime)
55       Вызывает SubmixEffectPresetChainOverride.Reset()
```

<a id="sym-99007"></a>

## FProxyMutator_SubmixOverride::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 61 · function

```
void FProxyMutator_SubmixOverride::Remove(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 61–77

```
63 Вызывает check(IsInAudioThread())
65 Объявляет — FAudioDeviceHandle AudioDeviceHandle = FAudioDeviceManager::Get()->GetAudioDevice(Listener.GetOwningDeviceId());
66 Если (AudioDeviceHandle.IsValid())
69   Перебор — for (const FAudioVolumeSubmixOverrideSettings& OverrideSettings : SubmixOverrideSettings)
71     Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "SubmixOverride Remove - Submix: %ls, Priority: %d, VolumeID: %08x, CrossfadeTime: %.3f", OverrideSettings.Submix ? *OverrideSettings.Submix->GetName() : TEXT("null"), Priority, VolumeID, OverrideSettings.CrossfadeTime)
74     Вызывает AudioDeviceHandle->ClearSubmixEffectChainOverride(OverrideSettings.Submix, OverrideSettings.CrossfadeTime)
```

<a id="sym-99008"></a>

## USubmixOverrideVolumeComponent::USubmixOverrideVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 79 · function

```
USubmixOverrideVolumeComponent::USubmixOverrideVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–84

```
80 Инициализирует — : Super(ObjectInitializer)
82 Записывает в PayloadType значение AudioGameplay::EComponentPayload::AGCP_Listener
83 Записывает в bAutoActivate значение true
```

<a id="sym-99009"></a>

## USubmixOverrideVolumeComponent::SetSubmixOverrideSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 86 · function

```
void USubmixOverrideVolumeComponent::SetSubmixOverrideSettings(const TArray<FAudioVolumeSubmixOverrideSettings> & NewSubmixOverrideSettings)
```

AST · строки 86–92

```
88 Записывает в SubmixOverrideSettings значение NewSubmixOverrideSettings
91 Вызывает NotifyDataChanged()
```

<a id="sym-99010"></a>

## USubmixOverrideVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 94 · function

```
TSharedPtr<FProxyVolumeMutator> USubmixOverrideVolumeComponent::FactoryMutator() const
```

AST · строки 94–97

```
96 Возвращает MakeShared<FProxyMutator_SubmixOverride>()
```

<a id="sym-99011"></a>

## USubmixOverrideVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixOverrideVolumeComponent.cpp, строка 99 · function

```
void USubmixOverrideVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 99–103

```
101 Объявляет — TSharedPtr<FProxyMutator_SubmixOverride> SubmixMutator = StaticCastSharedPtr<FProxyMutator_SubmixOverride>(Mutator);
102 Записывает в SubmixMutator->SubmixOverrideSettings значение SubmixOverrideSettings
```

<a id="sym-99012"></a>

## FProxyMutator_SubmixSend::FProxyMutator_SubmixSend

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 11 · function

```
FProxyMutator_SubmixSend::FProxyMutator_SubmixSend()
```

Выполняет присваивание MutatorName из MutatorSubmixSendName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в MutatorName значение MutatorSubmixSendName
```

<a id="sym-99013"></a>

## FProxyMutator_SubmixSend::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 16 · function

```
void FProxyMutator_SubmixSend::Apply(FAudioProxyActiveSoundParams & Params) const
```

AST · строки 16–42

```
18 Вызывает check(IsInAudioThread())
23 Объявляет — EAudioVolumeLocationState LocationState = EAudioVolumeLocationState::OutsideTheVolume;
24 Если (Params.bListenerInVolume || !Params.bAllowSpatialization || Params.bUsingWorldSettings)
26   Записывает в LocationState значение EAudioVolumeLocationState::InsideTheVolume
29 Если (SubmixSendSettings.Num() > 0)
31   Перебор — for (const FAudioVolumeSubmixSendSettings& SendSetting : SubmixSendSettings)
33     Если (SendSetting.ListenerLocationState == LocationState)
35       Перебор — for (const FSoundSubmixSendInfo& SendInfo : SendSetting.SubmixSends)
37         Вызывает Params.SoundSubmixSends.Add(SendInfo)
```

<a id="sym-99014"></a>

## USubmixSendVolumeComponent::USubmixSendVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 44 · function

```
USubmixSendVolumeComponent::USubmixSendVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–49

```
45 Инициализирует — : Super(ObjectInitializer)
47 Записывает в PayloadType значение AudioGameplay::EComponentPayload::AGCP_ActiveSound
48 Записывает в bAutoActivate значение true
```

<a id="sym-99015"></a>

## USubmixSendVolumeComponent::SetSubmixSendSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 51 · function

```
void USubmixSendVolumeComponent::SetSubmixSendSettings(const TArray<FAudioVolumeSubmixSendSettings> & NewSubmixSendSettings)
```

AST · строки 51–57

```
53 Записывает в SubmixSendSettings значение NewSubmixSendSettings
56 Вызывает NotifyDataChanged()
```

<a id="sym-99016"></a>

## USubmixSendVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 59 · function

```
TSharedPtr<FProxyVolumeMutator> USubmixSendVolumeComponent::FactoryMutator() const
```

AST · строки 59–62

```
61 Возвращает MakeShared<FProxyMutator_SubmixSend>()
```

<a id="sym-99017"></a>

## USubmixSendVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/SubmixSendVolumeComponent.cpp, строка 64 · function

```
void USubmixSendVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 64–68

```
66 Объявляет — TSharedPtr<FProxyMutator_SubmixSend> SubmixMutator = StaticCastSharedPtr<FProxyMutator_SubmixSend>(Mutator);
67 Записывает в SubmixMutator->SubmixSendSettings значение SubmixSendSettings
```

<a id="sym-99018"></a>

## FProxyMutator_Attenuation::FProxyMutator_Attenuation

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 17 · prototype

```
FProxyMutator_Attenuation::FProxyMutator_Attenuation()
```

[Разбор связанной реализации](symbols-0099.md#sym-98886)

<a id="sym-99019"></a>

## FProxyMutator_Attenuation::~FProxyMutator_Attenuation

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 18 · prototype

```
FProxyMutator_Attenuation::~FProxyMutator_Attenuation()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99020"></a>

## FProxyMutator_Attenuation::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 25 · prototype

```
void FProxyMutator_Attenuation::Apply(FInteriorSettings & InteriorSettings) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98887)

<a id="sym-99021"></a>

## FProxyMutator_Attenuation::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 26 · prototype

```
void FProxyMutator_Attenuation::Apply(FAudioProxyActiveSoundParams & Params) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98888)

<a id="sym-99022"></a>

## UAttenuationVolumeComponent::~UAttenuationVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 45 · prototype

```
UAttenuationVolumeComponent::~UAttenuationVolumeComponent()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99023"></a>

## UAttenuationVolumeComponent::SetExteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 48 · prototype

```
UE_API void UAttenuationVolumeComponent::SetExteriorVolume(float Volume,float InterpolateTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98890)

<a id="sym-99024"></a>

## UAttenuationVolumeComponent::GetExteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 50 · function

```
float UAttenuationVolumeComponent::GetExteriorVolume() const
```

AST · строки 50–50

```
50 Возвращает ExteriorVolume
```

<a id="sym-99025"></a>

## UAttenuationVolumeComponent::GetExteriorTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 51 · function

```
float UAttenuationVolumeComponent::GetExteriorTime() const
```

AST · строки 51–51

```
51 Возвращает ExteriorTime
```

<a id="sym-99026"></a>

## UAttenuationVolumeComponent::SetInteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 54 · prototype

```
UE_API void UAttenuationVolumeComponent::SetInteriorVolume(float Volume,float InterpolateTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98891)

<a id="sym-99027"></a>

## UAttenuationVolumeComponent::GetInteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 56 · function

```
float UAttenuationVolumeComponent::GetInteriorVolume() const
```

AST · строки 56–56

```
56 Возвращает InteriorVolume
```

<a id="sym-99028"></a>

## UAttenuationVolumeComponent::GetInteriorTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 57 · function

```
float UAttenuationVolumeComponent::GetInteriorTime() const
```

AST · строки 57–57

```
57 Возвращает InteriorTime
```

<a id="sym-99029"></a>

## UAttenuationVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 62 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> UAttenuationVolumeComponent::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98892)

Комментарий исходника

```
~ Begin UAudioGameplayVolumeMutator interface
```

<a id="sym-99030"></a>

## UAttenuationVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AttenuationVolumeComponent.h, строка 63 · prototype

```
UE_API void UAttenuationVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98893)

<a id="sym-99031"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAudioGameplayVolumeEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FAudioGameplayVolumeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99032"></a>

## AAudioGameplayVolume::GetEnabled

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 45 · function

```
bool AAudioGameplayVolume::GetEnabled() const
```

AST · строки 45–45

```
45 Возвращает bEnabled
```

<a id="sym-99033"></a>

## AAudioGameplayVolume::SetEnabled

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 49 · prototype

```
UE_API void AAudioGameplayVolume::SetEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0099.md#sym-98895)

Комментарий исходника

```
Sets whether the volume is enabled
```

<a id="sym-99034"></a>

## AAudioGameplayVolume::OnListenerEnter

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 53 · prototype

```
UE_API void AAudioGameplayVolume::OnListenerEnter()
```

Явное объявление · строки 53–53

```
53 Событие AAudioGameplayVolume::OnListenerEnter допускает переопределение в Blueprint. Нативная точка реализации — OnListenerEnter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98896)

<a id="sym-99035"></a>

## AAudioGameplayVolume::OnListenerExit

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 57 · prototype

```
UE_API void AAudioGameplayVolume::OnListenerExit()
```

Явное объявление · строки 57–57

```
57 Событие AAudioGameplayVolume::OnListenerExit допускает переопределение в Blueprint. Нативная точка реализации — OnListenerExit_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98897)

<a id="sym-99036"></a>

## AAudioGameplayVolume::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 67 · prototype

```
UE_API void AAudioGameplayVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98898)

<a id="sym-99037"></a>

## AAudioGameplayVolume::ShouldCheckCollisionComponentForErrors

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 68 · function

```
bool AAudioGameplayVolume::ShouldCheckCollisionComponentForErrors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-99038"></a>

## AAudioGameplayVolume::GetLifetimeReplicatedProps

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 70 · prototype

```
UE_API void AAudioGameplayVolume::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98899)

<a id="sym-99039"></a>

## AAudioGameplayVolume::PostInitializeComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 74 · prototype

```
UE_API void AAudioGameplayVolume::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0099.md#sym-98900)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-99040"></a>

## AAudioGameplayVolume::PostRegisterAllComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 75 · prototype

```
UE_API void AAudioGameplayVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0099.md#sym-98901)

<a id="sym-99041"></a>

## AAudioGameplayVolume::PostUnregisterAllComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 76 · prototype

```
UE_API void AAudioGameplayVolume::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0099.md#sym-98902)

<a id="sym-99042"></a>

## AAudioGameplayVolume::OnComponentDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 80 · prototype

```
UE_API void AAudioGameplayVolume::OnComponentDataChanged()
```

[Разбор связанной реализации](symbols-0099.md#sym-98903)

Комментарий исходника

```
Called by a child component to notify our proxy may need updating
```

<a id="sym-99043"></a>

## AAudioGameplayVolume::CanSupportProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 82 · prototype

```
UE_API bool AAudioGameplayVolume::CanSupportProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98904)

<a id="sym-99044"></a>

## AAudioGameplayVolume::OnRep_bEnabled

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 87 · prototype

```
UE_API void AAudioGameplayVolume::OnRep_bEnabled()
```

[Разбор связанной реализации](symbols-0099.md#sym-98905)

<a id="sym-99045"></a>

## AAudioGameplayVolume::TransformUpdated

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 89 · prototype

```
UE_API void AAudioGameplayVolume::TransformUpdated(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0099.md#sym-98906)

<a id="sym-99046"></a>

## AAudioGameplayVolume::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 91 · prototype

```
UE_API void AAudioGameplayVolume::AddProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98907)

<a id="sym-99047"></a>

## AAudioGameplayVolume::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 92 · prototype

```
UE_API void AAudioGameplayVolume::RemoveProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98908)

<a id="sym-99048"></a>

## AAudioGameplayVolume::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolume.h, строка 93 · prototype

```
UE_API void AAudioGameplayVolume::UpdateProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98909)

<a id="sym-99049"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAudioGameplayVolumeProxyStateChange)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioGameplayVolumeProxyStateChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99050"></a>

## UAudioGameplayVolumeComponent::~UAudioGameplayVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 35 · prototype

```
UAudioGameplayVolumeComponent::~UAudioGameplayVolumeComponent()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99051"></a>

## UAudioGameplayVolumeComponent::SetProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 37 · prototype

```
UE_API void UAudioGameplayVolumeComponent::SetProxy(UAudioGameplayVolumeProxy * NewProxy)
```

[Разбор связанной реализации](symbols-0099.md#sym-98911)

<a id="sym-99052"></a>

## UAudioGameplayVolumeComponent::GetProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 38 · function

```
UAudioGameplayVolumeProxy * UAudioGameplayVolumeComponent::GetProxy() const
```

AST · строки 38–38

```
38 Возвращает Proxy
```

<a id="sym-99053"></a>

## UAudioGameplayVolumeComponent::OnComponentDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 41 · prototype

```
UE_API void UAudioGameplayVolumeComponent::OnComponentDataChanged()
```

[Разбор связанной реализации](symbols-0099.md#sym-98912)

Комментарий исходника

```
Called by a component on same actor to notify our proxy may need updating
```

<a id="sym-99054"></a>

## UAudioGameplayVolumeComponent::EnterProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 44 · prototype

```
UE_API void UAudioGameplayVolumeComponent::EnterProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98913)

Комментарий исходника

```
Called when the proxy is 'entered' - This is when the proxy goes from zero listeners to at least one.
```

<a id="sym-99055"></a>

## UAudioGameplayVolumeComponent::ExitProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 47 · prototype

```
UE_API void UAudioGameplayVolumeComponent::ExitProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98914)

Комментарий исходника

```
Called when the proxy is 'exited' - This is when the proxy goes from at least one listeners to zero.
```

<a id="sym-99056"></a>

## UAudioGameplayVolumeComponent::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 67 · prototype

```
UE_API void UAudioGameplayVolumeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98915)

<a id="sym-99057"></a>

## UAudioGameplayVolumeComponent::OnRegister

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 71 · prototype

```
UE_API void UAudioGameplayVolumeComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0099.md#sym-98916)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-99058"></a>

## UAudioGameplayVolumeComponent::OnUnregister

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 72 · prototype

```
UE_API void UAudioGameplayVolumeComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0099.md#sym-98917)

<a id="sym-99059"></a>

## UAudioGameplayVolumeComponent::Enable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 76 · prototype

```
UE_API void UAudioGameplayVolumeComponent::Enable()
```

[Разбор связанной реализации](symbols-0099.md#sym-98918)

Комментарий исходника

```
~ Begin UAudioGameplayComponent Interface
```

<a id="sym-99060"></a>

## UAudioGameplayVolumeComponent::Disable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 77 · prototype

```
UE_API void UAudioGameplayVolumeComponent::Disable()
```

[Разбор связанной реализации](symbols-0099.md#sym-98919)

<a id="sym-99061"></a>

## UAudioGameplayVolumeComponent::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 80 · prototype

```
UE_API void UAudioGameplayVolumeComponent::AddProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98920)

<a id="sym-99062"></a>

## UAudioGameplayVolumeComponent::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 81 · prototype

```
UE_API void UAudioGameplayVolumeComponent::RemoveProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98921)

<a id="sym-99063"></a>

## UAudioGameplayVolumeComponent::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 82 · prototype

```
UE_API void UAudioGameplayVolumeComponent::UpdateProxy() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98922)

<a id="sym-99064"></a>

## UAudioGameplayVolumeComponent::GetSubsystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 84 · prototype

```
UE_API UAudioGameplayVolumeSubsystem * UAudioGameplayVolumeComponent::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98923)

<a id="sym-99065"></a>

## UAudioGameplayVolumeComponentBase::~UAudioGameplayVolumeComponentBase

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeComponent.h, строка 99 · prototype

```
UAudioGameplayVolumeComponentBase::~UAudioGameplayVolumeComponentBase()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99066"></a>

## FInterpolatedInteriorSettings::FInterpolatedInteriorSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 18 · prototype

```
FInterpolatedInteriorSettings::FInterpolatedInteriorSettings()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99067"></a>

## FInterpolatedInteriorSettings::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 21 · prototype

```
void FInterpolatedInteriorSettings::Apply(const FInteriorSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0099.md#sym-98925)

Комментарий исходника

```
Set a new interior settings target
```

<a id="sym-99068"></a>

## FInterpolatedInteriorSettings::Interpolate

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 24 · prototype

```
float FInterpolatedInteriorSettings::Interpolate(double CurrentTime,double EndTime) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98926)

Комментарий исходника

```
Interpolates between the source and end
```

<a id="sym-99069"></a>

## FInterpolatedInteriorSettings::UpdateInteriorValues

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 27 · prototype

```
void FInterpolatedInteriorSettings::UpdateInteriorValues()
```

[Разбор связанной реализации](symbols-0099.md#sym-98927)

Комментарий исходника

```
Updates the current state of the interior settings
```

<a id="sym-99070"></a>

## FInterpolatedInteriorSettings::SetInteriorStartTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 29 · function

```
void FInterpolatedInteriorSettings::SetInteriorStartTime(double InTime)
```

Выполняет присваивание InteriorStartTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в InteriorStartTime значение InTime
```

<a id="sym-99071"></a>

## FInterpolatedInteriorSettings::GetInteriorStartTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 31 · function

```
double FInterpolatedInteriorSettings::GetInteriorStartTime() const
```

AST · строки 31–31

```
31 Возвращает InteriorStartTime
```

<a id="sym-99072"></a>

## FInterpolatedInteriorSettings::GetInteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 33 · function

```
float FInterpolatedInteriorSettings::GetInteriorVolume() const
```

AST · строки 33–33

```
33 Возвращает InteriorSettings.InteriorVolume
```

<a id="sym-99073"></a>

## FInterpolatedInteriorSettings::GetInteriorVolumeInterp

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 34 · function

```
float FInterpolatedInteriorSettings::GetInteriorVolumeInterp() const
```

AST · строки 34–34

```
34 Возвращает InteriorVolumeInterp
```

<a id="sym-99074"></a>

## FInterpolatedInteriorSettings::GetExteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 36 · function

```
float FInterpolatedInteriorSettings::GetExteriorVolume() const
```

AST · строки 36–36

```
36 Возвращает InteriorSettings.ExteriorVolume
```

<a id="sym-99075"></a>

## FInterpolatedInteriorSettings::GetExteriorVolumeInterp

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 37 · function

```
float FInterpolatedInteriorSettings::GetExteriorVolumeInterp() const
```

AST · строки 37–37

```
37 Возвращает ExteriorVolumeInterp
```

<a id="sym-99076"></a>

## FInterpolatedInteriorSettings::GetInteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 39 · function

```
float FInterpolatedInteriorSettings::GetInteriorLPF() const
```

AST · строки 39–39

```
39 Возвращает InteriorSettings.InteriorLPF
```

<a id="sym-99077"></a>

## FInterpolatedInteriorSettings::GetInteriorLPFInterp

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 40 · function

```
float FInterpolatedInteriorSettings::GetInteriorLPFInterp() const
```

AST · строки 40–40

```
40 Возвращает InteriorLPFInterp
```

<a id="sym-99078"></a>

## FInterpolatedInteriorSettings::GetExteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 42 · function

```
float FInterpolatedInteriorSettings::GetExteriorLPF() const
```

AST · строки 42–42

```
42 Возвращает InteriorSettings.ExteriorLPF
```

<a id="sym-99079"></a>

## FInterpolatedInteriorSettings::GetExteriorLPFInterp

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 43 · function

```
float FInterpolatedInteriorSettings::GetExteriorLPFInterp() const
```

AST · строки 43–43

```
43 Возвращает ExteriorLPFInterp
```

<a id="sym-99080"></a>

## FInterpolatedInteriorSettings::IsWorldSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 45 · function

```
bool FInterpolatedInteriorSettings::IsWorldSettings() const
```

AST · строки 45–45

```
45 Возвращает InteriorSettings.bIsWorldSettings
```

<a id="sym-99081"></a>

## FAudioGameplayVolumeListener::FAudioGameplayVolumeListener

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 73 · prototype

```
FAudioGameplayVolumeListener::FAudioGameplayVolumeListener()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99082"></a>

## FAudioGameplayVolumeListener::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 75 · prototype

```
void FAudioGameplayVolumeListener::Update(const FAudioProxyMutatorSearchResult & Result,const FVector & InPosition,uint32 InDeviceId)
```

[Разбор связанной реализации](symbols-0099.md#sym-98928)

<a id="sym-99083"></a>

## FAudioGameplayVolumeListener::GetCurrentProxies

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 77 · function

```
const TSet<uint32> & FAudioGameplayVolumeListener::GetCurrentProxies() const
```

Границы Ctags · строки 77–77

```
77 Возвращает CurrentProxies
```

<a id="sym-99084"></a>

## FAudioGameplayVolumeListener::GetOwningDeviceId

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 79 · function

```
uint32 FAudioGameplayVolumeListener::GetOwningDeviceId() const
```

AST · строки 79–79

```
79 Возвращает OwningDeviceId
```

<a id="sym-99085"></a>

## FAudioGameplayVolumeListener::GetAffectedByLegacySystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 81 · function

```
bool FAudioGameplayVolumeListener::GetAffectedByLegacySystem() const
```

AST · строки 81–81

```
81 Возвращает bAffectedByLegacySystem
```

<a id="sym-99086"></a>

## FAudioGameplayVolumeListener::SetAffectedByLegacySystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 82 · function

```
void FAudioGameplayVolumeListener::SetAffectedByLegacySystem(bool bIsAffected)
```

Выполняет присваивание bAffectedByLegacySystem из bIsAffected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bAffectedByLegacySystem значение bIsAffected
```

<a id="sym-99087"></a>

## FAudioGameplayVolumeListener::GetInteriorSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeListener.h, строка 84 · function

```
const FInterpolatedInteriorSettings & FAudioGameplayVolumeListener::GetInteriorSettings() const
```

Границы Ctags · строки 84–84

```
84 Возвращает InteriorSettings
```

<a id="sym-99088"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AudioGameplayVolumeLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-99089"></a>

## FAudioGameplayVolumeModule::StartupModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeModule.h, строка 15 · prototype

```
void FAudioGameplayVolumeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98930)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-99090"></a>

## FAudioGameplayVolumeModule::ShutdownModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeModule.h, строка 16 · prototype

```
void FAudioGameplayVolumeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98931)

<a id="sym-99091"></a>

## FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 23 · prototype

```
FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-99092"></a>

## FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 24 · prototype

```
FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams(const FAudioGameplayActiveSoundInfo & SoundInfo,const FAudioGameplayVolumeListener & InListener)
```

[Разбор связанной реализации](symbols-0099.md#sym-98932)

<a id="sym-99093"></a>

## FAudioProxyActiveSoundParams::UpdateInteriorValues

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 42 · prototype

```
void FAudioProxyActiveSoundParams::UpdateInteriorValues()
```

[Разбор связанной реализации](symbols-0099.md#sym-98933)

<a id="sym-99094"></a>

## FProxyVolumeMutator::FProxyVolumeMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 52 · prototype

```
UE_API FProxyVolumeMutator::FProxyVolumeMutator()
```

[Разбор связанной реализации](symbols-0099.md#sym-98934)

<a id="sym-99095"></a>

## FProxyVolumeMutator::~FProxyVolumeMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 53 · prototype

```
FProxyVolumeMutator::~FProxyVolumeMutator()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99096"></a>

## FProxyVolumeMutator::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 57 · prototype

```
void FProxyVolumeMutator::Apply(FInteriorSettings & InteriorSettings) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98935)

<a id="sym-99097"></a>

## FProxyVolumeMutator::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 58 · function

```
void FProxyVolumeMutator::Apply(FAudioProxyActiveSoundParams & Params) const
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-99098"></a>

## FProxyVolumeMutator::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 59 · function

```
void FProxyVolumeMutator::Apply(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-99099"></a>

## FProxyVolumeMutator::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 61 · function

```
void FProxyVolumeMutator::Remove(FAudioProxyActiveSoundParams & Params) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-99100"></a>

## FProxyVolumeMutator::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 62 · function

```
void FProxyVolumeMutator::Remove(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-99101"></a>

## FProxyVolumeMutator::HasPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 64 · prototype

```
UE_API bool FProxyVolumeMutator::HasPayloadType(PayloadFlags InType) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98936)

<a id="sym-99102"></a>

## UAudioGameplayVolumeMutator::~UAudioGameplayVolumeMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 91 · prototype

```
UAudioGameplayVolumeMutator::~UAudioGameplayVolumeMutator()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99103"></a>

## UAudioGameplayVolumeMutator::SetPriority

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 94 · prototype

```
UE_API void UAudioGameplayVolumeMutator::SetPriority(int32 InPriority)
```

[Разбор связанной реализации](symbols-0099.md#sym-98938)

<a id="sym-99104"></a>

## UAudioGameplayVolumeMutator::GetPriority

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 96 · function

```
int32 UAudioGameplayVolumeMutator::GetPriority() const
```

AST · строки 96–96

```
96 Возвращает Priority
```

<a id="sym-99105"></a>

## UAudioGameplayVolumeMutator::CreateMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 99 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> UAudioGameplayVolumeMutator::CreateMutator() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98939)

Комментарий исходника

```
Create and fill the appropriate proxy mutator for this component
```

<a id="sym-99106"></a>

## UAudioGameplayVolumeMutator::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 103 · prototype

```
UE_API void UAudioGameplayVolumeMutator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98940)

<a id="sym-99107"></a>

## UAudioGameplayVolumeMutator::Enable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 110 · prototype

```
UE_API void UAudioGameplayVolumeMutator::Enable()
```

[Разбор связанной реализации](symbols-0099.md#sym-98941)

Комментарий исходника

```
~ Begin UAudioGameplayComponent interface
```

<a id="sym-99108"></a>

## UAudioGameplayVolumeMutator::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 114 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> UAudioGameplayVolumeMutator::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98942)

Комментарий исходника

```
Create this component's type of mutator
```

<a id="sym-99109"></a>

## UAudioGameplayVolumeMutator::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 117 · function

```
void UAudioGameplayVolumeMutator::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-99110"></a>

## UAudioGameplayVolumeMutator::NotifyDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 120 · prototype

```
UE_API void UAudioGameplayVolumeMutator::NotifyDataChanged() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98943)

Комментарий исходника

```
Notify our parent volume our proxy may need updating
```

<a id="sym-99111"></a>

## UAudioGameplayVolumeMutator::CopyAudioDataToMutatorBase

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeMutator.h, строка 129 · prototype

```
UE_API void UAudioGameplayVolumeMutator::CopyAudioDataToMutatorBase(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98944)

Комментарий исходника

```
Called for you during mutator creation. See CopyAudioDataToMutator for adding data to derived classes
```

<a id="sym-99112"></a>

## UAudioGameplayVolumeProxy::~UAudioGameplayVolumeProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 38 · prototype

```
UAudioGameplayVolumeProxy::~UAudioGameplayVolumeProxy()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99113"></a>

## UAudioGameplayVolumeProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 40 · prototype

```
UE_API bool UAudioGameplayVolumeProxy::ContainsPosition(const FVector & Position) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98946)

<a id="sym-99114"></a>

## UAudioGameplayVolumeProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 41 · prototype

```
UE_API void UAudioGameplayVolumeProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

[Разбор связанной реализации](symbols-0099.md#sym-98947)

<a id="sym-99115"></a>

## UAudioGameplayVolumeProxy::CollectMutators

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 43 · prototype

```
UE_API void UAudioGameplayVolumeProxy::CollectMutators(ProxyMutatorList & OutMutators) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98948)

<a id="sym-99116"></a>

## UAudioGameplayVolumeProxy::AddPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 45 · prototype

```
UE_API void UAudioGameplayVolumeProxy::AddPayloadType(PayloadFlags InType)
```

[Разбор связанной реализации](symbols-0099.md#sym-98949)

<a id="sym-99117"></a>

## UAudioGameplayVolumeProxy::HasPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 46 · prototype

```
UE_API bool UAudioGameplayVolumeProxy::HasPayloadType(PayloadFlags InType) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98950)

<a id="sym-99118"></a>

## UAudioGameplayVolumeProxy::GetVolumeID

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 48 · prototype

```
UE_API uint32 UAudioGameplayVolumeProxy::GetVolumeID() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98951)

<a id="sym-99119"></a>

## UAudioGameplayVolumeProxy::GetWorldID

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 49 · prototype

```
UE_API uint32 UAudioGameplayVolumeProxy::GetWorldID() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98952)

<a id="sym-99120"></a>

## UAudioGameplayVolumeProxy::DrawVisualization

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 52 · function

```
void UAudioGameplayVolumeProxy::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-99121"></a>

## UAudioGameplayVolumeProxy::GetOwnerName

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 64 · prototype

```
FName UAudioGameplayVolumeProxy::GetOwnerName() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98953)

<a id="sym-99122"></a>

## UAGVPrimitiveComponentProxy::~UAGVPrimitiveComponentProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 86 · prototype

```
UAGVPrimitiveComponentProxy::~UAGVPrimitiveComponentProxy()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99123"></a>

## UAGVPrimitiveComponentProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 88 · prototype

```
UE_API bool UAGVPrimitiveComponentProxy::ContainsPosition(const FVector & Position) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98954)

<a id="sym-99124"></a>

## UAGVPrimitiveComponentProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 89 · prototype

```
UE_API void UAGVPrimitiveComponentProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

[Разбор связанной реализации](symbols-0099.md#sym-98955)

<a id="sym-99125"></a>

## UAGVConditionProxy::~UAGVConditionProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 113 · prototype

```
UAGVConditionProxy::~UAGVConditionProxy()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99126"></a>

## UAGVConditionProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 115 · prototype

```
UE_API bool UAGVConditionProxy::ContainsPosition(const FVector & Position) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98956)

<a id="sym-99127"></a>

## UAGVConditionProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeProxy.h, строка 116 · prototype

```
UE_API void UAGVConditionProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

[Разбор связанной реализации](symbols-0099.md#sym-98957)

<a id="sym-99128"></a>

## FAudioGameplayActiveSoundInfo::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 36 · prototype

```
void FAudioGameplayActiveSoundInfo::Update(double ListenerInteriorStartTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98958)

<a id="sym-99129"></a>

## FAudioProxyMutatorSearchResult::Reset

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 58 · function

```
void FAudioProxyMutatorSearchResult::Reset()
```

AST · строки 58–64

```
60 Вызывает VolumeSet.Reset()
61 Вызывает MatchingMutators.Empty()
62 Записывает в ReverbSettings значение FReverbSettings()
63 Записывает в InteriorSettings значение FInteriorSettings()
```

<a id="sym-99130"></a>

## FAudioProxyMutatorSearchObject::SearchVolumes

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 84 · prototype

```
void FAudioProxyMutatorSearchObject::SearchVolumes(const TArray<UAudioGameplayVolumeProxy * > & ProxyVolumes,FAudioProxyMutatorSearchResult & OutResult)
```

[Разбор связанной реализации](symbols-0099.md#sym-98959)

<a id="sym-99131"></a>

## FAudioGameplayVolumeProxyInfo::FAudioGameplayVolumeProxyInfo

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 94 · prototype

```
FAudioGameplayVolumeProxyInfo::FAudioGameplayVolumeProxyInfo()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99132"></a>

## FAudioGameplayVolumeProxyInfo::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 97 · prototype

```
void FAudioGameplayVolumeProxyInfo::Update(const TArray<FAudioGameplayVolumeListener> & VolumeListeners,FAudioGameplayProxyUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0099.md#sym-98962)

Комментарий исходника

```
Aggregate proxies from all listeners into a single world list
```

<a id="sym-99133"></a>

## FAudioGameplayVolumeProxyInfo::AddListenerIndex

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 100 · prototype

```
void FAudioGameplayVolumeProxyInfo::AddListenerIndex(int32 ListenerIndex)
```

[Разбор связанной реализации](symbols-0099.md#sym-98963)

Комментарий исходника

```
Add a listener's index to be checked on the next Update call
```

<a id="sym-99134"></a>

## FAudioGameplayVolumeProxyInfo::IsVolumeInCurrentList

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 103 · prototype

```
bool FAudioGameplayVolumeProxyInfo::IsVolumeInCurrentList(uint32 VolumeID) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98964)

Комментарий исходника

```
Returns true if the volume contains at least one listener
```

<a id="sym-99135"></a>

## UAudioGameplayVolumeSubsystem::~UAudioGameplayVolumeSubsystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 124 · prototype

```
UAudioGameplayVolumeSubsystem::~UAudioGameplayVolumeSubsystem()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99136"></a>

## UAudioGameplayVolumeSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 127 · prototype

```
bool UAudioGameplayVolumeSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98965)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-99137"></a>

## UAudioGameplayVolumeSubsystem::Deinitialize

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 128 · prototype

```
void UAudioGameplayVolumeSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0099.md#sym-98966)

<a id="sym-99138"></a>

## UAudioGameplayVolumeSubsystem::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 132 · prototype

```
void UAudioGameplayVolumeSubsystem::Update()
```

[Разбор связанной реализации](symbols-0099.md#sym-98967)

Комментарий исходника

```
~ Begin UAudioEngineSubsystem interface
```

<a id="sym-99139"></a>

## UAudioGameplayVolumeSubsystem::GatherInteriorData

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 136 · prototype

```
void UAudioGameplayVolumeSubsystem::GatherInteriorData(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

[Разбор связанной реализации](symbols-0099.md#sym-98968)

Комментарий исходника

```
~ Begin IActiveSoundUpdateInterface
```

<a id="sym-99140"></a>

## UAudioGameplayVolumeSubsystem::ApplyInteriorSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 137 · prototype

```
void UAudioGameplayVolumeSubsystem::ApplyInteriorSettings(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

[Разбор связанной реализации](symbols-0099.md#sym-98969)

<a id="sym-99141"></a>

## UAudioGameplayVolumeSubsystem::NotifyActiveSoundDeleting

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 138 · prototype

```
void UAudioGameplayVolumeSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0099.md#sym-98970)

<a id="sym-99142"></a>

## UAudioGameplayVolumeSubsystem::AddVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 142 · prototype

```
void UAudioGameplayVolumeSubsystem::AddVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98971)

Комментарий исходника

```
Add a volume to the system
```

<a id="sym-99143"></a>

## UAudioGameplayVolumeSubsystem::UpdateVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 145 · prototype

```
void UAudioGameplayVolumeSubsystem::UpdateVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98973)

Комментарий исходника

```
Update an existing volume in the system
```

<a id="sym-99144"></a>

## UAudioGameplayVolumeSubsystem::RemoveVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 148 · prototype

```
void UAudioGameplayVolumeSubsystem::RemoveVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98975)

Комментарий исходника

```
Remove a volume from the system
```

<a id="sym-99145"></a>

## UAudioGameplayVolumeSubsystem::DoesSupportWorld

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 153 · prototype

```
bool UAudioGameplayVolumeSubsystem::DoesSupportWorld(UWorld * World) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98978)

Комментарий исходника

```
Returns true if we allow volumes from the world's type
```

<a id="sym-99146"></a>

## UAudioGameplayVolumeSubsystem::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 156 · prototype

```
bool UAudioGameplayVolumeSubsystem::AddProxy(uint32 AudioGameplayVolumeID,uint32 WorldID)
```

[Разбор связанной реализации](symbols-0099.md#sym-98979)

Комментарий исходника

```
(Audio Thread Only) Add, Update, Remove ProxyVolumes
```

<a id="sym-99147"></a>

## UAudioGameplayVolumeSubsystem::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 157 · prototype

```
bool UAudioGameplayVolumeSubsystem::UpdateProxy(uint32 AudioGameplayVolumeID)
```

[Разбор связанной реализации](symbols-0099.md#sym-98980)

<a id="sym-99148"></a>

## UAudioGameplayVolumeSubsystem::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 158 · prototype

```
bool UAudioGameplayVolumeSubsystem::RemoveProxy(uint32 AudioGameplayVolumeID)
```

[Разбор связанной реализации](symbols-0099.md#sym-98981)

<a id="sym-99149"></a>

## UAudioGameplayVolumeSubsystem::IsAnyListenerInVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 161 · prototype

```
bool UAudioGameplayVolumeSubsystem::IsAnyListenerInVolume(uint32 WorldID,uint32 VolumeID) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98984)

Комментарий исходника

```
Returns true if a listener associated with WorldID is inside the volume (by ID)
```

<a id="sym-99150"></a>

## UAudioGameplayVolumeSubsystem::UpdateComponentsFromProxyInfo

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 164 · prototype

```
void UAudioGameplayVolumeSubsystem::UpdateComponentsFromProxyInfo(const FAudioGameplayProxyUpdateResult & ProxyResults) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98985)

Комментарий исходника

```
Update the components driven by proxies on the game thread
```

<a id="sym-99151"></a>

## UAudioGameplayVolumeSubsystem::UpdateFromListeners

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 167 · prototype

```
void UAudioGameplayVolumeSubsystem::UpdateFromListeners()
```

[Разбор связанной реализации](symbols-0099.md#sym-98986)

Комментарий исходника

```
Update our representation of audio listeners on the audio thread
```

<a id="sym-99152"></a>

## UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/AudioGameplayVolumeSubsystem.h, строка 170 · prototype

```
void UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList()
```

[Разбор связанной реализации](symbols-0099.md#sym-98982)

Комментарий исходника

```
Generate a list of volume proxies from our component list
```

<a id="sym-99153"></a>

## FProxyMutator_Filter::FProxyMutator_Filter

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 17 · prototype

```
FProxyMutator_Filter::FProxyMutator_Filter()
```

[Разбор связанной реализации](symbols-0099.md#sym-98988)

<a id="sym-99154"></a>

## FProxyMutator_Filter::~FProxyMutator_Filter

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 18 · prototype

```
FProxyMutator_Filter::~FProxyMutator_Filter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99155"></a>

## FProxyMutator_Filter::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 25 · prototype

```
void FProxyMutator_Filter::Apply(FInteriorSettings & InteriorSettings) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98989)

<a id="sym-99156"></a>

## FProxyMutator_Filter::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 26 · prototype

```
void FProxyMutator_Filter::Apply(FAudioProxyActiveSoundParams & Params) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98990)

<a id="sym-99157"></a>

## UFilterVolumeComponent::~UFilterVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 43 · prototype

```
UFilterVolumeComponent::~UFilterVolumeComponent()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99158"></a>

## UFilterVolumeComponent::SetExteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 46 · prototype

```
UE_API void UFilterVolumeComponent::SetExteriorLPF(float Volume,float InterpolateTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98992)

<a id="sym-99159"></a>

## UFilterVolumeComponent::GetExteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 48 · function

```
float UFilterVolumeComponent::GetExteriorLPF() const
```

AST · строки 48–48

```
48 Возвращает ExteriorLPF
```

<a id="sym-99160"></a>

## UFilterVolumeComponent::GetExteriorLPFTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 49 · function

```
float UFilterVolumeComponent::GetExteriorLPFTime() const
```

AST · строки 49–49

```
49 Возвращает ExteriorLPFTime
```

<a id="sym-99161"></a>

## UFilterVolumeComponent::SetInteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 52 · prototype

```
UE_API void UFilterVolumeComponent::SetInteriorLPF(float Volume,float InterpolateTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98993)

<a id="sym-99162"></a>

## UFilterVolumeComponent::GetInteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 54 · function

```
float UFilterVolumeComponent::GetInteriorLPF() const
```

AST · строки 54–54

```
54 Возвращает InteriorLPF
```

<a id="sym-99163"></a>

## UFilterVolumeComponent::GetInteriorLPFTime

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 55 · function

```
float UFilterVolumeComponent::GetInteriorLPFTime() const
```

AST · строки 55–55

```
55 Возвращает InteriorLPFTime
```

<a id="sym-99164"></a>

## UFilterVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 60 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> UFilterVolumeComponent::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98994)

Комментарий исходника

```
~ Begin UAudioGameplayVolumeMutator interface
```

<a id="sym-99165"></a>

## UFilterVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/FilterVolumeComponent.h, строка 61 · prototype

```
UE_API void UFilterVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98995)

<a id="sym-99166"></a>

## FProxyMutator_Reverb::FProxyMutator_Reverb

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 18 · prototype

```
FProxyMutator_Reverb::FProxyMutator_Reverb()
```

[Разбор связанной реализации](symbols-0099.md#sym-98996)

<a id="sym-99167"></a>

## FProxyMutator_Reverb::~FProxyMutator_Reverb

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 19 · prototype

```
FProxyMutator_Reverb::~FProxyMutator_Reverb()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99168"></a>

## FProxyMutator_Reverb::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 23 · prototype

```
void FProxyMutator_Reverb::Apply(FAudioGameplayVolumeListener & Listener) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98997)

<a id="sym-99169"></a>

## FProxyMutator_Reverb::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 24 · prototype

```
void FProxyMutator_Reverb::Remove(FAudioGameplayVolumeListener & Listener) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98999)

<a id="sym-99170"></a>

## UReverbVolumeComponent::~UReverbVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 41 · prototype

```
UReverbVolumeComponent::~UReverbVolumeComponent()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99171"></a>

## UReverbVolumeComponent::SetReverbSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 44 · prototype

```
UE_API void UReverbVolumeComponent::SetReverbSettings(const FReverbSettings & NewReverbSettings)
```

[Разбор связанной реализации](symbols-0100.md#sym-99002)

<a id="sym-99172"></a>

## UReverbVolumeComponent::GetReverbSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 46 · function

```
const FReverbSettings & UReverbVolumeComponent::GetReverbSettings() const
```

Границы Ctags · строки 46–46

```
46 Возвращает ReverbSettings
```

<a id="sym-99173"></a>

## UReverbVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 53 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> UReverbVolumeComponent::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99003)

Комментарий исходника

```
~ Begin UAudioGameplayVolumeMutator interface
```

<a id="sym-99174"></a>

## UReverbVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/ReverbVolumeComponent.h, строка 54 · prototype

```
UE_API void UReverbVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99004)

<a id="sym-99175"></a>

## FProxyMutator_SubmixOverride::FProxyMutator_SubmixOverride

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 18 · prototype

```
FProxyMutator_SubmixOverride::FProxyMutator_SubmixOverride()
```

[Разбор связанной реализации](symbols-0100.md#sym-99005)

<a id="sym-99176"></a>

## FProxyMutator_SubmixOverride::~FProxyMutator_SubmixOverride

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 19 · prototype

```
FProxyMutator_SubmixOverride::~FProxyMutator_SubmixOverride()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99177"></a>

## FProxyMutator_SubmixOverride::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 23 · prototype

```
void FProxyMutator_SubmixOverride::Apply(FAudioGameplayVolumeListener & Listener) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99006)

<a id="sym-99178"></a>

## FProxyMutator_SubmixOverride::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 24 · prototype

```
void FProxyMutator_SubmixOverride::Remove(FAudioGameplayVolumeListener & Listener) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99007)

<a id="sym-99179"></a>

## USubmixOverrideVolumeComponent::~USubmixOverrideVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 41 · prototype

```
USubmixOverrideVolumeComponent::~USubmixOverrideVolumeComponent()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99180"></a>

## USubmixOverrideVolumeComponent::SetSubmixOverrideSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 44 · prototype

```
UE_API void USubmixOverrideVolumeComponent::SetSubmixOverrideSettings(const TArray<FAudioVolumeSubmixOverrideSettings> & NewSubmixOverrideSettings)
```

[Разбор связанной реализации](symbols-0100.md#sym-99009)

<a id="sym-99181"></a>

## USubmixOverrideVolumeComponent::GetSubmixOverrideSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 46 · function

```
const TArray<FAudioVolumeSubmixOverrideSettings> & USubmixOverrideVolumeComponent::GetSubmixOverrideSettings() const
```

Границы Ctags · строки 46–46

```
46 Возвращает SubmixOverrideSettings
```

<a id="sym-99182"></a>

## USubmixOverrideVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 51 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> USubmixOverrideVolumeComponent::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99010)

Комментарий исходника

```
~ Begin UAudioGameplayVolumeMutator interface
```

<a id="sym-99183"></a>

## USubmixOverrideVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixOverrideVolumeComponent.h, строка 52 · prototype

```
UE_API void USubmixOverrideVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99011)

<a id="sym-99184"></a>

## FProxyMutator_SubmixSend::FProxyMutator_SubmixSend

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 18 · prototype

```
FProxyMutator_SubmixSend::FProxyMutator_SubmixSend()
```

[Разбор связанной реализации](symbols-0100.md#sym-99012)

<a id="sym-99185"></a>

## FProxyMutator_SubmixSend::~FProxyMutator_SubmixSend

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 19 · prototype

```
FProxyMutator_SubmixSend::~FProxyMutator_SubmixSend()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99186"></a>

## FProxyMutator_SubmixSend::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 23 · prototype

```
void FProxyMutator_SubmixSend::Apply(FAudioProxyActiveSoundParams & Params) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99013)

<a id="sym-99187"></a>

## USubmixSendVolumeComponent::~USubmixSendVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 40 · prototype

```
USubmixSendVolumeComponent::~USubmixSendVolumeComponent()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99188"></a>

## USubmixSendVolumeComponent::SetSubmixSendSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 43 · prototype

```
UE_API void USubmixSendVolumeComponent::SetSubmixSendSettings(const TArray<FAudioVolumeSubmixSendSettings> & NewSubmixSendSettings)
```

[Разбор связанной реализации](symbols-0100.md#sym-99015)

<a id="sym-99189"></a>

## USubmixSendVolumeComponent::GetSubmixSendSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 45 · function

```
const TArray<FAudioVolumeSubmixSendSettings> & USubmixSendVolumeComponent::GetSubmixSendSettings() const
```

Границы Ctags · строки 45–45

```
45 Возвращает SubmixSendSettings
```

<a id="sym-99190"></a>

## USubmixSendVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 50 · prototype

```
UE_API TSharedPtr<FProxyVolumeMutator> USubmixSendVolumeComponent::FactoryMutator() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99016)

Комментарий исходника

```
~ Begin UAudioGameplayVolumeMutator interface
```

<a id="sym-99191"></a>

## USubmixSendVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Public/SubmixSendVolumeComponent.h, строка 51 · prototype

```
UE_API void USubmixSendVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99017)

<a id="sym-99192"></a>

## FAudioGameplayVolumeComponentVisualizer::DrawVisualization

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeComponentVisualizers.cpp, строка 8 · function

```
void FAudioGameplayVolumeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 8–20

```
10 Если (const UAudioGameplayVolumeComponent* AGVComponent = Cast<const UAudioGameplayVolumeComponent>(Component))
12   Объявляет — UAudioGameplayVolumeProxy* Proxy = AGVComponent->GetProxy();
13   Если (!AGVComponent->IsActive() || Proxy == nullptr)
15     Завершает вызов без значения
18   Вызывает Proxy->DrawVisualization(Component, View, PDI)
```

<a id="sym-99193"></a>

## FAudioGameplayVolumeEditorModule::StartupModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 12 · function

```
void FAudioGameplayVolumeEditorModule::StartupModule()
```

AST · строки 12–17

```
14 Объявляет — constexpr bool bRegister = true;
15 Вызывает HandleCustomPropertyLayouts(bRegister)
16 Вызывает HandleComponentVisualizers(bRegister)
```

<a id="sym-99194"></a>

## FAudioGameplayVolumeEditorModule::ShutdownModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 19 · function

```
void FAudioGameplayVolumeEditorModule::ShutdownModule()
```

AST · строки 19–24

```
21 Объявляет — constexpr bool bRegister = false;
22 Вызывает HandleCustomPropertyLayouts(bRegister)
23 Вызывает HandleComponentVisualizers(bRegister)
```

<a id="sym-99195"></a>

## FAudioGameplayVolumeEditorModule::HandleCustomPropertyLayouts

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 26 · function

```
void FAudioGameplayVolumeEditorModule::HandleCustomPropertyLayouts(bool bRegister)
```

AST · строки 26–39

```
29 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
31 Если (bRegister)
33   Вызывает PropertyModule.RegisterCustomClassLayout("ReverbVolumeComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FReverbVolumeComponentDetail::MakeInstance))
35 Иначе
37   Вызывает PropertyModule.UnregisterCustomClassLayout("ReverbVolumeComponent")
```

<a id="sym-99196"></a>

## FAudioGameplayVolumeEditorModule::HandleComponentVisualizers

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 41 · function

```
void FAudioGameplayVolumeEditorModule::HandleComponentVisualizers(bool bRegister)
```

AST · строки 41–61

```
43 Если (!GUnrealEd)
45   Завершает вызов без значения
48 Если (bRegister)
50   Вызывает RegisterComponentVisualizer(UAudioGameplayVolumeComponent::StaticClass()->GetFName(), MakeShared<FAudioGameplayVolumeComponentVisualizer>())
52 Иначе
54   Перебор — for (FName ClassName : RegisteredComponentVisualizers)
56     Вызывает GUnrealEd->UnregisterComponentVisualizer(ClassName)
59   Вызывает RegisteredComponentVisualizers.Reset(0)
```

<a id="sym-99197"></a>

## FAudioGameplayVolumeEditorModule::RegisterComponentVisualizer

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 63 · function

```
void FAudioGameplayVolumeEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

AST · строки 63–73

```
65 Вызывает check(GUnrealEd)
66 Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
67 Вызывает RegisteredComponentVisualizers.Add(ComponentClassName)
69 Если (Visualizer.IsValid())
71   Вызывает Visualizer->OnRegister()
```

<a id="sym-99198"></a>

## IMPLEMENT_MODULE

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/AudioGameplayVolumeEditorModule.cpp, строка 75 · prototype

```
IMPLEMENT_MODULE(FAudioGameplayVolumeEditorModule,AudioGameplayVolumeEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-99199"></a>

## FReverbVolumeComponentDetail::CustomizeDetails

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/DetailCustomizations/ReverbVolumeComponentDetail.cpp, строка 10 · function

```
void FReverbVolumeComponentDetail::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 10–65

```
12 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
13 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
15 Объявляет — const int32 CustomizedObjects = Objects.Num();
16 Записывает в ComponentToModify значение nullptr
18 Перебор — for (TWeakObjectPtr<UObject>& Object : Objects)
20   Если (Object->IsA<UReverbVolumeComponent>())
22     Записывает в ComponentToModify значение Cast<UReverbVolumeComponent>(Object.Get())
23     Выходит из ближайшего цикла или switch — break;
27 Если (!ComponentToModify)
29   Завершает вызов без значения
32 Объявляет — TSharedPtr<IPropertyHandle> ReverbSettingsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UReverbVolumeComponent, ReverbSettings));
33 Вызывает check(ReverbSettingsProperty->IsValidHandle())
35 Объявляет — IDetailCategoryBuilder& ReverbCategory = DetailBuilder.EditCategory("Reverb");
37 Объявляет — uint32 NumChildren = 0;
38 Вызывает ReverbSettingsProperty->GetNumChildren(NumChildren)
39 Объявляет — TArray<TSharedRef<IPropertyHandle>> ChildPropertyHandles;
41 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
43   Вызывает ChildPropertyHandles.Add(ReverbSettingsProperty->GetChildHandle(ChildIndex).ToSharedRef())
46 Перебор — for (const TSharedRef<IPropertyHandle>& ChildPropertyHandle : ChildPropertyHandles)
49   Если (ChildPropertyHandle->IsCustomized())
51     Переходит к следующей итерации — continue;
54   Объявляет — const FProperty* ChildProperty = ChildPropertyHandle->GetProperty();
55   Объявляет — const FName ChildPropertyName = ChildProperty->GetFName();
57   Если (ChildPropertyName != GET_MEMBER_NAME_CHECKED(FReverbSettings, bApplyReverb) && ChildPropertyName != GET_MEMBER_NAME_CHECKED(FReverbSettings, ReverbPluginEffect))
60     Вызывает ReverbCategory.AddProperty(ChildPropertyHandle)
64 Вызывает DetailBuilder.HideProperty(ReverbSettingsProperty)
```

<a id="sym-99200"></a>

## FReverbVolumeComponentDetail::MakeInstance

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/DetailCustomizations/ReverbVolumeComponentDetail.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FReverbVolumeComponentDetail::MakeInstance()
```

AST · строки 16–16

```
16 Возвращает MakeShared<FReverbVolumeComponentDetail>()
```

<a id="sym-99201"></a>

## FReverbVolumeComponentDetail::CustomizeDetails

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/DetailCustomizations/ReverbVolumeComponentDetail.h, строка 18 · prototype

```
void FReverbVolumeComponentDetail::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0100.md#sym-99199)

<a id="sym-99202"></a>

## FReverbVolumeComponentDetail::SortCategories

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/DetailCustomizations/ReverbVolumeComponentDetail.h, строка 22 · prototype

```
void FReverbVolumeComponentDetail::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategories)
```

Реализация для этой записи пока не установлена.

<a id="sym-99203"></a>

## FReverbVolumeComponentDetail::ShouldFilterAsset

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Private/DetailCustomizations/ReverbVolumeComponentDetail.h, строка 23 · prototype

```
bool FReverbVolumeComponentDetail::ShouldFilterAsset(const FAssetData & AssetData)
```

Реализация для этой записи пока не установлена.

<a id="sym-99204"></a>

## FAudioGameplayVolumeComponentVisualizer::FAudioGameplayVolumeComponentVisualizer

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeComponentVisualizers.h, строка 16 · prototype

```
FAudioGameplayVolumeComponentVisualizer::FAudioGameplayVolumeComponentVisualizer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99205"></a>

## FAudioGameplayVolumeComponentVisualizer::~FAudioGameplayVolumeComponentVisualizer

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeComponentVisualizers.h, строка 17 · prototype

```
FAudioGameplayVolumeComponentVisualizer::~FAudioGameplayVolumeComponentVisualizer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99206"></a>

## FAudioGameplayVolumeComponentVisualizer::DrawVisualization

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeComponentVisualizers.h, строка 20 · prototype

```
void FAudioGameplayVolumeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0100.md#sym-99192)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-99207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AudioGameplayVolumeEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-99208"></a>

## FAudioGameplayVolumeEditorModule::StartupModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 18 · prototype

```
void FAudioGameplayVolumeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99193)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-99209"></a>

## FAudioGameplayVolumeEditorModule::ShutdownModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 19 · prototype

```
void FAudioGameplayVolumeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99194)

<a id="sym-99210"></a>

## FAudioGameplayVolumeEditorModule::HandleCustomPropertyLayouts

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 23 · prototype

```
void FAudioGameplayVolumeEditorModule::HandleCustomPropertyLayouts(bool bRegister)
```

[Разбор связанной реализации](symbols-0100.md#sym-99195)

<a id="sym-99211"></a>

## FAudioGameplayVolumeEditorModule::HandleComponentVisualizers

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 24 · prototype

```
void FAudioGameplayVolumeEditorModule::HandleComponentVisualizers(bool bRegister)
```

[Разбор связанной реализации](symbols-0100.md#sym-99196)

<a id="sym-99212"></a>

## FAudioGameplayVolumeEditorModule::RegisterComponentVisualizer

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/Public/AudioGameplayVolumeEditorModule.h, строка 26 · prototype

```
void FAudioGameplayVolumeEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-0100.md#sym-99197)

<a id="sym-99213"></a>

## UE::Audio::Insights::FAssetEditorCommands::FAssetEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.cpp, строка 12 · function

```
UE::Audio::Insights::FAssetEditorCommands::FAssetEditorCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FAssetEditorCommands>("AssetEditorCommands", LOCTEXT("AssetEditorCommands_ContextDescText", "Asset Editor Commands"), NAME_None, UE::Audio::Insights::FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-99214"></a>

## UE::Audio::Insights::FAssetEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.cpp, строка 17 · function

```
void UE::Audio::Insights::FAssetEditorCommands::RegisterCommands()
```

AST · строки 17–21

```
19 Вызывает UI_COMMAND(Browse, "Browse To Asset", "Browses to the selected node asset in the content browser.", EUserInterfaceActionType::Button, FInputChord(EKeys::B, EModifierKey::Control))
20 Вызывает UI_COMMAND(Edit, "Edit", "Opens the selected node for edit.", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Control))
```

<a id="sym-99215"></a>

## UE::Audio::Insights::FAssetEditorCommands::FAssetEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.h, строка 14 · prototype

```
UE::Audio::Insights::FAssetEditorCommands::FAssetEditorCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99213)

<a id="sym-99216"></a>

## UE::Audio::Insights::FAssetEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.h, строка 16 · prototype

```
void UE::Audio::Insights::FAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99214)

<a id="sym-99217"></a>

## UE::Audio::Insights::FAssetEditorCommands::GetBrowseCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.h, строка 18 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FAssetEditorCommands::GetBrowseCommand() const
```

AST · строки 18–18

```
18 Возвращает Browse
```

<a id="sym-99218"></a>

## UE::Audio::Insights::FAssetEditorCommands::GetEditCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AssetEditorCommands.h, строка 19 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FAssetEditorCommands::GetEditCommand() const
```

AST · строки 19–19

```
19 Возвращает Edit
```

<a id="sym-99219"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::FAudioEventLogEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.cpp, строка 12 · function

```
UE::Audio::Insights::FAudioEventLogEditorCommands::FAudioEventLogEditorCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FAudioEventLogEditorCommands>("AudioEventLogEditorCommands", LOCTEXT("AudioEventLogEditorCommands_ContextDescText", "Audio Event Log Editor Commands"), NAME_None, UE::Audio::Insights::FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-99220"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.cpp, строка 17 · function

```
void UE::Audio::Insights::FAudioEventLogEditorCommands::RegisterCommands()
```

AST · строки 17–22

```
19 Вызывает UI_COMMAND(Browse, "Browse To Asset", "Browses to the selected sound asset in the content browser.", EUserInterfaceActionType::Button, FInputChord(EKeys::B, EModifierKey::Control))
20 Вызывает UI_COMMAND(Edit, "Edit", "Opens the selected sound for edit.", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Control))
21 Вызывает UI_COMMAND(ResetInspectTimestampEventLog, "Reset Inspect Timestamp Event Log", "Resumes gathering the latest audio data and auto-scrolling in the Event Log if previously paused.", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
```

<a id="sym-99221"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::FAudioEventLogEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.h, строка 14 · prototype

```
UE::Audio::Insights::FAudioEventLogEditorCommands::FAudioEventLogEditorCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99219)

<a id="sym-99222"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.h, строка 16 · prototype

```
void UE::Audio::Insights::FAudioEventLogEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0100.md#sym-99220)

<a id="sym-99223"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::GetBrowseCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.h, строка 18 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FAudioEventLogEditorCommands::GetBrowseCommand() const
```

AST · строки 18–18

```
18 Возвращает Browse
```

<a id="sym-99224"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::GetEditCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.h, строка 19 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FAudioEventLogEditorCommands::GetEditCommand() const
```

AST · строки 19–19

```
19 Возвращает Edit
```

<a id="sym-99225"></a>

## UE::Audio::Insights::FAudioEventLogEditorCommands::GetResetInspectTimestampCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioEventLogEditorCommands.h, строка 20 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FAudioEventLogEditorCommands::GetResetInspectTimestampCommand() const
```

AST · строки 20–20

```
20 Возвращает ResetInspectTimestampEventLog
```

<a id="sym-99226"></a>

## UE::Audio::Insights::FAudioInsightsComponent::~FAudioInsightsComponent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 23 · function

```
UE::Audio::Insights::FAudioInsightsComponent::~FAudioInsightsComponent()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ensure(!bIsInitialized)
```

<a id="sym-99227"></a>

## UE::Audio::Insights::FAudioInsightsComponent::CreateInstance

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 28 · function

```
TSharedPtr<FAudioInsightsComponent> UE::Audio::Insights::FAudioInsightsComponent::CreateInstance()
```

AST · строки 28–40

```
30 Вызывает ensure(!Instance.IsValid())
32 Если (Instance.IsValid())
34   Вызывает Instance.Reset()
37 Записывает в Instance значение MakeShared<FAudioInsightsComponent>()
39 Возвращает Instance
```

<a id="sym-99228"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Initialize

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 42 · function

```
void UE::Audio::Insights::FAudioInsightsComponent::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 42–63

```
44 Вызывает ensure(!bIsInitialized)
46 Если (!bIsInitialized)
48   Записывает в bIsInitialized значение true
50   Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FAudioInsightsComponent::Tick)
52   Объявляет — constexpr float TickDelay = 0.5f;
53   Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, TickDelay)
55   Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
57   Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
58   Если (InsightsManager.IsValid())
60     Вызывает InsightsManager->GetSessionAnalysisCompletedEvent().AddSP(this, &FAudioInsightsComponent::OnSessionAnalysisCompletedEvent)
```

<a id="sym-99229"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Shutdown

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 65 · function

```
void UE::Audio::Insights::FAudioInsightsComponent::Shutdown()
```

AST · строки 65–80

```
67 Если (!bIsInitialized)
69   Завершает вызов без значения
72 Записывает в bIsInitialized значение false
74 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
76 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsModule::GetChecked().GetTraceModule();
77 Вызывает TraceModule.ResetTicker()
79 Вызывает Instance.Reset()
```

<a id="sym-99230"></a>

## UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 82 · function

```
void UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 82–109

```
84 Объявляет — using namespace ComponentPrivate;
86 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(TabName);
88 Если (Config.bIsAvailable)
91   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateRaw(this, &FAudioInsightsComponent::SpawnTab), FCanSpawnTab::CreateRaw(this, &FAudioInsightsComponent::CanSpawnTab)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("AudioInsights_TabTitle", "Audio Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("AudioInsights_TooltipText", "Open the Audio Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Submix"));
98   Объявляет — const TSharedRef<FWorkspaceItem>* FoundWorkspace = FGlobalTabmanager::Get()->GetLocalWorkspaceMenuRoot()->GetChildItems().FindByPredicate( [](const TSharedRef<FWorkspaceItem>& WorkspaceItem) { return WorkspaceItem->GetDisplayName().ToString() == "Insights Tools"; });
104   Если (FoundWorkspace)
106     Вызывает TabSpawnerEntry.SetGroup(*FoundWorkspace)
```

<a id="sym-99231"></a>

## UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs::__anon504af1930102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 100 · function

```
UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs::__anon504af1930102(const TSharedRef<FWorkspaceItem>& WorkspaceItem)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает WorkspaceItem->GetDisplayName().ToString() == "Insights Tools"
```

<a id="sym-99232"></a>

## UE::Audio::Insights::FAudioInsightsComponent::UnregisterMajorTabs

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 111 · function

```
void UE::Audio::Insights::FAudioInsightsComponent::UnregisterMajorTabs()
```

AST · строки 111–114

```
113 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ComponentPrivate::TabName)
```

<a id="sym-99233"></a>

## UE::Audio::Insights::FAudioInsightsComponent::CanSpawnTab

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 116 · function

```
bool UE::Audio::Insights::FAudioInsightsComponent::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 116–119

```
118 Возвращает bCanSpawnTab
```

<a id="sym-99234"></a>

## UE::Audio::Insights::FAudioInsightsComponent::SpawnTab

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 121 · function

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsComponent::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 121–131

```
123 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsModule::GetChecked().GetTraceModule();
124 Вызывает TraceModule.RequestChannelUpdate()
126 Объявляет — const TSharedRef<SDockTab> DockTab = FAudioInsightsModule::GetChecked().CreateDashboardTabWidget(Args);
128 Вызывает OnTabSpawn.Broadcast()
130 Возвращает DockTab
```

<a id="sym-99235"></a>

## UE::Audio::Insights::FAudioInsightsComponent::OnSessionAnalysisCompletedEvent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 133 · function

```
void UE::Audio::Insights::FAudioInsightsComponent::OnSessionAnalysisCompletedEvent()
```

Передаёт управление OnSessionAnalysisCompleted.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает OnSessionAnalysisCompleted.Broadcast()
```

<a id="sym-99236"></a>

## UE::Audio::Insights::FAudioInsightsComponent::GetIsLiveSession

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 138 · function

```
bool UE::Audio::Insights::FAudioInsightsComponent::GetIsLiveSession() const
```

AST · строки 138–165

```
140 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
142 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UnrealInsightsModule.GetAnalysisSession();
143 Если (Session.IsValid())
145   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
147   Объявляет — const UE::Trace::FStoreClient* StoreClient = UnrealInsightsModule.GetStoreClient();
148   Если (StoreClient)
150     Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfoByTraceId(Session->GetTraceId());
151     Возвращает !Session->IsAnalysisComplete() && SessionInfo != nullptr
154   Иначе
154     Если (Session->GetTraceId() == 0)
156       Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*Session.Get());
157       Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
159         Возвращает !Session->IsAnalysisComplete()
164 Возвращает false
```

<a id="sym-99237"></a>

## UE::Audio::Insights::FAudioInsightsComponent::IsSessionAnalysisComplete

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 167 · function

```
bool UE::Audio::Insights::FAudioInsightsComponent::IsSessionAnalysisComplete() const
```

AST · строки 167–179

```
169 Объявляет — const IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
171 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UnrealInsightsModule.GetAnalysisSession();
172 Если (Session.IsValid())
174   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
175   Возвращает Session->IsAnalysisComplete()
178 Возвращает false
```

<a id="sym-99238"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.cpp, строка 181 · function

```
bool UE::Audio::Insights::FAudioInsightsComponent::Tick(float DeltaTime)
```

AST · строки 181–208

```
183 Если (!bCanSpawnTab)
185   Объявляет — const IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
187   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UnrealInsightsModule.GetAnalysisSession();
188   Если (Session.IsValid())
190     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
192     Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*Session.Get());
193     Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
195       Объявляет — const TraceServices::FSessionInfo& TraceServicesSessionInfo = DiagnosticsProvider->GetSessionInfo();
197       Записывает в bIsEditorTrace значение TraceServicesSessionInfo.TargetType == EBuildTargetType::Editor
199       Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsModule::GetChecked().GetTraceModule();
200       Вызывает TraceModule.InitializeSessionInfo(TraceServicesSessionInfo)
203     Записывает в bCanSpawnTab значение true
207 Возвращает true
```

<a id="sym-99239"></a>

## UE::Audio::Insights::FAudioInsightsComponent::FAudioInsightsComponent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 17 · prototype

```
UE::Audio::Insights::FAudioInsightsComponent::FAudioInsightsComponent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99240"></a>

## UE::Audio::Insights::FAudioInsightsComponent::~FAudioInsightsComponent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 18 · prototype

```
UE::Audio::Insights::FAudioInsightsComponent::~FAudioInsightsComponent()
```

[Разбор связанной реализации](symbols-0100.md#sym-99226)

<a id="sym-99241"></a>

## UE::Audio::Insights::FAudioInsightsComponent::CreateInstance

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 20 · prototype

```
TSharedPtr<FAudioInsightsComponent> UE::Audio::Insights::FAudioInsightsComponent::CreateInstance()
```

[Разбор связанной реализации](symbols-0100.md#sym-99227)

<a id="sym-99242"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Initialize

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 23 · prototype

```
void UE::Audio::Insights::FAudioInsightsComponent::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0100.md#sym-99228)

Комментарий исходника

```
IInsightsComponent overrides
```

<a id="sym-99243"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Shutdown

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 24 · prototype

```
void UE::Audio::Insights::FAudioInsightsComponent::Shutdown()
```

[Разбор связанной реализации](symbols-0100.md#sym-99229)

<a id="sym-99244"></a>

## UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 25 · prototype

```
void UE::Audio::Insights::FAudioInsightsComponent::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0100.md#sym-99230)

<a id="sym-99245"></a>

## UE::Audio::Insights::FAudioInsightsComponent::UnregisterMajorTabs

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 26 · prototype

```
void UE::Audio::Insights::FAudioInsightsComponent::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0100.md#sym-99232)

<a id="sym-99246"></a>

## UE::Audio::Insights::FAudioInsightsComponent::GetIsLiveSession

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 28 · prototype

```
bool UE::Audio::Insights::FAudioInsightsComponent::GetIsLiveSession() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99236)

<a id="sym-99247"></a>

## UE::Audio::Insights::FAudioInsightsComponent::IsSessionAnalysisComplete

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 29 · prototype

```
bool UE::Audio::Insights::FAudioInsightsComponent::IsSessionAnalysisComplete() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99237)

<a id="sym-99248"></a>

## UE::Audio::Insights::FAudioInsightsComponent::GetIsEditorTrace

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 30 · function

```
bool UE::Audio::Insights::FAudioInsightsComponent::GetIsEditorTrace() const
```

AST · строки 30–30

```
30 Возвращает bIsEditorTrace
```

<a id="sym-99249"></a>

## UE::Audio::Insights::FAudioInsightsComponent::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 32 · prototype

```
UE::Audio::Insights::FAudioInsightsComponent::DECLARE_MULTICAST_DELEGATE(FOnTabSpawn)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTabSpawn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99250"></a>

## UE::Audio::Insights::FAudioInsightsComponent::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 35 · prototype

```
UE::Audio::Insights::FAudioInsightsComponent::DECLARE_MULTICAST_DELEGATE(FOnSessionAnalysisCompleted)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionAnalysisCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99251"></a>

## UE::Audio::Insights::FAudioInsightsComponent::CanSpawnTab

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 39 · prototype

```
bool UE::Audio::Insights::FAudioInsightsComponent::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99233)

<a id="sym-99252"></a>

## UE::Audio::Insights::FAudioInsightsComponent::SpawnTab

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 40 · prototype

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsComponent::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0100.md#sym-99234)

<a id="sym-99253"></a>

## UE::Audio::Insights::FAudioInsightsComponent::OnSessionAnalysisCompletedEvent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 42 · prototype

```
void UE::Audio::Insights::FAudioInsightsComponent::OnSessionAnalysisCompletedEvent()
```

[Разбор связанной реализации](symbols-0100.md#sym-99235)

<a id="sym-99254"></a>

## UE::Audio::Insights::FAudioInsightsComponent::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsComponent.h, строка 44 · prototype

```
bool UE::Audio::Insights::FAudioInsightsComponent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0100.md#sym-99238)

<a id="sym-99255"></a>

## UE::Audio::Insights::FDashboardAssetCommands::FDashboardAssetCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 16 · function

```
UE::Audio::Insights::FDashboardAssetCommands::FDashboardAssetCommands()
```

AST · строки 16–19

```
17 Инициализирует — : TCommands<FDashboardAssetCommands>("AudioInsightsDashboardAssetCommands", LOCTEXT("AudioInsightsDashboardAssetCommands", "Dashboard Asset Commands"), NAME_None, FSlateStyle::GetStyleName())
18 Пустое тело функции.
```

<a id="sym-99256"></a>

## UE::Audio::Insights::FDashboardAssetCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 21 · function

```
void UE::Audio::Insights::FDashboardAssetCommands::RegisterCommands()
```

AST · строки 21–28

```
23 Вызывает UI_COMMAND(BrowserSync, "Browse", "Browses to the selected asset in the content browser.", EUserInterfaceActionType::Button, FInputChord(EKeys::B, EModifierKey::Control))
24 Вызывает UI_COMMAND(Open, "Open", "Opens the selected asset(s) in respective editor(s).", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Control))
25 Вызывает UI_COMMAND(Save, "Save", "Saves the selected asset.", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Control))
26 Вызывает UI_COMMAND(SaveAll, "Save All", "Saves all modified assets.", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Control | EModifierKey::Shift))
27 Вызывает UI_COMMAND(CreateTraceBookmark, "Create Trace Bookmark", "Places a bookmark inside a trace file when tracing with Audio Insights.", EUserInterfaceActionType::Button, FInputChord(EKeys::M, EModifierKey::Control))
```

<a id="sym-99257"></a>

## UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 30 · function

```
void UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands(FToolBarBuilder & OutToolbarBuilder) const
```

AST · строки 30–49

```
32 Вызывает OutToolbarBuilder.AddToolBarButton( BrowserSync, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([]() { return FSlateStyle::Get().CreateIcon("AudioInsights.Icon.ContentBrowser"); }), "BrowserSync" )
41 Вызывает OutToolbarBuilder.AddToolBarButton( Open, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([]() { return FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Open"); }), "Open" )
```

<a id="sym-99258"></a>

## UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands::__anon7ef756fa0102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 37 · function

```
UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands::__anon7ef756fa0102()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.ContentBrowser")
```

<a id="sym-99259"></a>

## UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands::__anon7ef756fa0202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 46 · function

```
UE::Audio::Insights::FDashboardAssetCommands::AddAssetCommands::__anon7ef756fa0202()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Open")
```

<a id="sym-99260"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetBrowserSyncCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 51 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetBrowserSyncCommand() const
```

AST · строки 51–54

```
53 Возвращает BrowserSync
```

<a id="sym-99261"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetOpenCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 56 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetOpenCommand() const
```

AST · строки 56–59

```
58 Возвращает Open
```

<a id="sym-99262"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetSaveCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 61 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetSaveCommand() const
```

AST · строки 61–64

```
63 Возвращает Save
```

<a id="sym-99263"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetSaveAllCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 66 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetSaveAllCommand() const
```

AST · строки 66–69

```
68 Возвращает SaveAll
```

<a id="sym-99264"></a>

## UE::Audio::Insights::FDashboardAssetCommands::GetTraceBookmarkCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardAssetCommands.cpp, строка 71 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FDashboardAssetCommands::GetTraceBookmarkCommand() const
```

AST · строки 71–74

```
73 Возвращает CreateTraceBookmark
```

<a id="sym-99265"></a>

## UE::Audio::Insights::FDashboardFactory::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardFactory.cpp, строка 45 · function

```
::Audio::FDeviceId UE::Audio::Insights::FDashboardFactory::GetDeviceId() const
```

AST · строки 45–48

```
47 Возвращает ActiveDeviceId
```

<a id="sym-99266"></a>

## UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardFactory.cpp, строка 50 · function

```
TSharedRef<SDockTab> UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget(const FSpawnTabArgs & Args)
```

AST файла с фрагментами · строки 50–121

```
52 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(DashboardFactoryPrivate::ToolName) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab);
57 Записывает в DashboardTabManager значение FGlobalTabmanager::Get()->NewTabManager(DockTab)
59 Записывает в ToolbarWidgets значение MakeShared<FToolbarWidgets>()
61 Записывает в TabLayout значение GetDefaultTabLayout()
63 Вызывает RegisterTabSpawners()
65 Фрагмент с неоднозначным синтаксисом — const TSharedRef<SWidget> TabContent =
67 Ветка препроцессора — #if !WITH_EDITOR
68   Операция — SNew(SOverlay) + SOverlay::Slot() [ #endif // !WITH_EDITOR SNew(SVerticalBox) // Menu bar (File | View | etc.) + SVerticalBox::Slot() .AutoHeight() [ MakeMenuBarWidget() ] // Main Toolbar (for general Audio Insights buttons) + SVerticalBox::Slot() .AutoHeight() [ MakeMainToolbarWidget() ] // Spacing + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(4.0f) ] // Dashboards area + SVerticalBox::Slot() [ DashboardTabManager->RestoreFrom(TabLayout->AsShared(), Args.GetOwnerWindow()).ToSharedRef() #if WITH_EDITOR ]
100   Ветка препроцессора — #else
101     Фрагмент с неоднозначным синтаксисом — ] ]
104     Операция — + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MakeEnableTracesOverlay() ]
112 Вызывает DockTab->SetContent(TabContent)
114 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab> TabClosed) { UnregisterTabSpawners(); ToolbarWidgets.Reset(); }))
120 Возвращает DockTab
```

<a id="sym-99267"></a>

## UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget::__anon926ab0a00202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDashboardFactory.cpp, строка 115 · function

```
UE::Audio::Insights::FDashboardFactory::MakeDockTabWidget::__anon926ab0a00202(TSharedRef<SDockTab> TabClosed)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [this]
116 Вызывает UnregisterTabSpawners()
117 Вызывает ToolbarWidgets.Reset()
```

<a id="sym-99268"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::SetSelectedAsset

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDetailsSelectionManager.cpp, строка 8 · function

```
void UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::SetSelectedAsset(TObjectPtr<UObject> InAsset)
```

AST · строки 8–15

```
10 Если (SelectedAsset.Get() != InAsset)
12   Записывает в SelectedAsset значение InAsset
13   Вызывает OnAssetSelectionChanged.Broadcast(InAsset)
```

<a id="sym-99269"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::ClearSelection

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDetailsSelectionManager.cpp, строка 17 · function

```
void UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::ClearSelection()
```

Передаёт управление SetSelectedAsset с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает SetSelectedAsset(nullptr)
```

<a id="sym-99270"></a>

## UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::GetSelectedAsset

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsDetailsSelectionManager.cpp, строка 22 · function

```
TWeakObjectPtr<UObject> UE::Audio::Insights::FAudioInsightsDetailsSelectionManager::GetSelectedAsset() const
```

AST · строки 22–25

```
24 Возвращает SelectedAsset
```

<a id="sym-99271"></a>

## DEFINE_LOG_CATEGORY

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-99272"></a>

## UE::Audio::Insights::FAudioInsightsModule::StartupModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 40 · function

```
void UE::Audio::Insights::FAudioInsightsModule::StartupModule()
```

AST · строки 40–108

```
43 Если (!IsRunningCommandlet())
45   Ветка препроцессора — #if WITH_EDITOR
47     Вызывает GetMutableDefault<UAudioInsightsSettings>()->LoadConfig(nullptr, *UAudioInsightsSettings::GetAudioInsightsConfigFilename())
50   Записывает в TraceModule значение MakeUnique<FTraceModule>()
51   Записывает в RewindDebuggerExtension значение MakeUnique<FRewindDebuggerAudioInsightsRuntime>()
53   Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
54   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerExtension.Get())
56   Вызывает AudioInsightsTimingViewExtender.BindToTraceModule(*TraceModule)
58   Ветка препроцессора — #if !WITH_EDITOR
59     Записывает в AudioInsightsComponent значение FAudioInsightsComponent::CreateInstance()
61     Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
62     Вызывает UnrealInsightsModule.RegisterComponent(AudioInsightsComponent)
65   Записывает в DashboardFactory значение MakeShared<FDashboardFactory>()
66   Вызывает FDashboardAssetCommands::Register()
68   Ветка препроцессора — #if WITH_EDITOR
69     Вызывает FAssetEditorCommands::Register()
72   Записывает в CacheManager значение MakeUnique<FAudioInsightsCacheManager>()
73   Вызывает AudioInsightsTimingViewExtender.BindToCacheManager(*CacheManager)
75   Ветка препроцессора — #if !WITH_EDITOR
76     Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &AudioInsightsTimingViewExtender)
78     Объявляет — TSharedRef<FSoundDashboardViewFactory> SoundsDashboard = MakeShared<FSoundDashboardViewFactory>();
79     Объявляет — TSharedRef<FSoundPlotsDashboardViewFactory> PlotsDashboard = MakeShared<FSoundPlotsDashboardViewFactory>();
80     Объявляет — TSharedRef<FSubmixDashboardViewFactory> SubmixDashboard = MakeShared<FSubmixDashboardViewFactory>();
81     Записывает в EventLogViewFactory значение MakeShared<FAudioEventLogDashboardViewFactory>()
83     Вызывает DashboardFactory->RegisterViewFactory(EventLogViewFactory.ToSharedRef())
84     Вызывает DashboardFactory->RegisterViewFactory(SoundsDashboard)
85     Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FVirtualLoopDashboardViewFactory>())
86     Вызывает DashboardFactory->RegisterViewFactory(PlotsDashboard)
87     Вызывает DashboardFactory->RegisterViewFactory(SubmixDashboard)
88     Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FAudioBusDashboardViewFactory>())
89     Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FAudioMetersPanelDashboardViewFactory>())
90     Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FOutputMeterDashboardViewFactory>(SubmixDashboard))
91     Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FSignalFlowDashboardViewFactory>())
93     Вызывает PlotsDashboard->InitPlots(SoundsDashboard)
96   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this] { LLM_SCOPE_BYNAME(TEXT("Insights/AudioInsights")); IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); if (!UnrealInsightsModule.GetStoreClient()) { UE_LOGF(LogCore, Display, "AudioInsights module auto-connecting to local trace server..."); UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1")); UnrealInsightsModule.CreateSessionViewer(false); } })
```

<a id="sym-99273"></a>

## UE::Audio::Insights::FAudioInsightsModule::StartupModule::__anon490358660102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 97 · function

```
UE::Audio::Insights::FAudioInsightsModule::StartupModule::__anon490358660102
```

Лямбда AST · строки 97–106

```
96 Захват лямбды — [this]
98 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/AudioInsights"))
99 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
100 Если (!UnrealInsightsModule.GetStoreClient())
102   Вызывает UE_LOGF(LogCore, Display, "AudioInsights module auto-connecting to local trace server...")
103   Вызывает UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1"))
104   Вызывает UnrealInsightsModule.CreateSessionViewer(false)
```

<a id="sym-99274"></a>

## UE::Audio::Insights::FAudioInsightsModule::ShutdownModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 110 · function

```
void UE::Audio::Insights::FAudioInsightsModule::ShutdownModule()
```

AST · строки 110–144

```
112 Если (!IsRunningCommandlet())
114   Ветка препроцессора — #if !WITH_EDITOR
115     Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
116     Вызывает UnrealInsightsModule.UnregisterComponent(AudioInsightsComponent)
118     Вызывает AudioInsightsComponent.Reset()
120     Вызывает EventLogViewFactory.Reset()
122     Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &AudioInsightsTimingViewExtender)
125   Вызывает FDashboardAssetCommands::Unregister()
127   Ветка препроцессора — #if WITH_EDITOR
128     Вызывает FAssetEditorCommands::Unregister()
131   Вызывает DashboardFactory.Reset()
133   Вызывает AudioInsightsTimingViewExtender.UnbindFromTraceModule(*TraceModule)
135   Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
136   Вызывает TraceModule.Reset()
138   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerExtension.Get())
139   Вызывает RewindDebuggerExtension.Reset()
141   Вызывает AudioInsightsTimingViewExtender.UnbindFromCacheManager(*CacheManager)
142   Вызывает CacheManager.Reset()
```

<a id="sym-99275"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 146 · function

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterDashboardViewFactory(TSharedRef<IDashboardViewFactory> InDashboardFactory)
```

AST · строки 146–154

```
148 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
150 Если (DashboardFactory.IsValid())
152   Вызывает DashboardFactory->RegisterViewFactory(InDashboardFactory)
```

<a id="sym-99276"></a>

## UE::Audio::Insights::FAudioInsightsModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 156 · function

```
void UE::Audio::Insights::FAudioInsightsModule::UnregisterDashboardViewFactory(FName InName)
```

AST · строки 156–164

```
158 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
160 Если (DashboardFactory.IsValid())
162   Вызывает DashboardFactory->UnregisterViewFactory(InName)
```

<a id="sym-99277"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogCategories

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 166 · function

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogCategories(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

AST · строки 166–174

```
168 Ветка препроцессора — #if !WITH_EDITOR
169   Если (EventLogViewFactory.IsValid())
171     Вызывает EventLogViewFactory->RegisterExternalEventTypes(InCategoriesToEvents)
```

<a id="sym-99278"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogDisplayNames

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 176 · function

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

AST · строки 176–184

```
178 Ветка препроцессора — #if !WITH_EDITOR
179   Если (EventLogViewFactory.IsValid())
181     Вызывает EventLogViewFactory->RegisterExternalDisplayNames(InDisplayNames)
```

<a id="sym-99279"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 186 · function

```
::Audio::FDeviceId UE::Audio::Insights::FAudioInsightsModule::GetDeviceId() const
```

AST · строки 186–191

```
188 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
190 Возвращает DashboardFactory->GetDeviceId()
```

<a id="sym-99280"></a>

## UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 193 · function

```
bool UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded()
```

AST · строки 193–196

```
195 Возвращает FModuleManager::Get().IsModuleLoaded("AudioInsights")
```

<a id="sym-99281"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetChecked

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 198 · function

```
FAudioInsightsModule & UE::Audio::Insights::FAudioInsightsModule::GetChecked()
```

Границы Ctags · строки 198–203

```
200 Вызывает ensureMsgf(IsInGameThread(), TEXT("Do not call this from outside of the Game Thread, if the module is not loaded this will fail - use FAudioInsightsModule::GetModulePtr() instead."))
202 Возвращает static_cast<FAudioInsightsModule&>(FModuleManager::LoadModuleChecked<IAudioInsightsModule>("AudioInsights"))
```

<a id="sym-99282"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetModulePtr

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 205 · function

```
FAudioInsightsModule * UE::Audio::Insights::FAudioInsightsModule::GetModulePtr()
```

AST · строки 205–213

```
207 Если (IAudioInsightsModule* AudioInsightsModulePtr = FModuleManager::LoadModulePtr<IAudioInsightsModule>("AudioInsights"))
209   Возвращает static_cast<FAudioInsightsModule*>(AudioInsightsModulePtr)
212 Возвращает nullptr
```

<a id="sym-99283"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 215 · function

```
TSharedRef<FDashboardFactory> UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory()
```

AST · строки 215–220

```
217 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
219 Возвращает DashboardFactory->AsShared()
```

<a id="sym-99284"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 222 · function

```
const TSharedRef<FDashboardFactory> UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory() const
```

AST · строки 222–227

```
224 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
226 Возвращает DashboardFactory->AsShared()
```

<a id="sym-99285"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 229 · function

```
IAudioInsightsTraceModule & UE::Audio::Insights::FAudioInsightsModule::GetTraceModule()
```

Границы Ctags · строки 229–234

```
231 Вызывает check(!IsRunningCommandlet() && TraceModule.IsValid())
233 Возвращает *TraceModule
```

<a id="sym-99286"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 236 · function

```
FAudioInsightsCacheManager & UE::Audio::Insights::FAudioInsightsModule::GetCacheManager()
```

Границы Ctags · строки 236–241

```
238 Вызывает check(!IsRunningCommandlet() && CacheManager.IsValid())
240 Возвращает *CacheManager
```

<a id="sym-99287"></a>

## UE::Audio::Insights::FAudioInsightsModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.cpp, строка 243 · function

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

AST · строки 243–248

```
245 Вызывает check(!IsRunningCommandlet() && DashboardFactory.IsValid())
247 Возвращает DashboardFactory->MakeDockTabWidget(Args)
```

<a id="sym-99288"></a>

## UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 28 · prototype

```
UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99289"></a>

## UE::Audio::Insights::FAudioInsightsModule::~FAudioInsightsModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 29 · prototype

```
UE::Audio::Insights::FAudioInsightsModule::~FAudioInsightsModule()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99290"></a>

## UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 31 · prototype

```
UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule(const FAudioInsightsModule &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-99291"></a>

## UE::Audio::Insights::FAudioInsightsModule::operator =

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 32 · prototype

```
FAudioInsightsModule & UE::Audio::Insights::FAudioInsightsModule::operator =(const FAudioInsightsModule &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-99292"></a>

## UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 33 · prototype

```
UE::Audio::Insights::FAudioInsightsModule::FAudioInsightsModule(FAudioInsightsModule &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-99293"></a>

## UE::Audio::Insights::FAudioInsightsModule::operator =

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 34 · prototype

```
FAudioInsightsModule & UE::Audio::Insights::FAudioInsightsModule::operator =(FAudioInsightsModule &&)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-99294"></a>

## UE::Audio::Insights::FAudioInsightsModule::StartupModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 36 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99272)

<a id="sym-99295"></a>

## UE::Audio::Insights::FAudioInsightsModule::ShutdownModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 37 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99274)

<a id="sym-99296"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 38 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterDashboardViewFactory(TSharedRef<IDashboardViewFactory> InDashboardFactory)
```

[Разбор связанной реализации](symbols-0100.md#sym-99275)

<a id="sym-99297"></a>

## UE::Audio::Insights::FAudioInsightsModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 39 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::UnregisterDashboardViewFactory(FName InName)
```

[Разбор связанной реализации](symbols-0100.md#sym-99276)

<a id="sym-99298"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogCategories

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 40 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogCategories(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

[Разбор связанной реализации](symbols-0100.md#sym-99277)

<a id="sym-99299"></a>

## UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogDisplayNames

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 41 · prototype

```
void UE::Audio::Insights::FAudioInsightsModule::RegisterEventLogDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

[Разбор связанной реализации](symbols-0100.md#sym-99278)

<a id="sym-99300"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 43 · prototype

```
::Audio::FDeviceId UE::Audio::Insights::FAudioInsightsModule::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99279)

<a id="sym-99301"></a>

## UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 45 · prototype

```
bool UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded()
```

[Разбор связанной реализации](symbols-0100.md#sym-99280)

<a id="sym-99302"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetChecked

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 46 · prototype

```
FAudioInsightsModule & UE::Audio::Insights::FAudioInsightsModule::GetChecked()
```

[Разбор связанной реализации](symbols-0100.md#sym-99281)

<a id="sym-99303"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetModulePtr

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 47 · prototype

```
FAudioInsightsModule * UE::Audio::Insights::FAudioInsightsModule::GetModulePtr()
```

[Разбор связанной реализации](symbols-0100.md#sym-99282)

<a id="sym-99304"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 48 · prototype

```
IAudioInsightsTraceModule & UE::Audio::Insights::FAudioInsightsModule::GetTraceModule()
```

[Разбор связанной реализации](symbols-0100.md#sym-99285)

<a id="sym-99305"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 49 · prototype

```
class:FAudioInsightsCacheManager & UE::Audio::Insights::FAudioInsightsModule::GetCacheManager()
```

[Разбор связанной реализации](symbols-0100.md#sym-99286)

<a id="sym-99306"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetAudioInsightsComponent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 52 · function

```
TSharedPtr<FAudioInsightsComponent> UE::Audio::Insights::FAudioInsightsModule::GetAudioInsightsComponent()
```

AST · строки 52–52

```
52 Возвращает AudioInsightsComponent
```

<a id="sym-99307"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 55 · function

```
FAudioInsightsTimingViewExtender & UE::Audio::Insights::FAudioInsightsModule::GetTimingViewExtender()
```

Границы Ctags · строки 55–55

```
55 Возвращает AudioInsightsTimingViewExtender
```

<a id="sym-99308"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 56 · function

```
const FAudioInsightsTimingViewExtender & UE::Audio::Insights::FAudioInsightsModule::GetTimingViewExtender() const
```

Границы Ctags · строки 56–56

```
56 Возвращает AudioInsightsTimingViewExtender
```

<a id="sym-99309"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 59 · function

```
FAudioInsightsDetailsSelectionManager & UE::Audio::Insights::FAudioInsightsModule::GetDetailsSelectionManager()
```

Границы Ctags · строки 59–59

```
59 Возвращает DetailsSelectionManager
```

<a id="sym-99310"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 62 · prototype

```
TSharedRef<FDashboardFactory> UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory()
```

[Разбор связанной реализации](symbols-0100.md#sym-99283)

<a id="sym-99311"></a>

## UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 63 · prototype

```
const TSharedRef<FDashboardFactory> UE::Audio::Insights::FAudioInsightsModule::GetDashboardFactory() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99284)

<a id="sym-99312"></a>

## UE::Audio::Insights::FAudioInsightsModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsModule.h, строка 65 · prototype

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0100.md#sym-99287)

<a id="sym-99313"></a>

## UAudioInsightsSettings::GetAudioInsightsConfigFilename

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 9 · function

```
FString UAudioInsightsSettings::GetAudioInsightsConfigFilename()
```

AST · строки 9–17

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Объявляет — const FName ConfigName = UAudioInsightsSettings::StaticClass()->ClassConfigName;
13   Возвращает FConfigCacheIni::GetDestIniFilename(*ConfigName.ToString(), nullptr, *FPaths::EngineEditorSettingsDir())
14   Ветка препроцессора — #else
15     Возвращает GetConfigFilename(GetMutableDefault<UAudioInsightsSettings>())
```

<a id="sym-99314"></a>

## UAudioInsightsSettings::GetSectionText

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 20 · function

```
FText UAudioInsightsSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "UAudioInsightsSettings", "SectionText", "Audio Insights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает NSLOCTEXT("UAudioInsightsSettings", "SectionText", "Audio Insights")
```

<a id="sym-99315"></a>

## UAudioInsightsSettings::PostEditChangeChainProperty

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 25 · function

```
void UAudioInsightsSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 25–36

```
27 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
29 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* const ActiveMemberNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
30 Если (ActiveMemberNode == nullptr || ActiveMemberNode->GetValue() == nullptr)
32   Завершает вызов без значения
35 Вызывает SavePropertyToConfigFile(ActiveMemberNode->GetValue())
```

<a id="sym-99316"></a>

## UAudioInsightsSettings::PostEditChangeProperty

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 38 · function

```
void UAudioInsightsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 38–49

```
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
43 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.ChangeType == EPropertyChangeType::ResetToDefault || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UAudioInsightsSettings, CacheSettings))
47   Вызывает SaveCacheSettings()
```

<a id="sym-99317"></a>

## UAudioInsightsSettings::SaveCacheSettings

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 52 · function

```
void UAudioInsightsSettings::SaveCacheSettings()
```

AST · строки 52–60

```
54 Объявляет — const FProperty* const CacheSettingProperty = UAudioInsightsSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAudioInsightsSettings, CacheSettings));
55 Вызывает ensure(CacheSettingProperty)
57 Вызывает SavePropertyToConfigFile(CacheSettingProperty)
59 Вызывает FCacheSettings::OnCacheSizeSettingsChanged.Broadcast()
```

<a id="sym-99318"></a>

## UAudioInsightsSettings::SavePropertyToConfigFile

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsSettings.cpp, строка 62 · function

```
void UAudioInsightsSettings::SavePropertyToConfigFile(const FProperty * const PropertyToSave)
```

AST · строки 62–71

```
64 Если (PropertyToSave == nullptr)
66   Завершает вызов без значения
70 Вызывает UpdateSinglePropertyInConfigFile(PropertyToSave, GetAudioInsightsConfigFilename())
```

<a id="sym-99319"></a>

## UE::Audio::Insights::FSlateStyle::Get

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 11 · function

```
FSlateStyle & UE::Audio::Insights::FSlateStyle::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FSlateStyle InsightsStyle;
14 Возвращает InsightsStyle
```

<a id="sym-99320"></a>

## UE::Audio::Insights::FSlateStyle::FormatTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 17 · function

```
FText UE::Audio::Insights::FSlateStyle::FormatTimestamp(const double InSeconds) const
```

AST · строки 17–27

```
19 Объявляет — const double AbsSeconds = FMath::Abs(InSeconds);
20 Объявляет — const int32 TotalSeconds = FMath::FloorToInt32(AbsSeconds);
21 Объявляет — const int32 Hours = TotalSeconds / 3600;
22 Объявляет — const int32 Minutes = (TotalSeconds / 60) % 60;
23 Объявляет — const int32 Seconds = TotalSeconds % 60;
24 Объявляет — const int32 Millis = FMath::FloorToInt32((AbsSeconds - static_cast<double>(TotalSeconds)) * 1000.0);
25 Объявляет — const TCHAR* const Sign = (InSeconds < 0.0) ? TEXT("-") : TEXT("");
26 Возвращает FText::FromString(FString::Printf(TEXT("%s%02d:%02d:%02d.%03d"), Sign, Hours, Minutes, Seconds, Millis))
```

<a id="sym-99321"></a>

## UE::Audio::Insights::FSlateStyle::CreateButtonContentWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 29 · function

```
TSharedRef<SBox> UE::Audio::Insights::FSlateStyle::CreateButtonContentWidget(const FName & IconName,const FText & Label,const FName & TextStyle,const float HeightOverride) const
```

AST · строки 29–68

```
31 Объявляет — TSharedRef<SHorizontalBox> ButtonContainerWidget = SNew(SHorizontalBox);
34 Если (!IconName.IsNone())
36   Операция — ButtonContainerWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateStyle::Get().GetBrush(IconName)) ]
47 Если (!Label.IsEmpty())
49   Объявляет — const float LeftPadding = IconName.IsNone() ? 0.0f : 4.0f;
51   Операция — ButtonContainerWidget->AddSlot() .VAlign(VAlign_Center) .Padding(LeftPadding, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FSlateStyle::Get().GetWidgetStyle<FTextBlockStyle>(TextStyle)) .Justification(ETextJustify::Center) .Text(Label) ]
63 Возвращает SNew(SBox) .HeightOverride(HeightOverride) [ ButtonContainerWidget ]
```

<a id="sym-99322"></a>

## UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 70 · function

```
TSharedRef<SBox> UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent(const FName & IconName,const FName & TextStyle,TFunction<FSlateColor ()> ColorFunction,TFunction<FText ()> TextFunction,const float HeightOverride) const
```

AST · строки 70–110

```
72 Объявляет — TSharedRef<SHorizontalBox> ButtonContainerWidget = SNew(SHorizontalBox);
74 Если (!IconName.IsNone())
76   Операция — ButtonContainerWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity_Lambda([ColorFunction]() { return ColorFunction(); }) .Image(FSlateStyle::Get().GetBrush(IconName)) ]
89 Объявляет — const float LeftPadding = IconName.IsNone() ? 0.0f : 4.0f;
91 Операция — ButtonContainerWidget->AddSlot() .VAlign(VAlign_Center) .Padding(LeftPadding, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FSlateStyle::Get().GetWidgetStyle<FTextBlockStyle>(TextStyle)) .Justification(ETextJustify::Center) .Text_Lambda([TextFunction]() { return TextFunction(); }) ]
105 Возвращает SNew(SBox) .HeightOverride(HeightOverride) [ ButtonContainerWidget ]
```

<a id="sym-99323"></a>

## UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent::__anon307d9c910102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 82 · function

```
UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent::__anon307d9c910102()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [ColorFunction]
83 Возвращает ColorFunction()
```

<a id="sym-99324"></a>

## UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent::__anon307d9c910202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsStyle.cpp, строка 100 · function

```
UE::Audio::Insights::FSlateStyle::CreateToggleButtonContent::__anon307d9c910202()
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [TextFunction]
101 Возвращает TextFunction()
```

<a id="sym-99325"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnBeginSession

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 17 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 17–27

```
19 Если (TimingView == nullptr)
21   Записывает в TimingView значение &InSession
24 Вызывает SystemControllingTime.Reset()
26 Вызывает InSession.OnTimeMarkerChanged().AddRaw(this, &FAudioInsightsTimingViewExtender::OnTimeMarkerChanged)
```

<a id="sym-99326"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnEndSession

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 29 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 29–34

```
31 Вызывает InSession.OnTimeMarkerChanged().RemoveAll(this)
33 Записывает в TimingView значение nullptr
```

<a id="sym-99327"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 36 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 36–44

```
38 Записывает в AnalysisSession значение &InAnalysisSession
41 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
42 Записывает в TraceDurationSeconds значение InAnalysisSession.GetDurationSeconds()
```

<a id="sym-99328"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::ResumeTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 46 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::ResumeTimeMarker()
```

AST · строки 46–60

```
48 Вызывает SystemControllingTime.Reset()
49 Записывает в PausedTimeMarker значение 0.0
52 Если (CacheAndProcessMessageStatus == ECacheAndProcess::Latest)
54   Завершает вызов без значения
57 Записывает в CacheAndProcessMessageStatus значение ECacheAndProcess::Latest
59 Вызывает OnTimeControlMethodReset.Broadcast()
```

<a id="sym-99329"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopProcessingNewMessages

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 62 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopProcessingNewMessages()
```

Выполняет присваивание CacheAndProcessMessageStatus из ECacheAndProcess::CacheLatestNoProcess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в CacheAndProcessMessageStatus значение ECacheAndProcess::CacheLatestNoProcess
```

<a id="sym-99330"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopCachingAndProcessingNewMessages

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 67 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::StopCachingAndProcessingNewMessages()
```

Выполняет присваивание CacheAndProcessMessageStatus из ECacheAndProcess::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в CacheAndProcessMessageStatus значение ECacheAndProcess::None
```

<a id="sym-99331"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetPlottingRange

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 72 · function

```
TRange<double> UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetPlottingRange() const
```

AST · строки 72–75

```
74 Возвращает PlottingRange
```

<a id="sym-99332"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetCurrentTraceDurationSeconds

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 77 · function

```
double UE::Audio::Insights::FAudioInsightsTimingViewExtender::GetCurrentTraceDurationSeconds() const
```

AST · строки 77–80

```
79 Возвращает TraceDurationSeconds
```

<a id="sym-99333"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::SetPausedTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 82 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::SetPausedTimeMarker(const double InTimeMarker)
```

AST · строки 82–86

```
84 Записывает в PausedTimeMarker значение InTimeMarker
85 Вызывает ApplyStopCacheWhenPausedBehaviour()
```

<a id="sym-99334"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::PauseTimeMarker

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 88 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::PauseTimeMarker(const double InTimestamp,const ESystemControllingTimeMarker InControllingSystem,TOptional<TRange<double>> InPlottingRange)
```

AST · строки 88–113

```
90 Записывает в SystemControllingTime значение InControllingSystem
91 Записывает в bUserInputDetected значение true
93 Вызывает SetPausedTimeMarker(InTimestamp)
95 Если (InPlottingRange.IsSet())
97   Записывает в PlottingRange значение InPlottingRange.GetValue()
99 Иначе
101   Записывает в PlottingRange значение TRange<double>(InTimestamp - MaxPlottingHistorySeconds, InTimestamp)
105 Если (TimingView != nullptr)
107   Вызывает TimingView->SetAndCenterOnTimeMarker(InTimestamp)
109 Иначе
111   Вызывает OnTimingViewTimeMarkerChanged.Broadcast(InTimestamp)
```

<a id="sym-99335"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 115 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToTraceModule(FTraceModule & InTraceModule)
```

AST · строки 115–118

```
117 Записывает в OnAnalysisStartingHandle значение InTraceModule.OnAnalysisStarting.AddRaw(this, &FAudioInsightsTimingViewExtender::OnAnalysisStarting)
```

<a id="sym-99336"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 120 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromTraceModule(FTraceModule & InTraceModule)
```

AST · строки 120–127

```
122 Если (OnAnalysisStartingHandle.IsValid())
124   Вызывает InTraceModule.OnAnalysisStarting.Remove(OnAnalysisStartingHandle)
125   Вызывает OnAnalysisStartingHandle.Reset()
```

<a id="sym-99337"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 129 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::BindToCacheManager(FAudioInsightsCacheManager & InCacheManager)
```

AST · строки 129–132

```
131 Записывает в OnCacheChunkOverwrittenHandle значение InCacheManager.OnChunkOverwritten.AddRaw(this, &FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten)
```

<a id="sym-99338"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 134 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::UnbindFromCacheManager(FAudioInsightsCacheManager & InCacheManager)
```

AST · строки 134–141

```
136 Если (OnCacheChunkOverwrittenHandle.IsValid())
138   Вызывает InCacheManager.OnChunkOverwritten.Remove(OnCacheChunkOverwrittenHandle)
139   Вызывает OnCacheChunkOverwrittenHandle.Reset()
```

<a id="sym-99339"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 143 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnAnalysisStarting(const double Timestamp)
```

Передаёт управление ResumeTimeMarker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает ResumeTimeMarker()
```

<a id="sym-99340"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 148 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 148–177

```
150 Если (AnalysisSession == nullptr)
152   Записывает в bUserInputDetected значение false
153   Завершает вызов без значения
156 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
158 Объявляет — const bool bIsValidTime = InTimeMarker >= 0.0 && InTimeMarker <= AnalysisSession->GetDurationSeconds();
159 Если (bIsValidTime)
161   Если (!bUserInputDetected)
163     Записывает в SystemControllingTime значение ESystemControllingTimeMarker::External
164     Записывает в PlottingRange значение TRange<double>(InTimeMarker - MaxPlottingHistorySeconds, InTimeMarker)
167   Вызывает SetPausedTimeMarker(InTimeMarker)
169   Вызывает OnTimingViewTimeMarkerChanged.Broadcast(InTimeMarker)
171 Иначе
173   Вызывает SystemControllingTime.Reset()
176 Записывает в bUserInputDetected значение false
```

<a id="sym-99341"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::ApplyStopCacheWhenPausedBehaviour

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 179 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::ApplyStopCacheWhenPausedBehaviour()
```

AST · строки 179–224

```
181 Ветка препроцессора — #if !WITH_EDITOR
182   Если (!IAudioInsightsModule::IsLiveSession())
184     Завершает вызов без значения
188 Объявляет — const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>();
190 Объявляет — const EStopCacheWhenPausedBehaviour StopCacheWhenPausedBehaviour = Settings ? Settings->CacheSettings.StopCacheWhenPausedBehaviour : FCacheSettings::DefaultStopCacheWhenPausedBehaviour;
194 Выбор ветви — switch (StopCacheWhenPausedBehaviour)
196   Ветка EStopCacheWhenPausedBehaviour::WhenMarkedForDeletion
198     Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
200     Объявляет — const bool bPausedTimeAlreadyOverwritten = PausedTimeMarker < CacheManager.GetCacheStartTimeStamp();
201     Если (bPausedTimeAlreadyOverwritten || CacheManager.IsTimestampMarkedForDeletion(PausedTimeMarker))
203       Вызывает StopCachingAndProcessingNewMessages()
205     Иначе
205       Если (CacheAndProcessMessageStatus != ECacheAndProcess::None)
207         Вызывает StopProcessingNewMessages()
209     Выходит из ближайшего цикла или switch — break;
212   Ветка EStopCacheWhenPausedBehaviour::Always
214     Вызывает StopCachingAndProcessingNewMessages()
215     Выходит из ближайшего цикла или switch — break;
218   Ветка EStopCacheWhenPausedBehaviour::Never
220     Вызывает StopProcessingNewMessages()
221     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-99342"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 226 · function

```
void UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten(const double)
```

AST · строки 226–245

```
228 Объявляет — auto ReapplyCacheBehaviour = [this]() { const bool bIsPaused = ((SystemControllingTime.IsSet()) && (CacheAndProcessMessageStatus == ECacheAndProcess::CacheLatestNoProcess)); if (bIsPaused) { ApplyStopCacheWhenPausedBehaviour(); } };
237 Если (IsInGameThread())
239   Вызывает ReapplyCacheBehaviour()
241 Иначе
243   Вызывает ExecuteOnGameThread(TEXT("FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten"), ReapplyCacheBehaviour)
```

<a id="sym-99343"></a>

## UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten::__anonb69dfe220102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTimingViewExtender.cpp, строка 229 · function

```
UE::Audio::Insights::FAudioInsightsTimingViewExtender::OnCacheChunkOverwritten::__anonb69dfe220102()
```

Лямбда AST · строки 229–235

```
228 Захват лямбды — [this]
230 Объявляет — const bool bIsPaused = ((SystemControllingTime.IsSet()) && (CacheAndProcessMessageStatus == ECacheAndProcess::CacheLatestNoProcess));
231 Если (bIsPaused)
233   Вызывает ApplyStopCacheWhenPausedBehaviour()
```

<a id="sym-99344"></a>

## UE::Audio::Insights::ToolbarWidgetsPrivate::GetNudgeStepSeconds

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 81 · function

```
double UE::Audio::Insights::ToolbarWidgetsPrivate::GetNudgeStepSeconds()
```

AST · строки 81–87

```
83 Объявляет — const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>();
84 Объявляет — const float RawValue = Settings ? Settings->CacheSettings.NudgeStepSeconds : FCacheSettings::DefaultNudgeStepSeconds;
86 Возвращает FMath::Clamp(RawValue, FCacheSettings::MinNudgeStepSeconds, FCacheSettings::MaxNudgeStepSeconds)
```

<a id="sym-99345"></a>

## UE::Audio::Insights::ToolbarWidgetsPrivate::SAudioInsightsTimeSlider::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 94 · function

```
void UE::Audio::Insights::ToolbarWidgetsPrivate::SAudioInsightsTimeSlider::Construct(const FArguments & InArgs)
```

AST · строки 94–105

```
96 Вызывает SSimpleTimeSlider::Construct(InArgs)
99 Объявляет — static const TUniquePtr<FSlateColorBrush> BackgroundOverride = MakeUnique<FSlateColorBrush>(FStyleColors::White);
100 Объявляет — static const TUniquePtr<FSlateColorBrush> ScrubHandleOverride = MakeUnique<FSlateColorBrush>(FLinearColor::White);
102 Записывает в CursorBackground значение BackgroundOverride.Get()
103 Записывает в ScrubHandleUp значение ScrubHandleOverride.Get()
104 Записывает в ScrubHandleDown значение ScrubHandleOverride.Get()
```

<a id="sym-99346"></a>

## UE::Audio::Insights::FToolbarWidgets::FToolbarWidgets

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 110 · function

```
UE::Audio::Insights::FToolbarWidgets::FToolbarWidgets()
```

Передаёт управление InitializeDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает InitializeDelegates()
```

<a id="sym-99347"></a>

## UE::Audio::Insights::FToolbarWidgets::~FToolbarWidgets

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 115 · function

```
UE::Audio::Insights::FToolbarWidgets::~FToolbarWidgets()
```

Передаёт управление DeinitializeDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает DeinitializeDelegates()
```

<a id="sym-99348"></a>

## UE::Audio::Insights::FToolbarWidgets::InitializeDelegates

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 120 · function

```
void UE::Audio::Insights::FToolbarWidgets::InitializeDelegates()
```

AST · строки 120–128

```
122 Объявляет — FTraceModule& TraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
123 Записывает в OnAnalysisStartingHandle значение TraceModule.OnAnalysisStarting.AddRaw(this, &FToolbarWidgets::OnAnalysisStarting)
125 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
126 Записывает в OnTimingViewTimeMarkerChangedHandle значение TimingViewExtender.OnTimingViewTimeMarkerChanged.AddRaw(this, &FToolbarWidgets::OnTimingViewTimeMarkerChanged)
127 Записывает в OnTimeControlMethodResetHandle значение TimingViewExtender.OnTimeControlMethodReset.AddRaw(this, &FToolbarWidgets::OnTimeControlMethodReset)
```

<a id="sym-99349"></a>

## UE::Audio::Insights::FToolbarWidgets::DeinitializeDelegates

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 130 · function

```
void UE::Audio::Insights::FToolbarWidgets::DeinitializeDelegates()
```

AST · строки 130–153

```
132 Объявляет — FTraceModule& TraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
134 Если (OnAnalysisStartingHandle.IsValid())
136   Вызывает TraceModule.OnAnalysisStarting.Remove(OnAnalysisStartingHandle)
137   Вызывает OnAnalysisStartingHandle.Reset()
140 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
142 Если (OnTimingViewTimeMarkerChangedHandle.IsValid())
144   Вызывает TimingViewExtender.OnTimingViewTimeMarkerChanged.Remove(OnTimingViewTimeMarkerChangedHandle)
145   Вызывает OnTimingViewTimeMarkerChangedHandle.Reset()
148 Если (OnTimeControlMethodResetHandle.IsValid())
150   Вызывает TimingViewExtender.OnTimeControlMethodReset.Remove(OnTimeControlMethodResetHandle)
151   Вызывает OnTimeControlMethodResetHandle.Reset()
```

<a id="sym-99350"></a>

## UE::Audio::Insights::FToolbarWidgets::GetCurrentRelativeTime

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 155 · function

```
double UE::Audio::Insights::FToolbarWidgets::GetCurrentRelativeTime() const
```

AST · строки 155–169

```
157 Если (bIsPaused)
159   Возвращает PausedTimeMarker - BeginTimestamp
162 Если (!IAudioInsightsModule::IsLiveSession())
164   Возвращает 0.0
167 Объявляет — const FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
168 Возвращает FMath::Max(0.0, CacheManager.GetCacheEndTimeStamp() - BeginTimestamp)
```

<a id="sym-99351"></a>

## UE::Audio::Insights::FToolbarWidgets::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 171 · function

```
void UE::Audio::Insights::FToolbarWidgets::OnAnalysisStarting(const double Timestamp)
```

AST · строки 171–181

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Записывает в BeginTimestamp значение Timestamp - GStartTime
175   Ветка препроцессора — #else
176     Записывает в BeginTimestamp значение 0.0
179 Записывает в TimelineViewRange значение TRange<double>(0.0, 10.0)
180 Записывает в bTimelineViewRangeSetByUser значение false
```

<a id="sym-99352"></a>

## UE::Audio::Insights::FToolbarWidgets::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 183 · function

```
void UE::Audio::Insights::FToolbarWidgets::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

AST · строки 183–196

```
186 Если (!bIsPaused)
188   Объявляет — const double RelativeTime = InTimeMarker - BeginTimestamp;
189   Объявляет — const double HalfViewSize = TimelineViewRange.Size<double>() * 0.5;
190   Записывает в TimelineViewRange значение TRange<double>(RelativeTime - HalfViewSize, RelativeTime + HalfViewSize)
191   Записывает в bTimelineViewRangeSetByUser значение true
194 Записывает в bIsPaused значение true
195 Записывает в PausedTimeMarker значение InTimeMarker
```

<a id="sym-99353"></a>

## UE::Audio::Insights::FToolbarWidgets::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 198 · function

```
void UE::Audio::Insights::FToolbarWidgets::OnTimeControlMethodReset()
```

AST · строки 198–202

```
200 Записывает в bIsPaused значение false
201 Записывает в bTimelineAutoScroll значение true
```

<a id="sym-99354"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 204 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheLabelWidget()
```

AST · строки 204–211

```
206 Объявляет — using namespace ToolbarWidgetsPrivate;
208 Возвращает SNew(STextBlock) .Justification(ETextJustify::Center) .Text(CacheLabelText)
```

<a id="sym-99355"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 213 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget()
```

AST · строки 213–261

```
215 Объявляет — using namespace ToolbarWidgetsPrivate;
217 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .IsEnabled_Lambda([]() { return IAudioInsightsModule::IsLiveSession(); }) .ToolTipText_Lambda([this]() { return bIsPaused ? CacheResumeTooltipText : CachePauseTooltipText; }) .OnClicked_Lambda([this]() { FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); if (bIsPaused) { TimingViewExtender.ResumeTimeMarker(); } else { const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp(); TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External); } return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CachePause")) .ColorAndOpacity_Lambda([this]() { return bIsPaused ? FStyleColors::AccentBlue : FSlateColor::UseForeground(); }) ] ] ]
```

<a id="sym-99356"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 220 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0102()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-99357"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 224 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0202()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Возвращает bIsPaused ? CacheResumeTooltipText : CachePauseTooltipText
```

<a id="sym-99358"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0302

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 228 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0302()
```

Лямбда AST · строки 228–242

```
227 Захват лямбды — [this]
229 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
231 Если (bIsPaused)
233   Вызывает TimingViewExtender.ResumeTimeMarker()
235 Иначе
237   Объявляет — const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp();
238   Вызывает TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External)
241 Возвращает FReply::Handled()
```

<a id="sym-99359"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0402

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 255 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCachePauseButtonWidget::__anon3c08adaa0402()
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [this]
256 Возвращает bIsPaused ? FStyleColors::AccentBlue : FSlateColor::UseForeground()
```

<a id="sym-99360"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 263 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget()
```

AST · строки 263–307

```
265 Объявляет — using namespace ToolbarWidgetsPrivate;
267 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .IsEnabled_Lambda([]() { return IAudioInsightsModule::IsLiveSession(); }) .ToolTipText_Lambda([this]() { const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus(); return Status == ECacheAndProcess::None ? StopCacheActiveTooltipText : StopCacheTooltipText; }) .OnClicked_Lambda([]() { FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp(); TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External); TimingViewExtender.StopCachingAndProcessingNewMessages(); return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CacheStop")) .ColorAndOpacity_Lambda([]() { const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus(); return Status == ECacheAndProcess::None ? FStyleColors::AccentBlue : FSlateColor::UseForeground(); }) ] ] ]
```

<a id="sym-99361"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0502

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 270 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0502()
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-99362"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0602

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 274 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0602()
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [this]
275 Объявляет — const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus();
276 Возвращает Status == ECacheAndProcess::None ? StopCacheActiveTooltipText : StopCacheTooltipText
```

<a id="sym-99363"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0702

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 279 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0702()
```

Лямбда AST · строки 279–287

```
278 Захват лямбды — []
280 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
282 Объявляет — const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp();
283 Вызывает TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External)
284 Вызывает TimingViewExtender.StopCachingAndProcessingNewMessages()
286 Возвращает FReply::Handled()
```

<a id="sym-99364"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0802

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 300 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheStopButtonWidget::__anon3c08adaa0802()
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — []
301 Объявляет — const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus();
302 Возвращает Status == ECacheAndProcess::None ? FStyleColors::AccentBlue : FSlateColor::UseForeground()
```

<a id="sym-99365"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 309 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget()
```

AST · строки 309–358

```
311 Объявляет — using namespace ToolbarWidgetsPrivate;
313 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .IsEnabled_Lambda([]() { return IAudioInsightsModule::IsLiveSession(); }) .ToolTipText_Lambda([this]() { return bIsPaused ? ResumeCacheTooltipText : CachePauseTooltipText; }) .OnClicked_Lambda([this]() { FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); if (bIsPaused) { TimingViewExtender.ResumeTimeMarker(); } else { const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp(); TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External); } return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CacheResume")) .ColorAndOpacity_Lambda([]() { const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus(); return Status == ECacheAndProcess::Latest ? FStyleColors::AccentBlue : FSlateColor::UseForeground(); }) ] ] ]
```

<a id="sym-99366"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0902

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 316 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0902()
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-99367"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0a02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 320 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0a02()
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [this]
321 Возвращает bIsPaused ? ResumeCacheTooltipText : CachePauseTooltipText
```

<a id="sym-99368"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0b02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 324 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0b02()
```

Лямбда AST · строки 324–338

```
323 Захват лямбды — [this]
325 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
327 Если (bIsPaused)
329   Вызывает TimingViewExtender.ResumeTimeMarker()
331 Иначе
333   Объявляет — const double PauseTime = IAudioInsightsModule::GetChecked().GetCacheManager().GetCacheEndTimeStamp();
334   Вызывает TimingViewExtender.PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::External)
337 Возвращает FReply::Handled()
```

<a id="sym-99369"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0c02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 351 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheResumeButtonWidget::__anon3c08adaa0c02()
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — []
352 Объявляет — const ECacheAndProcess Status = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetMessageCacheAndProcessingStatus();
353 Возвращает Status == ECacheAndProcess::Latest ? FStyleColors::AccentBlue : FSlateColor::UseForeground()
```

<a id="sym-99370"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 360 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget()
```

AST · строки 360–398

```
362 Объявляет — using namespace ToolbarWidgetsPrivate;
364 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .Visibility_Lambda([]() { return IAudioInsightsModule::IsLiveSession() ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText_Lambda([this]() { return bTimelineAutoScroll ? FollowEnabledTooltipText : FollowDisabledTooltipText; }) .OnClicked_Lambda([this]() { bTimelineAutoScroll = !bTimelineAutoScroll; return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CacheFollowPlayhead")) .ColorAndOpacity_Lambda([this]() { return bTimelineAutoScroll ? FStyleColors::AccentBlue : FSlateColor::UseForeground(); }) ] ] ]
```

<a id="sym-99371"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0d02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 367 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0d02()
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — []
368 Возвращает IAudioInsightsModule::IsLiveSession() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-99372"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0e02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 371 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0e02()
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Возвращает bTimelineAutoScroll ? FollowEnabledTooltipText : FollowDisabledTooltipText
```

<a id="sym-99373"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0f02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 375 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa0f02()
```

Лямбда AST · строки 375–379

```
374 Захват лямбды — [this]
376 Записывает в bTimelineAutoScroll значение !bTimelineAutoScroll
378 Возвращает FReply::Handled()
```

<a id="sym-99374"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa1002

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 392 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheFollowButtonWidget::__anon3c08adaa1002()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [this]
393 Возвращает bTimelineAutoScroll ? FStyleColors::AccentBlue : FSlateColor::UseForeground()
```

<a id="sym-99375"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 400 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget()
```

AST · строки 400–424

```
402 Объявляет — using namespace ToolbarWidgetsPrivate;
404 Возвращает SNew(SBox) .MinDesiredWidth(80.0f) .HAlign(HAlign_Left) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Justification(ETextJustify::Center) .ColorAndOpacity(FStyleColors::AccentBlue) .ToolTipText(CacheStatsCurrentTimeTooltipText) .Text_Lambda([this]() { const double CurrentTime = GetCurrentRelativeTime(); return FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(CurrentTime)); }) ] ]
```

<a id="sym-99376"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget::__anon3c08adaa1102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 417 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheCurrentTimestampWidget::__anon3c08adaa1102()
```

Лямбда AST · строки 417–421

```
416 Захват лямбды — [this]
418 Объявляет — const double CurrentTime = GetCurrentRelativeTime();
420 Возвращает FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(CurrentTime))
```

<a id="sym-99377"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 426 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget()
```

AST · строки 426–450

```
428 Объявляет — using namespace ToolbarWidgetsPrivate;
430 Возвращает SNew(SBox) .MinDesiredWidth(80.0f) .HAlign(HAlign_Left) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Justification(ETextJustify::Center) .ToolTipText(CacheStatsCacheBeginTimeTooltipText) .Text_Lambda([this]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); const double BeginTime = CacheManager.GetCacheStartTimeStamp() - BeginTimestamp; return FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(BeginTime)); }) ] ]
```

<a id="sym-99378"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget::__anon3c08adaa1202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 442 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheBeginTimestampWidget::__anon3c08adaa1202()
```

Лямбда AST · строки 442–447

```
441 Захват лямбды — [this]
443 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
444 Объявляет — const double BeginTime = CacheManager.GetCacheStartTimeStamp() - BeginTimestamp;
446 Возвращает FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(BeginTime))
```

<a id="sym-99379"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 452 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget()
```

AST · строки 452–476

```
454 Объявляет — using namespace ToolbarWidgetsPrivate;
456 Возвращает SNew(SBox) .MinDesiredWidth(80.0f) .HAlign(HAlign_Left) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Justification(ETextJustify::Center) .ToolTipText(CacheStatsCacheEndTimeTooltipText) .Text_Lambda([this]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); const double EndTime = CacheManager.GetCacheEndTimeStamp() - BeginTimestamp; return FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(EndTime)); }) ] ]
```

<a id="sym-99380"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget::__anon3c08adaa1302

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 468 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheEndTimestampWidget::__anon3c08adaa1302()
```

Лямбда AST · строки 468–473

```
467 Захват лямбды — [this]
469 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
470 Объявляет — const double EndTime = CacheManager.GetCacheEndTimeStamp() - BeginTimestamp;
472 Возвращает FText::Format(CacheStatsTimestampValueText, FSlateStyle::Get().FormatTimestamp(EndTime))
```

<a id="sym-99381"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 478 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget()
```

AST · строки 478–548

```
480 Объявляет — using namespace ToolbarWidgetsPrivate;
482 Объявляет — constexpr FLinearColor CacheStatsColor(1.0f, 1.0f, 1.0f, 0.5f);
484 Объявляет — const auto CacheStatsVisibilityLambda = []() { if (!IAudioInsightsModule::IsLiveSession()) { return EVisibility::Collapsed; } if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { const FCacheSettings& CacheSettings = Settings->CacheSettings; return CacheSettings.bShowCacheStats ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
500 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .ToolTipText(CacheSizeTooltipText) .Text_Lambda([]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); const float CacheSizeMb = static_cast<float>(CacheManager.GetUsedCacheSize()) / static_cast<float>(1 << 20); const float MaxCacheSizeMb = static_cast<float>(CacheManager.GetMaxCacheSize()) / static_cast<float>(1 << 20); return FText::Format(CacheStatsMemoryText , FText::AsNumber(CacheSizeMb, FSlateStyle::Get().GetMemoryFormat()) , FSlateStyle::Get().FormatMemoryAsMegabytes(MaxCacheSizeMb)); }) .Visibility_Lambda(CacheStatsVisibilityLambda) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .ColorAndOpacity(CacheStatsColor) .Text(CacheStatsDurationText) .Visibility_Lambda(CacheStatsVisibilityLambda) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); const float CacheDuration = CacheManager.GetCacheDuration(); return FText::Format(CacheStatsDurationValueText , FText::AsNumber(CacheDuration, FSlateStyle::Get().GetShortTimeFormat())); }) .Visibility_Lambda(CacheStatsVisibilityLambda) ]
```

<a id="sym-99382"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1402

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 485 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1402()
```

Лямбда AST · строки 485–498

```
484 Захват лямбды — []
486 Если (!IAudioInsightsModule::IsLiveSession())
488   Возвращает EVisibility::Collapsed
491 Если (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>())
493   Объявляет — const FCacheSettings& CacheSettings = Settings->CacheSettings;
494   Возвращает CacheSettings.bShowCacheStats ? EVisibility::Visible : EVisibility::Collapsed
497 Возвращает EVisibility::Collapsed
```

<a id="sym-99383"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1502

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 509 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1502()
```

Лямбда AST · строки 509–517

```
508 Захват лямбды — []
510 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
511 Объявляет — const float CacheSizeMb = static_cast<float>(CacheManager.GetUsedCacheSize()) / static_cast<float>(1 << 20);
512 Объявляет — const float MaxCacheSizeMb = static_cast<float>(CacheManager.GetMaxCacheSize()) / static_cast<float>(1 << 20);
514 Возвращает FText::Format(CacheStatsMemoryText , FText::AsNumber(CacheSizeMb, FSlateStyle::Get().GetMemoryFormat()) , FSlateStyle::Get().FormatMemoryAsMegabytes(MaxCacheSizeMb))
```

<a id="sym-99384"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1602

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 539 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSizeAndDurationWidget::__anon3c08adaa1602()
```

Лямбда AST · строки 539–545

```
538 Захват лямбды — []
540 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
541 Объявляет — const float CacheDuration = CacheManager.GetCacheDuration();
543 Возвращает FText::Format(CacheStatsDurationValueText , FText::AsNumber(CacheDuration, FSlateStyle::Get().GetShortTimeFormat()))
```

<a id="sym-99385"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 550 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget()
```

AST · строки 550–580

```
552 Объявляет — using namespace ToolbarWidgetsPrivate;
554 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(NudgeBackTooltipText) .IsFocusable(false) .OnClicked_Lambda([this]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); const double ClampMin = CacheManager.GetCacheStartTimeStamp(); const double CurrentTime = bIsPaused ? PausedTimeMarker : CacheManager.GetCacheEndTimeStamp(); const double NewTime = FMath::Max(CurrentTime - GetNudgeStepSeconds(), ClampMin); TimingViewExtender.PauseTimeMarker(NewTime, ESystemControllingTimeMarker::External); return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CacheNudgeBackward")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-99386"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget::__anon3c08adaa1702

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 559 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeBackButtonWidget::__anon3c08adaa1702()
```

Лямбда AST · строки 559–570

```
558 Захват лямбды — [this]
560 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
561 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
563 Объявляет — const double ClampMin = CacheManager.GetCacheStartTimeStamp();
564 Объявляет — const double CurrentTime = bIsPaused ? PausedTimeMarker : CacheManager.GetCacheEndTimeStamp();
565 Объявляет — const double NewTime = FMath::Max(CurrentTime - GetNudgeStepSeconds(), ClampMin);
567 Вызывает TimingViewExtender.PauseTimeMarker(NewTime, ESystemControllingTimeMarker::External)
569 Возвращает FReply::Handled()
```

<a id="sym-99387"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 582 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget()
```

AST · строки 582–612

```
584 Объявляет — using namespace ToolbarWidgetsPrivate;
586 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(NudgeForwardTooltipText) .IsFocusable(false) .OnClicked_Lambda([this]() { FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); const double ClampMax = CacheManager.GetCacheEndTimeStamp(); const double CurrentTime = bIsPaused ? PausedTimeMarker : ClampMax; const double NewTime = FMath::Min(CurrentTime + GetNudgeStepSeconds(), ClampMax); TimingViewExtender.PauseTimeMarker(NewTime, ESystemControllingTimeMarker::External); return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.CacheControls.CacheNudgeForward")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-99388"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget::__anon3c08adaa1802

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 591 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheNudgeForwardButtonWidget::__anon3c08adaa1802()
```

Лямбда AST · строки 591–602

```
590 Захват лямбды — [this]
592 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
593 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
595 Объявляет — const double ClampMax = CacheManager.GetCacheEndTimeStamp();
596 Объявляет — const double CurrentTime = bIsPaused ? PausedTimeMarker : ClampMax;
597 Объявляет — const double NewTime = FMath::Min(CurrentTime + GetNudgeStepSeconds(), ClampMax);
599 Вызывает TimingViewExtender.PauseTimeMarker(NewTime, ESystemControllingTimeMarker::External)
601 Возвращает FReply::Handled()
```

<a id="sym-99389"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 614 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget()
```

AST · строки 614–690

```
616 Объявляет — using namespace ToolbarWidgetsPrivate;
618 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .ToolTipText(TimelineRulerTooltipText) [ SNew(SBox) .HeightOverride(22.0f) [ SNew(SAudioInsightsTimeSlider) .DesiredSize(FVector2f(200.0f, 22.0f)) .OnFormatTickLabel_Lambda([](double InSeconds) { return FSlateStyle::Get().FormatTimestamp(InSeconds).ToString(); }) .MinPixelsPerDisplayTick(10) .ScrubPosition_Lambda([this]() -> double { return GetCurrentRelativeTime(); }) .ViewRange_Lambda([this]() -> TRange<double> { if (bTimelineAutoScroll && !bIsPaused) { if (!IAudioInsightsModule::IsLiveSession()) { const double TraceDuration = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetCurrentTraceDurationSeconds(); return TRange<double>(0.0, FMath::Max(TraceDuration, 1.0)); } constexpr double DefaultViewWindow = 50.0; const double ViewWindow = bTimelineViewRangeSetByUser ? TimelineViewRange.Size<double>() : DefaultViewWindow; const double CurrentTime = GetCurrentRelativeTime(); return TRange<double>(CurrentTime - ViewWindow, CurrentTime); } return TimelineViewRange; }) .ClampRange_Lambda([this]() -> TRange<double> { if (!IAudioInsightsModule::IsLiveSession()) { const double TraceDuration = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetCurrentTraceDurationSeconds(); return TRange<double>(0.0, FMath::Max(TraceDuration, 1.0)); } FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager(); const double ClampMin = CacheManager.GetCacheStartTimeStamp() - BeginTimestamp; const double ClampMax = CacheManager.GetCacheEndTimeStamp() - BeginTimestamp; if (ClampMax <= ClampMin) { return TRange<double>(0.0, 1.0); } return TRange<double>(ClampMin, ClampMax); }) .AllowZoom(true) .AllowPan(true) .ClampRangeHighlightSize(1.0f) .ClampRangeHighlightColor(FLinearColor(0.07f, 0.50f, 0.85f, 0.3f)) // cache region highlight color .OnScrubPositionChanged_Lambda([this](double NewValue, bool /*bIsScrubbing*/) { const double AbsoluteTime = NewValue + BeginTimestamp; FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender(); TimingViewExtender.PauseTimeMarker(AbsoluteTime, ESystemControllingTimeMarker::External); }) .OnViewRangeChanged_Lambda([this](TRange<double> NewRange) { TimelineViewRange = NewRange; bTimelineViewRangeSetByUser = true; bTimelineAutoScroll = false; }) ] ]
```

<a id="sym-99390"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1902

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 627 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1902(double InSeconds)
```

Лямбда AST · строки 627–627

```
627 Захват лямбды — []
627 Возвращает FSlateStyle::Get().FormatTimestamp(InSeconds).ToString()
```

<a id="sym-99391"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1a02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 630 · function

```
double UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1a02()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Возвращает GetCurrentRelativeTime()
```

<a id="sym-99392"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1b02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 634 · function

```
TRange<double> UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1b02()
```

Лямбда AST · строки 634–652

```
633 Захват лямбды — [this]
635 Если (bTimelineAutoScroll && !bIsPaused)
637   Если (!IAudioInsightsModule::IsLiveSession())
639     Объявляет — const double TraceDuration = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetCurrentTraceDurationSeconds();
640     Возвращает TRange<double>(0.0, FMath::Max(TraceDuration, 1.0))
643   Объявляет — constexpr double DefaultViewWindow = 50.0;
644   Объявляет — const double ViewWindow = bTimelineViewRangeSetByUser ? TimelineViewRange.Size<double>() : DefaultViewWindow;
647   Объявляет — const double CurrentTime = GetCurrentRelativeTime();
648   Возвращает TRange<double>(CurrentTime - ViewWindow, CurrentTime)
651 Возвращает TimelineViewRange
```

<a id="sym-99393"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1c02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 654 · function

```
TRange<double> UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1c02()
```

Лямбда AST · строки 654–671

```
653 Захват лямбды — [this]
655 Если (!IAudioInsightsModule::IsLiveSession())
657   Объявляет — const double TraceDuration = IAudioInsightsModule::GetChecked().GetTimingViewExtender().GetCurrentTraceDurationSeconds();
658   Возвращает TRange<double>(0.0, FMath::Max(TraceDuration, 1.0))
661 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
662 Объявляет — const double ClampMin = CacheManager.GetCacheStartTimeStamp() - BeginTimestamp;
663 Объявляет — const double ClampMax = CacheManager.GetCacheEndTimeStamp() - BeginTimestamp;
665 Если (ClampMax <= ClampMin)
667   Возвращает TRange<double>(0.0, 1.0)
670 Возвращает TRange<double>(ClampMin, ClampMax)
```

<a id="sym-99394"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1d02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 677 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1d02(double NewValue, bool )
```

Лямбда AST · строки 677–681

```
676 Захват лямбды — [this]
678 Объявляет — const double AbsoluteTime = NewValue + BeginTimestamp;
679 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = IAudioInsightsModule::GetChecked().GetTimingViewExtender();
680 Вызывает TimingViewExtender.PauseTimeMarker(AbsoluteTime, ESystemControllingTimeMarker::External)
```

<a id="sym-99395"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1e02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 683 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheTimelineRulerWidget::__anon3c08adaa1e02(TRange<double> NewRange)
```

Лямбда AST · строки 683–687

```
682 Захват лямбды — [this]
684 Записывает в TimelineViewRange значение NewRange
685 Записывает в bTimelineViewRangeSetByUser значение true
686 Записывает в bTimelineAutoScroll значение false
```

<a id="sym-99396"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 692 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent()
```

AST · строки 692–848

```
694 Объявляет — using namespace ToolbarWidgetsPrivate;
696 Объявляет — FMenuBuilder MenuBuilder(false /*bShouldCloseWindowAfterMenuSelection*/, TSharedPtr<FUICommandList>());
698 Если (IAudioInsightsModule::IsLiveSession())
700   Вызывает MenuBuilder.BeginSection("AudioInsightsToolbarCacheSettingsActions", CacheSettingsHeaderText)
702   Вызывает MenuBuilder.AddMenuEntry( CacheSettingsShowStatsText, CacheSettingsShowStatsTooltipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { FCacheSettings& CacheSettings = Settings->CacheSettings; CacheSettings.bShowCacheStats = !CacheSettings.bShowCacheStats; Settings->SaveCacheSettings(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { const FCacheSettings& CacheSettings = Settings->CacheSettings; return CacheSettings.bShowCacheStats; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
732   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(75.0f) [ SNew(SSpinBox<uint32>) .MinValue(8u) .MaxValue(512u) .BroadcastValueChangesPerKey(true) .Value_Lambda([]() -> uint32 { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { return Settings->CacheSettings.CacheSizeMB; } return FCacheSettings::DefaultCacheSizeMB; }) .OnValueChanged_Lambda([](uint32 NewValue) { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->CacheSettings.CacheSizeMB = NewValue; } }) .OnValueCommitted_Lambda([](uint32 /*NewValue*/, ETextCommit::Type) { // In-memory value is already updated per keystroke; persist to .ini on commit. if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->SaveCacheSettings(); } }) .ToolTipText(CacheSettingsCacheSizeTooltipText) ], CacheSettingsCacheSizeText )
769   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(75.0f) [ SNew(SSpinBox<float>) .MinValue(FCacheSettings::MinNudgeStepSeconds) .MaxValue(FCacheSettings::MaxNudgeStepSeconds) .Delta(0.1f) .MinFractionalDigits(1) .MaxFractionalDigits(2) .Value_Lambda([]() -> float { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { return FMath::Clamp(Settings->CacheSettings.NudgeStepSeconds, FCacheSettings::MinNudgeStepSeconds, FCacheSettings::MaxNudgeStepSeconds); } return FCacheSettings::DefaultNudgeStepSeconds; }) .OnValueCommitted_Lambda([](float NewValue, ETextCommit::Type) { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->CacheSettings.NudgeStepSeconds = FMath::Clamp(NewValue, FCacheSettings::MinNudgeStepSeconds, FCacheSettings::MaxNudgeStepSeconds); Settings->SaveCacheSettings(); } }) .ToolTipText(CacheSettingsNudgeStepTooltipText) ], CacheSettingsNudgeStepText )
801   Вызывает MenuBuilder.AddSubMenu( CacheSettingsStopCacheWhenPausedText, CacheSettingsStopCacheWhenPausedTooltipText, FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { auto AddBehaviourEntry = [&SubMenuBuilder](const EStopCacheWhenPausedBehaviour Behaviour, const FText& Label, const FText& Tooltip) { SubMenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Behaviour]() { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->CacheSettings.StopCacheWhenPausedBehaviour = Behaviour; Settings->SaveCacheSettings(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Behaviour]() { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { return Settings->CacheSettings.StopCacheWhenPausedBehaviour == Behaviour; } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); }; AddBehaviourEntry(EStopCacheWhenPausedBehaviour::WhenMarkedForDeletion, StopCacheWhenPaused_WhenMarkedForDeletionText, StopCacheWhenPaused_WhenMarkedForDeletionTooltipText); AddBehaviourEntry(EStopCacheWhenPausedBehaviour::Always, StopCacheWhenPaused_AlwaysText, StopCacheWhenPaused_AlwaysTooltipText); AddBehaviourEntry(EStopCacheWhenPausedBehaviour::Never, StopCacheWhenPaused_NeverText, StopCacheWhenPaused_NeverTooltipText); }) )
844   Вызывает MenuBuilder.EndSection()
847 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-99397"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa1f02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 708 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa1f02()
```

Лямбда AST · строки 708–715

```
707 Захват лямбды — []
709 Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
711   Объявляет — FCacheSettings& CacheSettings = Settings->CacheSettings;
712   Записывает в CacheSettings.bShowCacheStats значение !CacheSettings.bShowCacheStats
713   Вызывает Settings->SaveCacheSettings()
```

<a id="sym-99398"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2002

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 718 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2002()
```

Лямбда AST · строки 718–726

```
717 Захват лямбды — []
719 Если (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>())
721   Объявляет — const FCacheSettings& CacheSettings = Settings->CacheSettings;
722   Возвращает CacheSettings.bShowCacheStats
725 Возвращает false
```

<a id="sym-99399"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 741 · function

```
uint32 UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2102()
```

Лямбда AST · строки 741–748

```
740 Захват лямбды — []
742 Если (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>())
744   Возвращает Settings->CacheSettings.CacheSizeMB
747 Возвращает FCacheSettings::DefaultCacheSizeMB
```

<a id="sym-99400"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 750 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2202(uint32 NewValue)
```

Лямбда AST · строки 750–755

```
749 Захват лямбды — []
751 Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
753   Записывает в Settings->CacheSettings.CacheSizeMB значение NewValue
```

<a id="sym-99401"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2302

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 757 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2302(uint32 , ETextCommit::Type)
```

Лямбда AST · строки 757–763

```
756 Захват лямбды — []
759 Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
761   Вызывает Settings->SaveCacheSettings()
```

<a id="sym-99402"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2402

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 780 · function

```
float UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2402()
```

Лямбда AST · строки 780–787

```
779 Захват лямбды — []
781 Если (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>())
783   Возвращает FMath::Clamp(Settings->CacheSettings.NudgeStepSeconds, FCacheSettings::MinNudgeStepSeconds, FCacheSettings::MaxNudgeStepSeconds)
786 Возвращает FCacheSettings::DefaultNudgeStepSeconds
```

<a id="sym-99403"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2502

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 789 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2502(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 789–795

```
788 Захват лямбды — []
790 Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
792   Записывает в Settings->CacheSettings.NudgeStepSeconds значение FMath::Clamp(NewValue, FCacheSettings::MinNudgeStepSeconds, FCacheSettings::MaxNudgeStepSeconds)
793   Вызывает Settings->SaveCacheSettings()
```

<a id="sym-99404"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 805 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 805–840

```
804 Захват лямбды — []
806 Объявляет — auto AddBehaviourEntry = [&SubMenuBuilder](const EStopCacheWhenPausedBehaviour Behaviour, const FText& Label, const FText& Tooltip) { SubMenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Behaviour]() { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->CacheSettings.StopCacheWhenPausedBehaviour = Behaviour; Settings->SaveCacheSettings(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Behaviour]() { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { return Settings->CacheSettings.StopCacheWhenPausedBehaviour == Behaviour; } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
837 Вызывает AddBehaviourEntry(EStopCacheWhenPausedBehaviour::WhenMarkedForDeletion, StopCacheWhenPaused_WhenMarkedForDeletionText, StopCacheWhenPaused_WhenMarkedForDeletionTooltipText)
838 Вызывает AddBehaviourEntry(EStopCacheWhenPausedBehaviour::Always, StopCacheWhenPaused_AlwaysText, StopCacheWhenPaused_AlwaysTooltipText)
839 Вызывает AddBehaviourEntry(EStopCacheWhenPausedBehaviour::Never, StopCacheWhenPaused_NeverText, StopCacheWhenPaused_NeverTooltipText)
```

<a id="sym-99405"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 807 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702(const EStopCacheWhenPausedBehaviour Behaviour, const FText& Label, const FText& Tooltip)
```

Лямбда AST · строки 807–835

```
806 Захват лямбды — [&SubMenuBuilder]
808 Вызывает SubMenuBuilder.AddMenuEntry( Label, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Behaviour]() { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->CacheSettings.StopCacheWhenPausedBehaviour = Behaviour; Settings->SaveCacheSettings(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Behaviour]() { if (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>()) { return Settings->CacheSettings.StopCacheWhenPausedBehaviour == Behaviour; } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-99406"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702::__anon3c08adaa2802

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 814 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702::__anon3c08adaa2802()
```

Лямбда AST · строки 814–820

```
813 Захват лямбды — [Behaviour]
815 Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
817   Записывает в Settings->CacheSettings.StopCacheWhenPausedBehaviour значение Behaviour
818   Вызывает Settings->SaveCacheSettings()
```

<a id="sym-99407"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702::__anon3c08adaa2902

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 823 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsMenuContent::__anon3c08adaa2602::__anon3c08adaa2702::__anon3c08adaa2902()
```

Лямбда AST · строки 823–830

```
822 Захват лямбды — [Behaviour]
824 Если (const TObjectPtr<const UAudioInsightsSettings> Settings = GetDefault<UAudioInsightsSettings>())
826   Возвращает Settings->CacheSettings.StopCacheWhenPausedBehaviour == Behaviour
829 Возвращает false
```

<a id="sym-99408"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 850 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget()
```

AST · строки 850–889

```
852 Объявляет — using namespace ToolbarWidgetsPrivate;
854 Возвращает SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent_Lambda([this]() { return MakeCacheSettingsMenuContent(); }) .OnMenuOpenChanged_Lambda([](bool bIsOpen) { // Flush in-memory changes to .ini when the menu closes (covers click-outside where commit may not fire). if (!bIsOpen) { if (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>()) { Settings->SaveCacheSettings(); } } }) .MenuPlacement(EMenuPlacement::MenuPlacement_ComboBoxRight) .HasDownArrow(false) .ToolTipText(CacheSettingsTooltipText) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Settings")) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] ]
```

<a id="sym-99409"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget::__anon3c08adaa2a02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 857 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget::__anon3c08adaa2a02()
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [this]
858 Возвращает MakeCacheSettingsMenuContent()
```

<a id="sym-99410"></a>

## UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget::__anon3c08adaa2b02

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsToolbarWidgets.cpp, строка 861 · function

```
UE::Audio::Insights::FToolbarWidgets::MakeCacheSettingsButtonWidget::__anon3c08adaa2b02(bool bIsOpen)
```

Лямбда AST · строки 861–870

```
860 Захват лямбды — []
863 Если (!bIsOpen)
865   Если (TObjectPtr<UAudioInsightsSettings> Settings = GetMutableDefault<UAudioInsightsSettings>())
867     Вызывает Settings->SaveCacheSettings()
```

<a id="sym-99411"></a>

## UE::Audio::Insights::FTraceModulePrivate::GetTraceStoreFilePath

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 28 · function

```
FString UE::Audio::Insights::FTraceModulePrivate::GetTraceStoreFilePath(const FString & FileName)
```

AST · строки 28–67

```
30 Объявляет — auto GetTraceHostAddress = []() -> FString { TSharedPtr<FInternetAddr> RecorderAddress; if (ISocketSubsystem* const Sockets = ISocketSubsystem::Get()) { bool bCanBindAll = false; RecorderAddress = Sockets->GetLocalHostAddr(*GLog, bCanBindAll); } if (RecorderAddress.IsValid()) { constexpr bool bAppendPort = false; return RecorderAddress->ToString(bAppendPort); } return "127.0.0.1"; };
49 Объявляет — const TUniquePtr<UE::Trace::FStoreClient> StoreClient = UE::Trace::FStoreClient::Create(*GetTraceHostAddress());
51 Если (StoreClient.IsValid())
53   Если (const UE::Trace::FStoreClient::FStatus* StoreClientStatus = StoreClient->GetStatus())
55     Объявляет — const FString TraceStorePath = FString(StoreClientStatus->GetStoreDir());
57     Объявляет — FString FilePath = FPaths::Combine(TraceStorePath, FileName);
58     Вызывает FPaths::NormalizeFilename(FilePath)
60     Возвращает FilePath
64 Вызывает UE_LOGF(LogAudioInsights, Warning, "Failed to connect to the Trace Store Client, returning an empty path.")
66 Возвращает FString()
```

<a id="sym-99412"></a>

## UE::Audio::Insights::FTraceModulePrivate::GetTraceStoreFilePath::__anon5864a3d50102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 31 · function

```
FString UE::Audio::Insights::FTraceModulePrivate::GetTraceStoreFilePath::__anon5864a3d50102()
```

Лямбда AST · строки 31–47

```
30 Захват лямбды — []
32 Объявляет — TSharedPtr<FInternetAddr> RecorderAddress;
34 Если (ISocketSubsystem* const Sockets = ISocketSubsystem::Get())
36   Объявляет — bool bCanBindAll = false;
37   Записывает в RecorderAddress значение Sockets->GetLocalHostAddr(*GLog, bCanBindAll)
40 Если (RecorderAddress.IsValid())
42   Объявляет — constexpr bool bAppendPort = false;
43   Возвращает RecorderAddress->ToString(bAppendPort)
46 Возвращает "127.0.0.1"
```

<a id="sym-99413"></a>

## UE::Audio::Insights::FRewindDebuggerAudioInsightsRuntime::RecordingStarted

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 70 · function

```
void UE::Audio::Insights::FRewindDebuggerAudioInsightsRuntime::RecordingStarted()
```

AST · строки 70–77

```
72 Объявляет — using namespace FTraceModulePrivate;
74 Вызывает UE::Trace::ToggleChannel(AudioChannelName, true)
75 Вызывает UE::Trace::ToggleChannel(AudioMixerChannelName, true)
76 Вызывает UE::Trace::ToggleChannel(BookmarkChannelName, true)
```

<a id="sym-99414"></a>

## UE::Audio::Insights::FTraceModule::FTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 79 · function

```
UE::Audio::Insights::FTraceModule::FTraceModule()
```

Границы Ctags · строки 79–96

```
85 Ветка препроцессора — #if WITH_EDITOR
86   Вызывает FTraceAuxiliary::OnTraceStopped.AddRaw(this, &FTraceModule::OnTraceStopped)
87   Ветка препроцессора — #else
88     Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
90     Объявляет — const TSharedPtr<ISessionManager> SessionManager = SessionServicesModule.GetSessionManager();
91     Если (SessionManager.IsValid())
93       Вызывает SessionManager->OnSessionsUpdated().AddRaw(this, &FTraceModule::OnSessionsUpdated)
```

<a id="sym-99415"></a>

## UE::Audio::Insights::FTraceModule::~FTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 98 · function

```
UE::Audio::Insights::FTraceModule::~FTraceModule()
```

AST · строки 98–114

```
100 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает FTraceAuxiliary::OnTraceStopped.RemoveAll(this)
102   Ветка препроцессора — #else
103     Если (FModuleManager::Get().IsModuleLoaded("SessionServices"))
105       Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::GetModuleChecked<ISessionServicesModule>("SessionServices");
107       Объявляет — const TSharedPtr<ISessionManager> SessionManager = SessionServicesModule.GetSessionManager();
108       Если (SessionManager.IsValid())
110         Вызывает SessionManager->OnSessionsUpdated().RemoveAll(this)
```

<a id="sym-99416"></a>

## UE::Audio::Insights::FTraceModule::GetModuleInfo

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 116 · function

```
void UE::Audio::Insights::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 116–120

```
118 Записывает в OutModuleInfo.Name значение GetName()
119 Записывает в OutModuleInfo.DisplayName значение TEXT("Audio")
```

<a id="sym-99417"></a>

## UE::Audio::Insights::FTraceModule::AddTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 122 · function

```
void UE::Audio::Insights::FTraceModule::AddTraceProvider(TSharedPtr<FTraceProviderBase> TraceProvider)
```

AST · строки 122–125

```
124 Вызывает TraceProviders.Add(TraceProvider->GetName(), TraceProvider)
```

<a id="sym-99418"></a>

## UE::Audio::Insights::FTraceModule::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 127 · function

```
const FName UE::Audio::Insights::FTraceModule::GetName()
```

AST · строки 127–131

```
129 Объявляет — const FLazyName TraceName = { "TraceModule_AudioTrace" };
130 Возвращает TraceName.Resolve()
```

<a id="sym-99419"></a>

## UE::Audio::Insights::FTraceModule::DisableAllTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 133 · function

```
void UE::Audio::Insights::FTraceModule::DisableAllTraceChannels()
```

AST · строки 133–145

```
135 Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { // Only disable channels that are not read only (i.e. set from the command line) if (!ChannelInfo.bIsReadOnly && ChannelInfo.bIsEnabled) { UE::Trace::ToggleChannel(ANSI_TO_TCHAR(ChannelInfo.Name), false); } return true; } , nullptr)
```

<a id="sym-99420"></a>

## UE::Audio::Insights::FTraceModule::DisableAllTraceChannels::__anon5864a3d50202

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 136 · function

```
UE::Audio::Insights::FTraceModule::DisableAllTraceChannels::__anon5864a3d50202(const UE::Trace::FChannelInfo& ChannelInfo, void* User)
```

Лямбда AST · строки 136–143

```
135 Захват лямбды — []
138 Если (!ChannelInfo.bIsReadOnly && ChannelInfo.bIsEnabled)
140   Вызывает UE::Trace::ToggleChannel(ANSI_TO_TCHAR(ChannelInfo.Name), false)
142 Возвращает true
```

<a id="sym-99421"></a>

## UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 147 · function

```
bool UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels()
```

AST · строки 147–185

```
149 Объявляет — using namespace FTraceModulePrivate;
151 Ветка препроцессора — #if WITH_EDITOR
152   Объявляет — const bool bAudioOn = UE::Trace::ToggleChannel(AudioChannelName, true);
153   Объявляет — const bool bAudioMixerOn = UE::Trace::ToggleChannel(AudioMixerChannelName, true);
154   Объявляет — const bool bBookmarkChannelOn = UE::Trace::ToggleChannel(BookmarkChannelName, true);
156   Возвращает bAudioOn && bAudioMixerOn && bBookmarkChannelOn
157   Ветка препроцессора — #else
158     Если (!InstanceID.IsValid())
160       Возвращает false
163     Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
164     Объявляет — TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
165     Если (!TraceController.IsValid())
167       Возвращает false
171     Если (TraceController->HasAvailableInstance(InstanceID))
173       Вызывает TraceController->WithInstance(InstanceID, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { if (Status.bIsTracing) { Commands.SetChannels(AudioChannels, EmptyArray); } })
181       Возвращает true
183     Возвращает false
```

<a id="sym-99422"></a>

## UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels::__anon5864a3d50302

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 174 · function

```
UE::Audio::Insights::FTraceModule::EnableAudioInsightsTraceChannels::__anon5864a3d50302(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — [&]
175 Если (Status.bIsTracing)
177   Вызывает Commands.SetChannels(AudioChannels, EmptyArray)
```

<a id="sym-99423"></a>

## UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 187 · function

```
void UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels() const
```

AST · строки 187–202

```
189 Объявляет — using namespace FTraceModulePrivate;
191 Объявляет — auto DisableIfNotMarkedToRestore = [this](const TCHAR* ChannelName) { if (!ChannelsToRestore.Contains(ChannelName)) { UE::Trace::ToggleChannel(ChannelName, false); } };
199 Вызывает DisableIfNotMarkedToRestore(AudioChannelName)
200 Вызывает DisableIfNotMarkedToRestore(AudioMixerChannelName)
201 Вызывает DisableIfNotMarkedToRestore(BookmarkChannelName)
```

<a id="sym-99424"></a>

## UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels::__anon5864a3d50402

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 192 · function

```
UE::Audio::Insights::FTraceModule::DisableAudioInsightsTraceChannels::__anon5864a3d50402(const TCHAR* ChannelName)
```

Лямбда AST · строки 192–197

```
191 Захват лямбды — [this]
193 Если (!ChannelsToRestore.Contains(ChannelName))
195   Вызывает UE::Trace::ToggleChannel(ChannelName, false)
```

<a id="sym-99425"></a>

## UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 204 · function

```
void UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels()
```

AST · строки 204–218

```
206 Вызывает ChannelsToRestore.Empty()
208 Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { TArray<FString>* EnabledChannels = static_cast<TArray<FString>*>(User); if (!ChannelInfo.bIsReadOnly && ChannelInfo.bIsEnabled) { EnabledChannels->Emplace(ANSI_TO_TCHAR(ChannelInfo.Name)); } return true; }, &ChannelsToRestore)
```

<a id="sym-99426"></a>

## UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels::__anon5864a3d50502

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 209 · function

```
UE::Audio::Insights::FTraceModule::CacheCurrentlyEnabledTraceChannels::__anon5864a3d50502(const UE::Trace::FChannelInfo& ChannelInfo, void* User)
```

Лямбда AST · строки 209–217

```
208 Захват лямбды — []
210 Объявляет — TArray<FString>* EnabledChannels = static_cast<TArray<FString>*>(User);
211 Если (!ChannelInfo.bIsReadOnly && ChannelInfo.bIsEnabled)
213   Вызывает EnabledChannels->Emplace(ANSI_TO_TCHAR(ChannelInfo.Name))
216 Возвращает true
```

<a id="sym-99427"></a>

## UE::Audio::Insights::FTraceModule::RestoreCachedChannels

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 220 · function

```
void UE::Audio::Insights::FTraceModule::RestoreCachedChannels() const
```

AST · строки 220–226

```
222 Перебор — for (const FString& Channel : ChannelsToRestore)
224   Вызывает UE::Trace::ToggleChannel(Channel.GetCharArray().GetData(), true)
```

<a id="sym-99428"></a>

## UE::Audio::Insights::FTraceModule::IsSessionInfoAvailable

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 229 · function

```
bool UE::Audio::Insights::FTraceModule::IsSessionInfoAvailable() const
```

AST · строки 229–256

```
231 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::GetModuleChecked<IUnrealInsightsModule>("TraceInsights");
233 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = InsightsModule.GetAnalysisSession();
234 Если (AnalysisSession.IsValid())
236   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession.Get());
238   Объявляет — UE::Trace::FStoreClient* StoreClient = InsightsModule.GetStoreClient();
239   Если (StoreClient)
241     Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfoByTraceId(AnalysisSession->GetTraceId());
242     Возвращает SessionInfo != nullptr
245   Иначе
245     Если (AnalysisSession->GetTraceId() == 0)
247       Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*AnalysisSession.Get());
248       Если (DiagnosticsProvider)
250         Возвращает DiagnosticsProvider->IsSessionInfoAvailable()
255 Возвращает false
```

<a id="sym-99429"></a>

## UE::Audio::Insights::FTraceModule::GetAudioTracesAreEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 258 · function

```
bool UE::Audio::Insights::FTraceModule::GetAudioTracesAreEnabled() const
```

AST · строки 258–301

```
260 Объявляет — using namespace FTraceModulePrivate;
262 Объявляет — const IUnrealInsightsModule& InsightsModule = FModuleManager::GetModuleChecked<IUnrealInsightsModule>("TraceInsights");
263 Объявляет — const TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = InsightsModule.GetAnalysisSession();
265 Если (!AnalysisSession.IsValid())
267   Возвращает false
270 Объявляет — const TraceServices::IChannelProvider* ChannelProvider = AnalysisSession->ReadProvider<TraceServices::IChannelProvider>("ChannelProvider");
271 Если (ChannelProvider == nullptr)
273   Возвращает false
276 Объявляет — bool bAudioChannelIsEnabled = false;
277 Объявляет — bool bAudioMixerChannelIsEnabled = false;
279 Объявляет — const TArray<TraceServices::FChannelEntry>& Channels = ChannelProvider->GetChannels();
280 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
282   Если (Channels[ChannelIndex].bIsEnabled)
284     Если (!bAudioChannelIsEnabled && Channels[ChannelIndex].Name.Compare(AudioChannelName) == 0)
286       Записывает в bAudioChannelIsEnabled значение true
288     Иначе
288       Если (!bAudioMixerChannelIsEnabled && Channels[ChannelIndex].Name.Compare(AudioMixerChannelName) == 0)
290         Записывает в bAudioMixerChannelIsEnabled значение true
293     Если (bAudioChannelIsEnabled && bAudioMixerChannelIsEnabled)
295       Возвращает true
300 Возвращает false
```

<a id="sym-99430"></a>

## UE::Audio::Insights::FTraceModule::SendDiscoveryRequestToTraceController

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 303 · function

```
void UE::Audio::Insights::FTraceModule::SendDiscoveryRequestToTraceController() const
```

AST · строки 303–320

```
306 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
308 Объявляет — TSharedPtr<ISessionManager> SessionManager = SessionServicesModule.GetSessionManager();
309 Объявляет — TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
310 Если (SessionManager.IsValid() && TraceController.IsValid())
312   Объявляет — const FGuid SessionId = FApp::GetSessionId();
314   Если (TraceController.IsValid())
316     Вызывает TraceController->SendDiscoveryRequest(SessionId, InstanceID)
317     Вызывает TraceController->SendStatusUpdateRequest()
```

<a id="sym-99431"></a>

## UE::Audio::Insights::FTraceModule::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 322 · function

```
bool UE::Audio::Insights::FTraceModule::Tick(float DeltaTime)
```

AST · строки 322–335

```
324 Если (TraceControllerIsAvailable())
326   Вызывает RequestChannelUpdate()
327   Вызывает ResetTicker()
329 Иначе
331   Вызывает SendDiscoveryRequestToTraceController()
334 Возвращает true
```

<a id="sym-99432"></a>

## UE::Audio::Insights::FTraceModule::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 338 · function

```
void UE::Audio::Insights::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 338–354

```
340 Перебор — for (const auto& [ProviderName, Provider] : TraceProviders)
342   Ветка препроцессора — #if !WITH_EDITOR
343     Вызывает Provider->InitSessionCachedMessages(InSession)
346   Вызывает InSession.AddProvider(ProviderName, Provider, Provider)
347   Вызывает InSession.AddAnalyzer(Provider->ConstructAnalyzer(InSession))
350 Объявляет — FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
351 Вызывает CacheManager.ClearCache()
353 Вызывает OnAnalysisStarting.Broadcast(FPlatformTime::Seconds())
```

<a id="sym-99433"></a>

## UE::Audio::Insights::FTraceModule::StartTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 356 · function

```
void UE::Audio::Insights::FTraceModule::StartTraceAnalysis(const bool bInOnlyTraceAudioChannels,const ETraceMode InTraceMode)
```

AST · строки 356–430

```
358 Если (bTraceAnalysisHasStarted)
360   Завершает вызов без значения
363 Ветка препроцессора — #if WITH_EDITOR
367   Объявляет — const bool bIsExternalTrace = FTraceAuxiliary::IsConnected();
369   Вызывает CacheCurrentlyEnabledTraceChannels()
371   Если ((bInOnlyTraceAudioChannels) && (!bIsExternalTrace))
373     Вызывает DisableAllTraceChannels()
376   Записывает в CurrentTraceMode значение InTraceMode
377   Записывает в bAudioTraceChannelsEnabled значение EnableAudioInsightsTraceChannels()
379   Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
381   Если (bIsExternalTrace)
384     Объявляет — const FString& TraceDestination = FTraceAuxiliary::GetTraceDestinationString();
386     Если (TraceDestination == "localhost" || TraceDestination == "127.0.0.1")
388       Вызывает UnrealInsightsModule.StartAnalysisForLastLiveSession()
391   Иначе
393     Записывает в bIsAudioInsightsTrace значение true
395     Объявляет — bool bTraceStarted = false;
398     Объявляет — FTraceAuxiliary::FOptions Options;
399     Записывает в Options.bExcludeTail значение true
401     Если (CurrentTraceMode == ETraceMode::Recording)
403       Записывает в bTraceStarted значение FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network, TEXT("localhost"), TEXT(""), &Options)
405       Если (bTraceStarted)
407         Вызывает UnrealInsightsModule.StartAnalysisForLastLiveSession()
410     Иначе
410       Если (CurrentTraceMode == ETraceMode::Monitoring)
412         Объявляет — const uint32 DirectTracePort = UnrealInsightsModule.StartAnalysisWithDirectTrace();
414         Объявляет — const FString DirectTraceHost = FString::Printf(TEXT("127.0.0.1:%u"), DirectTracePort);
416         Записывает в bTraceStarted значение FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network, *DirectTraceHost, TEXT(""), &Options)
419     Если (!bTraceStarted)
421       Вызывает OnTraceStopped(FTraceAuxiliary::EConnectionType::Network, FString())
422       Завершает вызов без значения
425   Ветка препроцессора — #else
426     Записывает в bAudioTraceChannelsEnabled значение EnableAudioInsightsTraceChannels()
429 Записывает в bTraceAnalysisHasStarted значение true
```

<a id="sym-99434"></a>

## UE::Audio::Insights::FTraceModule::StopTraceAnalysis

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 432 · function

```
void UE::Audio::Insights::FTraceModule::StopTraceAnalysis()
```

AST · строки 432–438

```
434 Если (FTraceAuxiliary::IsConnected())
436   Вызывает FTraceAuxiliary::Stop()
```

<a id="sym-99435"></a>

## UE::Audio::Insights::FTraceModule::OnTraceStopped

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 441 · function

```
void UE::Audio::Insights::FTraceModule::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 441–459

```
443 Если (bIsAudioInsightsTrace)
445   Записывает в bIsAudioInsightsTrace значение false
448 Если (bAudioTraceChannelsEnabled)
450   Вызывает DisableAudioInsightsTraceChannels()
451   Вызывает RestoreCachedChannels()
452   Вызывает ChannelsToRestore.Empty()
454   Записывает в bAudioTraceChannelsEnabled значение false
457 Записывает в bTraceAnalysisHasStarted значение false
458 Записывает в CurrentTraceMode значение ETraceMode::None
```

<a id="sym-99436"></a>

## UE::Audio::Insights::FTraceModule::OnOnlyTraceAudioChannelsStateChanged

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 462 · function

```
void UE::Audio::Insights::FTraceModule::OnOnlyTraceAudioChannelsStateChanged(const bool bOnlyTraceAudioChannels)
```

AST · строки 462–487

```
464 Если (!bTraceAnalysisHasStarted)
466   Завершает вызов без значения
469 Если (bOnlyTraceAudioChannels)
472   Вызывает CacheCurrentlyEnabledTraceChannels()
476   Если (bIsAudioInsightsTrace)
478     Вызывает DisableAllTraceChannels()
481   Вызывает EnableAudioInsightsTraceChannels()
483 Иначе
485   Вызывает RestoreCachedChannels()
```

<a id="sym-99437"></a>

## UE::Audio::Insights::FTraceModule::IsTraceAnalysisActive

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 489 · function

```
bool UE::Audio::Insights::FTraceModule::IsTraceAnalysisActive() const
```

AST · строки 489–492

```
491 Возвращает FTraceAuxiliary::IsConnected() && bTraceAnalysisHasStarted
```

<a id="sym-99438"></a>

## UE::Audio::Insights::FTraceModule::AudioChannelsCanBeManuallyEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 494 · function

```
bool UE::Audio::Insights::FTraceModule::AudioChannelsCanBeManuallyEnabled() const
```

AST · строки 494–502

```
496 Ветка препроцессора — #if WITH_EDITOR
497   Возвращает false
498   Ветка препроцессора — #else
500     Возвращает !bTraceAnalysisHasStarted && !bAudioTraceChannelsEnabled && IsSessionInfoAvailable() && !GetAudioTracesAreEnabled()
```

<a id="sym-99439"></a>

## UE::Audio::Insights::FTraceModule::InitializeSessionInfo

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 505 · function

```
void UE::Audio::Insights::FTraceModule::InitializeSessionInfo(const TraceServices::FSessionInfo & SessionInfo)
```

AST · строки 505–513

```
507 Записывает в InstanceID значение SessionInfo.InstanceId
509 Записывает в OnTick значение FTickerDelegate::CreateRaw(this, &FTraceModule::Tick)
511 Объявляет — constexpr float TickDelay = 0.5f;
512 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, TickDelay)
```

<a id="sym-99440"></a>

## UE::Audio::Insights::FTraceModule::RequestChannelUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 515 · function

```
void UE::Audio::Insights::FTraceModule::RequestChannelUpdate()
```

AST · строки 515–526

```
518 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
519 Объявляет — TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
520 Если (!TraceController.IsValid())
522   Завершает вызов без значения
525 Вызывает TraceController->SendChannelUpdateRequest()
```

<a id="sym-99441"></a>

## UE::Audio::Insights::FTraceModule::ResetTicker

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 528 · function

```
void UE::Audio::Insights::FTraceModule::ResetTicker()
```

AST · строки 528–534

```
530 Если (OnTickHandle.IsValid())
532   Вызывает FTSTicker::RemoveTicker(OnTickHandle)
```

<a id="sym-99442"></a>

## UE::Audio::Insights::FTraceModule::TraceControllerIsAvailable

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 536 · function

```
bool UE::Audio::Insights::FTraceModule::TraceControllerIsAvailable() const
```

AST · строки 536–551

```
538 Если (!InstanceID.IsValid())
540   Возвращает false
543 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
544 Объявляет — TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
545 Если (!TraceController.IsValid())
547   Возвращает false
550 Возвращает TraceController->HasAvailableInstance(InstanceID)
```

<a id="sym-99443"></a>

## UE::Audio::Insights::FTraceModule::OnSessionsUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 553 · function

```
void UE::Audio::Insights::FTraceModule::OnSessionsUpdated()
```

AST · строки 553–580

```
555 Если (!InstanceID.IsValid())
557   Объявляет — const IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
559   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = UnrealInsightsModule.GetAnalysisSession();
560   Если (AnalysisSession.IsValid())
562     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession.Get());
564     Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*AnalysisSession.Get());
565     Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
567       Записывает в InstanceID значение DiagnosticsProvider->GetSessionInfo().InstanceId
572 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
574 Объявляет — const TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
575 Если (TraceController.IsValid() && !TraceController->HasAvailableInstance(InstanceID))
577   Вызывает TraceController->SendDiscoveryRequest()
578   Вызывает TraceController->SendStatusUpdateRequest()
```

<a id="sym-99444"></a>

## UE::Audio::Insights::FTraceModule::ExecuteConsoleCommand

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 583 · function

```
void UE::Audio::Insights::FTraceModule::ExecuteConsoleCommand(const FString & InCommandStr) const
```

AST · строки 583–607

```
585 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
586 Объявляет — TSharedPtr<ISessionManager> SessionManager = SessionServicesModule.GetSessionManager();
588 Если (SessionManager.IsValid())
590   Объявляет — TArray<TSharedPtr<ISessionInfo>> Sessions;
591   Вызывает SessionManager->GetSessions(Sessions)
593   Перебор — for (const TSharedPtr<ISessionInfo>& Session : Sessions)
595     Если (Session.IsValid())
597       Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> SessionInstances;
598       Вызывает Session->GetInstances(SessionInstances)
600       Перебор — for (const TSharedPtr<ISessionInstanceInfo>& SessionInstance : SessionInstances)
602         Вызывает SessionInstance->ExecuteCommand(InCommandStr)
```

<a id="sym-99445"></a>

## UE::Audio::Insights::FTraceModule::SaveCacheSnapshot

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 609 · function

```
void UE::Audio::Insights::FTraceModule::SaveCacheSnapshot()
```

AST · строки 609–634

```
611 Объявляет — using namespace FTraceModulePrivate;
613 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
615 Если (CacheManager.GetNumUsedChunks() == 0)
617   Вызывает UE_LOGF(LogAudioInsights, Warning, "Cache is empty, nothing to export.")
618   Завершает вызов без значения
621 Объявляет — const FString FileName = FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S_AudioInsightsCache.utrace"));
622 Объявляет — const FString FilePath = GetTraceStoreFilePath(FileName);
624 Если (FilePath.IsEmpty())
626   Вызывает UE_LOGF(LogAudioInsights, Warning, "Failed to determine trace store path for cache snapshot.")
627   Завершает вызов без значения
630 Если (!FAudioInsightsCacheTraceWriter::WriteCacheToFile(CacheManager, FilePath))
632   Вызывает UE_LOGF(LogAudioInsights, Warning, "Failed to write cache snapshot to %ls", *FilePath)
```

<a id="sym-99446"></a>

## UE::Audio::Insights::FTraceModule::GetTraceMode

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 636 · function

```
ETraceMode UE::Audio::Insights::FTraceModule::GetTraceMode() const
```

AST · строки 636–639

```
638 Возвращает CurrentTraceMode
```

<a id="sym-99447"></a>

## UE::Audio::Insights::FTraceModule::GetLoggers

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 641 · function

```
void UE::Audio::Insights::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 641–644

```
643 Вызывает OutLoggers.Add(TEXT("Audio"))
```

<a id="sym-99448"></a>

## UE::Audio::Insights::FTraceModule::GenerateReports

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceModule.cpp, строка 646 · function

```
void UE::Audio::Insights::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 646–649

```
647 Пустое тело функции.
```

<a id="sym-99449"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 11 · function

```
UE::Audio::Insights::FTraceProviderBase::FTraceProviderBase(FName InName)
```

AST · строки 11–18

```
12 Инициализирует — : Name(InName)
14 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
15 Объявляет — FAudioInsightsTimingViewExtender& AudioInsightsTimingViewExtender = AudioInsightsModule.GetTimingViewExtender();
16 Вызывает AudioInsightsTimingViewExtender.OnTimingViewTimeMarkerChanged.AddRaw(this, &FTraceProviderBase::OnTimingViewTimeMarkerChanged)
17 Вызывает AudioInsightsTimingViewExtender.OnTimeControlMethodReset.AddRaw(this, &FTraceProviderBase::OnTimeControlMethodReset)
```

<a id="sym-99450"></a>

## UE::Audio::Insights::FTraceProviderBase::~FTraceProviderBase

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 20 · function

```
UE::Audio::Insights::FTraceProviderBase::~FTraceProviderBase()
```

AST · строки 20–29

```
22 Если (FModuleManager::Get().IsModuleLoaded("AudioInsights"))
24   Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
25   Объявляет — FAudioInsightsTimingViewExtender& AudioInsightsTimingViewExtender = AudioInsightsModule.GetTimingViewExtender();
26   Вызывает AudioInsightsTimingViewExtender.OnTimingViewTimeMarkerChanged.RemoveAll(this)
27   Вызывает AudioInsightsTimingViewExtender.OnTimeControlMethodReset.RemoveAll(this)
```

<a id="sym-99451"></a>

## UE::Audio::Insights::FTraceProviderBase::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 31 · function

```
FName UE::Audio::Insights::FTraceProviderBase::GetName() const
```

AST · строки 31–34

```
33 Возвращает Name
```

<a id="sym-99452"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::FTraceAnalyzerBase

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 36 · function

```
UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::FTraceAnalyzerBase(TSharedRef<FTraceProviderBase> InProvider)
```

Границы Ctags · строки 36–40

```
39 Пустое тело функции.
```

<a id="sym-99453"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 42 · function

```
void UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

Границы Ctags · строки 42–49

```
44 Вызывает Provider->Reset()
46 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
47 Вызывает Builder.RouteEvent(RouteID_ChannelAnnounce, "Trace", "ChannelAnnounce")
48 Вызывает Builder.RouteEvent(RouteID_ChannelToggle, "Trace", "ChannelToggle")
```

<a id="sym-99454"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEvent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 51 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Границы Ctags · строки 51–71

```
53 Если (ShouldIgnoreNewEvents())
55   Возвращает true
58 Выбор ветви — switch (RouteId)
60   Ветка RouteID_ChannelAnnounce
62     Возвращает HandleChannelAnnounceEvent(RouteId, Style, Context)
64   Ветка RouteID_ChannelToggle
65     Возвращает HandleChannelToggleEvent(RouteId, Style, Context)
66   Ветка default
68     Возвращает OnHandleEvent(RouteId, Style, Context)
```

<a id="sym-99455"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelAnnounceEvent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 73 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelAnnounceEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Границы Ctags · строки 73–95

```
75 Если (AudioChannelID.IsSet() && AudioMixerChannelID.IsSet())
77   Возвращает OnEventSuccess(RouteId, Style, Context)
80 Объявляет — const Trace::IAnalyzer::FEventData& EventData = Context.EventData;
82 Объявляет — FString ChannelName;
83 Вызывает EventData.GetString("Name", ChannelName)
85 Если (!AudioChannelID.IsSet() && ChannelName.Compare("Audio") == 0)
87   Записывает в AudioChannelID значение EventData.GetValue<uint32>("Id")
89 Иначе
89   Если (!AudioMixerChannelID.IsSet() && ChannelName.Compare("AudioMixer") == 0)
91     Записывает в AudioMixerChannelID значение EventData.GetValue<uint32>("Id")
94 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99456"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 97 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Границы Ctags · строки 97–134

```
99 Если (!AudioChannelID.IsSet() || !AudioMixerChannelID.IsSet())
101   Возвращает OnEventSuccess(RouteId, Style, Context)
104 Объявляет — const bool bPrevAudioChannelIsEnabled = bAudioChannelIsEnabled;
105 Объявляет — const bool bPrevAudioMixerChannelIsEnabled = bAudioMixerChannelIsEnabled;
107 Объявляет — const Trace::IAnalyzer::FEventData& EventData = Context.EventData;
108 Объявляет — const uint32 ToggledChannelID = EventData.GetValue<uint32>("Id");
109 Если (ToggledChannelID == AudioChannelID.GetValue())
111   Записывает в bAudioChannelIsEnabled значение EventData.GetValue<bool>("IsEnabled")
113 Иначе
113   Если (ToggledChannelID == AudioMixerChannelID.GetValue())
115     Записывает в bAudioMixerChannelIsEnabled значение EventData.GetValue<bool>("IsEnabled")
118 Объявляет — const bool bChannelStateHasBeenChanged = bAudioChannelIsEnabled != bPrevAudioChannelIsEnabled || bAudioMixerChannelIsEnabled != bPrevAudioMixerChannelIsEnabled;
119 Объявляет — const bool bProviderRequiresRefresh = bAudioChannelIsEnabled && bAudioMixerChannelIsEnabled && bChannelStateHasBeenChanged;
121 Если (bProviderRequiresRefresh)
123   Если (IsInGameThread())
125     Вызывает Provider->OnTraceChannelsEnabled()
127   Иначе
129     Вызывает ExecuteOnGameThread(TEXT("FTraceProviderBase::FTraceAnalyzerBase::::OnTraceChannelsEnabled"), [this] { Provider->OnTraceChannelsEnabled(); })
133 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99457"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent::__anon1439b6950102

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 129 · function

```
UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::HandleChannelToggleEvent::__anon1439b6950102
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Вызывает Provider->OnTraceChannelsEnabled()
```

<a id="sym-99458"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventSuccess

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 136 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventSuccess(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Границы Ctags · строки 136–140

```
138 Операция — ++(Provider->LastMessageId)
139 Возвращает true
```

<a id="sym-99459"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventFailure

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 142 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnEventFailure(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Границы Ctags · строки 142–150

```
144 Операция — ++(Provider->LastMessageId)
146 Объявляет — const FString ProviderName = Provider->GetName().ToString();
147 Объявляет — constexpr bool bEventSucceeded = false;
148 Вызывает ensureAlwaysMsgf(bEventSucceeded, TEXT("'%s' TraceProvider's Analyzer message with RouteId '%u' event not handled"), *ProviderName, RouteId)
149 Возвращает bEventSucceeded
```

<a id="sym-99460"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldIgnoreNewEvents

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 152 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldIgnoreNewEvents() const
```

Границы Ctags · строки 152–155

```
154 Возвращает Provider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::None
```

<a id="sym-99461"></a>

## UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldProcessNewEvents

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 157 · function

```
bool UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::ShouldProcessNewEvents() const
```

Границы Ctags · строки 157–160

```
159 Возвращает Provider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest
```

<a id="sym-99462"></a>

## UE::Audio::Insights::FTraceProviderBase::IsMessageProcessingPaused

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 162 · function

```
bool UE::Audio::Insights::FTraceProviderBase::IsMessageProcessingPaused() const
```

AST · строки 162–165

```
164 Возвращает GetMessageCacheAndProcessingStatus() != ECacheAndProcess::Latest
```

<a id="sym-99463"></a>

## UE::Audio::Insights::FTraceProviderBase::GetMessageCacheAndProcessingStatus

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 167 · function

```
ECacheAndProcess UE::Audio::Insights::FTraceProviderBase::GetMessageCacheAndProcessingStatus() const
```

AST · строки 167–175

```
169 Если (const FAudioInsightsModule* AudioInsightsModulePtr = FAudioInsightsModule::GetModulePtr())
171   Возвращает AudioInsightsModulePtr->GetTimingViewExtender().GetMessageCacheAndProcessingStatus()
174 Возвращает ECacheAndProcess::None
```

<a id="sym-99464"></a>

## UE::Audio::Insights::FTraceProviderBase::ResetMessageProcessType

Plugins/AudioInsights/Source/AudioInsights/Private/AudioInsightsTraceProviderBase.cpp, строка 177 · function

```
void UE::Audio::Insights::FTraceProviderBase::ResetMessageProcessType()
```

AST · строки 177–183

```
179 Если (FAudioInsightsModule* AudioInsightsModulePtr = FAudioInsightsModule::GetModulePtr())
181   Вызывает AudioInsightsModulePtr->GetTimingViewExtender().ResumeTimeMarker()
```

<a id="sym-99465"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::AddMessageToChunk

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 6 · function

```
void UE::Audio::Insights::FAudioCachedMessageChunk::AddMessageToChunk(const TSharedPtr<IAudioCachedMessage> Message)
```

AST · строки 6–32

```
8 Если (!Message.IsValid())
10   Завершает вызов без значения
13 Объявляет — const double MessageTimestamp = Message->Timestamp;
15 Объявляет — TSharedPtr<TraceServices::TPagedArray<TSharedPtr<IAudioCachedMessage>>>& CachedMessages = Messages.FindOrAdd(Message->GetMessageName(), MakeShared<TraceServices::TPagedArray<TSharedPtr<IAudioCachedMessage>>>(Allocator, 4096));
16 Если (CachedMessages->Num() == 0 || CachedMessages->Last()->Timestamp <= MessageTimestamp)
18   Если (RangeStartTimestamp == INVALID_TIMESTAMP)
20     Записывает в RangeStartTimestamp значение MessageTimestamp
23   Если (RangeEndTimestamp < MessageTimestamp)
25     Записывает в RangeEndTimestamp значение MessageTimestamp
28   Обновляет CurrentChunkSize операцией += с Message->GetSizeOf()
30   Вызывает CachedMessages->EmplaceBack(Message)
```

<a id="sym-99466"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::ClearChunk

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 34 · function

```
void UE::Audio::Insights::FAudioCachedMessageChunk::ClearChunk()
```

AST · строки 34–41

```
36 Вызывает Messages.Reset()
37 Записывает в CurrentChunkSize значение 0u
39 Записывает в RangeStartTimestamp значение INVALID_TIMESTAMP
40 Записывает в RangeEndTimestamp значение INVALID_TIMESTAMP
```

<a id="sym-99467"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetCurrentChunkSize

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 43 · function

```
uint32 UE::Audio::Insights::FAudioCachedMessageChunk::GetCurrentChunkSize() const
```

AST · строки 43–46

```
45 Возвращает CurrentChunkSize
```

<a id="sym-99468"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::IsChunkFull

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 48 · function

```
bool UE::Audio::Insights::FAudioCachedMessageChunk::IsChunkFull() const
```

Результат определяет оператор >= для левого операнда CurrentChunkSize и правого операнда MaxChunkSize.

AST · строки 48–51

```
50 Возвращает CurrentChunkSize >= MaxChunkSize
```

<a id="sym-99469"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::HasAnyData

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 53 · function

```
bool UE::Audio::Insights::FAudioCachedMessageChunk::HasAnyData() const
```

Результат определяет оператор > для левого операнда CurrentChunkSize и правого операнда 0u.

AST · строки 53–56

```
55 Возвращает CurrentChunkSize > 0u
```

<a id="sym-99470"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetAllChunkMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 58 · function

```
const TMap<FName,TSharedPtr<FAudioCachedMessageChunk::TCachePagedArray>> & UE::Audio::Insights::FAudioCachedMessageChunk::GetAllChunkMessages() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Messages
```

<a id="sym-99471"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::TimestampIsInChunkRange

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 63 · function

```
bool UE::Audio::Insights::FAudioCachedMessageChunk::TimestampIsInChunkRange(const double Timestamp) const
```

Возвращает результат FMath::IsWithin с аргументами Timestamp, RangeStartTimestamp, RangeEndTimestamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FMath::IsWithin(Timestamp, RangeStartTimestamp, RangeEndTimestamp)
```

<a id="sym-99472"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeStart

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 68 · function

```
double UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeStart() const
```

AST · строки 68–71

```
70 Возвращает RangeStartTimestamp
```

<a id="sym-99473"></a>

## UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeEnd

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioCachedMessageChunk.cpp, строка 73 · function

```
double UE::Audio::Insights::FAudioCachedMessageChunk::GetChunkTimeRangeEnd() const
```

AST · строки 73–76

```
75 Возвращает RangeEndTimestamp
```

<a id="sym-99474"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 20 · function

```
UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager()
```

AST · строки 20–34

```
21 Инициализирует — : Allocator(8 << 20)
23 Вызывает OnCacheSizeSettingsChanged()
25 Вызывает check(NumChunks > 0u)
27 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("FAudioInsightsCacheManager::ProcessPendingMessages"), 0.0f, [this](float DeltaTime) { ProcessPendingMessages(DeltaTime); return true; })
33 Записывает в CacheSettingsChangedHandle значение FCacheSettings::OnCacheSizeSettingsChanged.AddRaw(this, &FAudioInsightsCacheManager::OnCacheSizeSettingsChanged)
```

<a id="sym-99475"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager::__anon54aa09b20102

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 28 · function

```
UE::Audio::Insights::FAudioInsightsCacheManager::FAudioInsightsCacheManager::__anon54aa09b20102(float DeltaTime)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [this]
29 Вызывает ProcessPendingMessages(DeltaTime)
30 Возвращает true
```

<a id="sym-99476"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::~FAudioInsightsCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 36 · function

```
UE::Audio::Insights::FAudioInsightsCacheManager::~FAudioInsightsCacheManager()
```

AST · строки 36–45

```
38 Вызывает FTSTicker::RemoveTicker(TickerHandle)
40 Если (CacheSettingsChangedHandle.IsValid())
42   Вызывает FCacheSettings::OnCacheSizeSettingsChanged.Remove(CacheSettingsChangedHandle)
43   Вызывает CacheSettingsChangedHandle.Reset()
```

<a id="sym-99477"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::AddMessageToCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 47 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::AddMessageToCache(TSharedPtr<IAudioCachedMessage> Message)
```

AST · строки 47–53

```
49 Если (Message.IsValid())
51   Вызывает NewMessageQueue.Enqueue(MoveTemp(Message))
```

<a id="sym-99478"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::ClearCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 55 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::ClearCache()
```

AST · строки 55–61

```
57 Вызывает NewMessageQueue.DequeueAll()
58 Вызывает MessageTypeRegistry.Empty()
60 Вызывает CreateCache()
```

<a id="sym-99479"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::OnCacheSizeSettingsChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 64 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::OnCacheSizeSettingsChanged()
```

AST · строки 64–87

```
66 Если (const UAudioInsightsSettings* const Settings = GetDefault<UAudioInsightsSettings>())
69   Объявляет — const uint32 ClampedCacheSizeMB = FMath::Clamp(Settings->CacheSettings.CacheSizeMB, FCacheSettings::MinCacheSizeMB, FCacheSettings::MaxCacheSizeMB);
70   Если (NumChunks != ClampedCacheSizeMB)
72     Записывает в NumChunks значение ClampedCacheSizeMB
76   Если (Cache.Capacity() != NumChunks)
78     Вызывает ClearCache()
81     Если (IAudioInsightsModule::IsModuleLoaded())
83       Вызывает IAudioInsightsModule::GetChecked().GetTimingViewExtender().ResumeTimeMarker()
```

<a id="sym-99480"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheDuration

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 89 · function

```
float UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheDuration() const
```

AST · строки 89–92

```
91 Возвращает FMath::Max(static_cast<float>(GetCacheEndTimeStamp() - GetCacheStartTimeStamp()), 0.0f)
```

<a id="sym-99481"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheStartTimeStamp

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 94 · function

```
double UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheStartTimeStamp() const
```

AST · строки 94–99

```
96 Вызывает check(StartIndex < Cache.Capacity())
98 Возвращает Cache[StartIndex].GetChunkTimeRangeStart()
```

<a id="sym-99482"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheEndTimeStamp

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 101 · function

```
double UE::Audio::Insights::FAudioInsightsCacheManager::GetCacheEndTimeStamp() const
```

AST · строки 101–106

```
103 Вызывает check(WriteIndex < Cache.Capacity())
105 Возвращает Cache[WriteIndex].GetChunkTimeRangeEnd()
```

<a id="sym-99483"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetUsedCacheSize

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 108 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetUsedCacheSize() const
```

AST · строки 108–117

```
110 Объявляет — uint32 UsedSpace = 0u;
111 Цикл — for (uint32 Index = 0u; Index < Cache.Capacity(); ++Index)
113   Обновляет UsedSpace операцией += с Cache[Index].GetCurrentChunkSize()
116 Возвращает UsedSpace
```

<a id="sym-99484"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetMaxCacheSize

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 119 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetMaxCacheSize() const
```

AST · строки 119–122

```
121 Возвращает CacheManagerPrivate::MaxChunkSize * GetNumChunks()
```

<a id="sym-99485"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetNumChunks

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 124 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetNumChunks() const
```

Возвращает результат Cache.Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Cache.Capacity()
```

<a id="sym-99486"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetNumUsedChunks

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 129 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCacheManager::GetNumUsedChunks() const
```

AST · строки 129–141

```
131 Объявляет — uint32 NumUsedChunks = 0u;
132 Цикл — for (uint32 Index = 0u; Index < Cache.Capacity(); ++Index)
134   Если (Cache[Index].HasAnyData())
136     Операция — ++NumUsedChunks
140 Возвращает NumUsedChunks
```

<a id="sym-99487"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::TryGetNumChunksFromStartForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 143 · function

```
TOptional<uint32> UE::Audio::Insights::FAudioInsightsCacheManager::TryGetNumChunksFromStartForTimestamp(const double Timestamp) const
```

AST · строки 143–163

```
145 Объявляет — uint32 ReadIndex = StartIndex;
146 Цикл — for (uint32 Index = 0u; Index < Cache.Capacity(); ++Index)
148   Если (Cache[ReadIndex].TimestampIsInChunkRange(Timestamp))
150     Возвращает Index
152   Иначе
154     Записывает в ReadIndex значение Cache.GetNextIndex(ReadIndex)
155     Если (ReadIndex >= Cache.Capacity())
157       Выходит из ближайшего цикла или switch — break;
162 Возвращает TOptional<uint32>()
```

<a id="sym-99488"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::GetChunk

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 165 · function

```
const FAudioCachedMessageChunk * const UE::Audio::Insights::FAudioInsightsCacheManager::GetChunk(const uint32 NumChunksFromStart) const
```

AST · строки 165–190

```
167 Вызывает ensure(NumChunksFromStart < Cache.Capacity())
168 Если (NumChunksFromStart >= Cache.Capacity())
170   Возвращает nullptr
173 Объявляет — uint32 ReadIndex = StartIndex;
174 Цикл — for (uint32 Index = 0u; Index < NumChunksFromStart; ++Index)
176   Записывает в ReadIndex значение Cache.GetNextIndex(ReadIndex)
179 Если (ReadIndex >= Cache.Capacity())
181   Возвращает nullptr
184 Если (!Cache[ReadIndex].HasAnyData())
186   Возвращает nullptr
189 Возвращает &Cache[ReadIndex]
```

<a id="sym-99489"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::IsTimestampMarkedForDeletion

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 192 · function

```
bool UE::Audio::Insights::FAudioInsightsCacheManager::IsTimestampMarkedForDeletion(const double Timestamp) const
```

AST · строки 192–201

```
194 Если (GetNumUsedChunks() != GetNumChunks())
196   Возвращает false
199 Объявляет — const TOptional<uint32> NumChunksFromStart = TryGetNumChunksFromStartForTimestamp(Timestamp);
200 Возвращает NumChunksFromStart.IsSet() && (NumChunksFromStart.GetValue() == 0u)
```

<a id="sym-99490"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::CreateCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 203 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::CreateCache()
```

AST · строки 203–209

```
205 Вызывает Cache.ResetCache(Allocator, NumChunks)
207 Записывает в WriteIndex значение 0u
208 Записывает в StartIndex значение 0u
```

<a id="sym-99491"></a>

## UE::Audio::Insights::FAudioInsightsCacheManager::ProcessPendingMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 211 · function

```
void UE::Audio::Insights::FAudioInsightsCacheManager::ProcessPendingMessages(float DeltaTime)
```

AST · строки 211–256

```
213 Вызывает check(WriteIndex < Cache.Capacity())
215 Объявляет — FAudioCachedMessageChunk* Chunk = &Cache[WriteIndex];
217 Объявляет — const TArray<TSharedPtr<IAudioCachedMessage>> NewMessages = NewMessageQueue.DequeueAll();
218 Перебор — for (const TSharedPtr<IAudioCachedMessage>& Message : NewMessages)
220   Объявляет — const FName MessageName = Message->GetMessageName();
221   Если (!MessageTypeRegistry.Contains(MessageName))
223     Вызывает MessageTypeRegistry.Emplace(MessageName, Message)
226   Если (Chunk->IsChunkFull())
228     Объявляет — const uint32 NextWriteIndex = Cache.GetNextIndex(WriteIndex);
231     Если (NextWriteIndex >= Cache.Capacity())
233       Вызывает Cache.ReserveNewChunks(Allocator, NumChunks)
236     Записывает в WriteIndex значение NextWriteIndex
238     Записывает в Chunk значение &Cache[WriteIndex]
241     Если (Chunk->HasAnyData())
243       Записывает в StartIndex значение Cache.GetNextIndex(WriteIndex)
244       Вызывает Chunk->ClearChunk()
247     Вызывает Chunk->AddMessageToChunk(Message)
249     Вызывает OnChunkOverwritten.Broadcast(GetCacheStartTimeStamp())
251   Иначе
253     Вызывает Chunk->AddMessageToChunk(Message)
```

<a id="sym-99492"></a>

## UE::Audio::Insights::FAudioInsightsCache::FAudioInsightsCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 258 · function

```
UE::Audio::Insights::FAudioInsightsCache::FAudioInsightsCache()
```

AST · строки 258–278

```
260 Ветка препроцессора — #if WITH_EDITOR
261   Записывает в bLimitCacheSize значение true
262   Ветка препроцессора — #else
263     Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
264     Если (UnrealInsightsModule.GetAnalysisSession().IsValid())
266       Вызывает InitCacheIsLimited()
268     Иначе
271       Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
272       Если (InsightsManager.IsValid())
274         Вызывает InsightsManager->GetSessionChangedEvent().AddRaw(this, &FAudioInsightsCache::OnSessionChangedEvent)
```

<a id="sym-99493"></a>

## UE::Audio::Insights::FAudioInsightsCache::~FAudioInsightsCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 280 · function

```
UE::Audio::Insights::FAudioInsightsCache::~FAudioInsightsCache()
```

AST · строки 280–292

```
282 Ветка препроцессора — #if !WITH_EDITOR
283   Если (IUnrealInsightsModule* UnrealInsightsModule = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
285     Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule->GetInsightsManager();
286     Если (InsightsManager.IsValid())
288       Вызывает InsightsManager->GetSessionChangedEvent().RemoveAll(this)
```

<a id="sym-99494"></a>

## UE::Audio::Insights::FAudioInsightsCache::ResetCache

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 294 · function

```
void UE::Audio::Insights::FAudioInsightsCache::ResetCache(TraceServices::FSlabAllocator & Allocator,const uint32 InNumChunks)
```

AST · строки 294–299

```
296 Вызывает Cache.Empty()
298 Вызывает ReserveNewChunks(Allocator, InNumChunks)
```

<a id="sym-99495"></a>

## UE::Audio::Insights::FAudioInsightsCache::ReserveNewChunks

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 301 · function

```
void UE::Audio::Insights::FAudioInsightsCache::ReserveNewChunks(TraceServices::FSlabAllocator & Allocator,const uint32 NumToReserve)
```

AST · строки 301–309

```
303 Вызывает Cache.Reserve(Cache.Num() + NumToReserve)
305 Цикл — for (uint32 Index = 0u; Index < NumToReserve; ++Index)
307   Вызывает Cache.Add(MakeUnique<FAudioCachedMessageChunk>(Allocator, CacheManagerPrivate::MaxChunkSize))
```

<a id="sym-99496"></a>

## UE::Audio::Insights::FAudioInsightsCache::Capacity

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 311 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCache::Capacity() const
```

AST · строки 311–314

```
313 Возвращает static_cast<uint32>(Cache.Num())
```

<a id="sym-99497"></a>

## UE::Audio::Insights::FAudioInsightsCache::GetNextIndex

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 316 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCache::GetNextIndex(uint32 ReadIndex) const
```

AST · строки 316–325

```
318 Операция — ReadIndex++
319 Если (bLimitCacheSize && ReadIndex >= Capacity())
321   Записывает в ReadIndex значение 0u
324 Возвращает ReadIndex
```

<a id="sym-99498"></a>

## UE::Audio::Insights::FAudioInsightsCache::GetPreviousIndex

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 327 · function

```
uint32 UE::Audio::Insights::FAudioInsightsCache::GetPreviousIndex(uint32 ReadIndex) const
```

AST · строки 327–343

```
329 Если (ReadIndex > 0u)
331   Операция — ReadIndex--
333 Иначе
333   Если (bLimitCacheSize)
335     Записывает в ReadIndex значение Capacity() - 1u
337   Иначе
339     Записывает в ReadIndex значение INDEX_NONE
342 Возвращает ReadIndex
```

<a id="sym-99499"></a>

## UE::Audio::Insights::FAudioInsightsCache::InitCacheIsLimited

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 346 · function

```
void UE::Audio::Insights::FAudioInsightsCache::InitCacheIsLimited()
```

AST · строки 346–369

```
350 Если (IAudioInsightsModule::IsLiveSession())
352   Записывает в bLimitCacheSize значение true
353   Завершает вызов без значения
357 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
358 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UnrealInsightsModule.GetAnalysisSession();
360 Если (Session.IsValid())
362   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
364   Если (Session->GetTraceId() == 0)
366     Записывает в bLimitCacheSize значение true
```

<a id="sym-99500"></a>

## UE::Audio::Insights::FAudioInsightsCache::OnSessionChangedEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Cache/AudioInsightsCacheManager.cpp, строка 371 · function

```
void UE::Audio::Insights::FAudioInsightsCache::OnSessionChangedEvent()
```

AST · строки 371–381

```
373 Вызывает InitCacheIsLimited()
375 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
376 Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
377 Если (InsightsManager.IsValid())
379   Вызывает InsightsManager->GetSessionChangedEvent().RemoveAll(this)
```

<a id="sym-99501"></a>

## IAudioInsightsModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 7 · function

```
IAudioInsightsTraceModule & IAudioInsightsModule::GetTraceModule()
```

Границы Ctags · строки 7–11

```
9 Объявляет — IAudioInsightsModule& AudioInsightsModule = static_cast<IAudioInsightsModule&>(UE::Audio::Insights::FAudioInsightsModule::GetChecked());
10 Возвращает AudioInsightsModule.GetTraceModule()
```

<a id="sym-99502"></a>

## IAudioInsightsModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 13 · function

```
UE::Audio::Insights::FAudioInsightsCacheManager & IAudioInsightsModule::GetCacheManager()
```

Границы Ctags · строки 13–17

```
15 Объявляет — IAudioInsightsModule& AudioInsightsModule = static_cast<IAudioInsightsModule&>(UE::Audio::Insights::FAudioInsightsModule::GetChecked());
16 Возвращает AudioInsightsModule.GetCacheManager()
```

<a id="sym-99503"></a>

## IAudioInsightsModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 19 · function

```
UE::Audio::Insights::FAudioInsightsTimingViewExtender & IAudioInsightsModule::GetTimingViewExtender()
```

Границы Ctags · строки 19–23

```
21 Объявляет — IAudioInsightsModule& AudioInsightsModule = static_cast<IAudioInsightsModule&>(UE::Audio::Insights::FAudioInsightsModule::GetChecked());
22 Возвращает AudioInsightsModule.GetTimingViewExtender()
```

<a id="sym-99504"></a>

## IAudioInsightsModule::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 26 · function

```
UE::Audio::Insights::FAudioInsightsDetailsSelectionManager & IAudioInsightsModule::GetDetailsSelectionManager()
```

Границы Ctags · строки 26–30

```
28 Объявляет — IAudioInsightsModule& AudioInsightsModule = static_cast<IAudioInsightsModule&>(UE::Audio::Insights::FAudioInsightsModule::GetChecked());
29 Возвращает AudioInsightsModule.GetDetailsSelectionManager()
```

<a id="sym-99505"></a>

## IAudioInsightsModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 33 · function

```
bool IAudioInsightsModule::IsModuleLoaded()
```

Возвращает результат UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UE::Audio::Insights::FAudioInsightsModule::IsModuleLoaded()
```

<a id="sym-99506"></a>

## IAudioInsightsModule::IsLiveSession

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 38 · function

```
bool IAudioInsightsModule::IsLiveSession()
```

AST · строки 38–52

```
40 Если (UE::Audio::Insights::FAudioInsightsModule* const ModulePtr = UE::Audio::Insights::FAudioInsightsModule::GetModulePtr())
42   Ветка препроцессора — #if WITH_EDITOR
43     Объявляет — const IAudioInsightsTraceModule& TraceModule = ModulePtr->GetTraceModule();
44     Возвращает TraceModule.IsTraceAnalysisActive()
45     Ветка препроцессора — #else
46       Объявляет — const TSharedPtr<UE::Audio::Insights::FAudioInsightsComponent> Component = ModulePtr->GetAudioInsightsComponent();
47       Возвращает Component.IsValid() && Component->GetIsLiveSession()
51 Возвращает false
```

<a id="sym-99507"></a>

## IAudioInsightsModule::GetChecked

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 54 · function

```
IAudioInsightsModule & IAudioInsightsModule::GetChecked()
```

Границы Ctags · строки 54–57

```
56 Возвращает static_cast<IAudioInsightsModule&>(UE::Audio::Insights::FAudioInsightsModule::GetChecked())
```

<a id="sym-99508"></a>

## IAudioInsightsModule::GetEditorChecked

Plugins/AudioInsights/Source/AudioInsights/Private/IAudioInsightsModule.cpp, строка 60 · function

```
IAudioInsightsModule & IAudioInsightsModule::GetEditorChecked()
```

Границы Ctags · строки 60–63

```
62 Возвращает static_cast<IAudioInsightsModule&>(FModuleManager::GetModuleChecked<IAudioInsightsModule>("AudioInsightsEditor"))
```

<a id="sym-99509"></a>

## UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 19 · function

```
UE::Audio::Insights::FAudioBusMessageBase::FAudioBusMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 19–26

```
21 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
23 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
24 Записывает в AudioBusId значение EventData.GetValue<uint32>("AudioBusId")
25 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
```

<a id="sym-99510"></a>

## UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 29 · function

```
UE::Audio::Insights::FAudioBusStartMessage::FAudioBusStartMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 29–38

```
30 Инициализирует — : FAudioBusMessageBase(InContext)
32 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
34 Вызывает EventData.GetString("Name", Name)
35 Записывает в NumChannels значение EventData.GetValue<int32>("NumChannels")
37 Записывает в AudioBusType значение FSoftObjectPath(Name).IsAsset() ? EAudioBusType::AssetBased : EAudioBusType::CodeGenerated
```

<a id="sym-99511"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 40 · function

```
uint32 UE::Audio::Insights::FAudioBusStartMessage::GetSizeOf() const
```

AST · строки 40–49

```
43 Объявляет — uint32 MemorySize = sizeof(FAudioBusStartMessage);
46 Обновляет MemorySize операцией += с Name.GetAllocatedSize()
48 Возвращает MemorySize
```

<a id="sym-99512"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 51 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler() const
```

AST · строки 51–77

```
53 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioBusStartMessage& Msg = static_cast<const FAudioBusStartMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .End(); } }
```

<a id="sym-99513"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler::__anon0aead40f0102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 55 · function

```
uint32 UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler::__anon0aead40f0102()
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — []
56 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .End()
```

<a id="sym-99514"></a>

## UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler::__anon0aead40f0202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 65 · function

```
UE::Audio::Insights::FAudioBusStartMessage::GetCacheWriteHandler::__anon0aead40f0202()
```

Лямбда AST · строки 65–75

```
64 Захват лямбды — []
66 Объявляет — const FAudioBusStartMessage& Msg = static_cast<const FAudioBusStartMessage&>(BaseMsg);
68 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .End()
```

<a id="sym-99515"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 80 · function

```
UE::Audio::Insights::FAudioBusHasActivityMessage::FAudioBusHasActivityMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 80–86

```
81 Инициализирует — : FAudioBusMessageBase(InContext)
83 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
85 Записывает в bHasActivity значение EventData.GetValue<bool>("HasActivity")
```

<a id="sym-99516"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 88 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler() const
```

AST · строки 88–112

```
90 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusHasActivity")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("HasActivity"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioBusHasActivityMessage& Msg = static_cast<const FAudioBusHasActivityMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("HasActivity", Msg.bHasActivity) .End(); } }
```

<a id="sym-99517"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler::__anon0aead40f0302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 92 · function

```
uint32 UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler::__anon0aead40f0302()
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — []
93 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusHasActivity")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("HasActivity"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99518"></a>

## UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler::__anon0aead40f0402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 101 · function

```
UE::Audio::Insights::FAudioBusHasActivityMessage::GetCacheWriteHandler::__anon0aead40f0402()
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — []
102 Объявляет — const FAudioBusHasActivityMessage& Msg = static_cast<const FAudioBusHasActivityMessage&>(BaseMsg);
104 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("HasActivity", Msg.bHasActivity) .End()
```

<a id="sym-99519"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 115 · function

```
UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::FAudioBusEnvelopeFollowerEnabledMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 115–121

```
116 Инициализирует — : FAudioBusMessageBase(InContext)
118 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
120 Записывает в bEnvelopeFollowerEnabled значение EventData.GetValue<bool>("EnvelopeFollowerEnabled")
```

<a id="sym-99520"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 123 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler() const
```

AST · строки 123–147

```
125 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusEnvelopeFollowerEnabled")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeFollowerEnabled"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioBusEnvelopeFollowerEnabledMessage& Msg = static_cast<const FAudioBusEnvelopeFollowerEnabledMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeFollowerEnabled", Msg.bEnvelopeFollowerEnabled) .End(); } }
```

<a id="sym-99521"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anon0aead40f0502

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 127 · function

```
uint32 UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anon0aead40f0502()
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — []
128 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusEnvelopeFollowerEnabled")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeFollowerEnabled"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99522"></a>

## UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anon0aead40f0602

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 136 · function

```
UE::Audio::Insights::FAudioBusEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anon0aead40f0602()
```

Лямбда AST · строки 136–145

```
135 Захват лямбды — []
137 Объявляет — const FAudioBusEnvelopeFollowerEnabledMessage& Msg = static_cast<const FAudioBusEnvelopeFollowerEnabledMessage&>(BaseMsg);
139 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeFollowerEnabled", Msg.bEnvelopeFollowerEnabled) .End()
```

<a id="sym-99523"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 150 · function

```
UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::FAudioBusEnvelopeValuesMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 150–161

```
151 Инициализирует — : FAudioBusMessageBase(InContext)
153 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
155 Объявляет — const TArrayView<const float> EnvelopeValuesView = EventData.GetArrayView<float>("EnvelopeValues");
157 Перебор — for (const auto& EnvelopeValue : EnvelopeValuesView)
159   Вызывает EnvelopeValues.Emplace(EnvelopeValue)
```

<a id="sym-99524"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 163 · function

```
uint32 UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetSizeOf() const
```

AST · строки 163–175

```
166 Объявляет — uint32 MemorySize = sizeof(FAudioBusEnvelopeValuesMessage);
169 Если (EnvelopeValues.Num() > 0)
171   Обновляет MemorySize операцией += с EnvelopeValues.Num() * sizeof(EnvelopeValues[0])
174 Возвращает MemorySize
```

<a id="sym-99525"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 177 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler() const
```

AST · строки 177–201

```
179 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusEnvelopeValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioBusEnvelopeValuesMessage& Msg = static_cast<const FAudioBusEnvelopeValuesMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeValues", TConstArrayView<float>(Msg.EnvelopeValues.GetData(), Msg.EnvelopeValues.Num())) .End(); } }
```

<a id="sym-99526"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler::__anon0aead40f0702

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 181 · function

```
uint32 UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler::__anon0aead40f0702()
```

Лямбда AST · строки 181–188

```
180 Захват лямбды — []
182 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusEnvelopeValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End()
```

<a id="sym-99527"></a>

## UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler::__anon0aead40f0802

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 190 · function

```
UE::Audio::Insights::FAudioBusEnvelopeValuesMessage::GetCacheWriteHandler::__anon0aead40f0802()
```

Лямбда AST · строки 190–199

```
189 Захват лямбды — []
191 Объявляет — const FAudioBusEnvelopeValuesMessage& Msg = static_cast<const FAudioBusEnvelopeValuesMessage&>(BaseMsg);
193 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeValues", TConstArrayView<float>(Msg.EnvelopeValues.GetData(), Msg.EnvelopeValues.Num())) .End()
```

<a id="sym-99528"></a>

## UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 204 · function

```
UE::Audio::Insights::FAudioBusStopMessage::FAudioBusStopMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 204–207

```
205 Инициализирует — : FAudioBusMessageBase(InContext)
206 Пустое тело функции.
```

<a id="sym-99529"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 209 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler() const
```

AST · строки 209–231

```
211 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioBusStopMessage& Msg = static_cast<const FAudioBusStopMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .End(); } }
```

<a id="sym-99530"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler::__anon0aead40f0902

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 213 · function

```
uint32 UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler::__anon0aead40f0902()
```

Лямбда AST · строки 213–219

```
212 Захват лямбды — []
214 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("AudioBusStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AudioBusId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End()
```

<a id="sym-99531"></a>

## UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler::__anon0aead40f0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 221 · function

```
UE::Audio::Insights::FAudioBusStopMessage::GetCacheWriteHandler::__anon0aead40f0a02()
```

Лямбда AST · строки 221–229

```
220 Захват лямбды — []
222 Объявляет — const FAudioBusStopMessage& Msg = static_cast<const FAudioBusStopMessage&>(BaseMsg);
224 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("AudioBusId", Msg.AudioBusId) .Field("Timestamp", TimestampCycles) .End()
```

<a id="sym-99532"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 234 · function

```
UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry()
```

AST · строки 234–237

```
235 Инициализирует — : AudioMeterInfo(MakeShared<FAudioMeterInfo>())
236 Пустое тело функции.
```

<a id="sym-99533"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 239 · function

```
UE::Audio::Insights::FAudioBusDashboardEntry::FAudioBusDashboardEntry(FAudioBusDashboardEntry & Other)
```

AST · строки 239–248

```
240 Инициализирует — : AudioBusId(Other.AudioBusId) , Timestamp(Other.Timestamp) , AudioMeterInfo(MakeShared<FAudioMeterInfo>(*Other.AudioMeterInfo)) , Name(Other.Name) , bHasActivity(Other.bHasActivity) , bEnvelopeFollowerEnabled(Other.bEnvelopeFollowerEnabled) , AudioBusType(Other.AudioBusType)
247 Пустое тело функции.
```

<a id="sym-99534"></a>

## UE::Audio::Insights::FAudioBusDashboardEntry::operator =

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioBusTraceMessages.cpp, строка 250 · function

```
FAudioBusDashboardEntry & UE::Audio::Insights::FAudioBusDashboardEntry::operator =(const FAudioBusDashboardEntry & Other)
```

Границы Ctags · строки 250–266

```
252 Если (this == &Other)
254   Возвращает *this
257 Записывает в AudioBusId значение Other.AudioBusId
258 Записывает в Timestamp значение Other.Timestamp
259 Записывает в AudioMeterInfo значение MakeShared<FAudioMeterInfo>(*Other.AudioMeterInfo)
260 Записывает в Name значение Other.Name
261 Записывает в bHasActivity значение Other.bHasActivity
262 Записывает в bEnvelopeFollowerEnabled значение Other.bEnvelopeFollowerEnabled
263 Записывает в AudioBusType значение Other.AudioBusType
265 Возвращает *this
```

<a id="sym-99535"></a>

## UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 9 · function

```
UE::Audio::Insights::FAudioEventLogMessage::FAudioEventLogMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 9–51

```
11 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
13 Объявляет — static uint32 MessageIDTracker = 0u;
14 Записывает в MessageID значение MessageIDTracker++
16 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
17 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
18 Записывает в PlayOrder значение EventData.GetValue<uint32>("PlayOrder")
20 Вызывает EventData.GetString("EventLogName", EventName)
21 Вызывает EventData.GetString("AssetPath", AssetPath)
22 Вызывает EventData.GetString("ActorLabel", ActorLabel)
23 Вызывает EventData.GetString("ActorIconName", ActorIconName)
24 Вызывает EventData.GetString("AudioComponentName", AudioComponentName)
25 Вызывает EventData.GetString("SoundClassName", CategoryName)
27 Если (CategoryName == SoundClassNames::SoundCue)
29   Записывает в CategoryType значение EAudioEventLogSoundCategory::SoundCue
31 Иначе
31   Если (CategoryName == SoundClassNames::SoundWave)
33     Записывает в CategoryType значение EAudioEventLogSoundCategory::SoundWave
35   Иначе
35     Если (CategoryName == SoundClassNames::MetaSoundSource)
37       Записывает в CategoryType значение EAudioEventLogSoundCategory::MetaSound
39     Иначе
39       Если (CategoryName == SoundClassNames::SoundWaveProcedural)
41         Записывает в CategoryType значение EAudioEventLogSoundCategory::ProceduralSource
43       Иначе
43         Если (CategoryName == SoundClassNames::SoundCueTemplate)
45           Записывает в CategoryType значение EAudioEventLogSoundCategory::SoundCueTemplate
47         Иначе
49           Записывает в CategoryType значение EAudioEventLogSoundCategory::None
```

<a id="sym-99536"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 53 · function

```
uint32 UE::Audio::Insights::FAudioEventLogMessage::GetSizeOf() const
```

AST · строки 53–67

```
56 Объявляет — uint32 MemorySize = sizeof(FAudioEventLogMessage);
59 Обновляет MemorySize операцией += с EventName.GetAllocatedSize()
60 Обновляет MemorySize операцией += с AssetPath.GetAllocatedSize()
61 Обновляет MemorySize операцией += с ActorLabel.GetAllocatedSize()
62 Обновляет MemorySize операцией += с ActorIconName.GetAllocatedSize()
63 Обновляет MemorySize операцией += с AudioComponentName.GetAllocatedSize()
64 Обновляет MemorySize операцией += с CategoryName.GetAllocatedSize()
66 Возвращает MemorySize
```

<a id="sym-99537"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetMessageName

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 69 · function

```
const FName UE::Audio::Insights::FAudioEventLogMessage::GetMessageName() const
```

AST · строки 69–73

```
71 Объявляет — static const FLazyName EventLogName = "EventLog";
72 Возвращает EventLogName
```

<a id="sym-99538"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 75 · function

```
FCacheWriteHandler UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler() const
```

AST · строки 75–109

```
77 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("EventLog")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FAudioEventLogMessage& Msg = static_cast<const FAudioEventLogMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("AssetPath", FStringView(Msg.AssetPath)) .Field("EventLogName", FStringView(Msg.EventName)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SoundClassName", FStringView(Msg.CategoryName)) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End(); } }
```

<a id="sym-99539"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler::__anon240d8da90102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 79 · function

```
uint32 UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler::__anon240d8da90102()
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — []
80 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("EventLog")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99540"></a>

## UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler::__anon240d8da90202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/AudioEventLogTraceMessages.cpp, строка 93 · function

```
UE::Audio::Insights::FAudioEventLogMessage::GetCacheWriteHandler::__anon240d8da90202()
```

Лямбда AST · строки 93–107

```
92 Захват лямбды — []
94 Объявляет — const FAudioEventLogMessage& Msg = static_cast<const FAudioEventLogMessage&>(BaseMsg);
96 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("AssetPath", FStringView(Msg.AssetPath)) .Field("EventLogName", FStringView(Msg.EventName)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SoundClassName", FStringView(Msg.CategoryName)) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End()
```

<a id="sym-99541"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::FBookmarkTraceMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/BookmarkTraceMessages.cpp, строка 15 · function

```
UE::Audio::Insights::FBookmarkTraceMessage::FBookmarkTraceMessage(double InTimestamp,const FString & InLabel)
```

AST · строки 15–19

```
16 Инициализирует — : Label(InLabel)
18 Записывает в Timestamp значение InTimestamp
```

<a id="sym-99542"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/BookmarkTraceMessages.cpp, строка 21 · function

```
uint32 UE::Audio::Insights::FBookmarkTraceMessage::GetSizeOf() const
```

AST · строки 21–28

```
23 Объявляет — uint32 MemorySize = sizeof(FBookmarkTraceMessage);
25 Обновляет MemorySize операцией += с Label.GetAllocatedSize()
27 Возвращает MemorySize
```

<a id="sym-99543"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/BookmarkTraceMessages.cpp, строка 30 · function

```
FCacheWriteHandler UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler() const
```

AST · строки 30–77

```
32 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { // Declare and write BookmarkSpec (once for all bookmark messages) const uint32 SpecEventId = Writer.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("BookmarkSpec"), UE::Trace::ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("BookmarkPoint"), UE::Trace::ETraceWriterFieldType::Pointer) .Field(ANSITEXTVIEW("Line"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("FormatString"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("FileName"), UE::Trace::ETraceWriterFieldType::AnsiString) .End(); constexpr uint64 SyntheticBookmarkPoint = 1; Writer.WriteEvent(SpecEventId) .Field(ANSITEXTVIEW("BookmarkPoint"), SyntheticBookmarkPoint) .Field(ANSITEXTVIEW("Line"), 0) .Field(ANSITEXTVIEW("FormatString"), TEXTVIEW("%s")) .Field(ANSITEXTVIEW("FileName"), ANSITEXTVIEW("AudioInsightsBookmark")) .End(); // Declare Bookmark event (written per cached bookmark message) return Writer.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("Bookmark")) .Field(ANSITEXTVIEW("Cycle"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("BookmarkPoint"), UE::Trace::ETraceWriterFieldType::Pointer) .Field(ANSITEXTVIEW("FormatArgs"), UE::Trace::ETraceWriterFieldType::Uint8 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("CallstackId"), UE::Trace::ETraceWriterFieldType::Uint32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FBookmarkTraceMessage& Msg = static_cast<const FBookmarkTraceMessage&>(BaseMsg); uint8 FormatArgsBuffer[4096]; const uint16 FormatArgsSize = FFormatArgsTrace::EncodeArguments(FormatArgsBuffer, *Msg.Label); constexpr uint64 SyntheticBookmarkPoint = 1; Writer.WriteEvent(EventId) .Field(ANSITEXTVIEW("Cycle"), TimestampCycles) .Field(ANSITEXTVIEW("BookmarkPoint"), SyntheticBookmarkPoint) .Field(ANSITEXTVIEW("FormatArgs"), TConstArrayView<uint8>(FormatArgsBuffer, FormatArgsSize)) .Field(ANSITEXTVIEW("CallstackId"), 0u) .End(); } }
```

<a id="sym-99544"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler::__anonf0952a490102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/BookmarkTraceMessages.cpp, строка 34 · function

```
uint32 UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler::__anonf0952a490102()
```

Лямбда AST · строки 34–59

```
33 Захват лямбды — []
36 Объявляет — const uint32 SpecEventId = Writer.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("BookmarkSpec"), UE::Trace::ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("BookmarkPoint"), UE::Trace::ETraceWriterFieldType::Pointer) .Field(ANSITEXTVIEW("Line"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("FormatString"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("FileName"), UE::Trace::ETraceWriterFieldType::AnsiString) .End();
43 Объявляет — constexpr uint64 SyntheticBookmarkPoint = 1;
45 Вызывает Writer.WriteEvent(SpecEventId) .Field(ANSITEXTVIEW("BookmarkPoint"), SyntheticBookmarkPoint) .Field(ANSITEXTVIEW("Line"), 0) .Field(ANSITEXTVIEW("FormatString"), TEXTVIEW("%s")) .Field(ANSITEXTVIEW("FileName"), ANSITEXTVIEW("AudioInsightsBookmark")) .End()
53 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("Bookmark")) .Field(ANSITEXTVIEW("Cycle"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("BookmarkPoint"), UE::Trace::ETraceWriterFieldType::Pointer) .Field(ANSITEXTVIEW("FormatArgs"), UE::Trace::ETraceWriterFieldType::Uint8 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("CallstackId"), UE::Trace::ETraceWriterFieldType::Uint32) .End()
```

<a id="sym-99545"></a>

## UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler::__anonf0952a490202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/BookmarkTraceMessages.cpp, строка 61 · function

```
UE::Audio::Insights::FBookmarkTraceMessage::GetCacheWriteHandler::__anonf0952a490202()
```

Лямбда AST · строки 61–75

```
60 Захват лямбды — []
62 Объявляет — const FBookmarkTraceMessage& Msg = static_cast<const FBookmarkTraceMessage&>(BaseMsg);
64 Объявляет — uint8 FormatArgsBuffer[4096];
65 Объявляет — const uint16 FormatArgsSize = FFormatArgsTrace::EncodeArguments(FormatArgsBuffer, *Msg.Label);
67 Объявляет — constexpr uint64 SyntheticBookmarkPoint = 1;
69 Вызывает Writer.WriteEvent(EventId) .Field(ANSITEXTVIEW("Cycle"), TimestampCycles) .Field(ANSITEXTVIEW("BookmarkPoint"), SyntheticBookmarkPoint) .Field(ANSITEXTVIEW("FormatArgs"), TConstArrayView<uint8>(FormatArgsBuffer, FormatArgsSize)) .Field(ANSITEXTVIEW("CallstackId"), 0u) .End()
```

<a id="sym-99546"></a>

## UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 18 · function

```
UE::Audio::Insights::FOutputMeterMessageBase::FOutputMeterMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 18–25

```
20 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
22 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
23 Записывает в SubmixId значение EventData.GetValue<uint32>("SubmixId")
24 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
```

<a id="sym-99547"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 28 · function

```
UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::FOutputMeterMainSubmixLoadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 28–31

```
29 Инициализирует — : FOutputMeterMessageBase(InContext)
30 Пустое тело функции.
```

<a id="sym-99548"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 33 · function

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FOutputMeterMainSubmixLoadedMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает sizeof(FOutputMeterMainSubmixLoadedMessage)
```

<a id="sym-99549"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 39 · function

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler() const
```

AST · строки 39–61

```
41 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixLoaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FOutputMeterMainSubmixLoadedMessage& Msg = static_cast<const FOutputMeterMainSubmixLoadedMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End(); } }
```

<a id="sym-99550"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler::__anon322c34210102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 43 · function

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler::__anon322c34210102()
```

Лямбда AST · строки 43–49

```
42 Захват лямбды — []
44 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixLoaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End()
```

<a id="sym-99551"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler::__anon322c34210202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 51 · function

```
UE::Audio::Insights::FOutputMeterMainSubmixLoadedMessage::GetCacheWriteHandler::__anon322c34210202()
```

Лямбда AST · строки 51–59

```
50 Захват лямбды — []
52 Объявляет — const FOutputMeterMainSubmixLoadedMessage& Msg = static_cast<const FOutputMeterMainSubmixLoadedMessage&>(BaseMsg);
54 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End()
```

<a id="sym-99552"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 64 · function

```
UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::FOutputMeterMainSubmixAlivePingMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 64–67

```
65 Инициализирует — : FOutputMeterMainSubmixLoadedMessage(InContext)
66 Пустое тело функции.
```

<a id="sym-99553"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 69 · function

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FOutputMeterMainSubmixAlivePingMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает sizeof(FOutputMeterMainSubmixAlivePingMessage)
```

<a id="sym-99554"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 75 · function

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler() const
```

AST · строки 75–97

```
77 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FOutputMeterMainSubmixAlivePingMessage& Msg = static_cast<const FOutputMeterMainSubmixAlivePingMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End(); } }
```

<a id="sym-99555"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler::__anon322c34210302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 79 · function

```
uint32 UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler::__anon322c34210302()
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — []
80 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End()
```

<a id="sym-99556"></a>

## UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler::__anon322c34210402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 87 · function

```
UE::Audio::Insights::FOutputMeterMainSubmixAlivePingMessage::GetCacheWriteHandler::__anon322c34210402()
```

Лямбда AST · строки 87–95

```
86 Захват лямбды — []
88 Объявляет — const FOutputMeterMainSubmixAlivePingMessage& Msg = static_cast<const FOutputMeterMainSubmixAlivePingMessage&>(BaseMsg);
90 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End()
```

<a id="sym-99557"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 100 · function

```
UE::Audio::Insights::FOutputMeterTruePeakMessage::FOutputMeterTruePeakMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 100–106

```
101 Инициализирует — : FOutputMeterMessageBase(InContext)
103 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
105 Записывает в TruePeakMaxValueDb значение EventData.GetValue<float>("TruePeakMaxValueDb")
```

<a id="sym-99558"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 108 · function

```
uint32 UE::Audio::Insights::FOutputMeterTruePeakMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FOutputMeterTruePeakMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–112

```
111 Возвращает sizeof(FOutputMeterTruePeakMessage)
```

<a id="sym-99559"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 114 · function

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler() const
```

AST · строки 114–138

```
116 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixTruePeakMaxValue")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("TruePeakMaxValueDb"),UE::Trace::ETraceWriterFieldType::Float32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FOutputMeterTruePeakMessage& Msg = static_cast<const FOutputMeterTruePeakMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("TruePeakMaxValueDb",Msg.TruePeakMaxValueDb) .End(); } }
```

<a id="sym-99560"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler::__anon322c34210502

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 118 · function

```
uint32 UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler::__anon322c34210502()
```

Лямбда AST · строки 118–125

```
117 Захват лямбды — []
119 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixTruePeakMaxValue")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("TruePeakMaxValueDb"),UE::Trace::ETraceWriterFieldType::Float32) .End()
```

<a id="sym-99561"></a>

## UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler::__anon322c34210602

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 127 · function

```
UE::Audio::Insights::FOutputMeterTruePeakMessage::GetCacheWriteHandler::__anon322c34210602()
```

Лямбда AST · строки 127–136

```
126 Захват лямбды — []
128 Объявляет — const FOutputMeterTruePeakMessage& Msg = static_cast<const FOutputMeterTruePeakMessage&>(BaseMsg);
130 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("TruePeakMaxValueDb",Msg.TruePeakMaxValueDb) .End()
```

<a id="sym-99562"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 141 · function

```
UE::Audio::Insights::FOutputMeterLKFSValuesMessage::FOutputMeterLKFSValuesMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 141–151

```
142 Инициализирует — : FOutputMeterMessageBase(InContext)
144 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
146 Записывает в LongTermLoudness значение EventData.GetValue<float>("LongTermLoudness")
147 Записывает в ShortTermLoudness значение EventData.GetValue<float>("ShortTermLoudness")
148 Записывает в MomentaryLoudness значение EventData.GetValue<float>("MomentaryLoudness")
149 Записывает в LoudnessRangeLowerBound значение EventData.GetValue<float>("LoudnessRangeLowerBound")
150 Записывает в LoudnessRangeUpperBound значение EventData.GetValue<float>("LoudnessRangeUpperBound")
```

<a id="sym-99563"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 153 · function

```
uint32 UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FOutputMeterLKFSValuesMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–157

```
156 Возвращает sizeof(FOutputMeterLKFSValuesMessage)
```

<a id="sym-99564"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 159 · function

```
FCacheWriteHandler UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler() const
```

AST · строки 159–191

```
161 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixLKFSValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("LongTermLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("ShortTermLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("MomentaryLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LoudnessRangeLowerBound"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LoudnessRangeUpperBound"), UE::Trace::ETraceWriterFieldType::Float32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FOutputMeterLKFSValuesMessage& Msg = static_cast<const FOutputMeterLKFSValuesMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("LongTermLoudness", Msg.LongTermLoudness) .Field("ShortTermLoudness", Msg.ShortTermLoudness) .Field("MomentaryLoudness", Msg.MomentaryLoudness) .Field("LoudnessRangeLowerBound", Msg.LoudnessRangeLowerBound) .Field("LoudnessRangeUpperBound", Msg.LoudnessRangeUpperBound) .End(); } }
```

<a id="sym-99565"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler::__anon322c34210702

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 163 · function

```
uint32 UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler::__anon322c34210702()
```

Лямбда AST · строки 163–174

```
162 Захват лямбды — []
164 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("MainSubmixLKFSValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("LongTermLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("ShortTermLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("MomentaryLoudness"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LoudnessRangeLowerBound"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LoudnessRangeUpperBound"), UE::Trace::ETraceWriterFieldType::Float32) .End()
```

<a id="sym-99566"></a>

## UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler::__anon322c34210802

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/OutputMeterTraceMessages.cpp, строка 176 · function

```
UE::Audio::Insights::FOutputMeterLKFSValuesMessage::GetCacheWriteHandler::__anon322c34210802()
```

Лямбда AST · строки 176–189

```
175 Захват лямбды — []
177 Объявляет — const FOutputMeterLKFSValuesMessage& Msg = static_cast<const FOutputMeterLKFSValuesMessage&>(BaseMsg);
179 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("LongTermLoudness", Msg.LongTermLoudness) .Field("ShortTermLoudness", Msg.ShortTermLoudness) .Field("MomentaryLoudness", Msg.MomentaryLoudness) .Field("LoudnessRangeLowerBound", Msg.LoudnessRangeLowerBound) .Field("LoudnessRangeUpperBound", Msg.LoudnessRangeUpperBound) .End()
```

<a id="sym-99567"></a>

## UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 25 · function

```
FCacheWriteHandler UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler(FAnsiStringView InEventName)
```

AST · строки 25–64

```
27 Объявляет — FAnsiString EventNameStr(InEventName);
28 Возвращает { [EventNameStr](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), FAnsiStringView(*EventNameStr)) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("SenderID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ReceiverIDs"), UE::Trace::ETraceWriterFieldType::Uint32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("SendLevels"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSignalFlowSendMessageBase& Msg = static_cast<const FSignalFlowSendMessageBase&>(BaseMsg); TArray<uint32> ReceiverIDs; TArray<float> SendLevels; ReceiverIDs.Reserve(Msg.SendInfos.Num()); SendLevels.Reserve(Msg.SendInfos.Num()); for (const FSignalFlowSendMessageBase::FSendInfoPair& Info : Msg.SendInfos) { ReceiverIDs.Add(Info.ReceiverID); SendLevels.Add(Info.SendLevel); } Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("SenderID", Msg.SenderID) .Field("ReceiverIDs", TConstArrayView<uint32>(ReceiverIDs.GetData(), ReceiverIDs.Num())) .Field("SendLevels", TConstArrayView<float>(SendLevels.GetData(), SendLevels.Num())) .End(); } }
```

<a id="sym-99568"></a>

## UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler::__anon8d60cf490102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 30 · function

```
uint32 UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler::__anon8d60cf490102()
```

Лямбда AST · строки 30–38

```
29 Захват лямбды — [EventNameStr]
31 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), FAnsiStringView(*EventNameStr)) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("SenderID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ReceiverIDs"), UE::Trace::ETraceWriterFieldType::Uint32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("SendLevels"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End()
```

<a id="sym-99569"></a>

## UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler::__anon8d60cf490202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 40 · function

```
UE::Audio::Insights::FSignalFlowMessagePrivate::MakeSendWriteHandler::__anon8d60cf490202()
```

Лямбда AST · строки 40–62

```
39 Захват лямбды — []
41 Объявляет — const FSignalFlowSendMessageBase& Msg = static_cast<const FSignalFlowSendMessageBase&>(BaseMsg);
43 Объявляет — TArray<uint32> ReceiverIDs;
44 Объявляет — TArray<float> SendLevels;
46 Вызывает ReceiverIDs.Reserve(Msg.SendInfos.Num())
47 Вызывает SendLevels.Reserve(Msg.SendInfos.Num())
49 Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& Info : Msg.SendInfos)
51   Вызывает ReceiverIDs.Add(Info.ReceiverID)
52   Вызывает SendLevels.Add(Info.SendLevel)
55 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("SenderID", Msg.SenderID) .Field("ReceiverIDs", TConstArrayView<uint32>(ReceiverIDs.GetData(), ReceiverIDs.Num())) .Field("SendLevels", TConstArrayView<float>(SendLevels.GetData(), SendLevels.Num())) .End()
```

<a id="sym-99570"></a>

## UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 67 · function

```
UE::Audio::Insights::FSignalFlowMessageBase::FSignalFlowMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 67–73

```
69 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
71 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
72 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
```

<a id="sym-99571"></a>

## UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 75 · function

```
UE::Audio::Insights::FSignalFlowSendMessageBase::FSignalFlowSendMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 75–93

```
76 Инициализирует — : FSignalFlowMessageBase(InContext)
78 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
80 Записывает в SenderID значение EventData.GetValue<uint32>("SenderID")
82 Объявляет — const TArrayView<const uint32> ReceiverIDs = EventData.GetArrayView<uint32>("ReceiverIDs");
83 Объявляет — const TArrayView<const float> SendLevels = EventData.GetArrayView<float>("SendLevels");
84 Если (ensure(ReceiverIDs.Num() == SendLevels.Num()))
86   Объявляет — const int32 NumSends = ReceiverIDs.Num();
87   Вызывает SendInfos.Reserve(NumSends)
88   Цикл — for (int32 SendIndex = 0; SendIndex < NumSends; ++SendIndex)
90     Вызывает SendInfos.Add(FSendInfoPair{ ReceiverIDs[SendIndex], SendLevels[SendIndex] })
```

<a id="sym-99572"></a>

## UE::Audio::Insights::FSignalFlowSendMessageBase::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 95 · function

```
uint32 UE::Audio::Insights::FSignalFlowSendMessageBase::GetSizeOf() const
```

AST · строки 95–98

```
97 Возвращает sizeof(FSignalFlowSendMessageBase) + SendInfos.GetAllocatedSize()
97 Операция — ;
```

<a id="sym-99573"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 100 · function

```
UE::Audio::Insights::FSubmixToSubmixSendMessage::FSubmixToSubmixSendMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 100–109

```
101 Инициализирует — : FSignalFlowMessageBase(InContext)
103 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
105 Записывает в SenderID значение EventData.GetValue<uint32>("SenderID")
106 Записывает в ReceiverID значение EventData.GetValue<uint32>("ReceiverID")
107 Записывает в SendLevel значение EventData.GetValue<float>("SendLevel")
108 Записывает в bIsFinalStage значение EventData.GetValue<bool>("IsFinalStage")
```

<a id="sym-99574"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 111 · function

```
uint32 UE::Audio::Insights::FSubmixToSubmixSendMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSubmixToSubmixSendMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает sizeof(FSubmixToSubmixSendMessage)
```

<a id="sym-99575"></a>

## UE::Audio::Insights::FSoundToBusSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 116 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundToBusSendMessage::GetCacheWriteHandler() const
```

Возвращает результат FSignalFlowMessagePrivate::MakeSendWriteHandler с аргументами "SoundToBusSend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FSignalFlowMessagePrivate::MakeSendWriteHandler("SoundToBusSend")
```

<a id="sym-99576"></a>

## UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 121 · function

```
FCacheWriteHandler UE::Audio::Insights::FBusPatchWriterConnectedMessage::GetCacheWriteHandler() const
```

Возвращает результат FSignalFlowMessagePrivate::MakeSendWriteHandler с аргументами "BusPatchWriterConnected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FSignalFlowMessagePrivate::MakeSendWriteHandler("BusPatchWriterConnected")
```

<a id="sym-99577"></a>

## UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 126 · function

```
FCacheWriteHandler UE::Audio::Insights::FBusPatchReaderConnectedMessage::GetCacheWriteHandler() const
```

Возвращает результат FSignalFlowMessagePrivate::MakeSendWriteHandler с аргументами "BusPatchReaderConnected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FSignalFlowMessagePrivate::MakeSendWriteHandler("BusPatchReaderConnected")
```

<a id="sym-99578"></a>

## UE::Audio::Insights::FSoundToSubmixSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 131 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundToSubmixSendMessage::GetCacheWriteHandler() const
```

Возвращает результат FSignalFlowMessagePrivate::MakeSendWriteHandler с аргументами "SoundToSubmixSend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FSignalFlowMessagePrivate::MakeSendWriteHandler("SoundToSubmixSend")
```

<a id="sym-99579"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 136 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler() const
```

AST · строки 136–164

```
138 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixToSubmixSend")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("SenderID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ReceiverID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SendLevel"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("IsFinalStage"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixToSubmixSendMessage& Msg = static_cast<const FSubmixToSubmixSendMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("SenderID", Msg.SenderID) .Field("ReceiverID", Msg.ReceiverID) .Field("SendLevel", Msg.SendLevel) .Field("IsFinalStage", Msg.bIsFinalStage) .End(); } }
```

<a id="sym-99580"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler::__anon8d60cf490302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 140 · function

```
uint32 UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler::__anon8d60cf490302()
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — []
141 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixToSubmixSend")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("SenderID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ReceiverID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SendLevel"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("IsFinalStage"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99581"></a>

## UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler::__anon8d60cf490402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 151 · function

```
UE::Audio::Insights::FSubmixToSubmixSendMessage::GetCacheWriteHandler::__anon8d60cf490402()
```

Лямбда AST · строки 151–162

```
150 Захват лямбды — []
152 Объявляет — const FSubmixToSubmixSendMessage& Msg = static_cast<const FSubmixToSubmixSendMessage&>(BaseMsg);
154 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("SenderID", Msg.SenderID) .Field("ReceiverID", Msg.ReceiverID) .Field("SendLevel", Msg.SendLevel) .Field("IsFinalStage", Msg.bIsFinalStage) .End()
```

<a id="sym-99582"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::FSignalFlowDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 166 · function

```
UE::Audio::Insights::FSignalFlowDashboardEntry::FSignalFlowDashboardEntry()
```

AST · строки 166–170

```
167 Инициализирует — : AmplitudeDataRange(FSignalFlowDashboardEntryPrivate::DataPointsCapacity, 0.0f) , NumConsecutiveSilentAmplitudeValues(FSignalFlowDashboardEntryPrivate::DataPointsCapacity)
169 Пустое тело функции.
```

<a id="sym-99583"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::WriteNewAmplitudeValue

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 172 · function

```
void UE::Audio::Insights::FSignalFlowDashboardEntry::WriteNewAmplitudeValue(const float Value)
```

AST · строки 172–186

```
174 Записывает в AmplitudeDataRange[AmplitudeWriteIndex] значение Value
175 Записывает в AmplitudeWriteIndex значение AmplitudeDataRange.GetNextIndex(AmplitudeWriteIndex)
177 Объявляет — constexpr float SilentAmplitudeThreshold = UE_KINDA_SMALL_NUMBER;
178 Если (FMath::IsNearlyZero(Value, SilentAmplitudeThreshold))
180   Записывает в NumConsecutiveSilentAmplitudeValues значение FMath::Min(NumConsecutiveSilentAmplitudeValues + 1u, FSignalFlowDashboardEntryPrivate::DataPointsCapacity)
182 Иначе
184   Записывает в NumConsecutiveSilentAmplitudeValues значение 0u
```

<a id="sym-99584"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::ResetDataBuffers

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 188 · function

```
void UE::Audio::Insights::FSignalFlowDashboardEntry::ResetDataBuffers()
```

AST · строки 188–197

```
190 Цикл — for (uint32 Index = 0u; Index < AmplitudeDataRange.Capacity(); ++Index)
192   Записывает в AmplitudeDataRange[Index] значение 0.0f
195 Записывает в AmplitudeWriteIndex значение 0
196 Записывает в NumConsecutiveSilentAmplitudeValues значение FSignalFlowDashboardEntryPrivate::DataPointsCapacity
```

<a id="sym-99585"></a>

## UE::Audio::Insights::FSignalFlowDashboardEntry::IsEntryAmplitudeWindowSilent

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SignalFlowTraceMessages.cpp, строка 199 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardEntry::IsEntryAmplitudeWindowSilent() const
```

Результат определяет оператор == для левого операнда NumConsecutiveSilentAmplitudeValues и правого операнда FSignalFlowDashboardEntryPrivate::DataPointsCapacity.

AST · строки 199–202

```
201 Возвращает NumConsecutiveSilentAmplitudeValues == FSignalFlowDashboardEntryPrivate::DataPointsCapacity
```

<a id="sym-99586"></a>

## UE::Audio::Insights::SoundMessageUtils::GeneratePlayOrderUniqueID

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 31 · function

```
uint64 UE::Audio::Insights::SoundMessageUtils::GeneratePlayOrderUniqueID(const uint32 ActiveSoundPlayOrder,const uint32 WaveInstancePlayOrder)
```

AST · строки 31–34

```
33 Возвращает (static_cast<uint64>(ActiveSoundPlayOrder) << 32) + static_cast<uint64>(WaveInstancePlayOrder)
```

<a id="sym-99587"></a>

## UE::Audio::Insights::SoundMessageUtils::IsPriorityValueSetToMax

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 36 · function

```
bool UE::Audio::Insights::SoundMessageUtils::IsPriorityValueSetToMax(const float PriorityValue)
```

AST · строки 36–42

```
39 Объявляет — static constexpr float VolumeWeightedMaxPriority = TNumericLimits<float>::Max() / MAX_VOLUME;
41 Возвращает PriorityValue >= VolumeWeightedMaxPriority
```

<a id="sym-99588"></a>

## UE::Audio::Insights::FSoundMessagePrivate::GetSoundClassNameFromEntryType

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 47 · function

```
FStringView UE::Audio::Insights::FSoundMessagePrivate::GetSoundClassNameFromEntryType(ESoundDashboardEntryType InEntryType)
```

AST · строки 47–66

```
49 Выбор ветви — switch (InEntryType)
51   Ветка ESoundDashboardEntryType::SoundCue
52     Возвращает SoundClassNames::SoundCue
53   Ветка ESoundDashboardEntryType::SoundWave
54     Возвращает SoundClassNames::SoundWave
55   Ветка ESoundDashboardEntryType::MetaSound
56     Возвращает SoundClassNames::MetaSoundSource
57   Ветка ESoundDashboardEntryType::ProceduralSource
58     Возвращает SoundClassNames::SoundWaveProcedural
59   Ветка ESoundDashboardEntryType::SoundCueTemplate
60     Возвращает SoundClassNames::SoundCueTemplate
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
65 Возвращает TEXTVIEW("")
```

<a id="sym-99589"></a>

## UE::Audio::Insights::FSoundMessagePrivate::DeclareParamEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 68 · function

```
uint32 UE::Audio::Insights::FSoundMessagePrivate::DeclareParamEvent(UE::Trace::FTraceWriter & Writer,FAnsiStringView InEventName,FAnsiStringView InParamFieldName)
```

AST · строки 68–77

```
70 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), FAnsiStringView(InEventName)) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(FAnsiStringView(InParamFieldName), UE::Trace::ETraceWriterFieldType::Float32) .End()
```

<a id="sym-99590"></a>

## UE::Audio::Insights::FSoundMessagePrivate::DeclareSoundSourceFiltersEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 79 · function

```
uint32 UE::Audio::Insights::FSoundMessagePrivate::DeclareSoundSourceFiltersEvent(UE::Trace::FTraceWriter & Writer)
```

AST · строки 79–89

```
81 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundSourceFilters")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("LPFFrequency"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("HPFFrequency"), UE::Trace::ETraceWriterFieldType::Float32) .End()
```

<a id="sym-99591"></a>

## UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 92 · function

```
UE::Audio::Insights::FSoundMessageBase::FSoundMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 92–98

```
94 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
96 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
97 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
```

<a id="sym-99592"></a>

## UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 100 · function

```
UE::Audio::Insights::FSoundStartMessage::FSoundStartMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 100–138

```
101 Инициализирует — : FSoundMessageBase(InContext)
103 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
104 Вызывает EventData.GetString("AssetPath", Name)
105 Записывает в ActiveSoundPlayOrder значение EventData.GetValue<uint32>("PlayOrder")
107 Объявляет — FString SoundClassName;
109 Вызывает EventData.GetString("SoundClassName", SoundClassName)
111 Если (SoundClassName == SoundClassNames::SoundCue)
113   Записывает в EntryType значение ESoundDashboardEntryType::SoundCue
115 Иначе
115   Если (SoundClassName == SoundClassNames::SoundWave)
117     Записывает в EntryType значение ESoundDashboardEntryType::SoundWave
119   Иначе
119     Если (SoundClassName == SoundClassNames::MetaSoundSource)
121       Записывает в EntryType значение ESoundDashboardEntryType::MetaSound
123     Иначе
123       Если (SoundClassName == SoundClassNames::SoundWaveProcedural)
125         Записывает в EntryType значение ESoundDashboardEntryType::ProceduralSource
127       Иначе
127         Если (SoundClassName == SoundClassNames::SoundCueTemplate)
129           Записывает в EntryType значение ESoundDashboardEntryType::SoundCueTemplate
131         Иначе
133           Записывает в EntryType значение ESoundDashboardEntryType::None
136 Вызывает EventData.GetString("ActorLabel", ActorLabel)
137 Вызывает EventData.GetString("AudioComponentName", AudioComponentName)
```

<a id="sym-99593"></a>

## UE::Audio::Insights::FSoundStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 140 · function

```
uint32 UE::Audio::Insights::FSoundStartMessage::GetSizeOf() const
```

AST · строки 140–151

```
143 Объявляет — uint32 MemorySize = sizeof(FSoundStartMessage);
146 Обновляет MemorySize операцией += с Name.GetAllocatedSize()
147 Обновляет MemorySize операцией += с ActorLabel.GetAllocatedSize()
148 Обновляет MemorySize операцией += с AudioComponentName.GetAllocatedSize()
150 Возвращает MemorySize
```

<a id="sym-99594"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 153 · function

```
uint32 UE::Audio::Insights::FSoundWaveStartMessage::GetSizeOf() const
```

AST · строки 153–160

```
155 Объявляет — uint32 MemorySize = FSoundStartMessage::GetSizeOf();
156 Обновляет MemorySize операцией += с sizeof(FSoundWaveStartMessage) - sizeof(FSoundStartMessage)
157 Обновляет MemorySize операцией += с ActorIconName.GetAllocatedSize()
159 Возвращает MemorySize
```

<a id="sym-99595"></a>

## UE::Audio::Insights::FSoundStopMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 162 · function

```
uint32 UE::Audio::Insights::FSoundStopMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSoundStopMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает sizeof(FSoundStopMessage)
```

<a id="sym-99596"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 167 · function

```
uint32 UE::Audio::Insights::FSoundWaveStopMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FSoundWaveStopMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает sizeof(FSoundWaveStopMessage)
```

<a id="sym-99597"></a>

## UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 172 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler() const
```

AST · строки 172–206

```
174 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundStartMessage& Msg = static_cast<const FSoundStartMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("EventLogName", TEXTVIEW("")) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", TEXTVIEW("")) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End(); } }
```

<a id="sym-99598"></a>

## UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler::__anona657b63c0102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 176 · function

```
uint32 UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler::__anona657b63c0102()
```

Лямбда AST · строки 176–188

```
175 Захват лямбды — []
177 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99599"></a>

## UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler::__anona657b63c0202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 190 · function

```
UE::Audio::Insights::FSoundStartMessage::GetCacheWriteHandler::__anona657b63c0202()
```

Лямбда AST · строки 190–204

```
189 Захват лямбды — []
191 Объявляет — const FSoundStartMessage& Msg = static_cast<const FSoundStartMessage&>(BaseMsg);
193 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("EventLogName", TEXTVIEW("")) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", TEXTVIEW("")) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End()
```

<a id="sym-99600"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 208 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler() const
```

AST · строки 208–238

```
210 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundIsAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundIsAlivePingMessage& Msg = static_cast<const FSoundIsAlivePingMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End(); } }
```

<a id="sym-99601"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 212 · function

```
uint32 UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0302()
```

Лямбда AST · строки 212–222

```
211 Захват лямбды — []
213 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundIsAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99602"></a>

## UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 224 · function

```
UE::Audio::Insights::FSoundIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0402()
```

Лямбда AST · строки 224–236

```
223 Захват лямбды — []
225 Объявляет — const FSoundIsAlivePingMessage& Msg = static_cast<const FSoundIsAlivePingMessage&>(BaseMsg);
227 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End()
```

<a id="sym-99603"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 240 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler() const
```

AST · строки 240–276

```
242 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SourceBusID"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundWaveStartMessage& Msg = static_cast<const FSoundWaveStartMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SourceBusID", Msg.SourceBusID) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End(); } }
```

<a id="sym-99604"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler::__anona657b63c0502

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 244 · function

```
uint32 UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler::__anona657b63c0502()
```

Лямбда AST · строки 244–257

```
243 Захват лямбды — []
245 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveStart")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SourceBusID"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99605"></a>

## UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler::__anona657b63c0602

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 259 · function

```
UE::Audio::Insights::FSoundWaveStartMessage::GetCacheWriteHandler::__anona657b63c0602()
```

Лямбда AST · строки 259–274

```
258 Захват лямбды — []
260 Объявляет — const FSoundWaveStartMessage& Msg = static_cast<const FSoundWaveStartMessage&>(BaseMsg);
262 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SourceBusID", Msg.SourceBusID) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End()
```

<a id="sym-99606"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 278 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler() const
```

AST · строки 278–314

```
280 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveIsAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SourceBusID"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundWaveIsAlivePingMessage& Msg = static_cast<const FSoundWaveIsAlivePingMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SourceBusID", Msg.SourceBusID) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End(); } }
```

<a id="sym-99607"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0702

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 282 · function

```
uint32 UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0702()
```

Лямбда AST · строки 282–295

```
281 Захват лямбды — []
283 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveIsAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SourceBusID"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("AudioComponentName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99608"></a>

## UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0802

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 297 · function

```
UE::Audio::Insights::FSoundWaveIsAlivePingMessage::GetCacheWriteHandler::__anona657b63c0802()
```

Лямбда AST · строки 297–312

```
296 Захват лямбды — []
298 Объявляет — const FSoundWaveIsAlivePingMessage& Msg = static_cast<const FSoundWaveIsAlivePingMessage&>(BaseMsg);
300 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", FStringView(Msg.Name)) .Field("SoundClassName", FSoundMessagePrivate::GetSoundClassNameFromEntryType(Msg.EntryType)) .Field("ActorLabel", FStringView(Msg.ActorLabel)) .Field("ActorIconName", FStringView(Msg.ActorIconName)) .Field("SourceBusID", Msg.SourceBusID) .Field("AudioComponentName", FStringView(Msg.AudioComponentName)) .End()
```

<a id="sym-99609"></a>

## UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 316 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler() const
```

AST · строки 316–348

```
318 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundStopMessage& Msg = static_cast<const FSoundStopMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", TEXTVIEW("")) .Field("EventLogName", TEXTVIEW("")) .Field("SoundClassName", TEXTVIEW("")) .Field("ActorLabel", TEXTVIEW("")) .Field("ActorIconName", TEXTVIEW("")) .End(); } }
```

<a id="sym-99610"></a>

## UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler::__anona657b63c0902

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 320 · function

```
uint32 UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler::__anona657b63c0902()
```

Лямбда AST · строки 320–331

```
319 Захват лямбды — []
321 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("AssetPath"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EventLogName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("SoundClassName"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorLabel"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("ActorIconName"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99611"></a>

## UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler::__anona657b63c0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 333 · function

```
UE::Audio::Insights::FSoundStopMessage::GetCacheWriteHandler::__anona657b63c0a02()
```

Лямбда AST · строки 333–346

```
332 Захват лямбды — []
334 Объявляет — const FSoundStopMessage& Msg = static_cast<const FSoundStopMessage&>(BaseMsg);
336 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.ActiveSoundPlayOrder) .Field("AssetPath", TEXTVIEW("")) .Field("EventLogName", TEXTVIEW("")) .Field("SoundClassName", TEXTVIEW("")) .Field("ActorLabel", TEXTVIEW("")) .Field("ActorIconName", TEXTVIEW("")) .End()
```

<a id="sym-99612"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 350 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler() const
```

AST · строки 350–374

```
352 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundWaveStopMessage& Msg = static_cast<const FSoundWaveStopMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .End(); } }
```

<a id="sym-99613"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler::__anona657b63c0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 354 · function

```
uint32 UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler::__anona657b63c0b02()
```

Лямбда AST · строки 354–361

```
353 Захват лямбды — []
355 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SoundWaveStop")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ActiveSoundPlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .End()
```

<a id="sym-99614"></a>

## UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler::__anona657b63c0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 363 · function

```
UE::Audio::Insights::FSoundWaveStopMessage::GetCacheWriteHandler::__anona657b63c0c02()
```

Лямбда AST · строки 363–372

```
362 Захват лямбды — []
364 Объявляет — const FSoundWaveStopMessage& Msg = static_cast<const FSoundWaveStopMessage&>(BaseMsg);
366 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .End()
```

<a id="sym-99615"></a>

## UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 376 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler() const
```

AST · строки 376–394

```
378 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return FSoundMessagePrivate::DeclareSoundSourceFiltersEvent(Writer); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundLPFFreqMessage& Msg = static_cast<const FSoundLPFFreqMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("LPFFrequency", Msg.LPFFrequency) .Field("HPFFrequency", MIN_FILTER_FREQUENCY) .End(); } }
```

<a id="sym-99616"></a>

## UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler::__anona657b63c0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 379 · function

```
uint32 UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler::__anona657b63c0d02()
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — []
379 Возвращает FSoundMessagePrivate::DeclareSoundSourceFiltersEvent(Writer)
```

<a id="sym-99617"></a>

## UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler::__anona657b63c0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 381 · function

```
UE::Audio::Insights::FSoundLPFFreqMessage::GetCacheWriteHandler::__anona657b63c0e02()
```

Лямбда AST · строки 381–392

```
380 Захват лямбды — []
382 Объявляет — const FSoundLPFFreqMessage& Msg = static_cast<const FSoundLPFFreqMessage&>(BaseMsg);
384 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("LPFFrequency", Msg.LPFFrequency) .Field("HPFFrequency", MIN_FILTER_FREQUENCY) .End()
```

<a id="sym-99618"></a>

## UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 396 · function

```
FCacheWriteHandler UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler() const
```

AST · строки 396–414

```
398 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return FSoundMessagePrivate::DeclareSoundSourceFiltersEvent(Writer); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSoundHPFFreqMessage& Msg = static_cast<const FSoundHPFFreqMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("LPFFrequency", MAX_FILTER_FREQUENCY) .Field("HPFFrequency", Msg.HPFFrequency) .End(); } }
```

<a id="sym-99619"></a>

## UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler::__anona657b63c0f02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 399 · function

```
uint32 UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler::__anona657b63c0f02()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — []
399 Возвращает FSoundMessagePrivate::DeclareSoundSourceFiltersEvent(Writer)
```

<a id="sym-99620"></a>

## UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler::__anona657b63c1002

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 401 · function

```
UE::Audio::Insights::FSoundHPFFreqMessage::GetCacheWriteHandler::__anona657b63c1002()
```

Лямбда AST · строки 401–412

```
400 Захват лямбды — []
402 Объявляет — const FSoundHPFFreqMessage& Msg = static_cast<const FSoundHPFFreqMessage&>(BaseMsg);
404 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.WaveInstancePlayOrder) .Field("ActiveSoundPlayOrder", Msg.ActiveSoundPlayOrder) .Field("LPFFrequency", MAX_FILTER_FREQUENCY) .Field("HPFFrequency", Msg.HPFFrequency) .End()
```

<a id="sym-99621"></a>

## UE::Audio::Insights::FSoundDashboardEntry::FSoundDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 451 · function

```
UE::Audio::Insights::FSoundDashboardEntry::FSoundDashboardEntry()
```

AST · строки 451–464

```
453 Объявляет — constexpr uint32 DataPointsCapacity = 256u;
455 Вызывает PriorityDataRange.SetCapacity(DataPointsCapacity)
456 Вызывает DistanceDataRange.SetCapacity(DataPointsCapacity)
457 Вызывает DistanceAttenuationDataRange.SetCapacity(DataPointsCapacity)
458 Вызывает LPFFreqDataRange.SetCapacity(DataPointsCapacity)
459 Вызывает HPFFreqDataRange.SetCapacity(DataPointsCapacity)
460 Вызывает AmplitudeDataRange.SetCapacity(DataPointsCapacity)
461 Вызывает VolumeDataRange.SetCapacity(DataPointsCapacity)
462 Вызывает PitchDataRange.SetCapacity(DataPointsCapacity)
463 Вызывает RelativeRenderCostDataRange.SetCapacity(DataPointsCapacity)
```

<a id="sym-99622"></a>

## UE::Audio::Insights::FSoundDashboardEntry::ResetDataBuffers

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SoundTraceMessages.cpp, строка 466 · function

```
void UE::Audio::Insights::FSoundDashboardEntry::ResetDataBuffers(const uint32 DataPointsCapacity)
```

AST · строки 466–477

```
468 Вызывает PriorityDataRange.Reset(DataPointsCapacity)
469 Вызывает DistanceDataRange.Reset(DataPointsCapacity)
470 Вызывает DistanceAttenuationDataRange.Reset(DataPointsCapacity)
471 Вызывает LPFFreqDataRange.Reset(DataPointsCapacity)
472 Вызывает HPFFreqDataRange.Reset(DataPointsCapacity)
473 Вызывает AmplitudeDataRange.Reset(DataPointsCapacity)
474 Вызывает VolumeDataRange.Reset(DataPointsCapacity)
475 Вызывает PitchDataRange.Reset(DataPointsCapacity)
476 Вызывает RelativeRenderCostDataRange.Reset(DataPointsCapacity)
```

<a id="sym-99623"></a>

## UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 20 · function

```
UE::Audio::Insights::FSubmixMessageBase::FSubmixMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 20–27

```
22 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
24 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
25 Записывает в SubmixId значение EventData.GetValue<uint32>("SubmixId")
26 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
```

<a id="sym-99624"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 30 · function

```
UE::Audio::Insights::FSubmixLoadedMessage::FSubmixLoadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 30–38

```
31 Инициализирует — : FSubmixMessageBase(InContext)
33 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
35 Вызывает EventData.GetString("Name", Name)
36 Записывает в NumChannels значение EventData.GetValue<int32>("NumChannels")
37 Записывает в bIsMainSubmix значение EventData.GetValue<bool>("IsMainSubmix")
```

<a id="sym-99625"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 40 · function

```
uint32 UE::Audio::Insights::FSubmixLoadedMessage::GetSizeOf() const
```

AST · строки 40–49

```
43 Объявляет — uint32 MemorySize = sizeof(FSubmixLoadedMessage);
46 Обновляет MemorySize операцией += с Name.GetAllocatedSize()
48 Возвращает MemorySize
```

<a id="sym-99626"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 51 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler() const
```

AST · строки 51–79

```
53 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixLoaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("IsMainSubmix"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixLoadedMessage& Msg = static_cast<const FSubmixLoadedMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .Field("IsMainSubmix", Msg.bIsMainSubmix) .End(); } }
```

<a id="sym-99627"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler::__anond1d5bf4b0102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 55 · function

```
uint32 UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler::__anond1d5bf4b0102()
```

Лямбда AST · строки 55–64

```
54 Захват лямбды — []
56 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixLoaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("IsMainSubmix"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99628"></a>

## UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler::__anond1d5bf4b0202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 66 · function

```
UE::Audio::Insights::FSubmixLoadedMessage::GetCacheWriteHandler::__anond1d5bf4b0202()
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — []
67 Объявляет — const FSubmixLoadedMessage& Msg = static_cast<const FSubmixLoadedMessage&>(BaseMsg);
69 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .Field("IsMainSubmix", Msg.bIsMainSubmix) .End()
```

<a id="sym-99629"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 81 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler() const
```

AST · строки 81–109

```
83 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("IsMainSubmix"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixAlivePingMessage& Msg = static_cast<const FSubmixAlivePingMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .Field("IsMainSubmix", Msg.bIsMainSubmix) .End(); } }
```

<a id="sym-99630"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler::__anond1d5bf4b0302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 85 · function

```
uint32 UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler::__anond1d5bf4b0302()
```

Лямбда AST · строки 85–94

```
84 Захват лямбды — []
86 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixAlivePing")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("NumChannels"), UE::Trace::ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("IsMainSubmix"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99631"></a>

## UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler::__anond1d5bf4b0402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 96 · function

```
UE::Audio::Insights::FSubmixAlivePingMessage::GetCacheWriteHandler::__anond1d5bf4b0402()
```

Лямбда AST · строки 96–107

```
95 Захват лямбды — []
97 Объявляет — const FSubmixAlivePingMessage& Msg = static_cast<const FSubmixAlivePingMessage&>(BaseMsg);
99 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .Field("NumChannels", Msg.NumChannels) .Field("IsMainSubmix", Msg.bIsMainSubmix) .End()
```

<a id="sym-99632"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 112 · function

```
UE::Audio::Insights::FSubmixHasActivityMessage::FSubmixHasActivityMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 112–118

```
113 Инициализирует — : FSubmixMessageBase(InContext)
115 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
117 Записывает в bHasActivity значение EventData.GetValue<bool>("HasActivity")
```

<a id="sym-99633"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 120 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler() const
```

AST · строки 120–144

```
122 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixHasActivity")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("HasActivity"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixHasActivityMessage& Msg = static_cast<const FSubmixHasActivityMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("HasActivity", Msg.bHasActivity) .End(); } }
```

<a id="sym-99634"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler::__anond1d5bf4b0502

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 124 · function

```
uint32 UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler::__anond1d5bf4b0502()
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — []
125 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixHasActivity")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("HasActivity"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99635"></a>

## UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler::__anond1d5bf4b0602

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 133 · function

```
UE::Audio::Insights::FSubmixHasActivityMessage::GetCacheWriteHandler::__anond1d5bf4b0602()
```

Лямбда AST · строки 133–142

```
132 Захват лямбды — []
134 Объявляет — const FSubmixHasActivityMessage& Msg = static_cast<const FSubmixHasActivityMessage&>(BaseMsg);
136 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("HasActivity", Msg.bHasActivity) .End()
```

<a id="sym-99636"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 147 · function

```
UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::FSubmixEnvelopeFollowerEnabledMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 147–153

```
148 Инициализирует — : FSubmixMessageBase(InContext)
150 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
152 Записывает в bEnvelopeFollowerEnabled значение EventData.GetValue<bool>("EnvelopeFollowerEnabled")
```

<a id="sym-99637"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 155 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler() const
```

AST · строки 155–179

```
157 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixEnvelopeFollowerEnabled")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeFollowerEnabled"), UE::Trace::ETraceWriterFieldType::Bool) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixEnvelopeFollowerEnabledMessage& Msg = static_cast<const FSubmixEnvelopeFollowerEnabledMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeFollowerEnabled", Msg.bEnvelopeFollowerEnabled) .End(); } }
```

<a id="sym-99638"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anond1d5bf4b0702

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 159 · function

```
uint32 UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anond1d5bf4b0702()
```

Лямбда AST · строки 159–166

```
158 Захват лямбды — []
160 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixEnvelopeFollowerEnabled")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeFollowerEnabled"), UE::Trace::ETraceWriterFieldType::Bool) .End()
```

<a id="sym-99639"></a>

## UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anond1d5bf4b0802

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 168 · function

```
UE::Audio::Insights::FSubmixEnvelopeFollowerEnabledMessage::GetCacheWriteHandler::__anond1d5bf4b0802()
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — []
169 Объявляет — const FSubmixEnvelopeFollowerEnabledMessage& Msg = static_cast<const FSubmixEnvelopeFollowerEnabledMessage&>(BaseMsg);
171 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeFollowerEnabled", Msg.bEnvelopeFollowerEnabled) .End()
```

<a id="sym-99640"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 182 · function

```
UE::Audio::Insights::FSubmixEnvelopeValuesMessage::FSubmixEnvelopeValuesMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 182–193

```
183 Инициализирует — : FSubmixMessageBase(InContext)
185 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
187 Объявляет — const TArrayView<const float> EnvelopeValuesView = EventData.GetArrayView<float>("EnvelopeValues");
189 Перебор — for (const auto& EnvelopeValue : EnvelopeValuesView)
191   Вызывает EnvelopeValues.Emplace(EnvelopeValue)
```

<a id="sym-99641"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 195 · function

```
uint32 UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetSizeOf() const
```

AST · строки 195–207

```
198 Объявляет — uint32 MemorySize = sizeof(FSubmixEnvelopeValuesMessage);
201 Если (EnvelopeValues.Num() > 0)
203   Обновляет MemorySize операцией += с EnvelopeValues.Num() * sizeof(EnvelopeValues[0])
206 Возвращает MemorySize
```

<a id="sym-99642"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 209 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler() const
```

AST · строки 209–233

```
211 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixEnvelopeValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixEnvelopeValuesMessage& Msg = static_cast<const FSubmixEnvelopeValuesMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeValues", TConstArrayView<float>(Msg.EnvelopeValues.GetData(), Msg.EnvelopeValues.Num())) .End(); } }
```

<a id="sym-99643"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler::__anond1d5bf4b0902

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 213 · function

```
uint32 UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler::__anond1d5bf4b0902()
```

Лямбда AST · строки 213–220

```
212 Захват лямбды — []
214 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixEnvelopeValues")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("EnvelopeValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End()
```

<a id="sym-99644"></a>

## UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler::__anond1d5bf4b0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 222 · function

```
UE::Audio::Insights::FSubmixEnvelopeValuesMessage::GetCacheWriteHandler::__anond1d5bf4b0a02()
```

Лямбда AST · строки 222–231

```
221 Захват лямбды — []
223 Объявляет — const FSubmixEnvelopeValuesMessage& Msg = static_cast<const FSubmixEnvelopeValuesMessage&>(BaseMsg);
225 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .Field("EnvelopeValues", TConstArrayView<float>(Msg.EnvelopeValues.GetData(), Msg.EnvelopeValues.Num())) .End()
```

<a id="sym-99645"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 236 · function

```
UE::Audio::Insights::FSubmixUnloadedMessage::FSubmixUnloadedMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 236–240

```
237 Инициализирует — : FSubmixMessageBase(InContext)
238 Пустое тело функции.
```

<a id="sym-99646"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 242 · function

```
FCacheWriteHandler UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler() const
```

AST · строки 242–264

```
244 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixUnloaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FSubmixUnloadedMessage& Msg = static_cast<const FSubmixUnloadedMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End(); } }
```

<a id="sym-99647"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler::__anond1d5bf4b0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 246 · function

```
uint32 UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler::__anond1d5bf4b0b02()
```

Лямбда AST · строки 246–252

```
245 Захват лямбды — []
247 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("SubmixUnloaded")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SubmixId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End()
```

<a id="sym-99648"></a>

## UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler::__anond1d5bf4b0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 254 · function

```
UE::Audio::Insights::FSubmixUnloadedMessage::GetCacheWriteHandler::__anond1d5bf4b0c02()
```

Лямбда AST · строки 254–262

```
253 Захват лямбды — []
255 Объявляет — const FSubmixUnloadedMessage& Msg = static_cast<const FSubmixUnloadedMessage&>(BaseMsg);
257 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("SubmixId", Msg.SubmixId) .Field("Timestamp", TimestampCycles) .End()
```

<a id="sym-99649"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 267 · function

```
UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry()
```

AST · строки 267–270

```
268 Инициализирует — : AudioMeterInfo(MakeShared<FAudioMeterInfo>())
269 Пустое тело функции.
```

<a id="sym-99650"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 272 · function

```
UE::Audio::Insights::FSubmixDashboardEntry::FSubmixDashboardEntry(FSubmixDashboardEntry & Other)
```

AST · строки 272–281

```
273 Инициализирует — : SubmixId(Other.SubmixId) , Timestamp(Other.Timestamp) , AudioMeterInfo(MakeShared<FAudioMeterInfo>(*Other.AudioMeterInfo)) , Name(Other.Name) , bHasActivity(Other.bHasActivity) , bEnvelopeFollowerEnabled(Other.bEnvelopeFollowerEnabled) , bIsMainSubmix(Other.bIsMainSubmix)
280 Пустое тело функции.
```

<a id="sym-99651"></a>

## UE::Audio::Insights::FSubmixDashboardEntry::operator =

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/SubmixTraceMessages.cpp, строка 283 · function

```
FSubmixDashboardEntry & UE::Audio::Insights::FSubmixDashboardEntry::operator =(const FSubmixDashboardEntry & Other)
```

Границы Ctags · строки 283–299

```
285 Если (this == &Other)
287   Возвращает *this
290 Записывает в SubmixId значение Other.SubmixId
291 Записывает в Timestamp значение Other.Timestamp
292 Записывает в AudioMeterInfo значение MakeShared<FAudioMeterInfo>(*Other.AudioMeterInfo)
293 Записывает в Name значение Other.Name
294 Записывает в bHasActivity значение Other.bHasActivity
295 Записывает в bEnvelopeFollowerEnabled значение Other.bEnvelopeFollowerEnabled
296 Записывает в bIsMainSubmix значение Other.bIsMainSubmix
298 Возвращает *this
```

<a id="sym-99652"></a>

## UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 17 · function

```
UE::Audio::Insights::FVirtualLoopMessageBase::FVirtualLoopMessageBase(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 17–24

```
19 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
21 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
22 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
23 Записывает в PlayOrder значение EventData.GetValue<uint32>("PlayOrder")
```

<a id="sym-99653"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 27 · function

```
UE::Audio::Insights::FVirtualLoopVirtualizeMessage::FVirtualLoopVirtualizeMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 27–34

```
28 Инициализирует — : FVirtualLoopMessageBase(InContext)
30 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
32 Вызывает EventData.GetString("Name", Name)
33 Записывает в ComponentId значение EventData.GetValue<uint64>("ComponentId")
```

<a id="sym-99654"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 36 · function

```
uint32 UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetSizeOf() const
```

AST · строки 36–45

```
39 Объявляет — uint32 MemorySize = sizeof(FVirtualLoopVirtualizeMessage);
42 Обновляет MemorySize операцией += с Name.GetAllocatedSize()
44 Возвращает MemorySize
```

<a id="sym-99655"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 47 · function

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler() const
```

AST · строки 47–73

```
49 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopVirtualize")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ComponentId"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FVirtualLoopVirtualizeMessage& Msg = static_cast<const FVirtualLoopVirtualizeMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("ComponentId", Msg.ComponentId) .Field("Name", FStringView(Msg.Name)) .End(); } }
```

<a id="sym-99656"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler::__anon59149b740102

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 51 · function

```
uint32 UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler::__anon59149b740102()
```

Лямбда AST · строки 51–59

```
50 Захват лямбды — []
52 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopVirtualize")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ComponentId"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-99657"></a>

## UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler::__anon59149b740202

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 61 · function

```
UE::Audio::Insights::FVirtualLoopVirtualizeMessage::GetCacheWriteHandler::__anon59149b740202()
```

Лямбда AST · строки 61–71

```
60 Захват лямбды — []
62 Объявляет — const FVirtualLoopVirtualizeMessage& Msg = static_cast<const FVirtualLoopVirtualizeMessage&>(BaseMsg);
64 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("ComponentId", Msg.ComponentId) .Field("Name", FStringView(Msg.Name)) .End()
```

<a id="sym-99658"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 76 · function

```
UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::FVirtualLoopStopOrRealizeMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 76–79

```
77 Инициализирует — : FVirtualLoopMessageBase(InContext)
78 Пустое тело функции.
```

<a id="sym-99659"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 81 · function

```
uint32 UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FVirtualLoopStopOrRealizeMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает sizeof(FVirtualLoopStopOrRealizeMessage)
```

<a id="sym-99660"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 87 · function

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler() const
```

AST · строки 87–109

```
89 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopStopOrRealize")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FVirtualLoopStopOrRealizeMessage& Msg = static_cast<const FVirtualLoopStopOrRealizeMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .End(); } }
```

<a id="sym-99661"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler::__anon59149b740302

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 91 · function

```
uint32 UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler::__anon59149b740302()
```

Лямбда AST · строки 91–97

```
90 Захват лямбды — []
92 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopStopOrRealize")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .End()
```

<a id="sym-99662"></a>

## UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler::__anon59149b740402

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 99 · function

```
UE::Audio::Insights::FVirtualLoopStopOrRealizeMessage::GetCacheWriteHandler::__anon59149b740402()
```

Лямбда AST · строки 99–107

```
98 Захват лямбды — []
100 Объявляет — const FVirtualLoopStopOrRealizeMessage& Msg = static_cast<const FVirtualLoopStopOrRealizeMessage&>(BaseMsg);
102 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .End()
```

<a id="sym-99663"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 112 · function

```
UE::Audio::Insights::FVirtualLoopUpdateMessage::FVirtualLoopUpdateMessage(const Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 112–128

```
113 Инициализирует — : FVirtualLoopMessageBase(InContext)
115 Объявляет — const Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
117 Записывает в TimeVirtualized значение EventData.GetValue<float>("TimeVirtualized")
118 Записывает в PlaybackTime значение EventData.GetValue<float>("PlaybackTime")
119 Записывает в UpdateInterval значение EventData.GetValue<float>("UpdateInterval")
121 Записывает в LocationX значение EventData.GetValue<double>("LocationX")
122 Записывает в LocationY значение EventData.GetValue<double>("LocationY")
123 Записывает в LocationZ значение EventData.GetValue<double>("LocationZ")
125 Записывает в RotatorPitch значение EventData.GetValue<double>("RotatorPitch")
126 Записывает в RotatorYaw значение EventData.GetValue<double>("RotatorYaw")
127 Записывает в RotatorRoll значение EventData.GetValue<double>("RotatorRoll")
```

<a id="sym-99664"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetSizeOf

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 130 · function

```
uint32 UE::Audio::Insights::FVirtualLoopUpdateMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FVirtualLoopUpdateMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–134

```
133 Возвращает sizeof(FVirtualLoopUpdateMessage)
```

<a id="sym-99665"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 136 · function

```
FCacheWriteHandler UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler() const
```

AST · строки 136–176

```
138 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopUpdate")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("TimeVirtualized"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("PlaybackTime"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("UpdateInterval"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LocationX"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("LocationY"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("LocationZ"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorPitch"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorYaw"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorRoll"), UE::Trace::ETraceWriterFieldType::Float64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FVirtualLoopUpdateMessage& Msg = static_cast<const FVirtualLoopUpdateMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("TimeVirtualized", Msg.TimeVirtualized) .Field("PlaybackTime", Msg.PlaybackTime) .Field("UpdateInterval", Msg.UpdateInterval) .Field("LocationX", Msg.LocationX) .Field("LocationY", Msg.LocationY) .Field("LocationZ", Msg.LocationZ) .Field("RotatorPitch", Msg.RotatorPitch) .Field("RotatorYaw", Msg.RotatorYaw) .Field("RotatorRoll", Msg.RotatorRoll) .End(); } }
```

<a id="sym-99666"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler::__anon59149b740502

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 140 · function

```
uint32 UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler::__anon59149b740502()
```

Лямбда AST · строки 140–155

```
139 Захват лямбды — []
141 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("VirtualLoopUpdate")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("PlayOrder"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("TimeVirtualized"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("PlaybackTime"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("UpdateInterval"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("LocationX"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("LocationY"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("LocationZ"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorPitch"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorYaw"), UE::Trace::ETraceWriterFieldType::Float64) .Field(ANSITEXTVIEW("RotatorRoll"), UE::Trace::ETraceWriterFieldType::Float64) .End()
```

<a id="sym-99667"></a>

## UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler::__anon59149b740602

Plugins/AudioInsights/Source/AudioInsights/Private/Messages/VirtualLoopTraceMessages.cpp, строка 157 · function

```
UE::Audio::Insights::FVirtualLoopUpdateMessage::GetCacheWriteHandler::__anon59149b740602()
```

Лямбда AST · строки 157–174

```
156 Захват лямбды — []
158 Объявляет — const FVirtualLoopUpdateMessage& Msg = static_cast<const FVirtualLoopUpdateMessage&>(BaseMsg);
160 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("PlayOrder", Msg.PlayOrder) .Field("TimeVirtualized", Msg.TimeVirtualized) .Field("PlaybackTime", Msg.PlaybackTime) .Field("UpdateInterval", Msg.UpdateInterval) .Field("LocationX", Msg.LocationX) .Field("LocationY", Msg.LocationY) .Field("LocationZ", Msg.LocationZ) .Field("RotatorPitch", Msg.RotatorPitch) .Field("RotatorYaw", Msg.RotatorYaw) .Field("RotatorRoll", Msg.RotatorRoll) .End()
```

<a id="sym-99668"></a>

## UE::Audio::Insights::FAudioBusTraceProviderPrivate::ResolveAudioBusFromPath

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 22 · function

```
TObjectPtr<UAudioBus> UE::Audio::Insights::FAudioBusTraceProviderPrivate::ResolveAudioBusFromPath(const FString & InAssetPath)
```

AST · строки 22–33

```
24 Объявляет — const FSoftObjectPath SoftPath(InAssetPath);
26 Объявляет — TObjectPtr<UAudioBus> AudioBus = Cast<UAudioBus>(SoftPath.ResolveObject());
27 Если (AudioBus == nullptr && !IsGarbageCollecting())
29   Записывает в AudioBus значение Cast<UAudioBus>(SoftPath.TryLoad())
32 Возвращает AudioBus
```

<a id="sym-99669"></a>

## UE::Audio::Insights::FAudioBusTraceProviderPrivate::CreateEntryFromAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 35 · function

```
TSharedPtr<FAudioBusDashboardEntry> UE::Audio::Insights::FAudioBusTraceProviderPrivate::CreateEntryFromAsset(const FString & InAssetPath,const TObjectPtr<UAudioBus> InAudioBus)
```

AST · строки 35–48

```
37 Объявляет — TSharedPtr<FAudioBusDashboardEntry> Entry = MakeShared<FAudioBusDashboardEntry>();
39 Записывает в Entry->Timestamp значение FPlatformTime::Seconds() - GStartTime
40 Записывает в Entry->AudioBusId значение InAudioBus ? InAudioBus->GetUniqueID() : INDEX_NONE
42 Записывает в Entry->Name значение InAssetPath
44 Записывает в Entry->AudioMeterInfo->NumChannels значение InAudioBus ? InAudioBus->GetNumChannels() : 0
45 Записывает в Entry->AudioBusType значение EAudioBusType::AssetBased
47 Возвращает Entry
```

<a id="sym-99670"></a>

## UE::Audio::Insights::FAudioBusTraceProviderPrivate::ApplyAssetToEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 51 · function

```
bool UE::Audio::Insights::FAudioBusTraceProviderPrivate::ApplyAssetToEntry(TSharedPtr<FAudioBusDashboardEntry> & InOutEntry,const FString & InAssetPath,const TObjectPtr<UAudioBus> InAudioBus)
```

AST · строки 51–73

```
53 Если (!InOutEntry.IsValid())
55   Записывает в InOutEntry значение CreateEntryFromAsset(InAssetPath, InAudioBus)
56   Возвращает false
59 Если (InOutEntry->Name == InAssetPath)
61   Возвращает false
64 Записывает в InOutEntry->Name значение InAssetPath
65 Записывает в InOutEntry->AudioBusType значение EAudioBusType::AssetBased
67 Если (InOutEntry->AudioMeterInfo->NumChannels == 0 && InAudioBus)
69   Записывает в InOutEntry->AudioMeterInfo->NumChannels значение InAudioBus->GetNumChannels()
72 Возвращает true
```

<a id="sym-99671"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::FAudioBusTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 77 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::FAudioBusTraceProvider()
```

AST · строки 77–85

```
78 Инициализирует — : TDeviceDataMapTraceProvider<uint32, TSharedPtr<FAudioBusDashboardEntry>>(GetName_Static())
80 Ветка препроцессора — #if WITH_EDITOR
81   Вызывает AudioBusAssetProvider.OnAssetAdded.BindRaw(this, &FAudioBusTraceProvider::HandleOnAudioBusAssetAdded)
82   Вызывает AudioBusAssetProvider.OnAssetRemoved.BindRaw(this, &FAudioBusTraceProvider::HandleOnAudioBusAssetRemoved)
83   Вызывает AudioBusAssetProvider.OnAssetListUpdated.BindRaw(this, &FAudioBusTraceProvider::HandleOnAudioBusAssetListUpdated)
```

<a id="sym-99672"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::~FAudioBusTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 87 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::~FAudioBusTraceProvider()
```

AST · строки 87–94

```
89 Ветка препроцессора — #if WITH_EDITOR
90   Вызывает AudioBusAssetProvider.OnAssetAdded.Unbind()
91   Вызывает AudioBusAssetProvider.OnAssetRemoved.Unbind()
92   Вызывает AudioBusAssetProvider.OnAssetListUpdated.Unbind()
```

<a id="sym-99673"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 96 · function

```
FName UE::Audio::Insights::FAudioBusTraceProvider::GetName_Static()
```

AST · строки 96–100

```
98 Объявляет — static const FLazyName AudioBusTraceProviderName = "AudioBusProvider";
99 Возвращает AudioBusTraceProviderName
```

<a id="sym-99674"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 102 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 102–194

```
104 Операция — class FAudioBusTraceAnalyzer : public FTraceAnalyzerBase { public: FAudioBusTraceAnalyzer(TSharedRef<FAudioBusTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_Start, "Audio", "AudioBusStart"); Builder.RouteEvent(RouteId_HasActivity, "Audio", "AudioBusHasActivity"); Builder.RouteEvent(RouteId_EnvelopeFollowerEnabled, "Audio", "AudioBusEnvelopeFollowerEnabled"); Builder.RouteEvent(RouteId_EnvelopeValues, "Audio", "AudioBusEnvelopeValues"); Builder.RouteEvent(RouteId_Stop, "Audio", "AudioBusStop"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FAudioBusTraceAnalyzer")); FAudioBusMessages& Messages = GetProvider<FAudioBusTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_Start: { CacheMessage<FAudioBusStartMessage>(Context, Messages.StartMessages); break; } case RouteId_HasActivity: { CacheMessage<FAudioBusHasActivityMessage>(Context, Messages.HasActivityMessages); break; } case RouteId_EnvelopeFollowerEnabled: { CacheMessage<FAudioBusEnvelopeFollowerEnabledMessage>(Context, Messages.EnvelopeFollowerEnabledMessages); break; } case RouteId_EnvelopeValues: { CacheMessage<FAudioBusEnvelopeValuesMessage>(Context, Messages.EnvelopeValuesMessages); break; } case RouteId_Stop: { CacheMessage<FAudioBusStopMessage>(Context, Messages.StopMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_Start, RouteId_HasActivity, RouteId_EnvelopeFollowerEnabled, RouteId_EnvelopeValues, RouteId_Stop }; TraceServices::IAnalysisSession& Session; }
193 Возвращает new FAudioBusTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-99675"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::FAudioBusTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 107 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::FAudioBusTraceAnalyzer(TSharedRef<FAudioBusTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 107–111

```
108 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
110 Пустое тело функции.
```

<a id="sym-99676"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 113 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 113–124

```
115 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
117 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
119 Вызывает Builder.RouteEvent(RouteId_Start, "Audio", "AudioBusStart")
120 Вызывает Builder.RouteEvent(RouteId_HasActivity, "Audio", "AudioBusHasActivity")
121 Вызывает Builder.RouteEvent(RouteId_EnvelopeFollowerEnabled, "Audio", "AudioBusEnvelopeFollowerEnabled")
122 Вызывает Builder.RouteEvent(RouteId_EnvelopeValues, "Audio", "AudioBusEnvelopeValues")
123 Вызывает Builder.RouteEvent(RouteId_Stop, "Audio", "AudioBusStop")
```

<a id="sym-99677"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 126 · function

```
bool UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer::FAudioBusTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 126–178

```
128 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAudioBusTraceAnalyzer"))
130 Объявляет — FAudioBusMessages& Messages = GetProvider<FAudioBusTraceProvider>().TraceMessages;
132 Выбор ветви — switch (RouteId)
134   Ветка RouteId_Start
136     Вызывает CacheMessage<FAudioBusStartMessage>(Context, Messages.StartMessages)
137     Выходит из ближайшего цикла или switch — break;
140   Ветка RouteId_HasActivity
142     Вызывает CacheMessage<FAudioBusHasActivityMessage>(Context, Messages.HasActivityMessages)
143     Выходит из ближайшего цикла или switch — break;
146   Ветка RouteId_EnvelopeFollowerEnabled
148     Вызывает CacheMessage<FAudioBusEnvelopeFollowerEnabledMessage>(Context, Messages.EnvelopeFollowerEnabledMessages)
149     Выходит из ближайшего цикла или switch — break;
152   Ветка RouteId_EnvelopeValues
154     Вызывает CacheMessage<FAudioBusEnvelopeValuesMessage>(Context, Messages.EnvelopeValuesMessages)
155     Выходит из ближайшего цикла или switch — break;
158   Ветка RouteId_Stop
160     Вызывает CacheMessage<FAudioBusStopMessage>(Context, Messages.StopMessages)
161     Выходит из ближайшего цикла или switch — break;
164   Ветка default
166     Возвращает OnEventFailure(RouteId, Style, Context)
170 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
173 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
174 Вызывает Session.UpdateDurationSeconds(Timestamp)
177 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99678"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 196 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTraceChannelsEnabled()
```

AST · строки 196–204

```
198 Вызывает FTraceProviderBase::OnTraceChannelsEnabled()
200 Ветка препроцессора — #if WITH_EDITOR
201   Вызывает AudioBusAssetProvider.RequestEntriesUpdate()
202   Вызывает OnAudioBusListUpdated.ExecuteIfBound()
```

<a id="sym-99679"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 206 · function

```
bool UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages()
```

AST с фрагментами · строки 206–328

```
209 Объявляет — auto CreateEntry = [this](const FAudioBusMessageBase& Msg) { TSharedPtr<FAudioBusDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.AudioBusId, [&ToReturn, &Msg](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = Msg.AudioBusId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; }); return ToReturn; };
229 Объявляет — auto GetEntry = [this](const FAudioBusMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, Msg.AudioBusId); };
235 Вызывает ProcessMessageQueue<FAudioBusStartMessage>(TraceMessages.StartMessages, CreateEntry, [this](const FAudioBusStartMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry) { if (OutEntry) { FAudioBusDashboardEntry& EntryRef = *OutEntry->Get(); if (EntryRef.Name.IsEmpty()) { EntryRef.Name = Msg.Name; } if (EntryRef.AudioMeterInfo->NumChannels == 0) { EntryRef.AudioMeterInfo->NumChannels = Msg.NumChannels; } if (EntryRef.AudioBusType == EAudioBusType::None) { EntryRef.AudioBusType = Msg.AudioBusType; } OnAudioBusStarted.ExecuteIfBound(Msg.AudioBusId); } })
261 Вызывает ProcessMessageQueue<FAudioBusHasActivityMessage>(TraceMessages.HasActivityMessages, GetEntry, [this](const FAudioBusHasActivityMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry) { if (OutEntry) { FAudioBusDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bHasActivity = Msg.bHasActivity; EntryRef.Timestamp = Msg.Timestamp; } })
272 Вызывает ProcessMessageQueue<FAudioBusEnvelopeFollowerEnabledMessage>(TraceMessages.EnvelopeFollowerEnabledMessages, GetEntry, [this](const FAudioBusEnvelopeFollowerEnabledMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry) { if (OutEntry) { FAudioBusDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bEnvelopeFollowerEnabled = Msg.bEnvelopeFollowerEnabled; EntryRef.Timestamp = Msg.Timestamp; } })
283 Вызывает ProcessMessageQueue<FAudioBusEnvelopeValuesMessage>(TraceMessages.EnvelopeValuesMessages, GetEntry, [this](const FAudioBusEnvelopeValuesMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry) { if (OutEntry) { FAudioBusDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.AudioMeterInfo->EnvelopeValues = Msg.EnvelopeValues; EntryRef.Timestamp = Msg.Timestamp; } })
295 Вызывает ProcessMessageQueue<FAudioBusStopMessage>(TraceMessages.StopMessages, GetEntry, [this](const FAudioBusStopMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry) { if (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp) { #if WITH_EDITOR // Turn off audio bus entry activity, do not remove it since we are in Editor mode. // We keep in the dashboard all registered audio bus assets from Content Browser FAudioBusDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bHasActivity = false; TArray<float>& EnvelopeValues = EntryRef.AudioMeterInfo->EnvelopeValues; FMemory::Memzero(EnvelopeValues.GetData(), EnvelopeValues.Num() * sizeof(float)); if (EntryRef.AudioBusType == EAudioBusType::CodeGenerated) #endif // WITH_EDITOR { OnAudioBusRemoved.ExecuteIfBound(Msg.AudioBusId); RemoveDeviceEntry(Msg.DeviceId, Msg.AudioBusId); } } })
319 Ветка препроцессора — #if WITH_EDITOR
320   Если (bAssetsUpdated)
322     Вызывает OnAudioBusListUpdated.ExecuteIfBound()
323     Записывает в bAssetsUpdated значение false
327 Возвращает true
```

<a id="sym-99680"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 210 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80202(const FAudioBusMessageBase& Msg)
```

Лямбда AST · строки 210–227

```
209 Захват лямбды — [this]
211 Объявляет — TSharedPtr<FAudioBusDashboardEntry>* ToReturn = nullptr;
213 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.AudioBusId, [&ToReturn, &Msg](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = Msg.AudioBusId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
226 Возвращает ToReturn
```

<a id="sym-99681"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80202::__anon869204c80302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 214 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80202::__anon869204c80302(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 214–224

```
213 Захват лямбды — [&ToReturn, &Msg]
215 Если (!Entry.IsValid())
217   Записывает в Entry значение MakeShared<FAudioBusDashboardEntry>()
218   Записывает в Entry->AudioBusId значение Msg.AudioBusId
221 Записывает в Entry->Timestamp значение Msg.Timestamp
223 Записывает в ToReturn значение &Entry
```

<a id="sym-99682"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 230 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80402(const FAudioBusMessageBase& Msg)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [this]
231 Возвращает FindDeviceEntry(Msg.DeviceId, Msg.AudioBusId)
```

<a id="sym-99683"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 237 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80502(const FAudioBusStartMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry)
```

Лямбда AST · строки 237–259

```
236 Захват лямбды — [this]
238 Если (OutEntry)
240   Объявляет — FAudioBusDashboardEntry& EntryRef = *OutEntry->Get();
242   Если (EntryRef.Name.IsEmpty())
244     Записывает в EntryRef.Name значение Msg.Name
247   Если (EntryRef.AudioMeterInfo->NumChannels == 0)
249     Записывает в EntryRef.AudioMeterInfo->NumChannels значение Msg.NumChannels
252   Если (EntryRef.AudioBusType == EAudioBusType::None)
254     Записывает в EntryRef.AudioBusType значение Msg.AudioBusType
257   Вызывает OnAudioBusStarted.ExecuteIfBound(Msg.AudioBusId)
```

<a id="sym-99684"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 263 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80602(const FAudioBusHasActivityMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry)
```

Лямбда AST · строки 263–270

```
262 Захват лямбды — [this]
264 Если (OutEntry)
266   Объявляет — FAudioBusDashboardEntry& EntryRef = *OutEntry->Get();
267   Записывает в EntryRef.bHasActivity значение Msg.bHasActivity
268   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-99685"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 274 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80702(const FAudioBusEnvelopeFollowerEnabledMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry)
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [this]
275 Если (OutEntry)
277   Объявляет — FAudioBusDashboardEntry& EntryRef = *OutEntry->Get();
278   Записывает в EntryRef.bEnvelopeFollowerEnabled значение Msg.bEnvelopeFollowerEnabled
279   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-99686"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 285 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80802(const FAudioBusEnvelopeValuesMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry)
```

Лямбда AST · строки 285–293

```
284 Захват лямбды — [this]
286 Если (OutEntry)
288   Объявляет — FAudioBusDashboardEntry& EntryRef = *OutEntry->Get();
290   Записывает в EntryRef.AudioMeterInfo->EnvelopeValues значение Msg.EnvelopeValues
291   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-99687"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 297 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages::__anon869204c80902(const FAudioBusStopMessage& Msg, TSharedPtr<FAudioBusDashboardEntry>* OutEntry)
```

Лямбда AST с фрагментами · строки 297–317

```
296 Захват лямбды — [this]
298 Если (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp)
300   Ветка препроцессора — #if WITH_EDITOR
303     Объявляет — FAudioBusDashboardEntry& EntryRef = *OutEntry->Get();
305     Записывает в EntryRef.bHasActivity значение false
307     Объявляет — TArray<float>& EnvelopeValues = EntryRef.AudioMeterInfo->EnvelopeValues;
308     Вызывает FMemory::Memzero(EnvelopeValues.GetData(), EnvelopeValues.Num() * sizeof(float))
310     Если (EntryRef.AudioBusType == EAudioBusType::CodeGenerated)
310       Операция — 
313   Вызывает OnAudioBusRemoved.ExecuteIfBound(Msg.AudioBusId)
314   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.AudioBusId)
```

<a id="sym-99688"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::RequestEntriesUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 331 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::RequestEntriesUpdate()
```

Передаёт управление AudioBusAssetProvider.RequestEntriesUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает AudioBusAssetProvider.RequestEntriesUpdate()
```

<a id="sym-99689"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 336 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetAdded(const FString & InAssetPath)
```

AST · строки 336–358

```
338 Объявляет — using namespace FAudioBusTraceProviderPrivate;
340 Объявляет — const TObjectPtr<UAudioBus> AudioBus = ResolveAudioBusFromPath(InAssetPath);
341 Если (AudioBus == nullptr)
343   Вызывает UE_LOG(LogAudioInsights, Verbose, TEXT("HandleOnAudioBusAssetAdded: failed to resolve UAudioBus from path '%s'"), *InAssetPath)
344   Завершает вызов без значения
347 Объявляет — const uint32 AudioBusId = AudioBus->GetUniqueID();
348 Объявляет — const bool bUpgraded = ApplyAssetEntryToAllDevices(InAssetPath, AudioBus, AudioBusId);
350 Операция — ++LastUpdateId
351 Вызывает OnAudioBusAdded.ExecuteIfBound(AudioBusId)
352 Записывает в bAssetsUpdated значение true
354 Если (bUpgraded)
356   Вызывает OnAudioBusNameResolved.Broadcast(AudioBusId)
```

<a id="sym-99690"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 360 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetRemoved(const FString & InAssetPath)
```

AST · строки 360–401

```
362 Объявляет — const FAudioDeviceManager* const DeviceManager = FAudioDeviceManager::Get();
363 Если (DeviceManager == nullptr)
365   Завершает вызов без значения
369 Перебор — for (const FAudioDevice* AudioDevice : DeviceManager->GetAudioDevices())
371   Если (AudioDevice == nullptr)
373     Переходит к следующей итерации — continue;
376   Объявляет — const FDeviceData* const DeviceData = GetDeviceDataMap().Find(AudioDevice->DeviceID);
377   Если (DeviceData == nullptr)
379     Переходит к следующей итерации — continue;
382   Объявляет — uint32 AudioBusIdToRemove = INDEX_NONE;
383   Перебор — for (const FEntryPair& Pair : *DeviceData)
385     Если (Pair.Value.IsValid() && Pair.Value->Name == InAssetPath)
387       Записывает в AudioBusIdToRemove значение Pair.Key
388       Выходит из ближайшего цикла или switch — break;
392   Если (AudioBusIdToRemove != static_cast<uint32>(INDEX_NONE))
394     Вызывает RemoveDeviceEntry(AudioDevice->DeviceID, AudioBusIdToRemove)
396     Операция — ++LastUpdateId
397     Вызывает OnAudioBusRemoved.ExecuteIfBound(AudioBusIdToRemove)
398     Записывает в bAssetsUpdated значение true
```

<a id="sym-99691"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetListUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 403 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetListUpdated(const TArray<FString> & InAssetPaths)
```

AST · строки 403–426

```
405 Объявляет — using namespace FAudioBusTraceProviderPrivate;
407 Перебор — for (const FString& AssetPath : InAssetPaths)
409   Объявляет — const TObjectPtr<UAudioBus> AudioBus = ResolveAudioBusFromPath(AssetPath);
410   Если (AudioBus == nullptr)
412     Вызывает UE_LOG(LogAudioInsights, Verbose, TEXT("HandleOnAudioBusAssetListUpdated: failed to resolve UAudioBus from path '%s'"), *AssetPath)
413     Переходит к следующей итерации — continue;
416   Объявляет — const uint32 AudioBusId = AudioBus->GetUniqueID();
417   Объявляет — const bool bUpgraded = ApplyAssetEntryToAllDevices(AssetPath, AudioBus, AudioBusId);
418   Если (bUpgraded)
420     Вызывает OnAudioBusNameResolved.Broadcast(AudioBusId)
424 Операция — ++LastUpdateId
425 Записывает в bAssetsUpdated значение true
```

<a id="sym-99692"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 428 · function

```
bool UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices(const FString & InAssetPath,const TObjectPtr<UAudioBus> InAudioBus,const uint32 InAudioBusId)
```

AST · строки 428–457

```
430 Объявляет — using namespace FAudioBusTraceProviderPrivate;
432 Объявляет — const FAudioDeviceManager* const DeviceManager = FAudioDeviceManager::Get();
433 Если (DeviceManager == nullptr)
435   Возвращает false
438 Объявляет — bool bAnyEntryUpgraded = false;
440 Перебор — for (const FAudioDevice* const AudioDevice : DeviceManager->GetAudioDevices())
442   Если (AudioDevice == nullptr)
444     Переходит к следующей итерации — continue;
447   Вызывает UpdateDeviceEntry(AudioDevice->DeviceID, InAudioBusId, [&InAssetPath, &InAudioBus, &bAnyEntryUpgraded](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (ApplyAssetToEntry(Entry, InAssetPath, InAudioBus)) { bAnyEntryUpgraded = true; } })
456 Возвращает bAnyEntryUpgraded
```

<a id="sym-99693"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices::__anon869204c80a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 448 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices::__anon869204c80a02(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 448–453

```
447 Захват лямбды — [&InAssetPath, &InAudioBus, &bAnyEntryUpgraded]
449 Если (ApplyAssetToEntry(Entry, InAssetPath, InAudioBus))
451   Записывает в bAnyEntryUpgraded значение true
```

<a id="sym-99694"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 460 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 460–625

```
462 Объявляет — using namespace FAudioBusTraceProviderPrivate;
464 Вызывает DeviceDataMap.Empty()
468 Объявляет — constexpr double MaxLookbackTime = 2.0;
469 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
472 Объявляет — auto ProcessBusStartMessage = [this](const FAudioBusStartMessage& Msg) { UpdateDeviceEntry(Msg.DeviceId, Msg.AudioBusId, [&Msg](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = Msg.AudioBusId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->AudioBusType = Msg.AudioBusType; }); };
490 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
491 Вызывает CacheManager.IterateOverRange<FAudioBusStartMessage>(AudioBusMessageNames::Start, RangeCheckStart, TimeMarker, [&ProcessBusStartMessage](const FAudioBusStartMessage& AudioBusStartCachedMessage) { ProcessBusStartMessage(AudioBusStartCachedMessage); })
498 Объявляет — auto ProcessBusStopMessage = [this](const FAudioBusStopMessage& Msg) { auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.AudioBusId); if (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp) { RemoveDeviceEntry(Msg.DeviceId, Msg.AudioBusId); } };
508 Вызывает CacheManager.IterateOverRange<FAudioBusStopMessage>(AudioBusMessageNames::Stop, RangeCheckStart, TimeMarker, [&ProcessBusStopMessage](const FAudioBusStopMessage& AudioBusStopCachedMessage) { ProcessBusStopMessage(AudioBusStopCachedMessage); })
513 Объявляет — const FDeviceData* DeviceData = FindFilteredDeviceData();
514 Если (DeviceData)
517   Операция — struct CachedEntryInfo { TOptional<FAudioBusHasActivityMessage> HasActivityMessage; TOptional<FAudioBusEnvelopeFollowerEnabledMessage> EnvelopeFollowerEnabledMessage; TOptional<FAudioBusEnvelopeValuesMessage> EnvelopeValuesMessage; }
524   Объявляет — TArray<uint32> AudioBusIdArray;
525   Вызывает (*DeviceData).GenerateKeyArray(AudioBusIdArray)
527   Объявляет — TArray<CachedEntryInfo> CachedEntryInfos;
528   Вызывает CachedEntryInfos.SetNum(AudioBusIdArray.Num())
530   Вызывает ParallelFor(AudioBusIdArray.Num(), [&AudioBusIdArray, &CachedEntryInfos, &CacheManager, TimeMarker, this](const int32 Index) { const uint32 AudioBusId = AudioBusIdArray[Index]; // HasActivity const FAudioBusHasActivityMessage* FoundHasActivityCachedMessage = CacheManager.FindClosestMessage<FAudioBusHasActivityMessage>(AudioBusMessageNames::HasActivity, TimeMarker, AudioBusId); if (FoundHasActivityCachedMessage) { CachedEntryInfos[Index].HasActivityMessage = *FoundHasActivityCachedMessage; } // EnvelopeFollowerEnabled const FAudioBusEnvelopeFollowerEnabledMessage* FoundEnvelopeFollowerEnabledCachedMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeFollowerEnabledMessage>(AudioBusMessageNames::EnvelopeFollowerEnabled, TimeMarker, AudioBusId); if (FoundEnvelopeFollowerEnabledCachedMessage) { CachedEntryInfos[Index].EnvelopeFollowerEnabledMessage = *FoundEnvelopeFollowerEnabledCachedMessage; } // Envelope Values const FAudioBusEnvelopeValuesMessage* FoundEnvelopeValuesCachedMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, TimeMarker, AudioBusId); if (FoundEnvelopeValuesCachedMessage) { CachedEntryInfos[Index].EnvelopeValuesMessage = *FoundEnvelopeValuesCachedMessage; } })
557   Перебор — for (const CachedEntryInfo& CachedEntryInfo : CachedEntryInfos)
559     Если (CachedEntryInfo.HasActivityMessage.IsSet())
561       Объявляет — const FAudioBusHasActivityMessage& HasActivityMessage = CachedEntryInfo.HasActivityMessage.GetValue();
563       Вызывает UpdateDeviceEntry(HasActivityMessage.DeviceId, HasActivityMessage.AudioBusId, [&HasActivityMessage](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = HasActivityMessage.AudioBusId; } Entry->Timestamp = HasActivityMessage.Timestamp; Entry->bHasActivity = HasActivityMessage.bHasActivity; })
577     Если (CachedEntryInfo.EnvelopeFollowerEnabledMessage.IsSet())
579       Объявляет — const FAudioBusEnvelopeFollowerEnabledMessage& EnvelopeFollowerEnabledMessage = CachedEntryInfo.EnvelopeFollowerEnabledMessage.GetValue();
581       Вызывает UpdateDeviceEntry(EnvelopeFollowerEnabledMessage.DeviceId, EnvelopeFollowerEnabledMessage.AudioBusId, [&EnvelopeFollowerEnabledMessage](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = EnvelopeFollowerEnabledMessage.AudioBusId; } Entry->Timestamp = EnvelopeFollowerEnabledMessage.Timestamp; Entry->bEnvelopeFollowerEnabled = EnvelopeFollowerEnabledMessage.bEnvelopeFollowerEnabled; })
595     Если (CachedEntryInfo.EnvelopeValuesMessage.IsSet())
597       Объявляет — const FAudioBusEnvelopeValuesMessage& EnvelopeValuesMessage = CachedEntryInfo.EnvelopeValuesMessage.GetValue();
599       Вызывает UpdateDeviceEntry(EnvelopeValuesMessage.DeviceId, EnvelopeValuesMessage.AudioBusId, [&EnvelopeValuesMessage](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = EnvelopeValuesMessage.AudioBusId; } Entry->Timestamp = EnvelopeValuesMessage.Timestamp; Entry->AudioMeterInfo->NumChannels = EnvelopeValuesMessage.EnvelopeValues.Num(); Entry->AudioMeterInfo->EnvelopeValues = EnvelopeValuesMessage.EnvelopeValues; })
617 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
619 Ветка препроцессора — #if WITH_EDITOR
621   Вызывает AudioBusAssetProvider.RequestEntriesUpdate()
624 Вызывает OnTimeMarkerUpdated.ExecuteIfBound()
```

<a id="sym-99695"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 473 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80b02(const FAudioBusStartMessage& Msg)
```

Лямбда AST · строки 473–488

```
472 Захват лямбды — [this]
474 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.AudioBusId, [&Msg](TSharedPtr<FAudioBusDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FAudioBusDashboardEntry>(); Entry->AudioBusId = Msg.AudioBusId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->AudioBusType = Msg.AudioBusType; })
```

<a id="sym-99696"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80b02::__anon869204c80c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 475 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80b02::__anon869204c80c02(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 475–487

```
474 Захват лямбды — [&Msg]
476 Если (!Entry.IsValid())
478   Записывает в Entry значение MakeShared<FAudioBusDashboardEntry>()
479   Записывает в Entry->AudioBusId значение Msg.AudioBusId
482 Записывает в Entry->Timestamp значение Msg.Timestamp
484 Записывает в Entry->Name значение *Msg.Name
485 Записывает в Entry->AudioMeterInfo->NumChannels значение Msg.NumChannels
486 Записывает в Entry->AudioBusType значение Msg.AudioBusType
```

<a id="sym-99697"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 492 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80d02(const FAudioBusStartMessage& AudioBusStartCachedMessage)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [&ProcessBusStartMessage]
493 Вызывает ProcessBusStartMessage(AudioBusStartCachedMessage)
```

<a id="sym-99698"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 499 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80e02(const FAudioBusStopMessage& Msg)
```

Лямбда AST · строки 499–506

```
498 Захват лямбды — [this]
500 Объявляет — auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.AudioBusId);
502 Если (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp)
504   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.AudioBusId)
```

<a id="sym-99699"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 509 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c80f02(const FAudioBusStopMessage& AudioBusStopCachedMessage)
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — [&ProcessBusStopMessage]
510 Вызывает ProcessBusStopMessage(AudioBusStopCachedMessage)
```

<a id="sym-99700"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 531 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81002(const int32 Index)
```

Лямбда AST · строки 531–554

```
530 Захват лямбды — [&AudioBusIdArray, &CachedEntryInfos, &CacheManager, TimeMarker, this]
532 Объявляет — const uint32 AudioBusId = AudioBusIdArray[Index];
535 Объявляет — const FAudioBusHasActivityMessage* FoundHasActivityCachedMessage = CacheManager.FindClosestMessage<FAudioBusHasActivityMessage>(AudioBusMessageNames::HasActivity, TimeMarker, AudioBusId);
536 Если (FoundHasActivityCachedMessage)
538   Записывает в CachedEntryInfos[Index].HasActivityMessage значение *FoundHasActivityCachedMessage
542 Объявляет — const FAudioBusEnvelopeFollowerEnabledMessage* FoundEnvelopeFollowerEnabledCachedMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeFollowerEnabledMessage>(AudioBusMessageNames::EnvelopeFollowerEnabled, TimeMarker, AudioBusId);
543 Если (FoundEnvelopeFollowerEnabledCachedMessage)
545   Записывает в CachedEntryInfos[Index].EnvelopeFollowerEnabledMessage значение *FoundEnvelopeFollowerEnabledCachedMessage
549 Объявляет — const FAudioBusEnvelopeValuesMessage* FoundEnvelopeValuesCachedMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, TimeMarker, AudioBusId);
550 Если (FoundEnvelopeValuesCachedMessage)
552   Записывает в CachedEntryInfos[Index].EnvelopeValuesMessage значение *FoundEnvelopeValuesCachedMessage
```

<a id="sym-99701"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 564 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81102(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 564–574

```
563 Захват лямбды — [&HasActivityMessage]
565 Если (!Entry.IsValid())
567   Записывает в Entry значение MakeShared<FAudioBusDashboardEntry>()
568   Записывает в Entry->AudioBusId значение HasActivityMessage.AudioBusId
571 Записывает в Entry->Timestamp значение HasActivityMessage.Timestamp
573 Записывает в Entry->bHasActivity значение HasActivityMessage.bHasActivity
```

<a id="sym-99702"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 582 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81202(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 582–592

```
581 Захват лямбды — [&EnvelopeFollowerEnabledMessage]
583 Если (!Entry.IsValid())
585   Записывает в Entry значение MakeShared<FAudioBusDashboardEntry>()
586   Записывает в Entry->AudioBusId значение EnvelopeFollowerEnabledMessage.AudioBusId
589 Записывает в Entry->Timestamp значение EnvelopeFollowerEnabledMessage.Timestamp
591 Записывает в Entry->bEnvelopeFollowerEnabled значение EnvelopeFollowerEnabledMessage.bEnvelopeFollowerEnabled
```

<a id="sym-99703"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 600 · function

```
UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged::__anon869204c81302(TSharedPtr<FAudioBusDashboardEntry>& Entry)
```

Лямбда AST · строки 600–611

```
599 Захват лямбды — [&EnvelopeValuesMessage]
601 Если (!Entry.IsValid())
603   Записывает в Entry значение MakeShared<FAudioBusDashboardEntry>()
604   Записывает в Entry->AudioBusId значение EnvelopeValuesMessage.AudioBusId
607 Записывает в Entry->Timestamp значение EnvelopeValuesMessage.Timestamp
609 Записывает в Entry->AudioMeterInfo->NumChannels значение EnvelopeValuesMessage.EnvelopeValues.Num()
610 Записывает в Entry->AudioMeterInfo->EnvelopeValues значение EnvelopeValuesMessage.EnvelopeValues
```

<a id="sym-99704"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 628 · function

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTimeControlMethodReset()
```

AST · строки 628–632

```
630 Вызывает AudioBusAssetProvider.RequestEntriesUpdate()
631 Вызывает OnAudioBusListUpdated.ExecuteIfBound()
```

<a id="sym-99705"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::GetResolvedBusName

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.cpp, строка 634 · function

```
FString UE::Audio::Insights::FAudioBusTraceProvider::GetResolvedBusName(const::Audio::FDeviceId InDeviceId,const uint32 InAudioBusId,const FString & InFallbackName) const
```

AST · строки 634–643

```
636 Объявляет — const TSharedPtr<FAudioBusDashboardEntry>* const FoundEntry = FindDeviceEntry(InDeviceId, InAudioBusId);
637 Если (FoundEntry && FoundEntry->IsValid() && !(*FoundEntry)->Name.IsEmpty())
639   Возвращает (*FoundEntry)->Name
642 Возвращает InFallbackName
```

<a id="sym-99706"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::FAudioBusTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 19 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::FAudioBusTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99671)

<a id="sym-99707"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::~FAudioBusTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 20 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::~FAudioBusTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99672)

<a id="sym-99708"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 22 · prototype

```
FName UE::Audio::Insights::FAudioBusTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0100.md#sym-99673)

<a id="sym-99709"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 24 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FAudioBusTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99674)

<a id="sym-99710"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::RequestEntriesUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 26 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::RequestEntriesUpdate()
```

[Разбор связанной реализации](symbols-0100.md#sym-99688)

<a id="sym-99711"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 28 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE_OneParam(FOnAudioBusChanged,const uint32)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioBusChanged,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-99712"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 33 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE(FOnAudioBusListUpdated)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioBusListUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-99713"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 36 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_DELEGATE(FOnTimeMarkerUpdated)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimeMarkerUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-99714"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 40 · prototype

```
UE::Audio::Insights::FAudioBusTraceProvider::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAudioBusNameResolved,uint32)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioBusNameResolved,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-99715"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::GetResolvedBusName

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 43 · prototype

```
FString UE::Audio::Insights::FAudioBusTraceProvider::GetResolvedBusName(const::Audio::FDeviceId InDeviceId,const uint32 InAudioBusId,const FString & InFallbackName) const
```

[Разбор связанной реализации](symbols-0100.md#sym-99705)

<a id="sym-99716"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 47 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTraceChannelsEnabled()
```

[Разбор связанной реализации](symbols-0100.md#sym-99678)

<a id="sym-99717"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 50 · prototype

```
bool UE::Audio::Insights::FAudioBusTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99679)

<a id="sym-99718"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 53 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0100.md#sym-99704)

<a id="sym-99719"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 55 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetAdded(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0100.md#sym-99689)

<a id="sym-99720"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 56 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetRemoved(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0100.md#sym-99690)

<a id="sym-99721"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetListUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 57 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::HandleOnAudioBusAssetListUpdated(const TArray<FString> & InAssetPaths)
```

[Разбор связанной реализации](symbols-0100.md#sym-99691)

<a id="sym-99722"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 60 · prototype

```
bool UE::Audio::Insights::FAudioBusTraceProvider::ApplyAssetEntryToAllDevices(const FString & InAssetPath,const TObjectPtr<UAudioBus> InAudioBus,const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-0100.md#sym-99692)

Комментарий исходника

```
Returns true if any existing entry's Name was upgraded to InAssetPath.
```

<a id="sym-99723"></a>

## UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioBusTraceProvider.h, строка 63 · prototype

```
void UE::Audio::Insights::FAudioBusTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99694)

<a id="sym-99724"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::FAudioEventLogTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 22 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::FAudioEventLogTraceProvider()
```

AST · строки 22–27

```
23 Инициализирует — : TDeviceDataMapTraceProvider<uint32, TSharedPtr<FAudioEventLogDashboardEntry>>(GetName_Static())
25 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
26 Вызывает CacheManager.OnChunkOverwritten.AddRaw(this, &FAudioEventLogTraceProvider::OnCacheChunkOverwritten)
```

<a id="sym-99725"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::~FAudioEventLogTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 29 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::~FAudioEventLogTraceProvider()
```

AST · строки 29–36

```
31 Если (FModuleManager::Get().IsModuleLoaded("AudioInsights"))
33   Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
34   Вызывает CacheManager.OnChunkOverwritten.RemoveAll(this)
```

<a id="sym-99726"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 38 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 38–113

```
40 Операция — class FAudioEventLogTraceAnalyzer : public FTraceAnalyzerBase { public: FAudioEventLogTraceAnalyzer(TSharedRef<FAudioEventLogTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_EventLog, "Audio", "EventLog"); Builder.RouteEvent(RouteId_SoundStart, "Audio", "SoundStart"); Builder.RouteEvent(RouteId_SoundStop, "Audio", "SoundStop"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FAudioEventLogTraceAnalyzer")); FAudioEventLogMessages& Messages = GetProvider<FAudioEventLogTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_EventLog: case RouteId_SoundStart: case RouteId_SoundStop: { CacheMessage<FAudioEventLogMessage>(Context, Messages.AudioEventLogMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } protected: virtual bool ShouldProcessNewEvents() const override { return GetProvider<FAudioEventLogTraceProvider>().GetMessageCacheAndProcessingStatus() != ECacheAndProcess::None; } private: enum : uint16 { RouteId_EventLog, RouteId_SoundStart, RouteId_SoundStop }; TraceServices::IAnalysisSession& Session; }
107 Вызывает PlayOrderToActorInfoMap.Empty()
109 Записывает в CacheStartTimestamp значение 0.0
110 Записывает в bCacheChunksUpdated значение false
112 Возвращает new FAudioEventLogTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-99727"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::FAudioEventLogTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 43 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::FAudioEventLogTraceAnalyzer(TSharedRef<FAudioEventLogTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 43–47

```
44 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
46 Пустое тело функции.
```

<a id="sym-99728"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 49 · function

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 49–57

```
51 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
53 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
54 Вызывает Builder.RouteEvent(RouteId_EventLog, "Audio", "EventLog")
55 Вызывает Builder.RouteEvent(RouteId_SoundStart, "Audio", "SoundStart")
56 Вызывает Builder.RouteEvent(RouteId_SoundStop, "Audio", "SoundStop")
```

<a id="sym-99729"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 59 · function

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 59–88

```
61 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAudioEventLogTraceAnalyzer"))
63 Объявляет — FAudioEventLogMessages& Messages = GetProvider<FAudioEventLogTraceProvider>().TraceMessages;
64 Выбор ветви — switch (RouteId)
66   Ветка RouteId_EventLog
67   Ветка RouteId_SoundStart
68   Ветка RouteId_SoundStop
70     Вызывает CacheMessage<FAudioEventLogMessage>(Context, Messages.AudioEventLogMessages)
71     Выходит из ближайшего цикла или switch — break;
74   Ветка default
76     Возвращает OnEventFailure(RouteId, Style, Context)
80 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
83 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
84 Вызывает Session.UpdateDurationSeconds(Timestamp)
87 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99730"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::ShouldProcessNewEvents

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 91 · function

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer::FAudioEventLogTraceAnalyzer::ShouldProcessNewEvents() const
```

AST · строки 91–94

```
93 Возвращает GetProvider<FAudioEventLogTraceProvider>().GetMessageCacheAndProcessingStatus() != ECacheAndProcess::None
```

<a id="sym-99731"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 115 · function

```
FName UE::Audio::Insights::FAudioEventLogTraceProvider::GetName_Static()
```

AST · строки 115–118

```
117 Возвращает "AudioEventLogProvider"
```

<a id="sym-99732"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::IsMessageProcessingPaused

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 120 · function

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::IsMessageProcessingPaused() const
```

AST · строки 120–123

```
122 Возвращает GetMessageCacheAndProcessingStatus() == ECacheAndProcess::None
```

<a id="sym-99733"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 125 · function

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages()
```

AST · строки 125–157

```
127 Объявляет — auto AddEntryFunc = [this](const FAudioEventLogMessage& Msg) { TSharedPtr<FAudioEventLogDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.MessageID, [&ToReturn, &Msg, this](TSharedPtr<FAudioEventLogDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = CreateNewEntry(Msg); } else { #if WITH_EDITOR UE_LOGF(LogAudioInsights, Warning, "Duplicate entry processed inside FAudioEventLogTraceProvider - each entry should be unique"); #endif // WITH_EDITOR Entry->Timestamp = Msg.Timestamp; } ToReturn = &Entry; }); return ToReturn; };
150 Вызывает ProcessMessageQueue<FAudioEventLogMessage>(TraceMessages.AudioEventLogMessages, AddEntryFunc, [](const FAudioEventLogMessage& Msg, TSharedPtr<FAudioEventLogDashboardEntry>* OutEntry) { // Do nothing })
156 Возвращает true
```

<a id="sym-99734"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 128 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220202(const FAudioEventLogMessage& Msg)
```

Лямбда AST · строки 128–148

```
127 Захват лямбды — [this]
129 Объявляет — TSharedPtr<FAudioEventLogDashboardEntry>* ToReturn = nullptr;
130 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.MessageID, [&ToReturn, &Msg, this](TSharedPtr<FAudioEventLogDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = CreateNewEntry(Msg); } else { #if WITH_EDITOR UE_LOGF(LogAudioInsights, Warning, "Duplicate entry processed inside FAudioEventLogTraceProvider - each entry should be unique"); #endif // WITH_EDITOR Entry->Timestamp = Msg.Timestamp; } ToReturn = &Entry; })
147 Возвращает ToReturn
```

<a id="sym-99735"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220202::__anon682e22220302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 131 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220202::__anon682e22220302(TSharedPtr<FAudioEventLogDashboardEntry>& Entry)
```

Лямбда AST · строки 131–145

```
130 Захват лямбды — [&ToReturn, &Msg, this]
132 Если (!Entry.IsValid())
134   Записывает в Entry значение CreateNewEntry(Msg)
136 Иначе
138   Ветка препроцессора — #if WITH_EDITOR
139     Вызывает UE_LOGF(LogAudioInsights, Warning, "Duplicate entry processed inside FAudioEventLogTraceProvider - each entry should be unique")
141   Записывает в Entry->Timestamp значение Msg.Timestamp
144 Записывает в ToReturn значение &Entry
```

<a id="sym-99736"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 152 · function

```
UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages::__anon682e22220402(const FAudioEventLogMessage& Msg, TSharedPtr<FAudioEventLogDashboardEntry>* OutEntry)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — []
152 Пустое тело функции.
```

<a id="sym-99737"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessManuallyUpdatedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 159 · function

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessManuallyUpdatedEntries()
```

AST · строки 159–220

```
161 Если (!bCacheChunksUpdated)
163   Возвращает false
166 Ветка препроцессора — #if !WITH_EDITOR
167   Если (!IAudioInsightsModule::IsLiveSession())
170     Записывает в bCacheChunksUpdated значение false
171     Возвращает false
176 Объявляет — const double AboutToBeDeletedTimestamp = GetAboutToBeDeletedFromCacheTimeThreshold();
178 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
180 Объявляет — const uint32 HalfNumChunks = CacheManager.GetNumChunks() / 2;
181 Вызывает ensure(HalfNumChunks > 0u)
182 Если (HalfNumChunks == 0u)
184   Возвращает false
187 Объявляет — bool bAnyEntriesRemoved = false;
188 Перебор — for (auto& [DeviceID, MessageIDToDashboardEntryMap] : DeviceDataMap)
190   Объявляет — TArray<uint32> MessagesToRemove;
191   Вызывает MessagesToRemove.Reserve(MessageIDToDashboardEntryMap.Num() / HalfNumChunks)
193   Перебор — for (auto& [MessageID, DashboardEntry] : MessageIDToDashboardEntryMap)
195     Если (DashboardEntry->Timestamp < CacheStartTimestamp)
197       Вызывает MessagesToRemove.Add(MessageID)
199     Иначе
199       Если (DashboardEntry->Timestamp <= AboutToBeDeletedTimestamp)
201         Записывает в DashboardEntry->CachedState значение EAudioEventCacheState::NextToBeDeleted
202         Записывает в DashboardEntry->bCacheStatusIsDirty значение true
204       Иначе
206         Выходит из ближайшего цикла или switch — break;
210   Перебор — for (const uint32 MessageID : MessagesToRemove)
212     Вызывает MessageIDToDashboardEntryMap.Remove(MessageID)
215   Записывает в bAnyEntriesRemoved значение bAnyEntriesRemoved || MessagesToRemove.Num() > 0
218 Записывает в bCacheChunksUpdated значение false
219 Возвращает bAnyEntriesRemoved
```

<a id="sym-99738"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::CreateNewEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 222 · function

```
TSharedPtr<FAudioEventLogDashboardEntry> UE::Audio::Insights::FAudioEventLogTraceProvider::CreateNewEntry(const FAudioEventLogMessage & Msg)
```

AST · строки 222–271

```
224 Объявляет — TSharedPtr<FAudioEventLogDashboardEntry> Entry = MakeShared<FAudioEventLogDashboardEntry>();
226 Записывает в Entry->MessageID значение Msg.MessageID
227 Записывает в Entry->DeviceId значение Msg.DeviceId
228 Записывает в Entry->Timestamp значение Msg.Timestamp
229 Записывает в Entry->PlayOrder значение Msg.PlayOrder
230 Записывает в Entry->CategoryName значение Msg.CategoryName
231 Записывает в Entry->Category значение Msg.CategoryType
232 Записывает в Entry->EventName значение Msg.EventName
233 Записывает в Entry->Name значение Msg.AssetPath
237 Если (Msg.ActorLabel.IsEmpty())
239   Если (const FActorInformation* FoundActorInfo = PlayOrderToActorInfoMap.Find(Entry->PlayOrder))
241     Записывает в Entry->ActorLabel значение *FoundActorInfo->ActorLabel
242     Записывает в Entry->AudioComponentName значение FoundActorInfo->AudioComponentName
243     Ветка препроцессора — #if WITH_EDITOR
244       Записывает в Entry->ActorIconName значение FoundActorInfo->ActorIconName
245       Ветка препроцессора — #else
246         Записывает в Entry->ActorIconName значение NAME_None
249   Иначе
251     Записывает в Entry->ActorLabel значение LOCTEXT("AudioEventLog_None", "None").ToString()
252     Записывает в Entry->ActorIconName значение NAME_None
255 Иначе
257   Записывает в Entry->ActorLabel значение Msg.ActorLabel
258   Записывает в Entry->AudioComponentName значение Msg.AudioComponentName
260   Ветка препроцессора — #if WITH_EDITOR
261     Записывает в Entry->ActorIconName значение FName(Msg.ActorIconName)
262     Ветка препроцессора — #else
263       Записывает в Entry->ActorIconName значение NAME_None
267   Вызывает PlayOrderToActorInfoMap.Add(Entry->PlayOrder, FActorInformation{ Msg.ActorLabel, FName(Msg.ActorIconName), Msg.AudioComponentName, Msg.DeviceId })
270 Возвращает Entry
```

<a id="sym-99739"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::OnCacheChunkOverwritten

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 273 · function

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::OnCacheChunkOverwritten(const double NewCacheStartTimestamp)
```

AST · строки 273–277

```
275 Записывает в CacheStartTimestamp значение NewCacheStartTimestamp
276 Записывает в bCacheChunksUpdated значение true
```

<a id="sym-99740"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::GetAboutToBeDeletedFromCacheTimeThreshold

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 279 · function

```
double UE::Audio::Insights::FAudioEventLogTraceProvider::GetAboutToBeDeletedFromCacheTimeThreshold() const
```

AST · строки 279–305

```
281 Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
283 Объявляет — constexpr int32 NumChunksDeletedAtOnce = 1;
285 Объявляет — const int32 NumUsedChunks = CacheManager.GetNumUsedChunks();
286 Объявляет — const int32 MaxNumChunks = CacheManager.GetNumChunks();
288 Вызывает ensure(MaxNumChunks > NumChunksDeletedAtOnce)
289 Если (MaxNumChunks <= NumChunksDeletedAtOnce)
291   Возвращает TNumericLimits<double>::Lowest()
295 Если (NumUsedChunks < (MaxNumChunks - NumChunksDeletedAtOnce))
297   Возвращает TNumericLimits<double>::Lowest()
300 Объявляет — const int32 BeingDeletedChunkIndex = NumUsedChunks - MaxNumChunks + NumChunksDeletedAtOnce - 1;
302 Объявляет — const FAudioCachedMessageChunk* const NextToBeDeletedChunk = BeingDeletedChunkIndex >= 0 ? CacheManager.GetChunk(BeingDeletedChunkIndex) : nullptr;
304 Возвращает NextToBeDeletedChunk ? NextToBeDeletedChunk->GetChunkTimeRangeEnd() : TNumericLimits<double>::Lowest()
```

<a id="sym-99741"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ClearActiveAudioDeviceEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.cpp, строка 307 · function

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::ClearActiveAudioDeviceEntries()
```

AST · строки 307–325

```
309 Ветка препроцессора — #if WITH_EDITOR
310   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
311   Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
312   Ветка препроцессора — #else
313     Объявляет — const ::Audio::FDeviceId AudioDeviceId = GetAudioDeviceIdFromDeviceDataMap();
316 Цикл — for (auto It = PlayOrderToActorInfoMap.CreateIterator(); It; ++It)
318   Если (It.Value().AudioDeviceId == AudioDeviceId)
320     Вызывает It.RemoveCurrent()
324 Вызывает Super::ClearActiveAudioDeviceEntries()
```

<a id="sym-99742"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::FAudioEventLogTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 14 · prototype

```
UE::Audio::Insights::FAudioEventLogTraceProvider::FAudioEventLogTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99724)

<a id="sym-99743"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::~FAudioEventLogTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 15 · prototype

```
UE::Audio::Insights::FAudioEventLogTraceProvider::~FAudioEventLogTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99725)

<a id="sym-99744"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 17 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FAudioEventLogTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99726)

<a id="sym-99745"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 19 · prototype

```
FName UE::Audio::Insights::FAudioEventLogTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0100.md#sym-99731)

<a id="sym-99746"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ClearActiveAudioDeviceEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 21 · prototype

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::ClearActiveAudioDeviceEntries()
```

[Разбор связанной реализации](symbols-0100.md#sym-99741)

<a id="sym-99747"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::IsMessageProcessingPaused

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 24 · prototype

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::IsMessageProcessingPaused() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99732)

<a id="sym-99748"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 25 · function

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::OnTraceChannelsEnabled()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-99749"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 28 · prototype

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99733)

<a id="sym-99750"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessManuallyUpdatedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 29 · prototype

```
bool UE::Audio::Insights::FAudioEventLogTraceProvider::ProcessManuallyUpdatedEntries()
```

[Разбор связанной реализации](symbols-0100.md#sym-99737)

<a id="sym-99751"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::CreateNewEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 31 · prototype

```
TSharedPtr<FAudioEventLogDashboardEntry> UE::Audio::Insights::FAudioEventLogTraceProvider::CreateNewEntry(const FAudioEventLogMessage & Msg)
```

[Разбор связанной реализации](symbols-0100.md#sym-99738)

<a id="sym-99752"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::OnCacheChunkOverwritten

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 33 · prototype

```
void UE::Audio::Insights::FAudioEventLogTraceProvider::OnCacheChunkOverwritten(const double NewCacheStartTimestamp)
```

[Разбор связанной реализации](symbols-0100.md#sym-99739)

<a id="sym-99753"></a>

## UE::Audio::Insights::FAudioEventLogTraceProvider::GetAboutToBeDeletedFromCacheTimeThreshold

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioEventLogTraceProvider.h, строка 34 · prototype

```
double UE::Audio::Insights::FAudioEventLogTraceProvider::GetAboutToBeDeletedFromCacheTimeThreshold() const
```

[Разбор связанной реализации](symbols-0100.md#sym-99740)

<a id="sym-99754"></a>

## UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_FourParams

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioMeterProvider.h, строка 23 · prototype

```
UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_FourParams(FOnAddAudioMeter,const uint32,const TSharedRef<FAudioMeterInfo> &,const FText &,const FSlateColor &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddAudioMeter,const uint32,const TSharedRef<FAudioMeterInfo> &,const FText &,const FSlateColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-99755"></a>

## UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioMeterProvider.h, строка 26 · prototype

```
UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_OneParam(FOnRemoveAudioMeter,const uint32)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRemoveAudioMeter,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-99756"></a>

## UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_ThreeParams

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/AudioMeterProvider.h, строка 29 · prototype

```
UE::Audio::Insights::FAudioMeterProvider::DECLARE_DELEGATE_ThreeParams(FOnUpdateAudioMeterInfo,const uint32,const TSharedRef<FAudioMeterInfo> &,const FText &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateAudioMeterInfo,const uint32,const TSharedRef<FAudioMeterInfo> &,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-99757"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 11 · function

```
FName UE::Audio::Insights::FOutputMeterTraceProvider::GetName_Static()
```

AST · строки 11–14

```
13 Возвращает "OutputMeterProvider"
```

<a id="sym-99758"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 16 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 16–100

```
18 Операция — class FOutputMeterTraceAnalyzer : public FTraceAnalyzerBase { public: FOutputMeterTraceAnalyzer(TSharedRef<FOutputMeterTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_MainSubmixLoaded, "Audio", "MainSubmixLoaded"); Builder.RouteEvent(RouteId_MainSubmixAlivePing, "Audio", "MainSubmixAlivePing"); Builder.RouteEvent(RouteId_TruePeakMaxValue, "Audio", "MainSubmixTruePeakMaxValue"); Builder.RouteEvent(RouteId_LKFSValues, "Audio", "MainSubmixLKFSValues"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FOutputMeterTraceAnalyzer")); FOutputMeterMessages& Messages = GetProvider<FOutputMeterTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_MainSubmixLoaded: { CacheMessage<FOutputMeterMainSubmixLoadedMessage>(Context, Messages.MainSubmixLoadedMessages); break; } case RouteId_MainSubmixAlivePing: { CacheMessage<FOutputMeterMainSubmixAlivePingMessage>(Context, Messages.MainSubmixAlivePingMessages); break; } case RouteId_TruePeakMaxValue: { CacheMessage<FOutputMeterTruePeakMessage>(Context, Messages.TruePeakMessages); break; } case RouteId_LKFSValues: { CacheMessage<FOutputMeterLKFSValuesMessage>(Context, Messages.LKFSValuesMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_MainSubmixLoaded, RouteId_MainSubmixAlivePing, RouteId_TruePeakMaxValue, RouteId_LKFSValues }; TraceServices::IAnalysisSession& Session; }
99 Возвращает new FOutputMeterTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-99759"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::FOutputMeterTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 21 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::FOutputMeterTraceAnalyzer(TSharedRef<FOutputMeterTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 21–25

```
22 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
24 Пустое тело функции.
```

<a id="sym-99760"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 27 · function

```
void UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 27–37

```
29 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
31 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
33 Вызывает Builder.RouteEvent(RouteId_MainSubmixLoaded, "Audio", "MainSubmixLoaded")
34 Вызывает Builder.RouteEvent(RouteId_MainSubmixAlivePing, "Audio", "MainSubmixAlivePing")
35 Вызывает Builder.RouteEvent(RouteId_TruePeakMaxValue, "Audio", "MainSubmixTruePeakMaxValue")
36 Вызывает Builder.RouteEvent(RouteId_LKFSValues, "Audio", "MainSubmixLKFSValues")
```

<a id="sym-99761"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 39 · function

```
bool UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer::FOutputMeterTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 39–85

```
41 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FOutputMeterTraceAnalyzer"))
43 Объявляет — FOutputMeterMessages& Messages = GetProvider<FOutputMeterTraceProvider>().TraceMessages;
45 Выбор ветви — switch (RouteId)
47   Ветка RouteId_MainSubmixLoaded
49     Вызывает CacheMessage<FOutputMeterMainSubmixLoadedMessage>(Context, Messages.MainSubmixLoadedMessages)
50     Выходит из ближайшего цикла или switch — break;
53   Ветка RouteId_MainSubmixAlivePing
55     Вызывает CacheMessage<FOutputMeterMainSubmixAlivePingMessage>(Context, Messages.MainSubmixAlivePingMessages)
56     Выходит из ближайшего цикла или switch — break;
59   Ветка RouteId_TruePeakMaxValue
61     Вызывает CacheMessage<FOutputMeterTruePeakMessage>(Context, Messages.TruePeakMessages)
62     Выходит из ближайшего цикла или switch — break;
65   Ветка RouteId_LKFSValues
67     Вызывает CacheMessage<FOutputMeterLKFSValuesMessage>(Context, Messages.LKFSValuesMessages)
68     Выходит из ближайшего цикла или switch — break;
71   Ветка default
73     Возвращает OnEventFailure(RouteId, Style, Context)
77 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
80 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
81 Вызывает Session.UpdateDurationSeconds(Timestamp)
84 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99762"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 102 · function

```
bool UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages()
```

AST · строки 102–158

```
104 Объявляет — auto GetOrCreateEntryFunc = [this](const FOutputMeterMessageBase& Msg) { TSharedPtr<FOutputMeterDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&ToReturn, &Msg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; }); return ToReturn; };
123 Вызывает ProcessMessageQueue<FOutputMeterMainSubmixLoadedMessage>(TraceMessages.MainSubmixLoadedMessages, GetOrCreateEntryFunc, [this](const FOutputMeterMainSubmixLoadedMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry) { })
128 Вызывает ProcessMessageQueue<FOutputMeterMainSubmixAlivePingMessage>(TraceMessages.MainSubmixAlivePingMessages, GetOrCreateEntryFunc, [this](const FOutputMeterMainSubmixAlivePingMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry) { })
133 Вызывает ProcessMessageQueue<FOutputMeterTruePeakMessage>(TraceMessages.TruePeakMessages, GetOrCreateEntryFunc, [this](const FOutputMeterTruePeakMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry) { if (OutEntry) { FOutputMeterDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.TruePeakMaxValueDb = Msg.TruePeakMaxValueDb; } })
143 Вызывает ProcessMessageQueue<FOutputMeterLKFSValuesMessage>(TraceMessages.LKFSValuesMessages, GetOrCreateEntryFunc, [this](const FOutputMeterLKFSValuesMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry) { if (OutEntry) { FOutputMeterDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.LongTermLoudness = Msg.LongTermLoudness; EntryRef.ShortTermLoudness = Msg.ShortTermLoudness; EntryRef.MomentaryLoudness = Msg.MomentaryLoudness; EntryRef.LoudnessRangeLowerBound = Msg.LoudnessRangeLowerBound; EntryRef.LoudnessRangeUpperBound = Msg.LoudnessRangeUpperBound; } })
157 Возвращает true
```

<a id="sym-99763"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 105 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0202(const FOutputMeterMessageBase& Msg)
```

Лямбда AST · строки 105–121

```
104 Захват лямбды — [this]
106 Объявляет — TSharedPtr<FOutputMeterDashboardEntry>* ToReturn = nullptr;
107 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&ToReturn, &Msg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
120 Возвращает ToReturn
```

<a id="sym-99764"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0202::__anon2817bf1a0302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 108 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0202::__anon2817bf1a0302(TSharedPtr<FOutputMeterDashboardEntry>& Entry)
```

Лямбда AST · строки 108–118

```
107 Захват лямбды — [&ToReturn, &Msg]
109 Если (!Entry.IsValid())
111   Записывает в Entry значение MakeShared<FOutputMeterDashboardEntry>()
112   Записывает в Entry->DeviceId значение Msg.DeviceId
113   Записывает в Entry->SubmixId значение Msg.SubmixId
115 Записывает в Entry->Timestamp значение Msg.Timestamp
117 Записывает в ToReturn значение &Entry
```

<a id="sym-99765"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 125 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0402(const FOutputMeterMainSubmixLoadedMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry)
```

Лямбда AST · строки 125–126

```
124 Захват лямбды — [this]
125 Пустое тело функции.
```

<a id="sym-99766"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 130 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0502(const FOutputMeterMainSubmixAlivePingMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry)
```

Лямбда AST · строки 130–131

```
129 Захват лямбды — [this]
130 Пустое тело функции.
```

<a id="sym-99767"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 135 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0602(const FOutputMeterTruePeakMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry)
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [this]
136 Если (OutEntry)
138   Объявляет — FOutputMeterDashboardEntry& EntryRef = *OutEntry->Get();
139   Записывает в EntryRef.TruePeakMaxValueDb значение Msg.TruePeakMaxValueDb
```

<a id="sym-99768"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 145 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages::__anon2817bf1a0702(const FOutputMeterLKFSValuesMessage& Msg, TSharedPtr<FOutputMeterDashboardEntry>* OutEntry)
```

Лямбда AST · строки 145–155

```
144 Захват лямбды — [this]
146 Если (OutEntry)
148   Объявляет — FOutputMeterDashboardEntry& EntryRef = *OutEntry->Get();
149   Записывает в EntryRef.LongTermLoudness значение Msg.LongTermLoudness
150   Записывает в EntryRef.ShortTermLoudness значение Msg.ShortTermLoudness
151   Записывает в EntryRef.MomentaryLoudness значение Msg.MomentaryLoudness
152   Записывает в EntryRef.LoudnessRangeLowerBound значение Msg.LoudnessRangeLowerBound
153   Записывает в EntryRef.LoudnessRangeUpperBound значение Msg.LoudnessRangeUpperBound
```

<a id="sym-99769"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 160 · function

```
void UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 160–251

```
162 Вызывает DeviceDataMap.Empty()
165 Объявляет — auto ProcessLoadedOrAlivePingMessage = [this](const FOutputMeterMessageBase& InMsg) { UpdateDeviceEntry(InMsg.DeviceId, InMsg.SubmixId, [&InMsg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = InMsg.DeviceId; Entry->SubmixId = InMsg.SubmixId; } Entry->Timestamp = InMsg.Timestamp; }); };
180 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
184 Объявляет — constexpr double MaxLookbackTime = 2.0;
185 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
187 Вызывает CacheManager.IterateOverRange<FOutputMeterMainSubmixLoadedMessage>(OutputMeterMessageNames::MainSubmixLoaded, RangeCheckStart, TimeMarker, [&ProcessLoadedOrAlivePingMessage](const FOutputMeterMainSubmixLoadedMessage& InMsg) { ProcessLoadedOrAlivePingMessage(InMsg); })
192 Вызывает CacheManager.IterateOverRange<FOutputMeterMainSubmixAlivePingMessage>(OutputMeterMessageNames::MainSubmixAlivePing, RangeCheckStart, TimeMarker, [&ProcessLoadedOrAlivePingMessage](const FOutputMeterMainSubmixAlivePingMessage& InMsg) { ProcessLoadedOrAlivePingMessage(InMsg); })
198 Если (const FDeviceData* DeviceData = FindFilteredDeviceData())
200   Объявляет — const ::Audio::FDeviceId FilteredDeviceId = GetFilteredAudioDeviceID();
202   Перебор — for (const auto& [SubmixId, DashboardEntry] : *DeviceData)
204     Объявляет — auto MatchesDeviceIdAndSubmix = [FilteredDeviceId, InSubmixId = SubmixId](const FOutputMeterMessageBase& InMsg) { return InMsg.DeviceId == FilteredDeviceId && InMsg.SubmixId == InSubmixId; };
210     Если (const FOutputMeterTruePeakMessage* TruePeakMsg = CacheManager.FindClosestMessageByPredicate<FOutputMeterTruePeakMessage>(OutputMeterMessageNames::TruePeak, TimeMarker, MatchesDeviceIdAndSubmix))
212       Вызывает UpdateDeviceEntry(TruePeakMsg->DeviceId, TruePeakMsg->SubmixId, [TruePeakMsg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = TruePeakMsg->DeviceId; Entry->SubmixId = TruePeakMsg->SubmixId; } Entry->Timestamp = TruePeakMsg->Timestamp; Entry->TruePeakMaxValueDb = TruePeakMsg->TruePeakMaxValueDb; })
227     Если (const FOutputMeterLKFSValuesMessage* LKFSMsg = CacheManager.FindClosestMessageByPredicate<FOutputMeterLKFSValuesMessage>(OutputMeterMessageNames::LKFSValues, TimeMarker, MatchesDeviceIdAndSubmix))
229       Вызывает UpdateDeviceEntry(LKFSMsg->DeviceId, LKFSMsg->SubmixId, [LKFSMsg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = LKFSMsg->DeviceId; Entry->SubmixId = LKFSMsg->SubmixId; } Entry->Timestamp = LKFSMsg->Timestamp; Entry->LongTermLoudness = LKFSMsg->LongTermLoudness; Entry->ShortTermLoudness = LKFSMsg->ShortTermLoudness; Entry->MomentaryLoudness = LKFSMsg->MomentaryLoudness; Entry->LoudnessRangeLowerBound = LKFSMsg->LoudnessRangeLowerBound; Entry->LoudnessRangeUpperBound = LKFSMsg->LoudnessRangeUpperBound; })
250 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
```

<a id="sym-99770"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 166 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0802(const FOutputMeterMessageBase& InMsg)
```

Лямбда AST · строки 166–178

```
165 Захват лямбды — [this]
167 Вызывает UpdateDeviceEntry(InMsg.DeviceId, InMsg.SubmixId, [&InMsg](TSharedPtr<FOutputMeterDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FOutputMeterDashboardEntry>(); Entry->DeviceId = InMsg.DeviceId; Entry->SubmixId = InMsg.SubmixId; } Entry->Timestamp = InMsg.Timestamp; })
```

<a id="sym-99771"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0802::__anon2817bf1a0902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 168 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0802::__anon2817bf1a0902(TSharedPtr<FOutputMeterDashboardEntry>& Entry)
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — [&InMsg]
169 Если (!Entry.IsValid())
171   Записывает в Entry значение MakeShared<FOutputMeterDashboardEntry>()
172   Записывает в Entry->DeviceId значение InMsg.DeviceId
173   Записывает в Entry->SubmixId значение InMsg.SubmixId
176 Записывает в Entry->Timestamp значение InMsg.Timestamp
```

<a id="sym-99772"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 188 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0a02(const FOutputMeterMainSubmixLoadedMessage& InMsg)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&ProcessLoadedOrAlivePingMessage]
189 Вызывает ProcessLoadedOrAlivePingMessage(InMsg)
```

<a id="sym-99773"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 193 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0b02(const FOutputMeterMainSubmixAlivePingMessage& InMsg)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&ProcessLoadedOrAlivePingMessage]
194 Вызывает ProcessLoadedOrAlivePingMessage(InMsg)
```

<a id="sym-99774"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 205 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0c02(const FOutputMeterMessageBase& InMsg)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [FilteredDeviceId, InSubmixId = SubmixId]
206 Возвращает InMsg.DeviceId == FilteredDeviceId && InMsg.SubmixId == InSubmixId
```

<a id="sym-99775"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 213 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0d02(TSharedPtr<FOutputMeterDashboardEntry>& Entry)
```

Лямбда AST · строки 213–223

```
212 Захват лямбды — [TruePeakMsg]
214 Если (!Entry.IsValid())
216   Записывает в Entry значение MakeShared<FOutputMeterDashboardEntry>()
217   Записывает в Entry->DeviceId значение TruePeakMsg->DeviceId
218   Записывает в Entry->SubmixId значение TruePeakMsg->SubmixId
221 Записывает в Entry->Timestamp значение TruePeakMsg->Timestamp
222 Записывает в Entry->TruePeakMaxValueDb значение TruePeakMsg->TruePeakMaxValueDb
```

<a id="sym-99776"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.cpp, строка 230 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged::__anon2817bf1a0e02(TSharedPtr<FOutputMeterDashboardEntry>& Entry)
```

Лямбда AST · строки 230–244

```
229 Захват лямбды — [LKFSMsg]
231 Если (!Entry.IsValid())
233   Записывает в Entry значение MakeShared<FOutputMeterDashboardEntry>()
234   Записывает в Entry->DeviceId значение LKFSMsg->DeviceId
235   Записывает в Entry->SubmixId значение LKFSMsg->SubmixId
238 Записывает в Entry->Timestamp значение LKFSMsg->Timestamp
239 Записывает в Entry->LongTermLoudness значение LKFSMsg->LongTermLoudness
240 Записывает в Entry->ShortTermLoudness значение LKFSMsg->ShortTermLoudness
241 Записывает в Entry->MomentaryLoudness значение LKFSMsg->MomentaryLoudness
242 Записывает в Entry->LoudnessRangeLowerBound значение LKFSMsg->LoudnessRangeLowerBound
243 Записывает в Entry->LoudnessRangeUpperBound значение LKFSMsg->LoudnessRangeUpperBound
```

<a id="sym-99777"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::FOutputMeterTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 14 · function

```
UE::Audio::Insights::FOutputMeterTraceProvider::FOutputMeterTraceProvider()
```

AST · строки 14–17

```
15 Инициализирует — : TDeviceDataMapTraceProvider<uint32, TSharedPtr<FOutputMeterDashboardEntry>>(GetName_Static())
16 Пустое тело функции.
```

<a id="sym-99778"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::~FOutputMeterTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 19 · prototype

```
UE::Audio::Insights::FOutputMeterTraceProvider::~FOutputMeterTraceProvider()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99779"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 21 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FOutputMeterTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99758)

<a id="sym-99780"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 23 · prototype

```
FName UE::Audio::Insights::FOutputMeterTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0100.md#sym-99757)

<a id="sym-99781"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 26 · prototype

```
bool UE::Audio::Insights::FOutputMeterTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99762)

<a id="sym-99782"></a>

## UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/OutputMeterTraceProvider.h, строка 27 · prototype

```
void UE::Audio::Insights::FOutputMeterTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99769)

<a id="sym-99783"></a>

## UE::Audio::Insights::FSignalFlowTraceProviderPrivate::GetSourceIconName

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 29 · function

```
FName UE::Audio::Insights::FSignalFlowTraceProviderPrivate::GetSourceIconName(const ESoundDashboardEntryType SoundEntryType)
```

AST · строки 29–46

```
31 Выбор ветви — switch (SoundEntryType)
33   Ветка ESoundDashboardEntryType::MetaSound
34     Возвращает MetasoundIconName
35   Ветка ESoundDashboardEntryType::SoundCue
36     Возвращает SoundCueIconName
37   Ветка ESoundDashboardEntryType::ProceduralSource
38     Возвращает ProceduralSourceIconName
39   Ветка ESoundDashboardEntryType::SoundWave
40     Возвращает SoundWaveIconName
41   Ветка ESoundDashboardEntryType::SoundCueTemplate
42     Возвращает SoundCueTemplateIconName
45 Возвращает SoundWaveIconName
```

<a id="sym-99784"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::FSignalFlowTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 49 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::FSignalFlowTraceProvider()
```

AST · строки 49–52

```
50 Инициализирует — : TDeviceDataMapTraceProvider<FSignalFlowEntryKey, TSharedPtr<FSignalFlowDashboardEntry>>(GetName_Static())
51 Пустое тело функции.
```

<a id="sym-99785"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 54 · function

```
FName UE::Audio::Insights::FSignalFlowTraceProvider::GetName_Static()
```

AST · строки 54–58

```
56 Объявляет — static const FLazyName SignalFlowTraceProviderName = "SignalFlowProvider";
57 Возвращает SignalFlowTraceProviderName
```

<a id="sym-99786"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 60 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 60–325

```
62 Операция — class FSignalFlowTraceAnalyzer : public FTraceAnalyzerBase { public: FSignalFlowTraceAnalyzer(TSharedRef<FSignalFlowTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteID_SoundWaveStart, "Audio", "SoundWaveStart"); Builder.RouteEvent(RouteID_SoundWaveIsAlivePing, "Audio", "SoundWaveIsAlivePing"); Builder.RouteEvent(RouteID_SoundWaveStop, "Audio", "SoundWaveStop"); Builder.RouteEvent(RouteID_ActiveSoundStop, "Audio", "SoundStop"); Builder.RouteEvent(RouteId_BusStart, "Audio", "AudioBusStart"); Builder.RouteEvent(RouteId_BusIsAlivePing, "Audio", "AudioBusIsAlivePing"); Builder.RouteEvent(RouteId_BusStop, "Audio", "AudioBusStop"); Builder.RouteEvent(RouteId_SubmixLoaded, "Audio", "SubmixLoaded"); Builder.RouteEvent(RouteId_SubmixAlivePing, "Audio", "SubmixAlivePing"); Builder.RouteEvent(RouteId_SubmixUnloaded, "Audio", "SubmixUnloaded"); Builder.RouteEvent(RouteId_SoundToBusSend, "Audio", "SoundToBusSend"); Builder.RouteEvent(RouteId_BusPatchWriterConnected, "Audio", "BusPatchWriterConnected"); Builder.RouteEvent(RouteId_BusPatchReaderConnected, "Audio", "BusPatchReaderConnected"); Builder.RouteEvent(RouteId_SoundToSubmixSend, "Audio", "SoundToSubmixSend"); Builder.RouteEvent(RouteId_SubmixToSubmixSend, "Audio", "SubmixToSubmixSend"); Builder.RouteEvent(RouteId_SoundSourceEnvelope, "Audio", "SoundSourceEnvelope"); Builder.RouteEvent(RouteId_SoundSourceVolume, "Audio", "SoundVolume"); Builder.RouteEvent(RouteId_SoundSourcePitch, "Audio", "SoundPitch"); Builder.RouteEvent(RouteId_SoundSourceFilters, "Audio", "SoundSourceFilters"); Builder.RouteEvent(RouteId_SoundSourcePriority, "Audio", "SoundPriority"); Builder.RouteEvent(RouteId_SoundSourceDistance, "Audio", "SoundDistance"); Builder.RouteEvent(RouteId_SoundSourceAttenuation, "Audio", "SoundDistanceAttenuation"); Builder.RouteEvent(RouteId_SoundSourceRelativeRenderCost, "Audio", "SoundRelativeRenderCost"); Builder.RouteEvent(RouteId_AudioBusEnvelope, "Audio", "AudioBusEnvelopeValues"); Builder.RouteEvent(RouteId_SubmixEnvelope, "Audio", "SubmixEnvelopeValues"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FSignalFlowTraceAnalyzer")); FSignalFlowMessages& Messages = GetProvider<FSignalFlowTraceProvider>().TraceMessages; switch (RouteId) { // The first set of messages here are also used in other providers. // We do not need to add these messages to the cache multiple times. // Call AddMessageToQueue instead to just add them to the processing queue. case RouteID_SoundWaveStart: { AddMessageToQueue<FSoundWaveStartMessage>(Context, Messages.SoundWaveStartMessages); break; } case RouteID_SoundWaveIsAlivePing: { AddMessageToQueue<FSoundWaveIsAlivePingMessage>(Context, Messages.SoundWaveIsAlivePingMessages); break; } case RouteID_ActiveSoundStop: { AddMessageToQueue<FSoundStopMessage>(Context, Messages.SoundStopMessages); break; } case RouteId_BusStart: { AddMessageToQueue<FAudioBusStartMessage>(Context, Messages.BusStartMessages); break; } case RouteId_BusStop: { AddMessageToQueue<FAudioBusStopMessage>(Context, Messages.BusStopMessages); break; } case RouteId_SubmixLoaded: { AddMessageToQueue<FSubmixLoadedMessage>(Context, Messages.SubmixLoadedMessages); break; } case RouteId_SubmixAlivePing: { AddMessageToQueue<FSubmixAlivePingMessage>(Context, Messages.SubmixAliveMessages); break; } case RouteId_SubmixUnloaded: { AddMessageToQueue<FSubmixUnloadedMessage>(Context, Messages.SubmixUnloadedMessages); break; } case RouteId_SoundSourceEnvelope: { AddMessageToQueue<FSoundEnvelopeMessage>(Context, Messages.SoundEnvelopeMessages); break; } case RouteId_SoundSourceVolume: { AddMessageToQueue<FSoundVolumeMessage>(Context, Messages.SoundVolumeMessages); break; } case RouteId_SoundSourcePitch: { AddMessageToQueue<FSoundPitchMessage>(Context, Messages.SoundPitchMessages); break; } case RouteId_SoundSourceFilters: { AddMessageToQueue<FSoundLPFFreqMessage>(Context, Messages.SoundLPFFreqMessages); AddMessageToQueue<FSoundHPFFreqMessage>(Context, Messages.SoundHPFFreqMessages); break; } case RouteId_SoundSourcePriority: { AddMessageToQueue<FSoundPriorityMessage>(Context, Messages.SoundPriorityMessages); break; } case RouteId_SoundSourceDistance: { AddMessageToQueue<FSoundDistanceMessage>(Context, Messages.SoundDistanceMessages); break; } case RouteId_SoundSourceAttenuation: { AddMessageToQueue<FSoundDistanceAttenuationMessage>(Context, Messages.SoundAttenuationMessages); break; } case RouteId_SoundSourceRelativeRenderCost: { AddMessageToQueue<FSoundRelativeRenderCostMessage>(Context, Messages.SoundRelativeRenderCostMessages); break; } case RouteId_AudioBusEnvelope: { AddMessageToQueue<FAudioBusEnvelopeValuesMessage>(Context, Messages.AudioBusEnvelopeMessages); break; } case RouteId_SubmixEnvelope: { AddMessageToQueue<FSubmixEnvelopeValuesMessage>(Context, Messages.SubmixEnvelopeMessages); break; } // The second set of messages here are unique to signal flow. // Make sure these are added to the cache. case RouteID_SoundWaveStop: { CacheMessage<FSoundWaveStopMessage>(Context, Messages.SoundWaveStopMessages); break; } case RouteId_BusIsAlivePing: { CacheMessage<FAudioBusStartMessage>(Context, Messages.BusIsAlivePingMessages); break; } case RouteId_SoundToBusSend: { CacheMessage<FSoundToBusSendMessage>(Context, Messages.SoundToBusSendMessages); break; } case RouteId_BusPatchWriterConnected: { CacheMessage<FBusPatchWriterConnectedMessage>(Context, Messages.BusPatchWriterConnectedMessages); break; } case RouteId_BusPatchReaderConnected: { CacheMessage<FBusPatchReaderConnectedMessage>(Context, Messages.BusPatchReaderConnectedMessages); break; } case RouteId_SoundToSubmixSend: { CacheMessage<FSoundToSubmixSendMessage>(Context, Messages.SoundToSubmixSendMessages); break; } case RouteId_SubmixToSubmixSend: { CacheMessage<FSubmixToSubmixSendMessage>(Context, Messages.SubmixToSubmixSendMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteID_SoundWaveStart, RouteID_SoundWaveIsAlivePing, RouteID_SoundWaveStop, RouteID_ActiveSoundStop, RouteId_BusStart, RouteId_BusIsAlivePing, RouteId_BusStop, RouteId_SubmixLoaded, RouteId_SubmixAlivePing, RouteId_SubmixUnloaded, RouteId_SoundToBusSend, RouteId_BusPatchWriterConnected, RouteId_BusPatchReaderConnected, RouteId_SoundToSubmixSend, RouteId_SubmixToSubmixSend, RouteId_SoundSourceEnvelope, RouteId_SoundSourceVolume, RouteId_SoundSourcePitch, RouteId_SoundSourceFilters, RouteId_SoundSourcePriority, RouteId_SoundSourceDistance, RouteId_SoundSourceAttenuation, RouteId_SoundSourceRelativeRenderCost, RouteId_AudioBusEnvelope, RouteId_SubmixEnvelope }; TraceServices::IAnalysisSession& Session; }
324 Возвращает new FSignalFlowTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-99787"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::FSignalFlowTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 65 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::FSignalFlowTraceAnalyzer(TSharedRef<FSignalFlowTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 65–69

```
66 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
68 Пустое тело функции.
```

<a id="sym-99788"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 71 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 71–107

```
73 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
75 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
77 Вызывает Builder.RouteEvent(RouteID_SoundWaveStart, "Audio", "SoundWaveStart")
78 Вызывает Builder.RouteEvent(RouteID_SoundWaveIsAlivePing, "Audio", "SoundWaveIsAlivePing")
79 Вызывает Builder.RouteEvent(RouteID_SoundWaveStop, "Audio", "SoundWaveStop")
80 Вызывает Builder.RouteEvent(RouteID_ActiveSoundStop, "Audio", "SoundStop")
82 Вызывает Builder.RouteEvent(RouteId_BusStart, "Audio", "AudioBusStart")
83 Вызывает Builder.RouteEvent(RouteId_BusIsAlivePing, "Audio", "AudioBusIsAlivePing")
84 Вызывает Builder.RouteEvent(RouteId_BusStop, "Audio", "AudioBusStop")
86 Вызывает Builder.RouteEvent(RouteId_SubmixLoaded, "Audio", "SubmixLoaded")
87 Вызывает Builder.RouteEvent(RouteId_SubmixAlivePing, "Audio", "SubmixAlivePing")
88 Вызывает Builder.RouteEvent(RouteId_SubmixUnloaded, "Audio", "SubmixUnloaded")
90 Вызывает Builder.RouteEvent(RouteId_SoundToBusSend, "Audio", "SoundToBusSend")
91 Вызывает Builder.RouteEvent(RouteId_BusPatchWriterConnected, "Audio", "BusPatchWriterConnected")
92 Вызывает Builder.RouteEvent(RouteId_BusPatchReaderConnected, "Audio", "BusPatchReaderConnected")
93 Вызывает Builder.RouteEvent(RouteId_SoundToSubmixSend, "Audio", "SoundToSubmixSend")
94 Вызывает Builder.RouteEvent(RouteId_SubmixToSubmixSend, "Audio", "SubmixToSubmixSend")
96 Вызывает Builder.RouteEvent(RouteId_SoundSourceEnvelope, "Audio", "SoundSourceEnvelope")
97 Вызывает Builder.RouteEvent(RouteId_SoundSourceVolume, "Audio", "SoundVolume")
98 Вызывает Builder.RouteEvent(RouteId_SoundSourcePitch, "Audio", "SoundPitch")
99 Вызывает Builder.RouteEvent(RouteId_SoundSourceFilters, "Audio", "SoundSourceFilters")
100 Вызывает Builder.RouteEvent(RouteId_SoundSourcePriority, "Audio", "SoundPriority")
101 Вызывает Builder.RouteEvent(RouteId_SoundSourceDistance, "Audio", "SoundDistance")
102 Вызывает Builder.RouteEvent(RouteId_SoundSourceAttenuation, "Audio", "SoundDistanceAttenuation")
103 Вызывает Builder.RouteEvent(RouteId_SoundSourceRelativeRenderCost, "Audio", "SoundRelativeRenderCost")
105 Вызывает Builder.RouteEvent(RouteId_AudioBusEnvelope, "Audio", "AudioBusEnvelopeValues")
106 Вызывает Builder.RouteEvent(RouteId_SubmixEnvelope, "Audio", "SubmixEnvelopeValues")
```

<a id="sym-99789"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 109 · function

```
bool UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer::FSignalFlowTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 109–287

```
111 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FSignalFlowTraceAnalyzer"))
113 Объявляет — FSignalFlowMessages& Messages = GetProvider<FSignalFlowTraceProvider>().TraceMessages;
115 Выбор ветви — switch (RouteId)
120   Ветка RouteID_SoundWaveStart
122     Вызывает AddMessageToQueue<FSoundWaveStartMessage>(Context, Messages.SoundWaveStartMessages)
123     Выходит из ближайшего цикла или switch — break;
126   Ветка RouteID_SoundWaveIsAlivePing
128     Вызывает AddMessageToQueue<FSoundWaveIsAlivePingMessage>(Context, Messages.SoundWaveIsAlivePingMessages)
129     Выходит из ближайшего цикла или switch — break;
132   Ветка RouteID_ActiveSoundStop
134     Вызывает AddMessageToQueue<FSoundStopMessage>(Context, Messages.SoundStopMessages)
135     Выходит из ближайшего цикла или switch — break;
138   Ветка RouteId_BusStart
140     Вызывает AddMessageToQueue<FAudioBusStartMessage>(Context, Messages.BusStartMessages)
141     Выходит из ближайшего цикла или switch — break;
144   Ветка RouteId_BusStop
146     Вызывает AddMessageToQueue<FAudioBusStopMessage>(Context, Messages.BusStopMessages)
147     Выходит из ближайшего цикла или switch — break;
150   Ветка RouteId_SubmixLoaded
152     Вызывает AddMessageToQueue<FSubmixLoadedMessage>(Context, Messages.SubmixLoadedMessages)
153     Выходит из ближайшего цикла или switch — break;
156   Ветка RouteId_SubmixAlivePing
158     Вызывает AddMessageToQueue<FSubmixAlivePingMessage>(Context, Messages.SubmixAliveMessages)
159     Выходит из ближайшего цикла или switch — break;
162   Ветка RouteId_SubmixUnloaded
164     Вызывает AddMessageToQueue<FSubmixUnloadedMessage>(Context, Messages.SubmixUnloadedMessages)
165     Выходит из ближайшего цикла или switch — break;
168   Ветка RouteId_SoundSourceEnvelope
170     Вызывает AddMessageToQueue<FSoundEnvelopeMessage>(Context, Messages.SoundEnvelopeMessages)
171     Выходит из ближайшего цикла или switch — break;
174   Ветка RouteId_SoundSourceVolume
176     Вызывает AddMessageToQueue<FSoundVolumeMessage>(Context, Messages.SoundVolumeMessages)
177     Выходит из ближайшего цикла или switch — break;
180   Ветка RouteId_SoundSourcePitch
182     Вызывает AddMessageToQueue<FSoundPitchMessage>(Context, Messages.SoundPitchMessages)
183     Выходит из ближайшего цикла или switch — break;
186   Ветка RouteId_SoundSourceFilters
188     Вызывает AddMessageToQueue<FSoundLPFFreqMessage>(Context, Messages.SoundLPFFreqMessages)
189     Вызывает AddMessageToQueue<FSoundHPFFreqMessage>(Context, Messages.SoundHPFFreqMessages)
190     Выходит из ближайшего цикла или switch — break;
193   Ветка RouteId_SoundSourcePriority
195     Вызывает AddMessageToQueue<FSoundPriorityMessage>(Context, Messages.SoundPriorityMessages)
196     Выходит из ближайшего цикла или switch — break;
199   Ветка RouteId_SoundSourceDistance
201     Вызывает AddMessageToQueue<FSoundDistanceMessage>(Context, Messages.SoundDistanceMessages)
202     Выходит из ближайшего цикла или switch — break;
205   Ветка RouteId_SoundSourceAttenuation
207     Вызывает AddMessageToQueue<FSoundDistanceAttenuationMessage>(Context, Messages.SoundAttenuationMessages)
208     Выходит из ближайшего цикла или switch — break;
211   Ветка RouteId_SoundSourceRelativeRenderCost
213     Вызывает AddMessageToQueue<FSoundRelativeRenderCostMessage>(Context, Messages.SoundRelativeRenderCostMessages)
214     Выходит из ближайшего цикла или switch — break;
217   Ветка RouteId_AudioBusEnvelope
219     Вызывает AddMessageToQueue<FAudioBusEnvelopeValuesMessage>(Context, Messages.AudioBusEnvelopeMessages)
220     Выходит из ближайшего цикла или switch — break;
223   Ветка RouteId_SubmixEnvelope
225     Вызывает AddMessageToQueue<FSubmixEnvelopeValuesMessage>(Context, Messages.SubmixEnvelopeMessages)
226     Выходит из ближайшего цикла или switch — break;
231   Ветка RouteID_SoundWaveStop
233     Вызывает CacheMessage<FSoundWaveStopMessage>(Context, Messages.SoundWaveStopMessages)
234     Выходит из ближайшего цикла или switch — break;
237   Ветка RouteId_BusIsAlivePing
239     Вызывает CacheMessage<FAudioBusStartMessage>(Context, Messages.BusIsAlivePingMessages)
240     Выходит из ближайшего цикла или switch — break;
243   Ветка RouteId_SoundToBusSend
245     Вызывает CacheMessage<FSoundToBusSendMessage>(Context, Messages.SoundToBusSendMessages)
246     Выходит из ближайшего цикла или switch — break;
249   Ветка RouteId_BusPatchWriterConnected
251     Вызывает CacheMessage<FBusPatchWriterConnectedMessage>(Context, Messages.BusPatchWriterConnectedMessages)
252     Выходит из ближайшего цикла или switch — break;
255   Ветка RouteId_BusPatchReaderConnected
257     Вызывает CacheMessage<FBusPatchReaderConnectedMessage>(Context, Messages.BusPatchReaderConnectedMessages)
258     Выходит из ближайшего цикла или switch — break;
261   Ветка RouteId_SoundToSubmixSend
263     Вызывает CacheMessage<FSoundToSubmixSendMessage>(Context, Messages.SoundToSubmixSendMessages)
264     Выходит из ближайшего цикла или switch — break;
267   Ветка RouteId_SubmixToSubmixSend
269     Вызывает CacheMessage<FSubmixToSubmixSendMessage>(Context, Messages.SubmixToSubmixSendMessages)
270     Выходит из ближайшего цикла или switch — break;
273   Ветка default
275     Возвращает OnEventFailure(RouteId, Style, Context)
279 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
282 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
283 Вызывает Session.UpdateDurationSeconds(Timestamp)
286 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99790"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::Reset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 327 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::Reset()
```

AST · строки 327–332

```
329 Вызывает TDeviceDataMapTraceProvider<FSignalFlowEntryKey, TSharedPtr<FSignalFlowDashboardEntry>>::Reset()
331 Вызывает OnResetGraph.Broadcast()
```

<a id="sym-99791"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::BindDelegates

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 334 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::BindDelegates()
```

AST · строки 334–345

```
336 Ветка препроцессора — #if WITH_EDITOR
337   Объявляет — FTraceModule& TraceModule = static_cast<FTraceModule&>(IAudioInsightsModule::GetChecked().GetTraceModule());
339   Объявляет — const TSharedPtr<FAudioBusTraceProvider> AudioBusProvider = TraceModule.FindAudioTraceProvider<FAudioBusTraceProvider>();
340   Если (AudioBusProvider.IsValid())
342     Вызывает AudioBusProvider->OnAudioBusNameResolved.AddSP(this, &FSignalFlowTraceProvider::HandleOnAudioBusNameResolved)
```

<a id="sym-99792"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 347 · function

```
bool UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages()
```

AST · строки 347–661

```
349 Объявляет — auto GetOwnerEntry = [this](const FSoundStopMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder }); };
354 Объявляет — auto GetOwnerEntryFromSoundWaveStop = [this](const FSoundWaveStopMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder }); };
359 Объявляет — auto GetSoundwaveEntry = [this](const ::Audio::FDeviceId DeviceId, const uint32 WaveInstancePlayOrder) { return FindDeviceEntry(DeviceId, { DeviceId, ESignalFlowEntryType::SoundSource, WaveInstancePlayOrder }); };
364 Объявляет — auto GetSoundwaveEntryFromMessage = [this](const FSoundWaveStopMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder }); };
369 Объявляет — auto GetSoundwaveEntryFromParamMessage = [this](const FSoundParameterMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder }); };
374 Объявляет — auto GetEntryFromSendMessage = [&GetSoundwaveEntry](const FSignalFlowSendMessageBase& Msg) { return GetSoundwaveEntry(Msg.DeviceId, Msg.SenderID); };
379 Объявляет — auto GetBusEntry = [this](const FAudioBusMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.AudioBusId }); };
384 Объявляет — auto GetBusPatchReaderEntry = [this](const FBusPatchReaderConnectedMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.SenderID }); };
389 Объявляет — auto GetSubmixEntry = [this](const FSubmixMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SubmixId }); };
394 Объявляет — auto GetSubmixToSubmixEntry = [this](const FSubmixToSubmixSendMessage& Msg) { return FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SenderID }); };
399 Объявляет — TSet<FSignalFlowEntryKey> RemovedKeys;
400 Объявляет — TSet<FSignalFlowEntryKey> NewBuses;
402 Вызывает ProcessMessageQueue<FAudioBusStartMessage>(TraceMessages.BusStartMessages, [this](const FAudioBusStartMessage& Msg) { return CreateAudioBusEntry(Msg); }, [this, &NewBuses](const FAudioBusStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewBusEntry(Msg, OutEntry, NewBuses); })
412 Вызывает ProcessMessageQueue<FAudioBusStartMessage>(TraceMessages.BusIsAlivePingMessages, [this](const FAudioBusStartMessage& Msg) { return CreateAudioBusEntry(Msg); }, [this, &NewBuses](const FAudioBusStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewBusEntry(Msg, OutEntry, NewBuses); })
422 Вызывает ProcessMessageQueue<FAudioBusStopMessage>(TraceMessages.BusStopMessages, GetBusEntry, [this, &RemovedKeys](const FAudioBusStopMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys); })
428 Вызывает ProcessMessageQueue<FSubmixLoadedMessage>(TraceMessages.SubmixLoadedMessages, [this](const FSubmixLoadedMessage& Msg) { return CreateSubmixEntry(Msg); }, [this](const FSubmixLoadedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewSubmixEntry(Msg, OutEntry); })
438 Вызывает ProcessMessageQueue<FSubmixAlivePingMessage>(TraceMessages.SubmixAliveMessages, [this](const FSubmixLoadedMessage& Msg) { return CreateSubmixEntry(Msg); }, [this](const FSubmixAlivePingMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewSubmixEntry(Msg, OutEntry); })
448 Вызывает ProcessMessageQueue<FSubmixUnloadedMessage>(TraceMessages.SubmixUnloadedMessages, GetSubmixEntry, [this, &RemovedKeys](const FSubmixUnloadedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys); })
454 Вызывает ProcessMessageQueue<FSoundWaveStartMessage>(TraceMessages.SoundWaveStartMessages, [this](const FSoundWaveStartMessage& Msg) { return CreateSoundSourceEntry(Msg); }, [this](const FSoundWaveStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewSoundwaveEntry(Msg, OutEntry); })
464 Вызывает ProcessMessageQueue<FSoundWaveIsAlivePingMessage>(TraceMessages.SoundWaveIsAlivePingMessages, [this](const FSoundWaveIsAlivePingMessage& Msg) { return CreateSoundSourceEntry(Msg); }, [this](const FSoundWaveIsAlivePingMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessNewSoundwaveEntry(Msg, OutEntry); })
474 Вызывает ProcessMessageQueue<FSoundToBusSendMessage>(TraceMessages.SoundToBusSendMessages, GetEntryFromSendMessage, [this](const FSoundToBusSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { for (const FSignalFlowSendMessageBase::FSendInfoPair& BusSend : Msg.SendInfos) { const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, ESignalFlowEntryType::AudioBus, BusSend.ReceiverID }; ProcessOutputSendMessage(OutEntry, OutputEntryKey, BusSend.SendLevel); } })
484 Вызывает ProcessMessageQueue<FSoundToSubmixSendMessage>(TraceMessages.SoundToSubmixSendMessages, GetEntryFromSendMessage, [this](const FSoundToSubmixSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { for (const FSignalFlowSendMessageBase::FSendInfoPair& SubmixSend : Msg.SendInfos) { const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, ESignalFlowEntryType::Submix, SubmixSend.ReceiverID }; ProcessOutputSendMessage(OutEntry, OutputEntryKey, SubmixSend.SendLevel); } })
494 Вызывает ProcessMessageQueue<FBusPatchWriterConnectedMessage>(TraceMessages.BusPatchWriterConnectedMessages, GetEntryFromSendMessage, [this](const FBusPatchWriterConnectedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessBusPatchWriterMessage(Msg, OutEntry); })
500 Вызывает ProcessMessageQueue<FBusPatchReaderConnectedMessage>(TraceMessages.BusPatchReaderConnectedMessages, GetBusPatchReaderEntry, [this](const FBusPatchReaderConnectedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessBusPatchReaderMessage(Msg, OutEntry); })
506 Вызывает ProcessMessageQueue<FSubmixToSubmixSendMessage>(TraceMessages.SubmixToSubmixSendMessages, GetSubmixToSubmixEntry, [this](const FSubmixToSubmixSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, Msg.bIsFinalStage ? ESignalFlowEntryType::AudioDevice : ESignalFlowEntryType::Submix, Msg.ReceiverID }; ProcessOutputSendMessage(OutEntry, OutputEntryKey, Msg.SendLevel); })
513 Вызывает ProcessMessageQueue<FSoundWaveStopMessage>(TraceMessages.SoundWaveStopMessages, GetSoundwaveEntryFromMessage, [this, &RemovedKeys, &GetOwnerEntryFromSoundWaveStop](const FSoundWaveStopMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { if (TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = GetOwnerEntryFromSoundWaveStop(Msg)) { if (OwnerObjectEntry->IsValid()) { (*OwnerObjectEntry)->Outputs.Remove((*OutEntry)->GetSignalFlowEntryKey()); } } } ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys); })
530 Объявляет — const TArray<FSoundStopMessage> StopMessages = TraceMessages.SoundStopMessages.DequeueAll();
531 Перебор — for (const FSoundStopMessage& SoundStop : StopMessages)
534   Если (TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = GetOwnerEntry(SoundStop))
536     Если (OwnerObjectEntry->IsValid())
538       Вызывает RemovedKeys.Add((*OwnerObjectEntry)->GetSignalFlowEntryKey())
541     Вызывает RemoveDeviceEntry(SoundStop.DeviceId, { SoundStop.DeviceId, ESignalFlowEntryType::OwnerObject, SoundStop.ActiveSoundPlayOrder })
544   Если (TSortedMap<FSignalFlowEntryKey, TSharedPtr<FSignalFlowDashboardEntry>>* DeviceData = DeviceDataMap.Find(SoundStop.DeviceId))
547     Если (DeviceData->Num() == 1 && DeviceData->Contains({ SoundStop.DeviceId, ESignalFlowEntryType::AudioDevice, SoundStop.DeviceId }))
549       Вызывает DeviceDataMap.Remove(SoundStop.DeviceId)
554 Если (!RemovedKeys.IsEmpty() || !NewBuses.IsEmpty())
556   Вызывает TidyConnections(RemovedKeys, NewBuses)
557   Записывает в bForceGraphRefresh значение true
560 Вызывает ProcessMessageQueue<FSoundEnvelopeMessage>(TraceMessages.SoundEnvelopeMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundEnvelopeMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Amplitude = Msg.Envelope; (*OutEntry)->WriteNewAmplitudeValue(Msg.Envelope); } })
570 Вызывает ProcessMessageQueue<FSoundVolumeMessage>(TraceMessages.SoundVolumeMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundVolumeMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Volume = Msg.Volume; } })
579 Вызывает ProcessMessageQueue<FSoundPitchMessage>(TraceMessages.SoundPitchMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundPitchMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Pitch = Msg.Pitch; } })
588 Вызывает ProcessMessageQueue<FSoundLPFFreqMessage>(TraceMessages.SoundLPFFreqMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundLPFFreqMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->LPFFreq = Msg.LPFFrequency; } })
597 Вызывает ProcessMessageQueue<FSoundHPFFreqMessage>(TraceMessages.SoundHPFFreqMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundHPFFreqMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->HPFFreq = Msg.HPFFrequency; } })
606 Вызывает ProcessMessageQueue<FSoundPriorityMessage>(TraceMessages.SoundPriorityMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundPriorityMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Priority = Msg.Priority; } })
615 Вызывает ProcessMessageQueue<FSoundDistanceMessage>(TraceMessages.SoundDistanceMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundDistanceMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Distance = Msg.Distance; } })
624 Вызывает ProcessMessageQueue<FSoundDistanceAttenuationMessage>(TraceMessages.SoundAttenuationMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundDistanceAttenuationMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->Attenuation = Msg.DistanceAttenuation; } })
633 Вызывает ProcessMessageQueue<FSoundRelativeRenderCostMessage>(TraceMessages.SoundRelativeRenderCostMessages, GetSoundwaveEntryFromParamMessage, [this](const FSoundRelativeRenderCostMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { if (OutEntry && OutEntry->IsValid()) { (*OutEntry)->RelativeRenderCost = Msg.RelativeRenderCost; } })
642 Вызывает ProcessMessageQueue<FAudioBusEnvelopeValuesMessage>(TraceMessages.AudioBusEnvelopeMessages, GetBusEntry, [this](const FAudioBusEnvelopeValuesMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessMultiChannelEnvelopeMessage(OutEntry, Msg.EnvelopeValues); })
648 Вызывает ProcessMessageQueue<FSubmixEnvelopeValuesMessage>(TraceMessages.SubmixEnvelopeMessages, GetSubmixEntry, [this](const FSubmixEnvelopeValuesMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry) { ProcessMultiChannelEnvelopeMessage(OutEntry, Msg.EnvelopeValues); })
654 Если (bForceGraphRefresh)
656   Вызывает OnRequestGraphRefresh.Broadcast()
657   Записывает в bForceGraphRefresh значение false
660 Возвращает true
```

<a id="sym-99793"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 350 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820202(const FSoundStopMessage& Msg)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [this]
351 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder })
```

<a id="sym-99794"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 355 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820302(const FSoundWaveStopMessage& Msg)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [this]
356 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder })
```

<a id="sym-99795"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 360 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820402(const ::Audio::FDeviceId DeviceId, const uint32 WaveInstancePlayOrder)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [this]
361 Возвращает FindDeviceEntry(DeviceId, { DeviceId, ESignalFlowEntryType::SoundSource, WaveInstancePlayOrder })
```

<a id="sym-99796"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 365 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820502(const FSoundWaveStopMessage& Msg)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this]
366 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder })
```

<a id="sym-99797"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 370 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820602(const FSoundParameterMessage& Msg)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder })
```

<a id="sym-99798"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 375 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820702(const FSignalFlowSendMessageBase& Msg)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [&GetSoundwaveEntry]
376 Возвращает GetSoundwaveEntry(Msg.DeviceId, Msg.SenderID)
```

<a id="sym-99799"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 380 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820802(const FAudioBusMessageBase& Msg)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [this]
381 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.AudioBusId })
```

<a id="sym-99800"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 385 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820902(const FBusPatchReaderConnectedMessage& Msg)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.SenderID })
```

<a id="sym-99801"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 390 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820a02(const FSubmixMessageBase& Msg)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SubmixId })
```

<a id="sym-99802"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 395 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820b02(const FSubmixToSubmixSendMessage& Msg)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [this]
396 Возвращает FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SenderID })
```

<a id="sym-99803"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 404 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820c02(const FAudioBusStartMessage& Msg)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [this]
405 Возвращает CreateAudioBusEntry(Msg)
```

<a id="sym-99804"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 408 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820d02(const FAudioBusStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [this, &NewBuses]
409 Вызывает ProcessNewBusEntry(Msg, OutEntry, NewBuses)
```

<a id="sym-99805"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 414 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820e02(const FAudioBusStartMessage& Msg)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [this]
415 Возвращает CreateAudioBusEntry(Msg)
```

<a id="sym-99806"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 418 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79820f02(const FAudioBusStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — [this, &NewBuses]
419 Вызывает ProcessNewBusEntry(Msg, OutEntry, NewBuses)
```

<a id="sym-99807"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 424 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821002(const FAudioBusStopMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this, &RemovedKeys]
425 Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys)
```

<a id="sym-99808"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 430 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821102(const FSubmixLoadedMessage& Msg)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [this]
431 Возвращает CreateSubmixEntry(Msg)
```

<a id="sym-99809"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 434 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821202(const FSubmixLoadedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Вызывает ProcessNewSubmixEntry(Msg, OutEntry)
```

<a id="sym-99810"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 440 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821302(const FSubmixLoadedMessage& Msg)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [this]
441 Возвращает CreateSubmixEntry(Msg)
```

<a id="sym-99811"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 444 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821402(const FSubmixAlivePingMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Вызывает ProcessNewSubmixEntry(Msg, OutEntry)
```

<a id="sym-99812"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 450 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821502(const FSubmixUnloadedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [this, &RemovedKeys]
451 Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys)
```

<a id="sym-99813"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 456 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821602(const FSoundWaveStartMessage& Msg)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — [this]
457 Возвращает CreateSoundSourceEntry(Msg)
```

<a id="sym-99814"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 460 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821702(const FSoundWaveStartMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [this]
461 Вызывает ProcessNewSoundwaveEntry(Msg, OutEntry)
```

<a id="sym-99815"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 466 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821802(const FSoundWaveIsAlivePingMessage& Msg)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [this]
467 Возвращает CreateSoundSourceEntry(Msg)
```

<a id="sym-99816"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 470 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821902(const FSoundWaveIsAlivePingMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — [this]
471 Вызывает ProcessNewSoundwaveEntry(Msg, OutEntry)
```

<a id="sym-99817"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 476 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821a02(const FSoundToBusSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 476–482

```
475 Захват лямбды — [this]
477 Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& BusSend : Msg.SendInfos)
479   Объявляет — const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, ESignalFlowEntryType::AudioBus, BusSend.ReceiverID };
480   Вызывает ProcessOutputSendMessage(OutEntry, OutputEntryKey, BusSend.SendLevel)
```

<a id="sym-99818"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 486 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821b02(const FSoundToSubmixSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 486–492

```
485 Захват лямбды — [this]
487 Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& SubmixSend : Msg.SendInfos)
489   Объявляет — const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, ESignalFlowEntryType::Submix, SubmixSend.ReceiverID };
490   Вызывает ProcessOutputSendMessage(OutEntry, OutputEntryKey, SubmixSend.SendLevel)
```

<a id="sym-99819"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 496 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821c02(const FBusPatchWriterConnectedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [this]
497 Вызывает ProcessBusPatchWriterMessage(Msg, OutEntry)
```

<a id="sym-99820"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 502 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821d02(const FBusPatchReaderConnectedMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [this]
503 Вызывает ProcessBusPatchReaderMessage(Msg, OutEntry)
```

<a id="sym-99821"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 508 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821e02(const FSubmixToSubmixSendMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 508–511

```
507 Захват лямбды — [this]
509 Объявляет — const FSignalFlowEntryKey OutputEntryKey{ Msg.DeviceId, Msg.bIsFinalStage ? ESignalFlowEntryType::AudioDevice : ESignalFlowEntryType::Submix, Msg.ReceiverID };
510 Вызывает ProcessOutputSendMessage(OutEntry, OutputEntryKey, Msg.SendLevel)
```

<a id="sym-99822"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 515 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79821f02(const FSoundWaveStopMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 515–528

```
514 Захват лямбды — [this, &RemovedKeys, &GetOwnerEntryFromSoundWaveStop]
516 Если (OutEntry && OutEntry->IsValid())
518   Если (TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = GetOwnerEntryFromSoundWaveStop(Msg))
520     Если (OwnerObjectEntry->IsValid())
522       Вызывает (*OwnerObjectEntry)->Outputs.Remove((*OutEntry)->GetSignalFlowEntryKey())
527 Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, OutEntry, RemovedKeys)
```

<a id="sym-99823"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 562 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822002(const FSoundEnvelopeMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 562–568

```
561 Захват лямбды — [this]
563 Если (OutEntry && OutEntry->IsValid())
565   Записывает в (*OutEntry)->Amplitude значение Msg.Envelope
566   Вызывает (*OutEntry)->WriteNewAmplitudeValue(Msg.Envelope)
```

<a id="sym-99824"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 572 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822102(const FSoundVolumeMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 572–577

```
571 Захват лямбды — [this]
573 Если (OutEntry && OutEntry->IsValid())
575   Записывает в (*OutEntry)->Volume значение Msg.Volume
```

<a id="sym-99825"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 581 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822202(const FSoundPitchMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 581–586

```
580 Захват лямбды — [this]
582 Если (OutEntry && OutEntry->IsValid())
584   Записывает в (*OutEntry)->Pitch значение Msg.Pitch
```

<a id="sym-99826"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 590 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822302(const FSoundLPFFreqMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [this]
591 Если (OutEntry && OutEntry->IsValid())
593   Записывает в (*OutEntry)->LPFFreq значение Msg.LPFFrequency
```

<a id="sym-99827"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 599 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822402(const FSoundHPFFreqMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 599–604

```
598 Захват лямбды — [this]
600 Если (OutEntry && OutEntry->IsValid())
602   Записывает в (*OutEntry)->HPFFreq значение Msg.HPFFrequency
```

<a id="sym-99828"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 608 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822502(const FSoundPriorityMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 608–613

```
607 Захват лямбды — [this]
609 Если (OutEntry && OutEntry->IsValid())
611   Записывает в (*OutEntry)->Priority значение Msg.Priority
```

<a id="sym-99829"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 617 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822602(const FSoundDistanceMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 617–622

```
616 Захват лямбды — [this]
618 Если (OutEntry && OutEntry->IsValid())
620   Записывает в (*OutEntry)->Distance значение Msg.Distance
```

<a id="sym-99830"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 626 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822702(const FSoundDistanceAttenuationMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 626–631

```
625 Захват лямбды — [this]
627 Если (OutEntry && OutEntry->IsValid())
629   Записывает в (*OutEntry)->Attenuation значение Msg.DistanceAttenuation
```

<a id="sym-99831"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 635 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822802(const FSoundRelativeRenderCostMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 635–640

```
634 Захват лямбды — [this]
636 Если (OutEntry && OutEntry->IsValid())
638   Записывает в (*OutEntry)->RelativeRenderCost значение Msg.RelativeRenderCost
```

<a id="sym-99832"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 644 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822902(const FAudioBusEnvelopeValuesMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this]
645 Вызывает ProcessMultiChannelEnvelopeMessage(OutEntry, Msg.EnvelopeValues)
```

<a id="sym-99833"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 650 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages::__anonb4bd79822a02(const FSubmixEnvelopeValuesMessage& Msg, TSharedPtr<FSignalFlowDashboardEntry>* OutEntry)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [this]
651 Вызывает ProcessMultiChannelEnvelopeMessage(OutEntry, Msg.EnvelopeValues)
```

<a id="sym-99834"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 663 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 663–845

```
665 Объявляет — TSet<FSignalFlowEntryKey> ActiveEntries;
666 Объявляет — TSet<FSignalFlowEntryKey> RemovedKeys;
667 Объявляет — TSet<FSignalFlowEntryKey> NewBuses;
669 Объявляет — const FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
673 Объявляет — constexpr double MaxLookbackTime = 2.0;
674 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
679 Вызывает CacheManager.IterateOverRange<FAudioBusStartMessage>(AudioBusMessageNames::Start, RangeCheckStart, TimeMarker, [this, &ActiveEntries, &NewBuses](const FAudioBusStartMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateAudioBusEntry(Msg, &ActiveEntries); if (Entry && Entry->IsValid()) { ProcessNewBusEntry(Msg, Entry, NewBuses); } })
688 Вызывает CacheManager.IterateOverRange<FAudioBusStopMessage>(AudioBusMessageNames::Stop, RangeCheckStart, TimeMarker, [this, &ActiveEntries, &RemovedKeys](const FAudioBusStopMessage& Msg) { const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.AudioBusId }; TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey); if (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp) { ActiveEntries.Remove(EntryKey); ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys); } })
702 Вызывает CacheManager.IterateOverRange<FSubmixLoadedMessage>(SubmixMessageNames::Loaded, RangeCheckStart, TimeMarker, [this, &ActiveEntries](const FSubmixLoadedMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSubmixEntry(Msg, &ActiveEntries); if (Entry && Entry->IsValid()) { ProcessNewSubmixEntry(Msg, Entry); } })
711 Вызывает CacheManager.IterateOverRange<FSubmixAlivePingMessage>(SubmixMessageNames::IsAlivePing, RangeCheckStart, TimeMarker, [this, &ActiveEntries](const FSubmixAlivePingMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSubmixEntry(Msg, &ActiveEntries); if (Entry && Entry->IsValid()) { ProcessNewSubmixEntry(Msg, Entry); } })
720 Вызывает CacheManager.IterateOverRange<FSubmixUnloadedMessage>(SubmixMessageNames::Unloaded, RangeCheckStart, TimeMarker, [this, &ActiveEntries, &RemovedKeys](const FSubmixUnloadedMessage& Msg) { const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SubmixId }; TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey); if (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp) { ActiveEntries.Remove(EntryKey); ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys); } })
734 Вызывает CacheManager.IterateOverRange<FSoundWaveStartMessage>(SoundMessageNames::SoundWaveStart, RangeCheckStart, TimeMarker, [this, &ActiveEntries](const FSoundWaveStartMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSoundSourceEntry(Msg, &ActiveEntries); if (Entry && Entry->IsValid()) { ProcessNewSoundwaveEntry(Msg, Entry, &ActiveEntries); } })
743 Вызывает CacheManager.IterateOverRange<FSoundWaveIsAlivePingMessage>(SoundMessageNames::SoundWaveIsAlivePing, RangeCheckStart, TimeMarker, [this, &ActiveEntries](const FSoundWaveIsAlivePingMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSoundSourceEntry(Msg, &ActiveEntries); if (Entry && Entry->IsValid()) { ProcessNewSoundwaveEntry(Msg, Entry, &ActiveEntries); } })
755 Вызывает CacheManager.IterateOverRange<FSoundWaveStopMessage>(SoundMessageNames::SoundWaveStop, RangeCheckStart, TimeMarker, [this, &ActiveEntries, &RemovedKeys](const FSoundWaveStopMessage& Msg) { const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder }; TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey); if (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp) { TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder }); if (OwnerObjectEntry && OwnerObjectEntry->IsValid()) { (*OwnerObjectEntry)->Outputs.Remove(EntryKey); } ActiveEntries.Remove(EntryKey); ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys); } })
772 Вызывает CacheManager.IterateOverRange<FSoundStopMessage>(SoundMessageNames::SoundStop, RangeCheckStart, TimeMarker, [this, &ActiveEntries, &RemovedKeys](const FSoundStopMessage& Msg) { const FSignalFlowEntryKey OwnerObjectEntryKey = { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder }; TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = FindDeviceEntry(Msg.DeviceId, OwnerObjectEntryKey); if (OwnerObjectEntry && OwnerObjectEntry->IsValid() && (*OwnerObjectEntry)->Timestamp < Msg.Timestamp) { RemovedKeys.Add(OwnerObjectEntryKey); ActiveEntries.Remove(OwnerObjectEntryKey); RemoveDeviceEntry(Msg.DeviceId, OwnerObjectEntryKey); } })
788 Вызывает CacheManager.IterateOverRange<FBusPatchWriterConnectedMessage>(SignalFlowMessageNames::BusPatchWriterConnected, RangeCheckStart, TimeMarker, [this](const FBusPatchWriterConnectedMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.SenderID }); ProcessBusPatchWriterMessage(Msg, Entry); })
795 Вызывает CacheManager.IterateOverRange<FBusPatchReaderConnectedMessage>(SignalFlowMessageNames::BusPatchReaderConnected, RangeCheckStart, TimeMarker, [this](const FBusPatchReaderConnectedMessage& Msg) { TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.SenderID }); ProcessBusPatchReaderMessage(Msg, Entry); })
805 Цикл — for (auto DeviceItr = DeviceDataMap.CreateIterator(); DeviceItr; ++DeviceItr)
807   Цикл — for (auto DataItr = DeviceItr.Value().CreateIterator(); DataItr; ++DataItr)
809     Если (ActiveEntries.Contains(DataItr.Key()))
811       Вызывает CollectSendInfoForTimestamp(DataItr.Key(), &DataItr.Value(), CacheManager, TimeMarker, RangeCheckStart)
813     Иначе
815       Вызывает RemovedKeys.Add(DataItr.Key())
816       Вызывает DataItr.RemoveCurrent()
817       Записывает в bForceGraphRefresh значение true
821   Если (DeviceItr.Value().Num() == 1 && DeviceItr.Value().Contains({ DeviceItr.Key(), ESignalFlowEntryType::AudioDevice, DeviceItr.Key() }))
823     Вызывает RemovedKeys.Add({ DeviceItr.Key(), ESignalFlowEntryType::AudioDevice, DeviceItr.Key() })
824     Вызывает DeviceItr.RemoveCurrent()
825     Записывает в bForceGraphRefresh значение true
829 Если (!RemovedKeys.IsEmpty() || !NewBuses.IsEmpty())
831   Вызывает TidyConnections(RemovedKeys, NewBuses)
832   Записывает в bForceGraphRefresh значение true
835 Вызывает CollectParamsForTimestamp(CacheManager, ActiveEntries, TimeMarker)
837 Если (bForceGraphRefresh)
839   Вызывает OnRequestGraphRefresh.Broadcast()
840   Записывает в bForceGraphRefresh значение false
844 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
```

<a id="sym-99835"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 680 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822b02(const FAudioBusStartMessage& Msg)
```

Лямбда AST · строки 680–686

```
679 Захват лямбды — [this, &ActiveEntries, &NewBuses]
681 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateAudioBusEntry(Msg, &ActiveEntries);
682 Если (Entry && Entry->IsValid())
684   Вызывает ProcessNewBusEntry(Msg, Entry, NewBuses)
```

<a id="sym-99836"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 689 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822c02(const FAudioBusStopMessage& Msg)
```

Лямбда AST · строки 689–697

```
688 Захват лямбды — [this, &ActiveEntries, &RemovedKeys]
690 Объявляет — const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.AudioBusId };
691 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey);
692 Если (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp)
694   Вызывает ActiveEntries.Remove(EntryKey)
695   Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys)
```

<a id="sym-99837"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 703 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822d02(const FSubmixLoadedMessage& Msg)
```

Лямбда AST · строки 703–709

```
702 Захват лямбды — [this, &ActiveEntries]
704 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSubmixEntry(Msg, &ActiveEntries);
705 Если (Entry && Entry->IsValid())
707   Вызывает ProcessNewSubmixEntry(Msg, Entry)
```

<a id="sym-99838"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 712 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822e02(const FSubmixAlivePingMessage& Msg)
```

Лямбда AST · строки 712–718

```
711 Захват лямбды — [this, &ActiveEntries]
713 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSubmixEntry(Msg, &ActiveEntries);
714 Если (Entry && Entry->IsValid())
716   Вызывает ProcessNewSubmixEntry(Msg, Entry)
```

<a id="sym-99839"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 721 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79822f02(const FSubmixUnloadedMessage& Msg)
```

Лямбда AST · строки 721–729

```
720 Захват лямбды — [this, &ActiveEntries, &RemovedKeys]
722 Объявляет — const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SubmixId };
723 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey);
724 Если (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp)
726   Вызывает ActiveEntries.Remove(EntryKey)
727   Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys)
```

<a id="sym-99840"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 735 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823002(const FSoundWaveStartMessage& Msg)
```

Лямбда AST · строки 735–741

```
734 Захват лямбды — [this, &ActiveEntries]
736 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSoundSourceEntry(Msg, &ActiveEntries);
737 Если (Entry && Entry->IsValid())
739   Вызывает ProcessNewSoundwaveEntry(Msg, Entry, &ActiveEntries)
```

<a id="sym-99841"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 744 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823102(const FSoundWaveIsAlivePingMessage& Msg)
```

Лямбда AST · строки 744–750

```
743 Захват лямбды — [this, &ActiveEntries]
745 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = CreateSoundSourceEntry(Msg, &ActiveEntries);
746 Если (Entry && Entry->IsValid())
748   Вызывает ProcessNewSoundwaveEntry(Msg, Entry, &ActiveEntries)
```

<a id="sym-99842"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 756 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823202(const FSoundWaveStopMessage& Msg)
```

Лямбда AST · строки 756–770

```
755 Захват лямбды — [this, &ActiveEntries, &RemovedKeys]
757 Объявляет — const FSignalFlowEntryKey EntryKey = { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder };
758 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, EntryKey);
759 Если (Entry && Entry->IsValid() && (*Entry)->Timestamp < Msg.Timestamp)
761   Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder });
762   Если (OwnerObjectEntry && OwnerObjectEntry->IsValid())
764     Вызывает (*OwnerObjectEntry)->Outputs.Remove(EntryKey)
767   Вызывает ActiveEntries.Remove(EntryKey)
768   Вызывает ProcessStopMessage(Msg.DeviceId, Msg.Timestamp, Entry, RemovedKeys)
```

<a id="sym-99843"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 773 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823302(const FSoundStopMessage& Msg)
```

Лямбда AST · строки 773–783

```
772 Захват лямбды — [this, &ActiveEntries, &RemovedKeys]
774 Объявляет — const FSignalFlowEntryKey OwnerObjectEntryKey = { Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder };
775 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = FindDeviceEntry(Msg.DeviceId, OwnerObjectEntryKey);
776 Если (OwnerObjectEntry && OwnerObjectEntry->IsValid() && (*OwnerObjectEntry)->Timestamp < Msg.Timestamp)
778   Вызывает RemovedKeys.Add(OwnerObjectEntryKey)
779   Вызывает ActiveEntries.Remove(OwnerObjectEntryKey)
781   Вызывает RemoveDeviceEntry(Msg.DeviceId, OwnerObjectEntryKey)
```

<a id="sym-99844"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 790 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823402(const FBusPatchWriterConnectedMessage& Msg)
```

Лямбда AST · строки 790–793

```
789 Захват лямбды — [this]
791 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.SenderID });
792 Вызывает ProcessBusPatchWriterMessage(Msg, Entry)
```

<a id="sym-99845"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 797 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged::__anonb4bd79823502(const FBusPatchReaderConnectedMessage& Msg)
```

Лямбда AST · строки 797–800

```
796 Захват лямбды — [this]
798 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Msg.DeviceId, { Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.SenderID });
799 Вызывает ProcessBusPatchReaderMessage(Msg, Entry)
```

<a id="sym-99846"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectSendInfoForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 847 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::CollectSendInfoForTimestamp(const FSignalFlowEntryKey & EntryKey,TSharedPtr<FSignalFlowDashboardEntry> * Entry,const FAudioInsightsCacheManager & CacheManager,const double TimeMarker,const double RangeCheckStart)
```

AST · строки 847–898

```
849 Если (Entry == nullptr || !Entry->IsValid())
851   Завершает вызов без значения
854 Выбор ветви — switch (EntryKey.EntryType)
856   Ветка ESignalFlowEntryType::SoundSource
858     Объявляет — const FSoundToBusSendMessage* SoundToBusMsg = CacheManager.FindClosestMessage<FSoundToBusSendMessage>(SignalFlowMessageNames::SoundWaveToBusSend, TimeMarker, GetTypeHash(EntryKey), RangeCheckStart);
859     Если (SoundToBusMsg)
861       Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& SendInfo : SoundToBusMsg->SendInfos)
863         Объявляет — const FSignalFlowEntryKey OutputEntryKey{ SoundToBusMsg->DeviceId, ESignalFlowEntryType::AudioBus, SendInfo.ReceiverID };
864         Вызывает ProcessOutputSendMessage(Entry, OutputEntryKey, SendInfo.SendLevel)
868     Объявляет — const FSoundToSubmixSendMessage* SoundToSubmixMsg = CacheManager.FindClosestMessage<FSoundToSubmixSendMessage>(SignalFlowMessageNames::SoundWaveToSubmixSend, TimeMarker, GetTypeHash(EntryKey), RangeCheckStart);
869     Если (SoundToSubmixMsg)
871       Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& SendInfo : SoundToSubmixMsg->SendInfos)
873         Объявляет — const FSignalFlowEntryKey OutputEntryKey{ SoundToSubmixMsg->DeviceId, ESignalFlowEntryType::Submix, SendInfo.ReceiverID };
874         Вызывает ProcessOutputSendMessage(Entry, OutputEntryKey, SendInfo.SendLevel)
877     Выходит из ближайшего цикла или switch — break;
881   Ветка ESignalFlowEntryType::AudioBus
884     Выходит из ближайшего цикла или switch — break;
887   Ветка ESignalFlowEntryType::Submix
889     Объявляет — const FSubmixToSubmixSendMessage* SubmixToSubmixMsg = CacheManager.FindClosestMessage<FSubmixToSubmixSendMessage>(SignalFlowMessageNames::SubmixToSubmixSend, TimeMarker, GetTypeHash(EntryKey), RangeCheckStart);
890     Если (SubmixToSubmixMsg)
892       Объявляет — const FSignalFlowEntryKey OutputEntryKey{ SubmixToSubmixMsg->DeviceId, ESignalFlowEntryType::Submix, SubmixToSubmixMsg->ReceiverID };
893       Вызывает ProcessOutputSendMessage(Entry, OutputEntryKey, SubmixToSubmixMsg->SendLevel)
895     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-99847"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 900 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp(const FAudioInsightsCacheManager & CacheManager,const TSet<FSignalFlowEntryKey> & ActiveEntries,const double TimeMarker)
```

AST · строки 900–1079

```
902 Объявляет — TArray<const FSignalFlowEntryKey> ActiveEntriesArray;
903 Вызывает ActiveEntriesArray.Reserve(ActiveEntries.Num())
905 Цикл — for (auto Itr = ActiveEntries.CreateConstIterator(); Itr; ++Itr)
907   Вызывает ActiveEntriesArray.Add(*Itr)
912 Вызывает ParallelFor(ActiveEntriesArray.Num(), [&CacheManager, TimeMarker, &ActiveEntriesArray, this](const int32 Index) { const FSignalFlowEntryKey& EntryKey = ActiveEntriesArray[Index]; const bool bIsEntryWithParam = EntryKey.EntryType == ESignalFlowEntryType::SoundSource || (!bAnimateWires && (EntryKey.EntryType == ESignalFlowEntryType::AudioBus || EntryKey.EntryType == ESignalFlowEntryType::Submix)); if (!bIsEntryWithParam) { return; } TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(EntryKey.DeviceID, EntryKey); if (Entry == nullptr || !Entry->IsValid()) { return; } auto MatchingParamPredicate = [&EntryKey](const FSoundParameterMessage& Msg) { return Msg.WaveInstancePlayOrder == EntryKey.EntryID; }; if (EntryKey.EntryType == ESignalFlowEntryType::SoundSource) { const FSoundVolumeMessage* VolumeMessage = CacheManager.FindClosestMessageByPredicate<FSoundVolumeMessage>(SoundMessageNames::VolumeParam, TimeMarker, MatchingParamPredicate); if (VolumeMessage) { (*Entry)->Volume = VolumeMessage->Volume; } const FSoundPitchMessage* PitchMessage = CacheManager.FindClosestMessageByPredicate<FSoundPitchMessage>(SoundMessageNames::PitchParam, TimeMarker, MatchingParamPredicate); if (PitchMessage) { (*Entry)->Pitch = PitchMessage->Pitch; } const FSoundLPFFreqMessage* LPFMessage = CacheManager.FindClosestMessageByPredicate<FSoundLPFFreqMessage>(SoundMessageNames::LPFFreqParam, TimeMarker, MatchingParamPredicate); if (LPFMessage) { (*Entry)->LPFFreq = LPFMessage->LPFFrequency; } const FSoundHPFFreqMessage* HPFMessage = CacheManager.FindClosestMessageByPredicate<FSoundHPFFreqMessage>(SoundMessageNames::HPFFreqParam, TimeMarker, MatchingParamPredicate); if (HPFMessage) { (*Entry)->HPFFreq = HPFMessage->HPFFrequency; } const FSoundPriorityMessage* PriorityMessage = CacheManager.FindClosestMessageByPredicate<FSoundPriorityMessage>(SoundMessageNames::PriorityParam, TimeMarker, MatchingParamPredicate); if (PriorityMessage) { (*Entry)->Priority = PriorityMessage->Priority; } const FSoundDistanceMessage* DistanceMessage = CacheManager.FindClosestMessageByPredicate<FSoundDistanceMessage>(SoundMessageNames::DistanceParam, TimeMarker, MatchingParamPredicate); if (DistanceMessage) { (*Entry)->Distance = DistanceMessage->Distance; } const FSoundDistanceAttenuationMessage* AttenuationMessage = CacheManager.FindClosestMessageByPredicate<FSoundDistanceAttenuationMessage>(SoundMessageNames::DistanceAttenuationParam, TimeMarker, MatchingParamPredicate); if (AttenuationMessage) { (*Entry)->Attenuation = AttenuationMessage->DistanceAttenuation; } const FSoundRelativeRenderCostMessage* RelativeRenderCostMessage = CacheManager.FindClosestMessageByPredicate<FSoundRelativeRenderCostMessage>(SoundMessageNames::RelativeRenderCostParam, TimeMarker, MatchingParamPredicate); if (RelativeRenderCostMessage) { (*Entry)->RelativeRenderCost = RelativeRenderCostMessage->RelativeRenderCost; } } // If we are not animating wires, grab the latest envelope value here if (!bAnimateWires) { if (EntryKey.EntryType == ESignalFlowEntryType::SoundSource) { const FSoundEnvelopeMessage* EnvelopeMessage = CacheManager.FindClosestMessageByPredicate<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, TimeMarker, MatchingParamPredicate); if (EnvelopeMessage) { (*Entry)->Amplitude = EnvelopeMessage->Envelope; } } else if (EntryKey.EntryType == ESignalFlowEntryType::AudioBus) { const FAudioBusEnvelopeValuesMessage* AudioBusEnvelopeMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, TimeMarker, EntryKey.EntryID); if (AudioBusEnvelopeMessage) { ProcessMultiChannelEnvelopeMessage(Entry, AudioBusEnvelopeMessage->EnvelopeValues); } } else if (EntryKey.EntryType == ESignalFlowEntryType::Submix) { const FSubmixEnvelopeValuesMessage* SubmixEnvelopeMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, TimeMarker, EntryKey.EntryID); if (SubmixEnvelopeMessage) { ProcessMultiChannelEnvelopeMessage(Entry, SubmixEnvelopeMessage->EnvelopeValues); } } } })
1018 Если (bAnimateWires)
1021   Объявляет — constexpr float AmplitudeLookbackTime = 1.0f;
1022   Объявляет — const float StartTime = TimeMarker - AmplitudeLookbackTime;
1024   Объявляет — constexpr int32 NumMessagesToProcess = 3;
1026   Вызывает ParallelFor(NumMessagesToProcess, [&CacheManager, TimeMarker, StartTime, this](const int32 Index) { switch (Index) { case 0: // FSoundEnvelopeMessage { CacheManager.IterateOverRange<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, StartTime, TimeMarker, [this](const FSoundEnvelopeMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::SoundSource, Message.WaveInstancePlayOrder); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { (*Entry)->Amplitude = Message.Envelope; (*Entry)->WriteNewAmplitudeValue(Message.Envelope); } }); break; } case 1: // FAudioBusEnvelopeValuesMessage { CacheManager.IterateOverRange<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, StartTime, TimeMarker, [this](const FAudioBusEnvelopeValuesMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::AudioBus, Message.AudioBusId); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues); } }); break; } case 2: // FSubmixEnvelopeValuesMessage { CacheManager.IterateOverRange<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, StartTime, TimeMarker, [this](const FSubmixEnvelopeValuesMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::Submix, Message.SubmixId); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues); } }); break; } } })
```

<a id="sym-99848"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 913 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823602(const int32 Index)
```

Лямбда AST · строки 913–1016

```
912 Захват лямбды — [&CacheManager, TimeMarker, &ActiveEntriesArray, this]
914 Объявляет — const FSignalFlowEntryKey& EntryKey = ActiveEntriesArray[Index];
916 Объявляет — const bool bIsEntryWithParam = EntryKey.EntryType == ESignalFlowEntryType::SoundSource || (!bAnimateWires && (EntryKey.EntryType == ESignalFlowEntryType::AudioBus || EntryKey.EntryType == ESignalFlowEntryType::Submix));
920 Если (!bIsEntryWithParam)
922   Завершает вызов без значения
925 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(EntryKey.DeviceID, EntryKey);
926 Если (Entry == nullptr || !Entry->IsValid())
928   Завершает вызов без значения
931 Объявляет — auto MatchingParamPredicate = [&EntryKey](const FSoundParameterMessage& Msg) { return Msg.WaveInstancePlayOrder == EntryKey.EntryID; };
936 Если (EntryKey.EntryType == ESignalFlowEntryType::SoundSource)
938   Объявляет — const FSoundVolumeMessage* VolumeMessage = CacheManager.FindClosestMessageByPredicate<FSoundVolumeMessage>(SoundMessageNames::VolumeParam, TimeMarker, MatchingParamPredicate);
939   Если (VolumeMessage)
941     Записывает в (*Entry)->Volume значение VolumeMessage->Volume
944   Объявляет — const FSoundPitchMessage* PitchMessage = CacheManager.FindClosestMessageByPredicate<FSoundPitchMessage>(SoundMessageNames::PitchParam, TimeMarker, MatchingParamPredicate);
945   Если (PitchMessage)
947     Записывает в (*Entry)->Pitch значение PitchMessage->Pitch
950   Объявляет — const FSoundLPFFreqMessage* LPFMessage = CacheManager.FindClosestMessageByPredicate<FSoundLPFFreqMessage>(SoundMessageNames::LPFFreqParam, TimeMarker, MatchingParamPredicate);
951   Если (LPFMessage)
953     Записывает в (*Entry)->LPFFreq значение LPFMessage->LPFFrequency
956   Объявляет — const FSoundHPFFreqMessage* HPFMessage = CacheManager.FindClosestMessageByPredicate<FSoundHPFFreqMessage>(SoundMessageNames::HPFFreqParam, TimeMarker, MatchingParamPredicate);
957   Если (HPFMessage)
959     Записывает в (*Entry)->HPFFreq значение HPFMessage->HPFFrequency
962   Объявляет — const FSoundPriorityMessage* PriorityMessage = CacheManager.FindClosestMessageByPredicate<FSoundPriorityMessage>(SoundMessageNames::PriorityParam, TimeMarker, MatchingParamPredicate);
963   Если (PriorityMessage)
965     Записывает в (*Entry)->Priority значение PriorityMessage->Priority
968   Объявляет — const FSoundDistanceMessage* DistanceMessage = CacheManager.FindClosestMessageByPredicate<FSoundDistanceMessage>(SoundMessageNames::DistanceParam, TimeMarker, MatchingParamPredicate);
969   Если (DistanceMessage)
971     Записывает в (*Entry)->Distance значение DistanceMessage->Distance
974   Объявляет — const FSoundDistanceAttenuationMessage* AttenuationMessage = CacheManager.FindClosestMessageByPredicate<FSoundDistanceAttenuationMessage>(SoundMessageNames::DistanceAttenuationParam, TimeMarker, MatchingParamPredicate);
975   Если (AttenuationMessage)
977     Записывает в (*Entry)->Attenuation значение AttenuationMessage->DistanceAttenuation
980   Объявляет — const FSoundRelativeRenderCostMessage* RelativeRenderCostMessage = CacheManager.FindClosestMessageByPredicate<FSoundRelativeRenderCostMessage>(SoundMessageNames::RelativeRenderCostParam, TimeMarker, MatchingParamPredicate);
981   Если (RelativeRenderCostMessage)
983     Записывает в (*Entry)->RelativeRenderCost значение RelativeRenderCostMessage->RelativeRenderCost
988 Если (!bAnimateWires)
990   Если (EntryKey.EntryType == ESignalFlowEntryType::SoundSource)
992     Объявляет — const FSoundEnvelopeMessage* EnvelopeMessage = CacheManager.FindClosestMessageByPredicate<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, TimeMarker, MatchingParamPredicate);
993     Если (EnvelopeMessage)
995       Записывает в (*Entry)->Amplitude значение EnvelopeMessage->Envelope
998   Иначе
998     Если (EntryKey.EntryType == ESignalFlowEntryType::AudioBus)
1000       Объявляет — const FAudioBusEnvelopeValuesMessage* AudioBusEnvelopeMessage = CacheManager.FindClosestMessage<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, TimeMarker, EntryKey.EntryID);
1001       Если (AudioBusEnvelopeMessage)
1003         Вызывает ProcessMultiChannelEnvelopeMessage(Entry, AudioBusEnvelopeMessage->EnvelopeValues)
1006     Иначе
1006       Если (EntryKey.EntryType == ESignalFlowEntryType::Submix)
1008         Объявляет — const FSubmixEnvelopeValuesMessage* SubmixEnvelopeMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, TimeMarker, EntryKey.EntryID);
1009         Если (SubmixEnvelopeMessage)
1011           Вызывает ProcessMultiChannelEnvelopeMessage(Entry, SubmixEnvelopeMessage->EnvelopeValues)
```

<a id="sym-99849"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823602::__anonb4bd79823702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 932 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823602::__anonb4bd79823702(const FSoundParameterMessage& Msg)
```

Лямбда AST · строки 932–934

```
931 Захват лямбды — [&EntryKey]
933 Возвращает Msg.WaveInstancePlayOrder == EntryKey.EntryID
```

<a id="sym-99850"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1027 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802(const int32 Index)
```

Лямбда AST · строки 1027–1077

```
1026 Захват лямбды — [&CacheManager, TimeMarker, StartTime, this]
1028 Выбор ветви — switch (Index)
1030   Ветка 0
1032     Вызывает CacheManager.IterateOverRange<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, StartTime, TimeMarker, [this](const FSoundEnvelopeMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::SoundSource, Message.WaveInstancePlayOrder); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { (*Entry)->Amplitude = Message.Envelope; (*Entry)->WriteNewAmplitudeValue(Message.Envelope); } })
1044     Выходит из ближайшего цикла или switch — break;
1047   Ветка 1
1049     Вызывает CacheManager.IterateOverRange<FAudioBusEnvelopeValuesMessage>(AudioBusMessageNames::EnvelopeValues, StartTime, TimeMarker, [this](const FAudioBusEnvelopeValuesMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::AudioBus, Message.AudioBusId); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues); } })
1059     Выходит из ближайшего цикла или switch — break;
1062   Ветка 2
1064     Вызывает CacheManager.IterateOverRange<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, StartTime, TimeMarker, [this](const FSubmixEnvelopeValuesMessage& Message) { const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::Submix, Message.SubmixId); TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey); if (Entry && Entry->IsValid()) { ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues); } })
1074     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-99851"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1033 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823902(const FSoundEnvelopeMessage& Message)
```

Лямбда AST · строки 1033–1042

```
1032 Захват лямбды — [this]
1034 Объявляет — const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::SoundSource, Message.WaveInstancePlayOrder);
1035 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey);
1037 Если (Entry && Entry->IsValid())
1039   Записывает в (*Entry)->Amplitude значение Message.Envelope
1040   Вызывает (*Entry)->WriteNewAmplitudeValue(Message.Envelope)
```

<a id="sym-99852"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1050 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823a02(const FAudioBusEnvelopeValuesMessage& Message)
```

Лямбда AST · строки 1050–1058

```
1049 Захват лямбды — [this]
1051 Объявляет — const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::AudioBus, Message.AudioBusId);
1052 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey);
1054 Если (Entry && Entry->IsValid())
1056   Вызывает ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues)
```

<a id="sym-99853"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1065 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp::__anonb4bd79823802::__anonb4bd79823b02(const FSubmixEnvelopeValuesMessage& Message)
```

Лямбда AST · строки 1065–1073

```
1064 Захват лямбды — [this]
1066 Объявляет — const FSignalFlowEntryKey EntryKey(Message.DeviceId, ESignalFlowEntryType::Submix, Message.SubmixId);
1067 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* Entry = FindDeviceEntry(Message.DeviceId, EntryKey);
1069 Если (Entry && Entry->IsValid())
1071   Вызывает ProcessMultiChannelEnvelopeMessage(Entry, Message.EnvelopeValues)
```

<a id="sym-99854"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1081 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::OnTimeControlMethodReset()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает Reset()
```

<a id="sym-99855"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1086 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry(const IAudioCachedMessage & Msg,const::Audio::FDeviceId DeviceID,const ESignalFlowEntryType EntryType,const uint32 NodeID,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1086–1111

```
1088 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* ToReturn = nullptr;
1090 Вызывает UpdateDeviceEntry(DeviceID, { DeviceID, EntryType, NodeID }, [&ToReturn, &Msg, EntryType, DeviceID, NodeID](TSharedPtr<FSignalFlowDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSignalFlowDashboardEntry>(); Entry->SignalFlowNodeID = NodeID; Entry->DeviceId = DeviceID; Entry->EntryType = EntryType; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
1105 Если (OutActiveEntriesTracker && ToReturn && ToReturn->IsValid())
1107   Вызывает OutActiveEntriesTracker->Add((*ToReturn)->GetSignalFlowEntryKey())
1110 Возвращает ToReturn
```

<a id="sym-99856"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry::__anonb4bd79823c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1091 · function

```
UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry::__anonb4bd79823c02(TSharedPtr<FSignalFlowDashboardEntry>& Entry)
```

Лямбда AST · строки 1091–1103

```
1090 Захват лямбды — [&ToReturn, &Msg, EntryType, DeviceID, NodeID]
1092 Если (!Entry.IsValid())
1094   Записывает в Entry значение MakeShared<FSignalFlowDashboardEntry>()
1095   Записывает в Entry->SignalFlowNodeID значение NodeID
1096   Записывает в Entry->DeviceId значение DeviceID
1097   Записывает в Entry->EntryType значение EntryType
1100 Записывает в Entry->Timestamp значение Msg.Timestamp
1102 Записывает в ToReturn значение &Entry
```

<a id="sym-99857"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1113 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioDeviceEntry(const IAudioCachedMessage & Msg,const::Audio::FDeviceId DeviceID,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1113–1123

```
1115 Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* AudioDeviceEntry = CreateEntry(Msg, DeviceID, ESignalFlowEntryType::AudioDevice, DeviceID, OutActiveEntriesTracker);
1116 Если (AudioDeviceEntry && AudioDeviceEntry->IsValid())
1118   Записывает в (*AudioDeviceEntry)->Name значение FText::Format(LOCTEXT("SignalFlow_AudioDevice", "Audio Device {0}"), static_cast<uint32>(DeviceID)).ToString()
1119   Записывает в (*AudioDeviceEntry)->IconName значение FSignalFlowTraceProviderPrivate::AudioDeviceIconName
1122 Возвращает AudioDeviceEntry
```

<a id="sym-99858"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateOwnerEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1125 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateOwnerEntry(const FSoundWaveStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1125–1130

```
1127 Вызывает CreateAudioDeviceEntry(Msg, Msg.DeviceId, OutActiveEntriesTracker)
1129 Возвращает CreateEntry(Msg, Msg.DeviceId, ESignalFlowEntryType::OwnerObject, Msg.ActiveSoundPlayOrder, OutActiveEntriesTracker)
```

<a id="sym-99859"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateSoundSourceEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1132 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateSoundSourceEntry(const FSoundWaveStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1132–1137

```
1134 Вызывает CreateAudioDeviceEntry(Msg, Msg.DeviceId, OutActiveEntriesTracker)
1136 Возвращает CreateEntry(Msg, Msg.DeviceId, ESignalFlowEntryType::SoundSource, Msg.WaveInstancePlayOrder, OutActiveEntriesTracker)
```

<a id="sym-99860"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioBusEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1139 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioBusEntry(const FAudioBusStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1139–1144

```
1141 Вызывает CreateAudioDeviceEntry(Msg, Msg.DeviceId, OutActiveEntriesTracker)
1143 Возвращает CreateEntry(Msg, Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.AudioBusId, OutActiveEntriesTracker)
```

<a id="sym-99861"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateSubmixEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1146 · function

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateSubmixEntry(const FSubmixMessageBase & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1146–1151

```
1148 Вызывает CreateAudioDeviceEntry(Msg, Msg.DeviceId, OutActiveEntriesTracker)
1150 Возвращает CreateEntry(Msg, Msg.DeviceId, ESignalFlowEntryType::Submix, Msg.SubmixId, OutActiveEntriesTracker)
```

<a id="sym-99862"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::LinkInput

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1153 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::LinkInput(const FSignalFlowDashboardEntry & Entry,const FSignalFlowEntryKey & OutputKey,const::Audio::FDeviceId DeviceID)
```

AST · строки 1153–1168

```
1155 Если (const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = FindDeviceEntry(DeviceID, OutputKey))
1157   Если (OutputEntry->IsValid())
1159     Объявляет — bool bIsAlreadySet = false;
1160     Вызывает (*OutputEntry)->Inputs.FindOrAdd(Entry.GetSignalFlowEntryKey(), &bIsAlreadySet)
1162     Если (!bIsAlreadySet)
1164       Записывает в bForceGraphRefresh значение true
```

<a id="sym-99863"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewBusEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1170 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewBusEntry(const FAudioBusStartMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> & OutNewBuses)
```

AST · строки 1170–1192

```
1172 Если (OutEntry && OutEntry->IsValid())
1174   Объявляет — FSignalFlowDashboardEntry& EntryRef = *OutEntry->Get();
1176   Ветка препроцессора — #if WITH_EDITOR
1178     Объявляет — const FTraceModule& TraceModule = static_cast<FTraceModule&>(IAudioInsightsModule::GetChecked().GetTraceModule());
1179     Объявляет — const TSharedPtr<FAudioBusTraceProvider> AudioBusProvider = TraceModule.FindAudioTraceProvider<FAudioBusTraceProvider>();
1181     Записывает в EntryRef.Name значение AudioBusProvider.IsValid() ? AudioBusProvider->GetResolvedBusName(Msg.DeviceId, Msg.AudioBusId, Msg.Name) : Msg.Name
1183     Ветка препроцессора — #else
1184       Записывает в EntryRef.Name значение Msg.Name
1187   Записывает в EntryRef.IconName значение FSignalFlowTraceProviderPrivate::AudioBusIconName
1188   Записывает в EntryRef.Timestamp значение Msg.Timestamp
1190   Вызывает OutNewBuses.Add(EntryRef.GetSignalFlowEntryKey())
```

<a id="sym-99864"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::HandleOnAudioBusNameResolved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1195 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::HandleOnAudioBusNameResolved(const uint32 InAudioBusId)
```

AST · строки 1195–1231

```
1197 Объявляет — const FTraceModule& TraceModule = static_cast<FTraceModule&>(IAudioInsightsModule::GetChecked().GetTraceModule());
1198 Объявляет — const TSharedPtr<FAudioBusTraceProvider> AudioBusProvider = TraceModule.FindAudioTraceProvider<FAudioBusTraceProvider>();
1199 Если (!AudioBusProvider.IsValid())
1201   Завершает вызов без значения
1204 Объявляет — bool bAnyEntryRefreshed = false;
1206 Перебор — for (TPair<::Audio::FDeviceId, FDeviceData>& DevicePair : DeviceDataMap)
1208   Объявляет — const ::Audio::FDeviceId DeviceId = DevicePair.Key;
1209   Объявляет — const FSignalFlowEntryKey BusKey(DeviceId, ESignalFlowEntryType::AudioBus, InAudioBusId);
1211   Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* const EntryPtr = DevicePair.Value.Find(BusKey);
1212   Если (EntryPtr == nullptr || !EntryPtr->IsValid())
1214     Переходит к следующей итерации — continue;
1217   Объявляет — FSignalFlowDashboardEntry& EntryRef = **EntryPtr;
1218   Объявляет — const FString ResolvedName = AudioBusProvider->GetResolvedBusName(DeviceId, InAudioBusId, EntryRef.Name);
1220   Если (ResolvedName != EntryRef.Name)
1222     Записывает в EntryRef.Name значение ResolvedName
1223     Записывает в bAnyEntryRefreshed значение true
1227 Если (bAnyEntryRefreshed)
1229   Вызывает OnRequestGraphRefresh.Broadcast()
```

<a id="sym-99865"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSubmixEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1234 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSubmixEntry(const FSubmixLoadedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

AST · строки 1234–1251

```
1236 Если (OutEntry && OutEntry->IsValid())
1238   Объявляет — FSignalFlowDashboardEntry& EntryRef = *OutEntry->Get();
1239   Записывает в EntryRef.Name значение Msg.Name
1240   Записывает в EntryRef.IconName значение FSignalFlowTraceProviderPrivate::SubmixIconName
1241   Записывает в EntryRef.Timestamp значение Msg.Timestamp
1243   Если (Msg.bIsMainSubmix)
1245     Объявляет — const FSignalFlowEntryKey OutputAudioDeviceKey = { Msg.DeviceId, ESignalFlowEntryType::AudioDevice, Msg.DeviceId };
1247     Вызывает EntryRef.Outputs.FindOrAdd(OutputAudioDeviceKey)
1248     Вызывает LinkInput(EntryRef, OutputAudioDeviceKey, Msg.DeviceId)
```

<a id="sym-99866"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSoundwaveEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1253 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSoundwaveEntry(const FSoundWaveStartMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker)
```

AST · строки 1253–1289

```
1255 Если (OutEntry && OutEntry->IsValid())
1257   Объявляет — FSignalFlowDashboardEntry& EntryRef = *OutEntry->Get();
1258   Записывает в EntryRef.Name значение Msg.Name
1259   Записывает в EntryRef.IconName значение FSignalFlowTraceProviderPrivate::GetSourceIconName(Msg.EntryType)
1261   Если (!Msg.AudioComponentName.IsEmpty())
1263     Записывает в EntryRef.AudioComponentName значение Msg.AudioComponentName
1266   Если (Msg.SourceBusID != INDEX_NONE)
1268     Записывает в EntryRef.LinkedSourceBus значение FSignalFlowEntryKey(Msg.DeviceId, ESignalFlowEntryType::AudioBus, Msg.SourceBusID)
1270     Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* FoundBusEntry = FindDeviceEntry(Msg.DeviceId, EntryRef.LinkedSourceBus.GetValue());
1271     Если (FoundBusEntry && FoundBusEntry->IsValid())
1273       Вызывает (*FoundBusEntry)->LinkedSoundSources.Add(EntryRef.GetSignalFlowEntryKey())
1277   Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* OwnerObjectEntry = CreateOwnerEntry(Msg, OutActiveEntriesTracker);
1278   Если (OwnerObjectEntry && OwnerObjectEntry->IsValid())
1280     Записывает в (*OwnerObjectEntry)->Name значение Msg.ActorLabel
1281     Записывает в (*OwnerObjectEntry)->EntryType значение ESignalFlowEntryType::OwnerObject
1282     Записывает в (*OwnerObjectEntry)->Name значение Msg.ActorLabel
1283     Записывает в (*OwnerObjectEntry)->IconName значение FName(Msg.ActorIconName)
1285     Вызывает LinkInput((**OwnerObjectEntry), EntryRef.GetSignalFlowEntryKey(), Msg.DeviceId)
1286     Вызывает (*OwnerObjectEntry)->Outputs.FindOrAdd(EntryRef.GetSignalFlowEntryKey())
```

<a id="sym-99867"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessStopMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1291 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessStopMessage(const::Audio::FDeviceId DeviceID,const double MsgTimestamp,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> & OutRemovedKeys)
```

AST · строки 1291–1300

```
1293 Если (OutEntry && OutEntry->IsValid() && (*OutEntry)->Timestamp < MsgTimestamp)
1295   Объявляет — const FSignalFlowEntryKey EntryKey = (*OutEntry)->GetSignalFlowEntryKey();
1297   Вызывает OutRemovedKeys.Add(EntryKey)
1298   Вызывает RemoveDeviceEntry(DeviceID, EntryKey)
```

<a id="sym-99868"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessOutputSendMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1302 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessOutputSendMessage(TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,const FSignalFlowEntryKey & OutputEntryKey,const float SendLevel)
```

AST · строки 1302–1318

```
1304 Если (OutEntry && OutEntry->IsValid())
1306   Если (FSignalFlowOutputData* SendData = (*OutEntry)->Outputs.Find(OutputEntryKey))
1308     Записывает в SendData->SendLevel значение SendLevel
1310   Иначе
1312     Вызывает (*OutEntry)->Outputs.Add(OutputEntryKey, { SendLevel })
1313     Записывает в bForceGraphRefresh значение true
1316   Вызывает LinkInput(**OutEntry, OutputEntryKey, (*OutEntry)->DeviceId)
```

<a id="sym-99869"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchWriterMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1322 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchWriterMessage(const FBusPatchWriterConnectedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

AST · строки 1322–1347

```
1324 Если (OutEntry && OutEntry->IsValid())
1326   Объявляет — const FSignalFlowEntryKey SourceEntryKey = (*OutEntry)->GetSignalFlowEntryKey();
1328   Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& BusPatchInput : Msg.SendInfos)
1330     Объявляет — const FSignalFlowEntryKey BusEntryKey{ Msg.DeviceId, ESignalFlowEntryType::AudioBus, BusPatchInput.ReceiverID };
1332     Объявляет — bool bIsAlreadySet = false;
1333     Вызывает (*OutEntry)->LinkedBusPatchOutputs.FindOrAdd(BusEntryKey, &bIsAlreadySet)
1335     Если (!bIsAlreadySet)
1337       Записывает в bForceGraphRefresh значение true
1340     Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* BusEntry = FindDeviceEntry(Msg.DeviceId, BusEntryKey);
1341     Если (BusEntry && BusEntry->IsValid())
1343       Вызывает (*BusEntry)->LinkedBusPatchInputs.Add(SourceEntryKey)
```

<a id="sym-99870"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchReaderMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1351 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchReaderMessage(const FBusPatchReaderConnectedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

AST · строки 1351–1376

```
1353 Если (OutEntry && OutEntry->IsValid())
1355   Объявляет — const FSignalFlowEntryKey BusEntryKey = (*OutEntry)->GetSignalFlowEntryKey();
1357   Перебор — for (const FSignalFlowSendMessageBase::FSendInfoPair& BusPatchOutput : Msg.SendInfos)
1359     Объявляет — const FSignalFlowEntryKey SourceEntryKey{ Msg.DeviceId, ESignalFlowEntryType::SoundSource, BusPatchOutput.ReceiverID };
1361     Объявляет — bool bIsAlreadySet = false;
1362     Вызывает (*OutEntry)->LinkedBusPatchOutputs.FindOrAdd(SourceEntryKey, &bIsAlreadySet)
1364     Если (!bIsAlreadySet)
1366       Записывает в bForceGraphRefresh значение true
1369     Объявляет — TSharedPtr<FSignalFlowDashboardEntry>* SourceEntry = FindDeviceEntry(Msg.DeviceId, SourceEntryKey);
1370     Если (SourceEntry && SourceEntry->IsValid())
1372       Вызывает (*SourceEntry)->LinkedBusPatchInputs.Add(BusEntryKey)
```

<a id="sym-99871"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMultiChannelEnvelopeMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1378 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMultiChannelEnvelopeMessage(TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,const TArray<float> & EnvelopeValues)
```

AST · строки 1378–1396

```
1380 Если (OutEntry == nullptr || !OutEntry->IsValid() || EnvelopeValues.IsEmpty())
1382   Завершает вызов без значения
1385 Объявляет — float MaxPeakAmp = TNumericLimits<float>::Lowest();
1386 Перебор — for (const float AmpValue : EnvelopeValues)
1388   Записывает в MaxPeakAmp значение FMath::Max(MaxPeakAmp, AmpValue)
1391 Если (MaxPeakAmp > TNumericLimits<float>::Lowest())
1393   Записывает в (*OutEntry)->Amplitude значение MaxPeakAmp
1394   Вызывает (*OutEntry)->WriteNewAmplitudeValue(MaxPeakAmp)
```

<a id="sym-99872"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::TidyConnections

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.cpp, строка 1398 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::TidyConnections(const TSet<FSignalFlowEntryKey> & RemovedKeys,const TSet<FSignalFlowEntryKey> & NewBuses)
```

AST · строки 1398–1465

```
1401 Перебор — for (auto& [DeviceID, Entries] : DeviceDataMap)
1403   Перебор — for (auto& [EntryKey, Entry] : Entries)
1405     Если (!Entry.IsValid())
1407       Переходит к следующей итерации — continue;
1411     Цикл — for (auto Itr = Entry->Inputs.CreateIterator(); Itr; ++Itr)
1413       Если (RemovedKeys.Contains(*Itr))
1415         Вызывает Itr.RemoveCurrent()
1420     Если (Entry->LinkedSourceBus.IsSet())
1422       Объявляет — const FSignalFlowEntryKey SourceBusEntryKey = Entry->LinkedSourceBus.GetValue();
1423       Если (RemovedKeys.Contains(SourceBusEntryKey))
1425         Вызывает Entry->LinkedSourceBus.Reset()
1427       Иначе
1427         Если (NewBuses.Contains(SourceBusEntryKey))
1429           Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* SourceBusEntry = FindDeviceEntry(DeviceID, SourceBusEntryKey);
1430           Если (SourceBusEntry && SourceBusEntry->IsValid())
1432             Вызывает (*SourceBusEntry)->LinkedSoundSources.Add(EntryKey)
1438     Цикл — for (auto Itr = Entry->LinkedSoundSources.CreateIterator(); Itr; ++Itr)
1440       Если (RemovedKeys.Contains(*Itr))
1442         Вызывает Itr.RemoveCurrent()
1447     Цикл — for (auto Itr = Entry->LinkedBusPatchInputs.CreateIterator(); Itr; ++Itr)
1449       Если (RemovedKeys.Contains(*Itr))
1451         Вызывает Itr.RemoveCurrent()
1456     Цикл — for (auto Itr = Entry->LinkedBusPatchOutputs.CreateIterator(); Itr; ++Itr)
1458       Если (RemovedKeys.Contains(*Itr))
1460         Вызывает Itr.RemoveCurrent()
```

<a id="sym-99873"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::FSignalFlowTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 13 · prototype

```
UE::Audio::Insights::FSignalFlowTraceProvider::FSignalFlowTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99784)

<a id="sym-99874"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::~FSignalFlowTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 14 · prototype

```
UE::Audio::Insights::FSignalFlowTraceProvider::~FSignalFlowTraceProvider()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-99875"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 16 · prototype

```
FName UE::Audio::Insights::FSignalFlowTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0100.md#sym-99785)

<a id="sym-99876"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 18 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSignalFlowTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99786)

<a id="sym-99877"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::Reset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 19 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::Reset()
```

[Разбор связанной реализации](symbols-0100.md#sym-99790)

<a id="sym-99878"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::BindDelegates

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 21 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::BindDelegates()
```

[Разбор связанной реализации](symbols-0100.md#sym-99791)

<a id="sym-99879"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::SetConnectionWiresAreAnimated

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 23 · function

```
void UE::Audio::Insights::FSignalFlowTraceProvider::SetConnectionWiresAreAnimated(const bool bInAnimated)
```

Выполняет присваивание bAnimateWires из bInAnimated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в bAnimateWires значение bInAnimated
```

<a id="sym-99880"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 25 · prototype

```
UE::Audio::Insights::FSignalFlowTraceProvider::DECLARE_MULTICAST_DELEGATE(FOnRequestGraphRefresh)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestGraphRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99881"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 28 · prototype

```
UE::Audio::Insights::FSignalFlowTraceProvider::DECLARE_MULTICAST_DELEGATE(FOnResetGraph)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnResetGraph). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99882"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 32 · prototype

```
bool UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99792)

<a id="sym-99883"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 33 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99834)

<a id="sym-99884"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectSendInfoForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 35 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::CollectSendInfoForTimestamp(const FSignalFlowEntryKey & EntryKey,TSharedPtr<FSignalFlowDashboardEntry> * Entry,const FAudioInsightsCacheManager & CacheManager,const double TimeMarker,const double RangeCheckStart)
```

[Разбор связанной реализации](symbols-0100.md#sym-99846)

<a id="sym-99885"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 36 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::CollectParamsForTimestamp(const FAudioInsightsCacheManager & CacheManager,const TSet<FSignalFlowEntryKey> & ActiveEntries,const double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99847)

<a id="sym-99886"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 38 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0100.md#sym-99854)

<a id="sym-99887"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 40 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateEntry(const IAudioCachedMessage & Msg,const::Audio::FDeviceId DeviceID,const ESignalFlowEntryType EntryType,const uint32 NodeID,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99855)

<a id="sym-99888"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 41 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioDeviceEntry(const IAudioCachedMessage & Msg,const::Audio::FDeviceId DeviceID,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99857)

<a id="sym-99889"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateOwnerEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 42 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateOwnerEntry(const FSoundWaveStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99858)

<a id="sym-99890"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateSoundSourceEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 43 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateSoundSourceEntry(const FSoundWaveStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99859)

<a id="sym-99891"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioBusEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 44 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateAudioBusEntry(const FAudioBusStartMessage & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99860)

<a id="sym-99892"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::CreateSubmixEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 45 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> * UE::Audio::Insights::FSignalFlowTraceProvider::CreateSubmixEntry(const FSubmixMessageBase & Msg,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99861)

<a id="sym-99893"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewBusEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 47 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewBusEntry(const FAudioBusStartMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> & OutNewBuses)
```

[Разбор связанной реализации](symbols-0100.md#sym-99863)

<a id="sym-99894"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSubmixEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 48 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSubmixEntry(const FSubmixLoadedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99865)

<a id="sym-99895"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSoundwaveEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 49 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessNewSoundwaveEntry(const FSoundWaveStartMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> * OutActiveEntriesTracker=nullptr)
```

[Разбор связанной реализации](symbols-0100.md#sym-99866)

<a id="sym-99896"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessStopMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 50 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessStopMessage(const::Audio::FDeviceId DeviceID,const double MsgTimestamp,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,TSet<FSignalFlowEntryKey> & OutRemovedKeys)
```

[Разбор связанной реализации](symbols-0100.md#sym-99867)

<a id="sym-99897"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessOutputSendMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 52 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessOutputSendMessage(TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,const FSignalFlowEntryKey & OutputEntryKey,const float SendLevel)
```

[Разбор связанной реализации](symbols-0100.md#sym-99868)

<a id="sym-99898"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchWriterMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 53 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchWriterMessage(const FBusPatchWriterConnectedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99869)

<a id="sym-99899"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchReaderMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 54 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessBusPatchReaderMessage(const FBusPatchReaderConnectedMessage & Msg,TSharedPtr<FSignalFlowDashboardEntry> * OutEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99870)

<a id="sym-99900"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMultiChannelEnvelopeMessage

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 55 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::ProcessMultiChannelEnvelopeMessage(TSharedPtr<FSignalFlowDashboardEntry> * OutEntry,const TArray<float> & EnvelopeValues)
```

[Разбор связанной реализации](symbols-0100.md#sym-99871)

<a id="sym-99901"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::LinkInput

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 57 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::LinkInput(const FSignalFlowDashboardEntry & Entry,const FSignalFlowEntryKey & OutputKey,const::Audio::FDeviceId DeviceID)
```

[Разбор связанной реализации](symbols-0100.md#sym-99862)

<a id="sym-99902"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::TidyConnections

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 58 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::TidyConnections(const TSet<FSignalFlowEntryKey> & RemovedKeys,const TSet<FSignalFlowEntryKey> & NewBuses)
```

[Разбор связанной реализации](symbols-0100.md#sym-99872)

<a id="sym-99903"></a>

## UE::Audio::Insights::FSignalFlowTraceProvider::HandleOnAudioBusNameResolved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SignalFlowTraceProvider.h, строка 61 · prototype

```
void UE::Audio::Insights::FSignalFlowTraceProvider::HandleOnAudioBusNameResolved(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-0100.md#sym-99864)

<a id="sym-99904"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 24 · function

```
FSoundDashboardEntry & UE::Audio::Insights::FSoundTraceProviderPrivate::CastEntry(IDashboardDataTreeViewEntry & InData)
```

Границы Ctags · строки 24–27

```
26 Возвращает static_cast<FSoundDashboardEntry&>(InData)
```

<a id="sym-99905"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::GetEntryTypeDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 29 · function

```
FString UE::Audio::Insights::FSoundTraceProviderPrivate::GetEntryTypeDisplayName(const ESoundDashboardEntryType EntryType)
```

AST · строки 29–46

```
31 Выбор ветви — switch (EntryType)
33   Ветка ESoundDashboardEntryType::MetaSound
34     Возвращает MetaSoundDisplayName
35   Ветка ESoundDashboardEntryType::SoundCue
36     Возвращает SoundCueDisplayName
37   Ветка ESoundDashboardEntryType::SoundWave
38     Возвращает SoundWaveDisplayName
39   Ветка ESoundDashboardEntryType::ProceduralSource
40     Возвращает ProceduralSourceDisplayName
41   Ветка ESoundDashboardEntryType::SoundCueTemplate
42     Возвращает SoundCueTemplateName
45 Возвращает UncategorizedSoundName
```

<a id="sym-99906"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 48 · function

```
bool UE::Audio::Insights::FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries(const ESoundDashboardEntryType EntryType)
```

AST · строки 48–63

```
50 Выбор ветви — switch (EntryType)
52   Ветка ESoundDashboardEntryType::SoundCue
53   Ветка ESoundDashboardEntryType::SoundCueTemplate
54     Возвращает true
56   Ветка ESoundDashboardEntryType::MetaSound
57   Ветка ESoundDashboardEntryType::ProceduralSource
58   Ветка ESoundDashboardEntryType::SoundWave
59     Возвращает false
62 Возвращает true
```

<a id="sym-99907"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::PeekLastValue

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 65 · function

```
FDataPoint UE::Audio::Insights::FSoundTraceProviderPrivate::PeekLastValue(const::Audio::TCircularAudioBuffer<FDataPoint> & ParameterBuffer,const float DefaultReturn=0.0f)
```

AST · строки 65–74

```
67 Если (ParameterBuffer.Num() == 0)
69   Возвращает { 0.0, DefaultReturn }
72 Объявляет — const ::Audio::DisjointedArrayView<const FDataPoint> DataPointsDisjointedArrayView = ParameterBuffer.PeekInPlace(ParameterBuffer.Num());
73 Возвращает DataPointsDisjointedArrayView.FirstBuffer.Last()
```

<a id="sym-99908"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::UpdateParameterEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 76 · function

```
void UE::Audio::Insights::FSoundTraceProviderPrivate::UpdateParameterEntry(const FSoundParameterMessage & Msg,const float DataPoint,float & OutDataPoint,::Audio::TCircularAudioBuffer<FDataPoint> & OutDataRange,TArray<int32,TInlineAllocator<64>> & OutEntriesWithPoppedDataPoints)
```

AST · строки 76–86

```
78 Если (!OutEntriesWithPoppedDataPoints.Contains(Msg.WaveInstancePlayOrder))
80   Вызывает OutDataRange.Pop(OutDataRange.Num())
81   Вызывает OutEntriesWithPoppedDataPoints.Add(Msg.WaveInstancePlayOrder)
84 Записывает в OutDataPoint значение DataPoint
85 Вызывает OutDataRange.Push({ Msg.Timestamp, DataPoint })
```

<a id="sym-99909"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::FindActiveSoundEntryInCategory

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 90 · function

```
void UE::Audio::Insights::FSoundTraceProviderPrivate::FindActiveSoundEntryInCategory(const TSharedPtr<FSoundDashboardEntry> * CategoryEntry,const uint32 ActiveSoundPlayOrder,TSharedPtr<FSoundDashboardEntry> & OutActiveSoundEntry)
```

AST · строки 90–110

```
92 Записывает в OutActiveSoundEntry значение nullptr
93 Если (CategoryEntry == nullptr || !CategoryEntry->IsValid())
95   Завершает вызов без значения
98 Объявляет — TSharedPtr<IDashboardDataTreeViewEntry>* ActiveSoundEntry = CategoryEntry->Get()->Children.FindByPredicate([ActiveSoundPlayOrder](TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry) { FSoundDashboardEntry& NewEntry = CastEntry(*ChildEntry.Get()); return NewEntry.ActiveSoundPlayOrder == ActiveSoundPlayOrder; });
104 Если (ActiveSoundEntry == nullptr || !ActiveSoundEntry->IsValid())
106   Завершает вызов без значения
109 Записывает в OutActiveSoundEntry значение StaticCastSharedPtr<FSoundDashboardEntry>(*ActiveSoundEntry)
```

<a id="sym-99910"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::FindActiveSoundEntryInCategory::__anonc02664b50102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 99 · function

```
UE::Audio::Insights::FSoundTraceProviderPrivate::FindActiveSoundEntryInCategory::__anonc02664b50102(TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [ActiveSoundPlayOrder]
100 Объявляет — FSoundDashboardEntry& NewEntry = CastEntry(*ChildEntry.Get());
101 Возвращает NewEntry.ActiveSoundPlayOrder == ActiveSoundPlayOrder
```

<a id="sym-99911"></a>

## UE::Audio::Insights::FSoundTraceProviderPrivate::FindWaveEntryInActiveSound

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 114 · function

```
FSoundDashboardEntry * UE::Audio::Insights::FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(const uint32 SoundWavePlayOrder,const TSharedPtr<FSoundDashboardEntry> * ActiveSoundEntry)
```

AST · строки 114–141

```
116 Если (ActiveSoundEntry == nullptr || !ActiveSoundEntry->IsValid())
118   Возвращает nullptr
121 Если (!EntryTypeHasSoundWaveEntries((*ActiveSoundEntry)->EntryType))
123   Возвращает ActiveSoundEntry->Get()
126 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry> SoundWaveEntry : (*ActiveSoundEntry)->Children)
128   Если (SoundWaveEntry == nullptr || !SoundWaveEntry.IsValid())
130     Переходит к следующей итерации — continue;
133   Объявляет — FSoundDashboardEntry* SoundWaveEntryCast = static_cast<FSoundDashboardEntry*>(SoundWaveEntry.Get());
134   Если (SoundWaveEntryCast->WaveInstancePlayOrder == SoundWavePlayOrder)
136     Возвращает SoundWaveEntryCast
140 Возвращает nullptr
```

<a id="sym-99912"></a>

## UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 144 · function

```
UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider()
```

AST · строки 144–153

```
145 Инициализирует — : TDeviceDataMapTraceProvider<ESoundDashboardEntryType, TSharedPtr<FSoundDashboardEntry>>(GetName_Static())
147 Ветка препроцессора — #if WITH_EDITOR
148   Записывает в OnReadSettingsHandle значение FSoundDashboardSettings::OnReadSettings.AddLambda([this](const FSoundDashboardSettings& InSettings) { DashboardTimeoutTime = static_cast<double>(InSettings.StoppedSoundTimeoutTime); })
```

<a id="sym-99913"></a>

## UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider::__anonc02664b50202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 149 · function

```
UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider::__anonc02664b50202(const FSoundDashboardSettings& InSettings)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Записывает в DashboardTimeoutTime значение static_cast<double>(InSettings.StoppedSoundTimeoutTime)
```

<a id="sym-99914"></a>

## UE::Audio::Insights::FSoundTraceProvider::~FSoundTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 155 · function

```
UE::Audio::Insights::FSoundTraceProvider::~FSoundTraceProvider()
```

AST · строки 155–160

```
157 Ветка препроцессора — #if WITH_EDITOR
158   Вызывает FSoundDashboardSettings::OnReadSettings.Remove(OnReadSettingsHandle)
```

<a id="sym-99915"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 162 · function

```
FName UE::Audio::Insights::FSoundTraceProvider::GetName_Static()
```

AST · строки 162–166

```
164 Объявляет — static const FLazyName SoundTraceProviderName = "SoundProvider";
165 Возвращает SoundTraceProviderName
```

<a id="sym-99916"></a>

## UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 168 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 168–332

```
170 Операция — class FSoundTraceAnalyzer : public FTraceAnalyzerBase { public: FSoundTraceAnalyzer(TSharedRef<FSoundTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_ActiveSoundStart, "Audio", "SoundStart"); Builder.RouteEvent(RouteId_SoundWaveStart, "Audio", "SoundWaveStart"); Builder.RouteEvent(RouteId_SoundIsAlivePing, "Audio", "SoundIsAlivePing"); Builder.RouteEvent(RouteId_SoundWaveIsAlivePing, "Audio", "SoundWaveIsAlivePing"); Builder.RouteEvent(RouteId_Stop, "Audio", "SoundStop"); Builder.RouteEvent(RouteId_Priority, "Audio", "SoundPriority"); Builder.RouteEvent(RouteId_Distance, "Audio", "SoundDistance"); Builder.RouteEvent(RouteId_DistanceAttenuation, "Audio", "SoundDistanceAttenuation"); Builder.RouteEvent(RouteId_Filters, "Audio", "SoundSourceFilters"); Builder.RouteEvent(RouteId_Amplitude, "Audio", "SoundSourceEnvelope"); Builder.RouteEvent(RouteId_Volume, "Audio", "SoundVolume"); Builder.RouteEvent(RouteId_Pitch, "Audio", "SoundPitch"); Builder.RouteEvent(RouteId_RelativeRenderCost, "Audio", "SoundRelativeRenderCost"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FSoundTraceAnalyzer")); FSoundMessages& Messages = GetProvider<FSoundTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_ActiveSoundStart: { CacheMessage<FSoundStartMessage>(Context, Messages.ActiveSoundStartMessages); break; } case RouteId_SoundWaveStart: { CacheMessage<FSoundWaveStartMessage>(Context, Messages.SoundWaveStartMessages); break; } case RouteId_SoundIsAlivePing: { CacheMessage<FSoundIsAlivePingMessage>(Context, Messages.ActiveSoundIsAlivePingMessages); break; } case RouteId_SoundWaveIsAlivePing: { CacheMessage<FSoundWaveIsAlivePingMessage>(Context, Messages.SoundWaveIsAlivePingMessages); break; } case RouteId_Stop: { CacheMessage<FSoundStopMessage>(Context, Messages.StopMessages); break; } case RouteId_Priority: { CacheMessage<FSoundPriorityMessage>(Context, Messages.PriorityMessages); break; } case RouteId_Distance: { CacheMessage<FSoundDistanceMessage>(Context, Messages.DistanceMessages); break; } case RouteId_DistanceAttenuation: { CacheMessage<FSoundDistanceAttenuationMessage>(Context, Messages.DistanceAttenuationMessages); break; } case RouteId_Filters: { CacheMessage<FSoundLPFFreqMessage>(Context, Messages.LPFFreqMessages); CacheMessage<FSoundHPFFreqMessage>(Context, Messages.HPFFreqMessages); break; } case RouteId_Amplitude: { CacheMessage<FSoundEnvelopeMessage>(Context, Messages.AmplitudeMessages); break; } case RouteId_Volume: { CacheMessage<FSoundVolumeMessage>(Context, Messages.VolumeMessages); break; } case RouteId_Pitch: { CacheMessage<FSoundPitchMessage>(Context, Messages.PitchMessages); break; } case RouteId_RelativeRenderCost: { CacheMessage<FSoundRelativeRenderCostMessage>(Context, Messages.RelativeRenderCostMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_ActiveSoundStart, RouteId_SoundWaveStart, RouteId_SoundIsAlivePing, RouteId_SoundWaveIsAlivePing, RouteId_Stop, RouteId_Priority, RouteId_Distance, RouteId_DistanceAttenuation, RouteId_Filters, RouteId_Amplitude, RouteId_Volume, RouteId_Pitch, RouteId_RelativeRenderCost }; TraceServices::IAnalysisSession& Session; }
324 Вызывает ActiveSoundToEntryKeysMap.Empty()
325 Вызывает EntriesTimingOut.Empty()
326 Вызывает SoundsStoppedBeforeStart.Empty()
327 Вызывает PlottingSoundEntries.Empty()
328 Вызывает PlottingEntryColors.Empty()
329 Вызывает PinnedSoundEntries.Empty()
331 Возвращает new FSoundTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-99917"></a>

## UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::FSoundTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 173 · function

```
UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::FSoundTraceAnalyzer(TSharedRef<FSoundTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 173–177

```
174 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
176 Пустое тело функции.
```

<a id="sym-99918"></a>

## UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 179 · function

```
void UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 179–198

```
181 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
183 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
185 Вызывает Builder.RouteEvent(RouteId_ActiveSoundStart, "Audio", "SoundStart")
186 Вызывает Builder.RouteEvent(RouteId_SoundWaveStart, "Audio", "SoundWaveStart")
187 Вызывает Builder.RouteEvent(RouteId_SoundIsAlivePing, "Audio", "SoundIsAlivePing")
188 Вызывает Builder.RouteEvent(RouteId_SoundWaveIsAlivePing, "Audio", "SoundWaveIsAlivePing")
189 Вызывает Builder.RouteEvent(RouteId_Stop, "Audio", "SoundStop")
190 Вызывает Builder.RouteEvent(RouteId_Priority, "Audio", "SoundPriority")
191 Вызывает Builder.RouteEvent(RouteId_Distance, "Audio", "SoundDistance")
192 Вызывает Builder.RouteEvent(RouteId_DistanceAttenuation, "Audio", "SoundDistanceAttenuation")
193 Вызывает Builder.RouteEvent(RouteId_Filters, "Audio", "SoundSourceFilters")
194 Вызывает Builder.RouteEvent(RouteId_Amplitude, "Audio", "SoundSourceEnvelope")
195 Вызывает Builder.RouteEvent(RouteId_Volume, "Audio", "SoundVolume")
196 Вызывает Builder.RouteEvent(RouteId_Pitch, "Audio", "SoundPitch")
197 Вызывает Builder.RouteEvent(RouteId_RelativeRenderCost, "Audio", "SoundRelativeRenderCost")
```

<a id="sym-99919"></a>

## UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 200 · function

```
bool UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer::FSoundTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 200–301

```
202 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FSoundTraceAnalyzer"))
204 Объявляет — FSoundMessages& Messages = GetProvider<FSoundTraceProvider>().TraceMessages;
206 Выбор ветви — switch (RouteId)
208   Ветка RouteId_ActiveSoundStart
210     Вызывает CacheMessage<FSoundStartMessage>(Context, Messages.ActiveSoundStartMessages)
211     Выходит из ближайшего цикла или switch — break;
214   Ветка RouteId_SoundWaveStart
216     Вызывает CacheMessage<FSoundWaveStartMessage>(Context, Messages.SoundWaveStartMessages)
217     Выходит из ближайшего цикла или switch — break;
220   Ветка RouteId_SoundIsAlivePing
222     Вызывает CacheMessage<FSoundIsAlivePingMessage>(Context, Messages.ActiveSoundIsAlivePingMessages)
223     Выходит из ближайшего цикла или switch — break;
226   Ветка RouteId_SoundWaveIsAlivePing
228     Вызывает CacheMessage<FSoundWaveIsAlivePingMessage>(Context, Messages.SoundWaveIsAlivePingMessages)
229     Выходит из ближайшего цикла или switch — break;
232   Ветка RouteId_Stop
234     Вызывает CacheMessage<FSoundStopMessage>(Context, Messages.StopMessages)
235     Выходит из ближайшего цикла или switch — break;
238   Ветка RouteId_Priority
240     Вызывает CacheMessage<FSoundPriorityMessage>(Context, Messages.PriorityMessages)
241     Выходит из ближайшего цикла или switch — break;
244   Ветка RouteId_Distance
246     Вызывает CacheMessage<FSoundDistanceMessage>(Context, Messages.DistanceMessages)
247     Выходит из ближайшего цикла или switch — break;
250   Ветка RouteId_DistanceAttenuation
252     Вызывает CacheMessage<FSoundDistanceAttenuationMessage>(Context, Messages.DistanceAttenuationMessages)
253     Выходит из ближайшего цикла или switch — break;
256   Ветка RouteId_Filters
258     Вызывает CacheMessage<FSoundLPFFreqMessage>(Context, Messages.LPFFreqMessages)
259     Вызывает CacheMessage<FSoundHPFFreqMessage>(Context, Messages.HPFFreqMessages)
260     Выходит из ближайшего цикла или switch — break;
263   Ветка RouteId_Amplitude
265     Вызывает CacheMessage<FSoundEnvelopeMessage>(Context, Messages.AmplitudeMessages)
266     Выходит из ближайшего цикла или switch — break;
269   Ветка RouteId_Volume
271     Вызывает CacheMessage<FSoundVolumeMessage>(Context, Messages.VolumeMessages)
272     Выходит из ближайшего цикла или switch — break;
275   Ветка RouteId_Pitch
277     Вызывает CacheMessage<FSoundPitchMessage>(Context, Messages.PitchMessages)
278     Выходит из ближайшего цикла или switch — break;
281   Ветка RouteId_RelativeRenderCost
283     Вызывает CacheMessage<FSoundRelativeRenderCostMessage>(Context, Messages.RelativeRenderCostMessages)
284     Выходит из ближайшего цикла или switch — break;
287   Ветка default
289     Возвращает OnEventFailure(RouteId, Style, Context)
293 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
296 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
297 Вызывает Session.UpdateDurationSeconds(Timestamp)
300 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-99920"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 334 · function

```
bool UE::Audio::Insights::FSoundTraceProvider::ProcessMessages()
```

AST · строки 334–643

```
336 Объявляет — using namespace FSoundTraceProviderPrivate;
339 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntryReturn = nullptr;
340 Объявляет — auto GetActiveSoundEntryFromActiveStartMessage = [this, &ActiveSoundEntryReturn](const FSoundStartMessage& Msg) -> TSharedPtr<FSoundDashboardEntry>* { ActiveSoundEntryReturn = nullptr; GetOrCreateActiveSoundEntry(Msg, ActiveSoundEntryReturn); return &ActiveSoundEntryReturn; };
348 Объявляет — TSharedPtr<FSoundDashboardEntry> AlivePingSoundEntryReturn = nullptr;
349 Объявляет — auto CreateAndGetActiveSoundEntryFromPingIfNotFound = [this, &AlivePingSoundEntryReturn](const FSoundIsAlivePingMessage& Msg) -> TSharedPtr<FSoundDashboardEntry>* { AlivePingSoundEntryReturn = nullptr; CreateAndGetActiveSoundEntryIfNotFound(Msg, AlivePingSoundEntryReturn); return &AlivePingSoundEntryReturn; };
358 Объявляет — TSharedPtr<FSoundDashboardEntry> SoundWaveActiveEntryReturn = nullptr;
359 Объявляет — auto GetActiveSoundEntryFromSoundWaveStartMessage = [this, &SoundWaveActiveEntryReturn](const FSoundWaveStartMessage& Msg) -> TSharedPtr<FSoundDashboardEntry>* { SoundWaveActiveEntryReturn = nullptr; GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, SoundWaveActiveEntryReturn); return &SoundWaveActiveEntryReturn; };
367 Объявляет — TSharedPtr<FSoundDashboardEntry> ParamReturn = nullptr;
368 Объявляет — auto GetActiveSoundEntryFromParameterMessage = [this, &ParamReturn](const FSoundParameterMessage& Msg) -> TSharedPtr<FSoundDashboardEntry>* { ParamReturn = nullptr; GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, ParamReturn); return &ParamReturn; };
376 Объявляет — TSharedPtr<FSoundDashboardEntry> SoundEntryReturn = nullptr;
377 Объявляет — auto GetSoundEntryFromStopMessage = [this, &SoundEntryReturn](const FSoundStopMessage& Msg) -> TSharedPtr<FSoundDashboardEntry>* { SoundEntryReturn = nullptr; GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, SoundEntryReturn); return &SoundEntryReturn; };
385 Объявляет — auto ProcessStartMessage = [this](const FSoundStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { if (OutActiveSoundEntry == nullptr || !OutActiveSoundEntry->IsValid()) { return; } FSoundDashboardEntry& ActiveSoundEntryRef = *OutActiveSoundEntry->Get(); ActiveSoundEntryRef.SetName(*Msg.Name); ActiveSoundEntryRef.EntryType = Msg.EntryType; ActiveSoundEntryRef.CategoryName = FText::FromString(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType)); ActiveSoundEntryRef.ActiveSoundPlayOrder = Msg.ActiveSoundPlayOrder; if (PlottingSoundEntries.Contains(ActiveSoundEntryRef.GetEntryID())) { ActiveSoundEntryRef.bIsPlotActive = true; } RestoreCachedStateForEntry(ActiveSoundEntryRef); ActiveSoundEntryRef.ActorLabel = FText::FromString(*Msg.ActorLabel); ActiveSoundEntryRef.AudioComponentName = FText::FromString(*Msg.AudioComponentName); };
410 Объявляет — auto ProcessSoundWaveStartMessage = [this](const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { if (OutActiveSoundEntry == nullptr || !OutActiveSoundEntry->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries((*OutActiveSoundEntry)->EntryType)) { return; } // Avoid creating duplicate entries const bool bEntryExists = (*OutActiveSoundEntry)->Children.ContainsByPredicate([&Msg](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && Msg.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; }); if (bEntryExists) { return; } TSharedPtr<FSoundDashboardEntry> SoundWaveEntry = MakeShared<FSoundDashboardEntry>(); SoundWaveEntry->DeviceId = Msg.DeviceId; SoundWaveEntry->WaveInstancePlayOrder = Msg.WaveInstancePlayOrder; SoundWaveEntry->ActiveSoundPlayOrder = Msg.ActiveSoundPlayOrder; SoundWaveEntry->Timestamp = Msg.Timestamp; SoundWaveEntry->SetName(*Msg.Name); SoundWaveEntry->EntryType = Msg.EntryType; SoundWaveEntry->CategoryName = FText::FromString(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType)); SoundWaveEntry->PinnedEntryType = (*OutActiveSoundEntry)->PinnedEntryType; SoundWaveEntry->ActorLabel = FText::FromString(*Msg.ActorLabel); SoundWaveEntry->AudioComponentName = FText::FromString(*Msg.AudioComponentName); if (PlottingSoundEntries.Contains(SoundWaveEntry->GetEntryID())) { SoundWaveEntry->bIsPlotActive = true; } RestoreCachedStateForEntry(*SoundWaveEntry); (*OutActiveSoundEntry)->Children.Add(SoundWaveEntry); };
451 Вызывает ProcessMessageQueue<FSoundStartMessage>(TraceMessages.ActiveSoundStartMessages, GetActiveSoundEntryFromActiveStartMessage, [this, &ProcessStartMessage](const FSoundStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { ProcessStartMessage(Msg, OutActiveSoundEntry); })
457 Вызывает ProcessMessageQueue<FSoundWaveStartMessage>(TraceMessages.SoundWaveStartMessages, GetActiveSoundEntryFromSoundWaveStartMessage, [this, &ProcessSoundWaveStartMessage](const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { ProcessSoundWaveStartMessage(Msg, OutActiveSoundEntry); })
463 Вызывает ProcessMessageQueue<FSoundIsAlivePingMessage>(TraceMessages.ActiveSoundIsAlivePingMessages, CreateAndGetActiveSoundEntryFromPingIfNotFound, [this, &ProcessStartMessage](const FSoundIsAlivePingMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { ProcessStartMessage(Msg, OutActiveSoundEntry); })
469 Вызывает ProcessMessageQueue<FSoundWaveIsAlivePingMessage>(TraceMessages.SoundWaveIsAlivePingMessages, GetActiveSoundEntryFromSoundWaveStartMessage, [this, &ProcessSoundWaveStartMessage](const FSoundWaveIsAlivePingMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { ProcessSoundWaveStartMessage(Msg, OutActiveSoundEntry); })
475 Объявляет — TArray<int32, TInlineAllocator<64>> EntriesWithPoppedDataPoints;
477 Вызывает ProcessMessageQueue<FSoundPriorityMessage>(TraceMessages.PriorityMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundPriorityMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Priority, SoundEntry->PriorityDataPoint, SoundEntry->PriorityDataRange, EntriesWithPoppedDataPoints); })
488 Вызывает EntriesWithPoppedDataPoints.Reset()
490 Вызывает ProcessMessageQueue<FSoundDistanceMessage>(TraceMessages.DistanceMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundDistanceMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Distance, SoundEntry->DistanceDataPoint, SoundEntry->DistanceDataRange, EntriesWithPoppedDataPoints); })
501 Вызывает EntriesWithPoppedDataPoints.Reset()
503 Вызывает ProcessMessageQueue<FSoundDistanceAttenuationMessage>(TraceMessages.DistanceAttenuationMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundDistanceAttenuationMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.DistanceAttenuation, SoundEntry->DistanceAttenuationDataPoint, SoundEntry->DistanceAttenuationDataRange, EntriesWithPoppedDataPoints); })
514 Вызывает EntriesWithPoppedDataPoints.Reset()
516 Вызывает ProcessMessageQueue<FSoundLPFFreqMessage>(TraceMessages.LPFFreqMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundLPFFreqMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.LPFFrequency, SoundEntry->LPFFreqDataPoint, SoundEntry->LPFFreqDataRange, EntriesWithPoppedDataPoints); })
527 Вызывает EntriesWithPoppedDataPoints.Reset()
529 Вызывает ProcessMessageQueue<FSoundHPFFreqMessage>(TraceMessages.HPFFreqMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundHPFFreqMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.HPFFrequency, SoundEntry->HPFFreqDataPoint, SoundEntry->HPFFreqDataRange, EntriesWithPoppedDataPoints); })
540 Вызывает EntriesWithPoppedDataPoints.Reset()
542 Вызывает ProcessMessageQueue<FSoundEnvelopeMessage>(TraceMessages.AmplitudeMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundEnvelopeMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Envelope, SoundEntry->AmplitudeDataPoint, SoundEntry->AmplitudeDataRange, EntriesWithPoppedDataPoints); })
553 Вызывает EntriesWithPoppedDataPoints.Reset()
555 Вызывает ProcessMessageQueue<FSoundVolumeMessage>(TraceMessages.VolumeMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundVolumeMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Volume, SoundEntry->VolumeDataPoint, SoundEntry->VolumeDataRange, EntriesWithPoppedDataPoints); })
566 Вызывает EntriesWithPoppedDataPoints.Reset()
568 Вызывает ProcessMessageQueue<FSoundPitchMessage>(TraceMessages.PitchMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundPitchMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Pitch, SoundEntry->PitchDataPoint, SoundEntry->PitchDataRange, EntriesWithPoppedDataPoints); })
579 Вызывает EntriesWithPoppedDataPoints.Reset()
581 Вызывает ProcessMessageQueue<FSoundRelativeRenderCostMessage>(TraceMessages.RelativeRenderCostMessages, GetActiveSoundEntryFromParameterMessage, [this, &EntriesWithPoppedDataPoints](const FSoundRelativeRenderCostMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry); if (SoundEntry == nullptr) { return; } FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.RelativeRenderCost, SoundEntry->RelativeRenderCostDataPoint, SoundEntry->RelativeRenderCostDataRange, EntriesWithPoppedDataPoints); })
592 Вызывает EntriesWithPoppedDataPoints.Reset()
594 Вызывает ProcessMessageQueue<FSoundStopMessage>(TraceMessages.StopMessages, GetSoundEntryFromStopMessage, [this](const FSoundStopMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry) { if (OutActiveSoundEntry && OutActiveSoundEntry->IsValid()) { if ((*OutActiveSoundEntry)->Timestamp < Msg.Timestamp) { const double TimeoutTimestamp = FPlatformTime::Seconds() + DashboardTimeoutTime; (*OutActiveSoundEntry)->TimeoutTimestamp = TimeoutTimestamp; for (TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry : (*OutActiveSoundEntry)->Children) { FSoundDashboardEntry& SoundWaveEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get()); SoundWaveEntry.TimeoutTimestamp = TimeoutTimestamp; if (SoundWaveEntry.bIsPlotActive) { PlottingSoundEntries.FindOrAdd(SoundWaveEntry.GetEntryID()); } else if (PlottingSoundEntries.Contains(SoundWaveEntry.GetEntryID())) { PlottingSoundEntries.Remove(SoundWaveEntry.GetEntryID()); } } EntriesTimingOut.Push(SoundMessageIDs{ Msg.DeviceId, Msg.ActiveSoundPlayOrder }); // Cache the bIsPlotActive flag in case this sound returns in future if ((*OutActiveSoundEntry)->bIsPlotActive) { PlottingSoundEntries.FindOrAdd((*OutActiveSoundEntry)->GetEntryID()); } else if (PlottingSoundEntries.Contains((*OutActiveSoundEntry)->GetEntryID())) { PlottingSoundEntries.Remove((*OutActiveSoundEntry)->GetEntryID()); } } } else { // Keep track of any messages that have sent stop but no start message // In rare cases these can be processed out of order SoundsStoppedBeforeStart.Add(Msg.ActiveSoundPlayOrder); } })
640 Вызывает UpdateAggregateActiveSoundData()
642 Возвращает true
```

<a id="sym-99921"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 341 · function

```
TSharedPtr<FSoundDashboardEntry> * UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50402(const FSoundStartMessage& Msg)
```

Лямбда AST · строки 341–346

```
340 Захват лямбды — [this, &ActiveSoundEntryReturn]
342 Записывает в ActiveSoundEntryReturn значение nullptr
344 Вызывает GetOrCreateActiveSoundEntry(Msg, ActiveSoundEntryReturn)
345 Возвращает &ActiveSoundEntryReturn
```

<a id="sym-99922"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 350 · function

```
TSharedPtr<FSoundDashboardEntry> * UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50502(const FSoundIsAlivePingMessage& Msg)
```

Лямбда AST · строки 350–356

```
349 Захват лямбды — [this, &AlivePingSoundEntryReturn]
351 Записывает в AlivePingSoundEntryReturn значение nullptr
353 Вызывает CreateAndGetActiveSoundEntryIfNotFound(Msg, AlivePingSoundEntryReturn)
355 Возвращает &AlivePingSoundEntryReturn
```

<a id="sym-99923"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 360 · function

```
TSharedPtr<FSoundDashboardEntry> * UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50602(const FSoundWaveStartMessage& Msg)
```

Лямбда AST · строки 360–365

```
359 Захват лямбды — [this, &SoundWaveActiveEntryReturn]
361 Записывает в SoundWaveActiveEntryReturn значение nullptr
363 Вызывает GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, SoundWaveActiveEntryReturn)
364 Возвращает &SoundWaveActiveEntryReturn
```

<a id="sym-99924"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 369 · function

```
TSharedPtr<FSoundDashboardEntry> * UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50702(const FSoundParameterMessage& Msg)
```

Лямбда AST · строки 369–374

```
368 Захват лямбды — [this, &ParamReturn]
370 Записывает в ParamReturn значение nullptr
372 Вызывает GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, ParamReturn)
373 Возвращает &ParamReturn
```

<a id="sym-99925"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 378 · function

```
TSharedPtr<FSoundDashboardEntry> * UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50802(const FSoundStopMessage& Msg)
```

Лямбда AST · строки 378–383

```
377 Захват лямбды — [this, &SoundEntryReturn]
379 Записывает в SoundEntryReturn значение nullptr
381 Вызывает GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, SoundEntryReturn)
382 Возвращает &SoundEntryReturn
```

<a id="sym-99926"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 386 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50902(const FSoundStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 386–407

```
385 Захват лямбды — [this]
387 Если (OutActiveSoundEntry == nullptr || !OutActiveSoundEntry->IsValid())
389   Завершает вызов без значения
392 Объявляет — FSoundDashboardEntry& ActiveSoundEntryRef = *OutActiveSoundEntry->Get();
393 Вызывает ActiveSoundEntryRef.SetName(*Msg.Name)
394 Записывает в ActiveSoundEntryRef.EntryType значение Msg.EntryType
395 Записывает в ActiveSoundEntryRef.CategoryName значение FText::FromString(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType))
396 Записывает в ActiveSoundEntryRef.ActiveSoundPlayOrder значение Msg.ActiveSoundPlayOrder
398 Если (PlottingSoundEntries.Contains(ActiveSoundEntryRef.GetEntryID()))
400   Записывает в ActiveSoundEntryRef.bIsPlotActive значение true
403 Вызывает RestoreCachedStateForEntry(ActiveSoundEntryRef)
405 Записывает в ActiveSoundEntryRef.ActorLabel значение FText::FromString(*Msg.ActorLabel)
406 Записывает в ActiveSoundEntryRef.AudioComponentName значение FText::FromString(*Msg.AudioComponentName)
```

<a id="sym-99927"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 411 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50a02(const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 411–448

```
410 Захват лямбды — [this]
412 Если (OutActiveSoundEntry == nullptr || !OutActiveSoundEntry->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries((*OutActiveSoundEntry)->EntryType))
414   Завершает вызов без значения
418 Объявляет — const bool bEntryExists = (*OutActiveSoundEntry)->Children.ContainsByPredicate([&Msg](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && Msg.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; });
423 Если (bEntryExists)
425   Завершает вызов без значения
428 Объявляет — TSharedPtr<FSoundDashboardEntry> SoundWaveEntry = MakeShared<FSoundDashboardEntry>();
429 Записывает в SoundWaveEntry->DeviceId значение Msg.DeviceId
430 Записывает в SoundWaveEntry->WaveInstancePlayOrder значение Msg.WaveInstancePlayOrder
431 Записывает в SoundWaveEntry->ActiveSoundPlayOrder значение Msg.ActiveSoundPlayOrder
432 Записывает в SoundWaveEntry->Timestamp значение Msg.Timestamp
433 Вызывает SoundWaveEntry->SetName(*Msg.Name)
434 Записывает в SoundWaveEntry->EntryType значение Msg.EntryType
435 Записывает в SoundWaveEntry->CategoryName значение FText::FromString(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType))
436 Записывает в SoundWaveEntry->PinnedEntryType значение (*OutActiveSoundEntry)->PinnedEntryType
437 Записывает в SoundWaveEntry->ActorLabel значение FText::FromString(*Msg.ActorLabel)
438 Записывает в SoundWaveEntry->AudioComponentName значение FText::FromString(*Msg.AudioComponentName)
440 Если (PlottingSoundEntries.Contains(SoundWaveEntry->GetEntryID()))
442   Записывает в SoundWaveEntry->bIsPlotActive значение true
445 Вызывает RestoreCachedStateForEntry(*SoundWaveEntry)
447 Вызывает (*OutActiveSoundEntry)->Children.Add(SoundWaveEntry)
```

<a id="sym-99928"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50a02::__anonc02664b50b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 419 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50a02::__anonc02664b50b02(const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [&Msg]
420 Возвращает ChildEntry.IsValid() && Msg.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder
```

<a id="sym-99929"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 453 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50c02(const FSoundStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [this, &ProcessStartMessage]
454 Вызывает ProcessStartMessage(Msg, OutActiveSoundEntry)
```

<a id="sym-99930"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 459 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50d02(const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [this, &ProcessSoundWaveStartMessage]
460 Вызывает ProcessSoundWaveStartMessage(Msg, OutActiveSoundEntry)
```

<a id="sym-99931"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 465 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50e02(const FSoundIsAlivePingMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — [this, &ProcessStartMessage]
466 Вызывает ProcessStartMessage(Msg, OutActiveSoundEntry)
```

<a id="sym-99932"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 471 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b50f02(const FSoundWaveIsAlivePingMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [this, &ProcessSoundWaveStartMessage]
472 Вызывает ProcessSoundWaveStartMessage(Msg, OutActiveSoundEntry)
```

<a id="sym-99933"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 479 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51002(const FSoundPriorityMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 479–487

```
478 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
480 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
481 Если (SoundEntry == nullptr)
483   Завершает вызов без значения
486 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Priority, SoundEntry->PriorityDataPoint, SoundEntry->PriorityDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99934"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 492 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51102(const FSoundDistanceMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 492–500

```
491 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
493 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
494 Если (SoundEntry == nullptr)
496   Завершает вызов без значения
499 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Distance, SoundEntry->DistanceDataPoint, SoundEntry->DistanceDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99935"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 505 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51202(const FSoundDistanceAttenuationMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 505–513

```
504 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
506 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
507 Если (SoundEntry == nullptr)
509   Завершает вызов без значения
512 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.DistanceAttenuation, SoundEntry->DistanceAttenuationDataPoint, SoundEntry->DistanceAttenuationDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99936"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 518 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51302(const FSoundLPFFreqMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 518–526

```
517 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
519 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
520 Если (SoundEntry == nullptr)
522   Завершает вызов без значения
525 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.LPFFrequency, SoundEntry->LPFFreqDataPoint, SoundEntry->LPFFreqDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99937"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 531 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51402(const FSoundHPFFreqMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 531–539

```
530 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
532 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
533 Если (SoundEntry == nullptr)
535   Завершает вызов без значения
538 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.HPFFrequency, SoundEntry->HPFFreqDataPoint, SoundEntry->HPFFreqDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99938"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 544 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51502(const FSoundEnvelopeMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 544–552

```
543 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
545 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
546 Если (SoundEntry == nullptr)
548   Завершает вызов без значения
551 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Envelope, SoundEntry->AmplitudeDataPoint, SoundEntry->AmplitudeDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99939"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 557 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51602(const FSoundVolumeMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 557–565

```
556 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
558 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
559 Если (SoundEntry == nullptr)
561   Завершает вызов без значения
564 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Volume, SoundEntry->VolumeDataPoint, SoundEntry->VolumeDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99940"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 570 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51702(const FSoundPitchMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 570–578

```
569 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
571 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
572 Если (SoundEntry == nullptr)
574   Завершает вызов без значения
577 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.Pitch, SoundEntry->PitchDataPoint, SoundEntry->PitchDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99941"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 583 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51802(const FSoundRelativeRenderCostMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 583–591

```
582 Захват лямбды — [this, &EntriesWithPoppedDataPoints]
584 Объявляет — FSoundDashboardEntry* SoundEntry = FSoundTraceProviderPrivate::FindWaveEntryInActiveSound(Msg.WaveInstancePlayOrder, OutActiveSoundEntry);
585 Если (SoundEntry == nullptr)
587   Завершает вызов без значения
590 Вызывает FSoundTraceProviderPrivate::UpdateParameterEntry(Msg, Msg.RelativeRenderCost, SoundEntry->RelativeRenderCostDataPoint, SoundEntry->RelativeRenderCostDataRange, EntriesWithPoppedDataPoints)
```

<a id="sym-99942"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 596 · function

```
UE::Audio::Insights::FSoundTraceProvider::ProcessMessages::__anonc02664b51902(const FSoundStopMessage& Msg, const TSharedPtr<FSoundDashboardEntry>* OutActiveSoundEntry)
```

Лямбда AST · строки 596–638

```
595 Захват лямбды — [this]
597 Если (OutActiveSoundEntry && OutActiveSoundEntry->IsValid())
599   Если ((*OutActiveSoundEntry)->Timestamp < Msg.Timestamp)
601     Объявляет — const double TimeoutTimestamp = FPlatformTime::Seconds() + DashboardTimeoutTime;
603     Записывает в (*OutActiveSoundEntry)->TimeoutTimestamp значение TimeoutTimestamp
604     Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry : (*OutActiveSoundEntry)->Children)
606       Объявляет — FSoundDashboardEntry& SoundWaveEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get());
607       Записывает в SoundWaveEntry.TimeoutTimestamp значение TimeoutTimestamp
609       Если (SoundWaveEntry.bIsPlotActive)
611         Вызывает PlottingSoundEntries.FindOrAdd(SoundWaveEntry.GetEntryID())
613       Иначе
613         Если (PlottingSoundEntries.Contains(SoundWaveEntry.GetEntryID()))
615           Вызывает PlottingSoundEntries.Remove(SoundWaveEntry.GetEntryID())
619     Вызывает EntriesTimingOut.Push(SoundMessageIDs{ Msg.DeviceId, Msg.ActiveSoundPlayOrder })
622     Если ((*OutActiveSoundEntry)->bIsPlotActive)
624       Вызывает PlottingSoundEntries.FindOrAdd((*OutActiveSoundEntry)->GetEntryID())
626     Иначе
626       Если (PlottingSoundEntries.Contains((*OutActiveSoundEntry)->GetEntryID()))
628         Вызывает PlottingSoundEntries.Remove((*OutActiveSoundEntry)->GetEntryID())
632 Иначе
636   Вызывает SoundsStoppedBeforeStart.Add(Msg.ActiveSoundPlayOrder)
```

<a id="sym-99943"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessManuallyUpdatedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 645 · function

```
bool UE::Audio::Insights::FSoundTraceProvider::ProcessManuallyUpdatedEntries()
```

AST · строки 645–680

```
648 Объявляет — const double CurrentTimeStamp = FPlatformTime::Seconds();
650 Объявляет — int32 NumToTrim = 0;
651 Перебор — for (const SoundMessageIDs SoundMessageIDs : EntriesTimingOut)
653   Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr;
654   Вызывает GetActiveSoundEntryFromIDs(SoundMessageIDs.ActiveSoundPlayOrder, ActiveSoundEntry)
656   Если (!ActiveSoundEntry.IsValid())
658     Операция — NumToTrim++
659     Переходит к следующей итерации — continue;
662   Если (ActiveSoundEntry->TimeoutTimestamp <= CurrentTimeStamp)
664     Вызывает RemoveActiveSoundEntry(ActiveSoundEntry)
665     Операция — NumToTrim++
667   Иначе
669     Выходит из ближайшего цикла или switch — break;
673 Если (NumToTrim > 0)
675   Вызывает EntriesTimingOut.RemoveAt(0, NumToTrim, EAllowShrinking::No)
676   Возвращает true
679 Возвращает false
```

<a id="sym-99944"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 682 · function

```
void UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry(const FSoundStartMessage & Msg,TSharedPtr<FSoundDashboardEntry> & OutReturnedSoundEntry)
```

AST · строки 682–752

```
684 Записывает в OutReturnedSoundEntry значение nullptr
688 Если (SoundsStoppedBeforeStart.Contains(Msg.ActiveSoundPlayOrder))
690   Вызывает SoundsStoppedBeforeStart.Remove(Msg.ActiveSoundPlayOrder)
691   Завершает вызов без значения
694 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.EntryType, [this, &OutReturnedSoundEntry, &Msg](TSharedPtr<FSoundDashboardEntry>& CategoryEntry) { if (!CategoryEntry.IsValid()) { CategoryEntry = MakeShared<FSoundDashboardEntry>(); CategoryEntry->DeviceId = Msg.DeviceId; CategoryEntry->EntryType = Msg.EntryType; CategoryEntry->SetName(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType)); CategoryEntry->bIsCategory = true; } TSharedPtr<IDashboardDataTreeViewEntry>* ActiveSoundEntry = CategoryEntry->Children.FindByPredicate([&Msg](TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry) { FSoundDashboardEntry& NewEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get()); return NewEntry.ActiveSoundPlayOrder == Msg.ActiveSoundPlayOrder; }); if (ActiveSoundEntry == nullptr || !ActiveSoundEntry->IsValid()) { TSharedPtr<FSoundDashboardEntry> NewEntry = MakeShared<FSoundDashboardEntry>(); NewEntry->DeviceId = Msg.DeviceId; NewEntry->ActiveSoundPlayOrder = Msg.ActiveSoundPlayOrder; CategoryEntry->Children.Add(NewEntry); ActiveSoundToEntryKeysMap.Add(Msg.ActiveSoundPlayOrder, SoundEntryKeys{ Msg.EntryType, Msg.DeviceId }); OutReturnedSoundEntry = NewEntry; } else { TSharedPtr<FSoundDashboardEntry> NewEntry = StaticCastSharedPtr<FSoundDashboardEntry>(*ActiveSoundEntry); if (NewEntry->TimeoutTimestamp != INVALID_TIMEOUT) { NewEntry->TimeoutTimestamp = INVALID_TIMEOUT; EntriesTimingOut.RemoveAll([&Msg](const SoundMessageIDs& SoundMessageIDs) { return Msg.DeviceId == SoundMessageIDs.DeviceId && Msg.ActiveSoundPlayOrder == SoundMessageIDs.ActiveSoundPlayOrder; }); // If this entry has SoundWaves, they will replay with new play order IDs, so we need to clear the old ones out NewEntry->Children.RemoveAll([](TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry) { FSoundDashboardEntry& SoundWaveEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get()); return SoundWaveEntry.TimeoutTimestamp != INVALID_TIMEOUT; }); } OutReturnedSoundEntry = NewEntry; } if (OutReturnedSoundEntry == nullptr) { return; } OutReturnedSoundEntry->Timestamp = Msg.Timestamp; })
```

<a id="sym-99945"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 695 · function

```
UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02(TSharedPtr<FSoundDashboardEntry>& CategoryEntry)
```

Лямбда AST · строки 695–751

```
694 Захват лямбды — [this, &OutReturnedSoundEntry, &Msg]
696 Если (!CategoryEntry.IsValid())
698   Записывает в CategoryEntry значение MakeShared<FSoundDashboardEntry>()
699   Записывает в CategoryEntry->DeviceId значение Msg.DeviceId
700   Записывает в CategoryEntry->EntryType значение Msg.EntryType
701   Вызывает CategoryEntry->SetName(FSoundTraceProviderPrivate::GetEntryTypeDisplayName(Msg.EntryType))
702   Записывает в CategoryEntry->bIsCategory значение true
705 Объявляет — TSharedPtr<IDashboardDataTreeViewEntry>* ActiveSoundEntry = CategoryEntry->Children.FindByPredicate([&Msg](TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry) { FSoundDashboardEntry& NewEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get()); return NewEntry.ActiveSoundPlayOrder == Msg.ActiveSoundPlayOrder; });
711 Если (ActiveSoundEntry == nullptr || !ActiveSoundEntry->IsValid())
713   Объявляет — TSharedPtr<FSoundDashboardEntry> NewEntry = MakeShared<FSoundDashboardEntry>();
714   Записывает в NewEntry->DeviceId значение Msg.DeviceId
715   Записывает в NewEntry->ActiveSoundPlayOrder значение Msg.ActiveSoundPlayOrder
717   Вызывает CategoryEntry->Children.Add(NewEntry)
719   Вызывает ActiveSoundToEntryKeysMap.Add(Msg.ActiveSoundPlayOrder, SoundEntryKeys{ Msg.EntryType, Msg.DeviceId })
721   Записывает в OutReturnedSoundEntry значение NewEntry
723 Иначе
725   Объявляет — TSharedPtr<FSoundDashboardEntry> NewEntry = StaticCastSharedPtr<FSoundDashboardEntry>(*ActiveSoundEntry);
726   Если (NewEntry->TimeoutTimestamp != INVALID_TIMEOUT)
728     Записывает в NewEntry->TimeoutTimestamp значение INVALID_TIMEOUT
730     Вызывает EntriesTimingOut.RemoveAll([&Msg](const SoundMessageIDs& SoundMessageIDs) { return Msg.DeviceId == SoundMessageIDs.DeviceId && Msg.ActiveSoundPlayOrder == SoundMessageIDs.ActiveSoundPlayOrder; })
736     Вызывает NewEntry->Children.RemoveAll([](TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry) { FSoundDashboardEntry& SoundWaveEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get()); return SoundWaveEntry.TimeoutTimestamp != INVALID_TIMEOUT; })
742   Записывает в OutReturnedSoundEntry значение NewEntry
745 Если (OutReturnedSoundEntry == nullptr)
747   Завершает вызов без значения
750 Записывает в OutReturnedSoundEntry->Timestamp значение Msg.Timestamp
```

<a id="sym-99946"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 706 · function

```
UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51b02(TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry)
```

Лямбда AST · строки 706–709

```
705 Захват лямбды — [&Msg]
707 Объявляет — FSoundDashboardEntry& NewEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get());
708 Возвращает NewEntry.ActiveSoundPlayOrder == Msg.ActiveSoundPlayOrder
```

<a id="sym-99947"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 731 · function

```
UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51c02(const SoundMessageIDs& SoundMessageIDs)
```

Лямбда AST · строки 731–733

```
730 Захват лямбды — [&Msg]
732 Возвращает Msg.DeviceId == SoundMessageIDs.DeviceId && Msg.ActiveSoundPlayOrder == SoundMessageIDs.ActiveSoundPlayOrder
```

<a id="sym-99948"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 737 · function

```
UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry::__anonc02664b51a02::__anonc02664b51d02(TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry)
```

Лямбда AST · строки 737–740

```
736 Захват лямбды — []
738 Объявляет — FSoundDashboardEntry& SoundWaveEntry = FSoundTraceProviderPrivate::CastEntry(*ChildEntry.Get());
739 Возвращает SoundWaveEntry.TimeoutTimestamp != INVALID_TIMEOUT
```

<a id="sym-99949"></a>

## UE::Audio::Insights::FSoundTraceProvider::CreateAndGetActiveSoundEntryIfNotFound

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 754 · function

```
void UE::Audio::Insights::FSoundTraceProvider::CreateAndGetActiveSoundEntryIfNotFound(const FSoundStartMessage & Msg,TSharedPtr<FSoundDashboardEntry> & OutReturnedSoundEntry)
```

AST · строки 754–767

```
756 Записывает в OutReturnedSoundEntry значение nullptr
758 Вызывает GetActiveSoundEntryFromIDs(Msg.ActiveSoundPlayOrder, OutReturnedSoundEntry)
759 Если (!OutReturnedSoundEntry.IsValid())
761   Вызывает GetOrCreateActiveSoundEntry(Msg, OutReturnedSoundEntry)
763 Иначе
765   Вызывает OutReturnedSoundEntry.Reset()
```

<a id="sym-99950"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetActiveSoundEntryFromIDs

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 769 · function

```
void UE::Audio::Insights::FSoundTraceProvider::GetActiveSoundEntryFromIDs(const uint32 ActiveSoundPlayOrder,TSharedPtr<FSoundDashboardEntry> & OutActiveSoundEntry)
```

AST · строки 769–780

```
771 Объявляет — const SoundEntryKeys* SoundEntryKeys = ActiveSoundToEntryKeysMap.Find(ActiveSoundPlayOrder);
772 Если (SoundEntryKeys == nullptr)
774   Завершает вызов без значения
777 Объявляет — TSharedPtr<FSoundDashboardEntry>* CategoryEntry = FindDeviceEntry(SoundEntryKeys->DeviceId, SoundEntryKeys->EntryType);
779 Вызывает FSoundTraceProviderPrivate::FindActiveSoundEntryInCategory(CategoryEntry, ActiveSoundPlayOrder, OutActiveSoundEntry)
```

<a id="sym-99951"></a>

## UE::Audio::Insights::FSoundTraceProvider::RemoveActiveSoundEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 782 · function

```
void UE::Audio::Insights::FSoundTraceProvider::RemoveActiveSoundEntry(TSharedPtr<FSoundDashboardEntry> OutActiveSoundEntry)
```

AST · строки 782–811

```
784 Если (!OutActiveSoundEntry.IsValid())
786   Завершает вызов без значения
789 Объявляет — const uint32 ActiveSoundPlayOrder = OutActiveSoundEntry->ActiveSoundPlayOrder;
790 Объявляет — const SoundEntryKeys* SoundEntryKeys = ActiveSoundToEntryKeysMap.Find(ActiveSoundPlayOrder);
792 Если (SoundEntryKeys == nullptr)
794   Завершает вызов без значения
797 Объявляет — TSharedPtr<FSoundDashboardEntry>* CategoryEntry = FindDeviceEntry(SoundEntryKeys->DeviceId, SoundEntryKeys->EntryType);
798 Если (CategoryEntry == nullptr || !CategoryEntry->IsValid())
800   Завершает вызов без значения
803 Вызывает (*CategoryEntry)->Children.Remove(OutActiveSoundEntry)
805 Если ((*CategoryEntry)->Children.Num() == 0)
807   Вызывает RemoveDeviceEntry(SoundEntryKeys->DeviceId, OutActiveSoundEntry->EntryType)
810 Вызывает ActiveSoundToEntryKeysMap.Remove(ActiveSoundPlayOrder)
```

<a id="sym-99952"></a>

## UE::Audio::Insights::FSoundTraceProvider::UpdateAggregateActiveSoundData

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 813 · function

```
void UE::Audio::Insights::FSoundTraceProvider::UpdateAggregateActiveSoundData()
```

AST · строки 813–835

```
815 Объявляет — using namespace FSoundTraceProviderPrivate;
817 Перебор — for (const auto& [AudioDeviceID, DeviceData] : DeviceDataMap)
819   Перебор — for (const auto& [EntryType, SoundDashboardEntry] : DeviceData)
821     Если (!SoundDashboardEntry.IsValid() || !EntryTypeHasSoundWaveEntries(EntryType))
823       Переходит к следующей итерации — continue;
826     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ActiveSoundEntry : SoundDashboardEntry->Children)
828       Если (ActiveSoundEntry.IsValid())
830         Вызывает CollectAggregateData(CastEntry(*ActiveSoundEntry))
```

<a id="sym-99953"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 837 · function

```
void UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData(FSoundDashboardEntry & ActiveSoundEntry)
```

AST · строки 837–951

```
839 Объявляет — using namespace FSoundTraceProviderPrivate;
841 Объявляет — const int32 NumWaveInstances = ActiveSoundEntry.Children.Num();
842 Если (NumWaveInstances <= 0)
844   Завершает вызов без значения
847 Операция — struct FCumulativeDataPoint { float TotalAccumulationDataPoint = { 0.0f }; int32 NumDataPoints = 0; }
853 Объявляет — auto AccumulateDataPoints = [](const FCumulativeDataPoint& AccumulativeValue, const float DataPoint) -> FCumulativeDataPoint { return { AccumulativeValue.TotalAccumulationDataPoint + DataPoint, AccumulativeValue.NumDataPoints + 1 }; };
862 Объявляет — auto AverageDataPoints = [](const FCumulativeDataPoint& DataPointsTotal) -> float { if (DataPointsTotal.NumDataPoints == 0) { return 0.0f; } return DataPointsTotal.TotalAccumulationDataPoint / static_cast<float>(DataPointsTotal.NumDataPoints); };
872 Объявляет — auto AddSingleValueToBuffer = [](::Audio::TCircularAudioBuffer<FDataPoint>& To, const FDataPoint& Value) { if (To.Num() > 0) { To.Pop(1); } To.Push(Value); };
882 Объявляет — float MaxVolume = 0.0f;
883 Объявляет — float MinDistance = TNumericLimits<float>::Max();
884 Объявляет — float MaxPriority = 0.0f;
886 Объявляет — float AveragePeakAmp = 0.0f;
887 Объявляет — FCumulativeDataPoint CumulativePeakAmplitude;
889 Объявляет — float AveragePitch = 0.0f;
890 Объявляет — FCumulativeDataPoint CumulativePitch;
892 Объявляет — float AverageDistanceAttenuation = 0.0f;
893 Объявляет — FCumulativeDataPoint CumulativeDistanceAttenuation;
895 Объявляет — float AverageLPFFreq = 0.0f;
896 Объявляет — FCumulativeDataPoint CumulativeLPFFreq;
898 Объявляет — float AverageHPFFreq = 0.0f;
899 Объявляет — FCumulativeDataPoint CumulativeHPFFreq;
901 Объявляет — FCumulativeDataPoint CumulativeRelativeRenderCost;
903 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& WaveInstanceEntry : ActiveSoundEntry.Children)
905   Объявляет — const FSoundDashboardEntry& WaveSoundEntry = CastEntry(*WaveInstanceEntry);
907   Записывает в MaxVolume значение FMath::Max(MaxVolume, WaveSoundEntry.VolumeDataPoint)
908   Записывает в MinDistance значение FMath::Min(MinDistance, WaveSoundEntry.DistanceDataPoint)
909   Записывает в MaxPriority значение FMath::Max(MaxPriority, WaveSoundEntry.PriorityDataPoint)
911   Записывает в CumulativePeakAmplitude значение AccumulateDataPoints(CumulativePeakAmplitude, WaveSoundEntry.AmplitudeDataPoint)
912   Записывает в CumulativePitch значение AccumulateDataPoints(CumulativePitch, WaveSoundEntry.PitchDataPoint)
913   Записывает в CumulativeDistanceAttenuation значение AccumulateDataPoints(CumulativeDistanceAttenuation, WaveSoundEntry.DistanceAttenuationDataPoint)
914   Записывает в CumulativeLPFFreq значение AccumulateDataPoints(CumulativeLPFFreq, WaveSoundEntry.LPFFreqDataPoint)
915   Записывает в CumulativeHPFFreq значение AccumulateDataPoints(CumulativeHPFFreq, WaveSoundEntry.HPFFreqDataPoint)
916   Записывает в CumulativeRelativeRenderCost значение AccumulateDataPoints(CumulativeRelativeRenderCost, WaveSoundEntry.RelativeRenderCostDataPoint)
919 Записывает в AveragePeakAmp значение AverageDataPoints(CumulativePeakAmplitude)
920 Записывает в AveragePitch значение AverageDataPoints(CumulativePitch)
921 Записывает в AverageDistanceAttenuation значение AverageDataPoints(CumulativeDistanceAttenuation)
922 Записывает в AverageLPFFreq значение AverageDataPoints(CumulativeLPFFreq)
923 Записывает в AverageHPFFreq значение AverageDataPoints(CumulativeHPFFreq)
925 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.VolumeDataRange, { ActiveSoundEntry.Timestamp, MaxVolume })
926 Записывает в ActiveSoundEntry.VolumeDataPoint значение MaxVolume
928 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.DistanceDataRange, { ActiveSoundEntry.Timestamp, MinDistance })
929 Записывает в ActiveSoundEntry.DistanceDataPoint значение MinDistance
931 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.DistanceAttenuationDataRange, { ActiveSoundEntry.Timestamp, AverageDistanceAttenuation })
932 Записывает в ActiveSoundEntry.DistanceAttenuationDataPoint значение AverageDistanceAttenuation
934 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.LPFFreqDataRange, { ActiveSoundEntry.Timestamp, AverageLPFFreq })
935 Записывает в ActiveSoundEntry.LPFFreqDataPoint значение AverageLPFFreq
937 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.HPFFreqDataRange, { ActiveSoundEntry.Timestamp, AverageHPFFreq })
938 Записывает в ActiveSoundEntry.HPFFreqDataPoint значение AverageHPFFreq
940 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.PriorityDataRange, { ActiveSoundEntry.Timestamp, MaxPriority })
941 Записывает в ActiveSoundEntry.PriorityDataPoint значение MaxPriority
943 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.AmplitudeDataRange, { ActiveSoundEntry.Timestamp, AveragePeakAmp })
944 Записывает в ActiveSoundEntry.AmplitudeDataPoint значение AveragePeakAmp
946 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.PitchDataRange, { ActiveSoundEntry.Timestamp, AveragePitch })
947 Записывает в ActiveSoundEntry.PitchDataPoint значение AveragePitch
949 Вызывает AddSingleValueToBuffer(ActiveSoundEntry.RelativeRenderCostDataRange, { ActiveSoundEntry.Timestamp, CumulativeRelativeRenderCost.TotalAccumulationDataPoint })
950 Записывает в ActiveSoundEntry.RelativeRenderCostDataPoint значение CumulativeRelativeRenderCost.TotalAccumulationDataPoint
```

<a id="sym-99954"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b51e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 854 · function

```
FCumulativeDataPoint UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b51e02(const FCumulativeDataPoint& AccumulativeValue, const float DataPoint)
```

Лямбда AST · строки 854–860

```
853 Захват лямбды — []
855 Возвращает { AccumulativeValue.TotalAccumulationDataPoint + DataPoint, AccumulativeValue.NumDataPoints + 1 }
```

<a id="sym-99955"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b51f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 863 · function

```
float UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b51f02(const FCumulativeDataPoint& DataPointsTotal)
```

Лямбда AST · строки 863–870

```
862 Захват лямбды — []
864 Если (DataPointsTotal.NumDataPoints == 0)
866   Возвращает 0.0f
869 Возвращает DataPointsTotal.TotalAccumulationDataPoint / static_cast<float>(DataPointsTotal.NumDataPoints)
```

<a id="sym-99956"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b52002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 873 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData::__anonc02664b52002(::Audio::TCircularAudioBuffer<FDataPoint>& To, const FDataPoint& Value)
```

Лямбда AST · строки 873–880

```
872 Захват лямбды — []
874 Если (To.Num() > 0)
876   Вызывает To.Pop(1)
879 Вызывает To.Push(Value)
```

<a id="sym-99957"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 953 · function

```
void UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 953–1227

```
955 Объявляет — using namespace FSoundTraceProviderPrivate;
957 Объявляет — auto InitActiveSoundEntry = [this](const FSoundStartMessage& Msg, FSoundDashboardEntry& OutActiveSoundEntry) { OutActiveSoundEntry.SetName(*Msg.Name); OutActiveSoundEntry.EntryType = Msg.EntryType; OutActiveSoundEntry.bForceKeepEntryAlive = false; OutActiveSoundEntry.ActorLabel = FText::FromString(*Msg.ActorLabel); OutActiveSoundEntry.AudioComponentName = FText::FromString(*Msg.AudioComponentName); if (!OutActiveSoundEntry.bIsPlotActive) { OutActiveSoundEntry.bIsPlotActive = PlottingSoundEntries.Contains(OutActiveSoundEntry.GetEntryID()); } RestoreCachedStateForEntry(OutActiveSoundEntry); };
973 Объявляет — auto CreateChildEntry = [this](const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>& OutParentSoundEntry) { TSharedPtr<FSoundDashboardEntry> ChildEntry = MakeShared<FSoundDashboardEntry>(); ChildEntry->DeviceId = Msg.DeviceId; ChildEntry->WaveInstancePlayOrder = Msg.WaveInstancePlayOrder; ChildEntry->ActiveSoundPlayOrder = Msg.ActiveSoundPlayOrder; ChildEntry->Timestamp = Msg.Timestamp; ChildEntry->SetName(*Msg.Name); ChildEntry->ActorLabel = FText::FromString(*Msg.ActorLabel); ChildEntry->AudioComponentName = FText::FromString(*Msg.AudioComponentName); ChildEntry->EntryType = Msg.EntryType; ChildEntry->bForceKeepEntryAlive = false; if (!ChildEntry->bIsPlotActive) { ChildEntry->bIsPlotActive = PlottingSoundEntries.Contains(ChildEntry->GetEntryID()); } RestoreCachedStateForEntry(*ChildEntry); OutParentSoundEntry->Children.Add(ChildEntry); };
996 Перебор — for (const auto& [AudioDeviceID, DeviceData] : DeviceDataMap)
998   Перебор — for (const auto& [EntryType, SoundDashboardEntry] : DeviceData)
1000     Вызывает CacheIsPlottingFlagRecursive(SoundDashboardEntry)
1001     Вызывает CachePinnedFlagRecursive(SoundDashboardEntry)
1005 Объявляет — TSet<uint32> AliveActiveSoundIDs;
1006 Объявляет — TSet<uint32> AliveWaveInstanceIDs;
1010 Объявляет — constexpr double MaxLookbackTime = 2.0;
1011 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
1014 Объявляет — auto ProcessStartMessage = [this, &AliveActiveSoundIDs, &InitActiveSoundEntry](const FSoundStartMessage& StartCachedMessage) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr; GetOrCreateActiveSoundEntry(StartCachedMessage, ActiveSoundEntry); if (!ActiveSoundEntry.IsValid()) { return; } AliveActiveSoundIDs.Add(StartCachedMessage.ActiveSoundPlayOrder); InitActiveSoundEntry(StartCachedMessage, *ActiveSoundEntry); };
1028 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
1029 Вызывает CacheManager.IterateOverRange<FSoundStartMessage>(SoundMessageNames::SoundStart, RangeCheckStart, TimeMarker, [&ProcessStartMessage](const FSoundStartMessage& StartCachedMessage) { ProcessStartMessage(StartCachedMessage); })
1035 Объявляет — auto ProcessSoundIsAlivePingMessage = [this, &AliveActiveSoundIDs, &InitActiveSoundEntry](const FSoundIsAlivePingMessage& IsAlivePingCachedMessage) { AliveActiveSoundIDs.Add(IsAlivePingCachedMessage.ActiveSoundPlayOrder); TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr; CreateAndGetActiveSoundEntryIfNotFound(IsAlivePingCachedMessage, ActiveSoundEntry); if (!ActiveSoundEntry.IsValid()) { return; } InitActiveSoundEntry(IsAlivePingCachedMessage, *ActiveSoundEntry); };
1050 Вызывает CacheManager.IterateOverRange<FSoundIsAlivePingMessage>(SoundMessageNames::SoundIsAlivePing, RangeCheckStart, TimeMarker, [&ProcessSoundIsAlivePingMessage](const FSoundIsAlivePingMessage& IsAlivePingCachedMessage) { ProcessSoundIsAlivePingMessage(IsAlivePingCachedMessage); })
1057 Объявляет — auto ProcessSoundWaveStartMessage = [this, &AliveActiveSoundIDs, &AliveWaveInstanceIDs, &CreateChildEntry](const FSoundWaveStartMessage& SoundWaveStartCachedMessage) { TSharedPtr<FSoundDashboardEntry> ParentSoundEntryReturn = nullptr; GetActiveSoundEntryFromIDs(SoundWaveStartCachedMessage.ActiveSoundPlayOrder, ParentSoundEntryReturn); if (ParentSoundEntryReturn == nullptr || !ParentSoundEntryReturn->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries(ParentSoundEntryReturn->EntryType)) { return; } AliveActiveSoundIDs.Add(SoundWaveStartCachedMessage.ActiveSoundPlayOrder); AliveWaveInstanceIDs.Add(SoundWaveStartCachedMessage.WaveInstancePlayOrder); const bool bEntryExists = ParentSoundEntryReturn->Children.ContainsByPredicate([&SoundWaveStartCachedMessage](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && SoundWaveStartCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; }); if (bEntryExists) { return; } CreateChildEntry(SoundWaveStartCachedMessage, ParentSoundEntryReturn); };
1083 Вызывает CacheManager.IterateOverRange<FSoundWaveStartMessage>(SoundMessageNames::SoundWaveStart, RangeCheckStart, TimeMarker, [&ProcessSoundWaveStartMessage](const FSoundWaveStartMessage& SoundWaveStartCachedMessage) { ProcessSoundWaveStartMessage(SoundWaveStartCachedMessage); })
1090 Объявляет — auto ProcessSoundWaveIsAlivePingMessage = [this, &AliveActiveSoundIDs, &AliveWaveInstanceIDs, &CreateChildEntry](const FSoundWaveIsAlivePingMessage& SoundWaveIsAlivePingCachedMessage) { TSharedPtr<FSoundDashboardEntry> ParentSoundIsAlivePingEntryReturn = nullptr; GetActiveSoundEntryFromIDs(SoundWaveIsAlivePingCachedMessage.ActiveSoundPlayOrder, ParentSoundIsAlivePingEntryReturn); if (ParentSoundIsAlivePingEntryReturn == nullptr || !ParentSoundIsAlivePingEntryReturn->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries(ParentSoundIsAlivePingEntryReturn->EntryType)) { return; } AliveActiveSoundIDs.Add(SoundWaveIsAlivePingCachedMessage.ActiveSoundPlayOrder); AliveWaveInstanceIDs.Add(SoundWaveIsAlivePingCachedMessage.WaveInstancePlayOrder); // Avoid creating duplicate entries when receiving the IsAlivePing message const bool bEntryExists = ParentSoundIsAlivePingEntryReturn->Children.ContainsByPredicate([&SoundWaveIsAlivePingCachedMessage](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && SoundWaveIsAlivePingCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; }); if (bEntryExists) { return; } CreateChildEntry(SoundWaveIsAlivePingCachedMessage, ParentSoundIsAlivePingEntryReturn); };
1117 Вызывает CacheManager.IterateOverRange<FSoundWaveIsAlivePingMessage>(SoundMessageNames::SoundWaveIsAlivePing, RangeCheckStart, TimeMarker, [&ProcessSoundWaveIsAlivePingMessage](const FSoundWaveIsAlivePingMessage& SoundWaveIsAlivePingCachedMessage) { ProcessSoundWaveIsAlivePingMessage(SoundWaveIsAlivePingCachedMessage); })
1124 Объявляет — auto ProcessSoundStopMessageMessage = [this, &AliveWaveInstanceIDs](const FSoundStopMessage& StopCachedMessage) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr; GetActiveSoundEntryFromIDs(StopCachedMessage.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (ActiveSoundEntry->Timestamp < StopCachedMessage.Timestamp) { if (ActiveSoundEntry->bIsPlotActive) { ActiveSoundEntry->bForceKeepEntryAlive = true; } else { // This active sound has been stopped, clean up any child Wave Instance play orders for (auto Iter = ActiveSoundEntry->Children.CreateConstIterator(); Iter; ++Iter) { const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry = *Iter; if (ChildEntry.IsValid()) { AliveWaveInstanceIDs.Remove(CastEntry(*ChildEntry).WaveInstancePlayOrder); } } RemoveActiveSoundEntry(ActiveSoundEntry); } } else { // This active sound is alive, but may have virtualized/realized // Remove any old wave instances that are no longer alive for (auto Iter = ActiveSoundEntry->Children.CreateIterator(); Iter; ++Iter) { const TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry = *Iter; if (!ChildEntry.IsValid()) { Iter.RemoveCurrent(); } else if (CastEntry(*ChildEntry).Timestamp < StopCachedMessage.Timestamp) { AliveWaveInstanceIDs.Remove(CastEntry(*ChildEntry).WaveInstancePlayOrder); Iter.RemoveCurrent(); } } } } };
1173 Вызывает CacheManager.IterateOverRange<FSoundStopMessage>(SoundMessageNames::SoundStop, RangeCheckStart, TimeMarker, [&ProcessSoundStopMessageMessage](const FSoundStopMessage& StopCachedMessage) { ProcessSoundStopMessageMessage(StopCachedMessage); })
1178 Объявляет — TArray<uint32> ActiveSoundPlayOrderArray;
1179 Вызывает ActiveSoundToEntryKeysMap.GetKeys(ActiveSoundPlayOrderArray)
1183 Цикл — for (int ReverseIndex = ActiveSoundPlayOrderArray.Num() - 1; ReverseIndex >= 0; --ReverseIndex)
1185   Объявляет — const uint32 ActiveSoundPlayOrder = ActiveSoundPlayOrderArray[ReverseIndex];
1187   Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1188   Вызывает GetActiveSoundEntryFromIDs(ActiveSoundPlayOrder, ActiveSoundEntry)
1190   Если (!ActiveSoundEntry.IsValid())
1192     Переходит к следующей итерации — continue;
1195   Если (AliveActiveSoundIDs.Contains(ActiveSoundPlayOrder))
1198     Цикл — for (auto Iter = ActiveSoundEntry->Children.CreateIterator(); Iter; ++Iter)
1200       Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry = *Iter;
1201       Если (!ChildEntry.IsValid() || !AliveWaveInstanceIDs.Contains(CastEntry(*ChildEntry).WaveInstancePlayOrder))
1203         Вызывает Iter.RemoveCurrent()
1207   Иначе
1210     Цикл — for (auto Iter = ActiveSoundEntry->Children.CreateConstIterator(); Iter; ++Iter)
1212       Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry = *Iter;
1213       Если (ChildEntry.IsValid())
1215         Вызывает AliveWaveInstanceIDs.Remove(CastEntry(*ChildEntry).WaveInstancePlayOrder)
1219     Вызывает RemoveActiveSoundEntry(ActiveSoundEntry)
1223 Вызывает CollectParamsForTimestamp(CacheManager, TimeMarker)
1226 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
```

<a id="sym-99958"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 958 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52102(const FSoundStartMessage& Msg, FSoundDashboardEntry& OutActiveSoundEntry)
```

Лямбда AST · строки 958–971

```
957 Захват лямбды — [this]
959 Вызывает OutActiveSoundEntry.SetName(*Msg.Name)
960 Записывает в OutActiveSoundEntry.EntryType значение Msg.EntryType
961 Записывает в OutActiveSoundEntry.bForceKeepEntryAlive значение false
962 Записывает в OutActiveSoundEntry.ActorLabel значение FText::FromString(*Msg.ActorLabel)
963 Записывает в OutActiveSoundEntry.AudioComponentName значение FText::FromString(*Msg.AudioComponentName)
965 Если (!OutActiveSoundEntry.bIsPlotActive)
967   Записывает в OutActiveSoundEntry.bIsPlotActive значение PlottingSoundEntries.Contains(OutActiveSoundEntry.GetEntryID())
970 Вызывает RestoreCachedStateForEntry(OutActiveSoundEntry)
```

<a id="sym-99959"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 974 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52202(const FSoundWaveStartMessage& Msg, const TSharedPtr<FSoundDashboardEntry>& OutParentSoundEntry)
```

Лямбда AST · строки 974–994

```
973 Захват лямбды — [this]
975 Объявляет — TSharedPtr<FSoundDashboardEntry> ChildEntry = MakeShared<FSoundDashboardEntry>();
976 Записывает в ChildEntry->DeviceId значение Msg.DeviceId
977 Записывает в ChildEntry->WaveInstancePlayOrder значение Msg.WaveInstancePlayOrder
978 Записывает в ChildEntry->ActiveSoundPlayOrder значение Msg.ActiveSoundPlayOrder
979 Записывает в ChildEntry->Timestamp значение Msg.Timestamp
980 Вызывает ChildEntry->SetName(*Msg.Name)
981 Записывает в ChildEntry->ActorLabel значение FText::FromString(*Msg.ActorLabel)
982 Записывает в ChildEntry->AudioComponentName значение FText::FromString(*Msg.AudioComponentName)
983 Записывает в ChildEntry->EntryType значение Msg.EntryType
984 Записывает в ChildEntry->bForceKeepEntryAlive значение false
986 Если (!ChildEntry->bIsPlotActive)
988   Записывает в ChildEntry->bIsPlotActive значение PlottingSoundEntries.Contains(ChildEntry->GetEntryID())
991 Вызывает RestoreCachedStateForEntry(*ChildEntry)
993 Вызывает OutParentSoundEntry->Children.Add(ChildEntry)
```

<a id="sym-99960"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1015 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52302(const FSoundStartMessage& StartCachedMessage)
```

Лямбда AST · строки 1015–1026

```
1014 Захват лямбды — [this, &AliveActiveSoundIDs, &InitActiveSoundEntry]
1016 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr;
1017 Вызывает GetOrCreateActiveSoundEntry(StartCachedMessage, ActiveSoundEntry)
1019 Если (!ActiveSoundEntry.IsValid())
1021   Завершает вызов без значения
1024 Вызывает AliveActiveSoundIDs.Add(StartCachedMessage.ActiveSoundPlayOrder)
1025 Вызывает InitActiveSoundEntry(StartCachedMessage, *ActiveSoundEntry)
```

<a id="sym-99961"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1030 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52402(const FSoundStartMessage& StartCachedMessage)
```

Лямбда AST · строки 1030–1032

```
1029 Захват лямбды — [&ProcessStartMessage]
1031 Вызывает ProcessStartMessage(StartCachedMessage)
```

<a id="sym-99962"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1036 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52502(const FSoundIsAlivePingMessage& IsAlivePingCachedMessage)
```

Лямбда AST · строки 1036–1048

```
1035 Захват лямбды — [this, &AliveActiveSoundIDs, &InitActiveSoundEntry]
1037 Вызывает AliveActiveSoundIDs.Add(IsAlivePingCachedMessage.ActiveSoundPlayOrder)
1039 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr;
1040 Вызывает CreateAndGetActiveSoundEntryIfNotFound(IsAlivePingCachedMessage, ActiveSoundEntry)
1042 Если (!ActiveSoundEntry.IsValid())
1044   Завершает вызов без значения
1047 Вызывает InitActiveSoundEntry(IsAlivePingCachedMessage, *ActiveSoundEntry)
```

<a id="sym-99963"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1051 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52602(const FSoundIsAlivePingMessage& IsAlivePingCachedMessage)
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — [&ProcessSoundIsAlivePingMessage]
1052 Вызывает ProcessSoundIsAlivePingMessage(IsAlivePingCachedMessage)
```

<a id="sym-99964"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1058 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52702(const FSoundWaveStartMessage& SoundWaveStartCachedMessage)
```

Лямбда AST · строки 1058–1081

```
1057 Захват лямбды — [this, &AliveActiveSoundIDs, &AliveWaveInstanceIDs, &CreateChildEntry]
1059 Объявляет — TSharedPtr<FSoundDashboardEntry> ParentSoundEntryReturn = nullptr;
1060 Вызывает GetActiveSoundEntryFromIDs(SoundWaveStartCachedMessage.ActiveSoundPlayOrder, ParentSoundEntryReturn)
1062 Если (ParentSoundEntryReturn == nullptr || !ParentSoundEntryReturn->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries(ParentSoundEntryReturn->EntryType))
1064   Завершает вызов без значения
1067 Вызывает AliveActiveSoundIDs.Add(SoundWaveStartCachedMessage.ActiveSoundPlayOrder)
1068 Вызывает AliveWaveInstanceIDs.Add(SoundWaveStartCachedMessage.WaveInstancePlayOrder)
1070 Объявляет — const bool bEntryExists = ParentSoundEntryReturn->Children.ContainsByPredicate([&SoundWaveStartCachedMessage](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && SoundWaveStartCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; });
1075 Если (bEntryExists)
1077   Завершает вызов без значения
1080 Вызывает CreateChildEntry(SoundWaveStartCachedMessage, ParentSoundEntryReturn)
```

<a id="sym-99965"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52702::__anonc02664b52802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1071 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52702::__anonc02664b52802(const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry)
```

Лямбда AST · строки 1071–1073

```
1070 Захват лямбды — [&SoundWaveStartCachedMessage]
1072 Возвращает ChildEntry.IsValid() && SoundWaveStartCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder
```

<a id="sym-99966"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1084 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52902(const FSoundWaveStartMessage& SoundWaveStartCachedMessage)
```

Лямбда AST · строки 1084–1086

```
1083 Захват лямбды — [&ProcessSoundWaveStartMessage]
1085 Вызывает ProcessSoundWaveStartMessage(SoundWaveStartCachedMessage)
```

<a id="sym-99967"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1091 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52a02(const FSoundWaveIsAlivePingMessage& SoundWaveIsAlivePingCachedMessage)
```

Лямбда AST · строки 1091–1115

```
1090 Захват лямбды — [this, &AliveActiveSoundIDs, &AliveWaveInstanceIDs, &CreateChildEntry]
1092 Объявляет — TSharedPtr<FSoundDashboardEntry> ParentSoundIsAlivePingEntryReturn = nullptr;
1093 Вызывает GetActiveSoundEntryFromIDs(SoundWaveIsAlivePingCachedMessage.ActiveSoundPlayOrder, ParentSoundIsAlivePingEntryReturn)
1095 Если (ParentSoundIsAlivePingEntryReturn == nullptr || !ParentSoundIsAlivePingEntryReturn->IsValid() || !FSoundTraceProviderPrivate::EntryTypeHasSoundWaveEntries(ParentSoundIsAlivePingEntryReturn->EntryType))
1097   Завершает вызов без значения
1100 Вызывает AliveActiveSoundIDs.Add(SoundWaveIsAlivePingCachedMessage.ActiveSoundPlayOrder)
1101 Вызывает AliveWaveInstanceIDs.Add(SoundWaveIsAlivePingCachedMessage.WaveInstancePlayOrder)
1104 Объявляет — const bool bEntryExists = ParentSoundIsAlivePingEntryReturn->Children.ContainsByPredicate([&SoundWaveIsAlivePingCachedMessage](const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry) { return ChildEntry.IsValid() && SoundWaveIsAlivePingCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder; });
1109 Если (bEntryExists)
1111   Завершает вызов без значения
1114 Вызывает CreateChildEntry(SoundWaveIsAlivePingCachedMessage, ParentSoundIsAlivePingEntryReturn)
```

<a id="sym-99968"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52a02::__anonc02664b52b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1105 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52a02::__anonc02664b52b02(const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry)
```

Лямбда AST · строки 1105–1107

```
1104 Захват лямбды — [&SoundWaveIsAlivePingCachedMessage]
1106 Возвращает ChildEntry.IsValid() && SoundWaveIsAlivePingCachedMessage.WaveInstancePlayOrder == CastEntry(*ChildEntry).WaveInstancePlayOrder
```

<a id="sym-99969"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1118 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52c02(const FSoundWaveIsAlivePingMessage& SoundWaveIsAlivePingCachedMessage)
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — [&ProcessSoundWaveIsAlivePingMessage]
1119 Вызывает ProcessSoundWaveIsAlivePingMessage(SoundWaveIsAlivePingCachedMessage)
```

<a id="sym-99970"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1125 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52d02(const FSoundStopMessage& StopCachedMessage)
```

Лямбда AST · строки 1125–1171

```
1124 Захват лямбды — [this, &AliveWaveInstanceIDs]
1126 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry = nullptr;
1127 Вызывает GetActiveSoundEntryFromIDs(StopCachedMessage.ActiveSoundPlayOrder, ActiveSoundEntry)
1129 Если (ActiveSoundEntry.IsValid())
1131   Если (ActiveSoundEntry->Timestamp < StopCachedMessage.Timestamp)
1133     Если (ActiveSoundEntry->bIsPlotActive)
1135       Записывает в ActiveSoundEntry->bForceKeepEntryAlive значение true
1137     Иначе
1140       Цикл — for (auto Iter = ActiveSoundEntry->Children.CreateConstIterator(); Iter; ++Iter)
1142         Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry = *Iter;
1143         Если (ChildEntry.IsValid())
1145           Вызывает AliveWaveInstanceIDs.Remove(CastEntry(*ChildEntry).WaveInstancePlayOrder)
1149       Вызывает RemoveActiveSoundEntry(ActiveSoundEntry)
1152   Иначе
1156     Цикл — for (auto Iter = ActiveSoundEntry->Children.CreateIterator(); Iter; ++Iter)
1158       Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry> ChildEntry = *Iter;
1159       Если (!ChildEntry.IsValid())
1161         Вызывает Iter.RemoveCurrent()
1163       Иначе
1163         Если (CastEntry(*ChildEntry).Timestamp < StopCachedMessage.Timestamp)
1165           Вызывает AliveWaveInstanceIDs.Remove(CastEntry(*ChildEntry).WaveInstancePlayOrder)
1166           Вызывает Iter.RemoveCurrent()
```

<a id="sym-99971"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1174 · function

```
UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged::__anonc02664b52e02(const FSoundStopMessage& StopCachedMessage)
```

Лямбда AST · строки 1174–1176

```
1173 Захват лямбды — [&ProcessSoundStopMessageMessage]
1175 Вызывает ProcessSoundStopMessageMessage(StopCachedMessage)
```

<a id="sym-99972"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1229 · function

```
void UE::Audio::Insights::FSoundTraceProvider::OnTimeControlMethodReset()
```

AST · строки 1229–1241

```
1231 Перебор — for (const auto& [AudioDeviceID, DeviceData] : DeviceDataMap)
1233   Перебор — for (const auto& [EntryType, SoundDashboardEntry] : DeviceData)
1235     Вызывает CacheIsPlottingFlagRecursive(SoundDashboardEntry)
1236     Вызывает CachePinnedFlagRecursive(SoundDashboardEntry)
1240 Вызывает Reset()
```

<a id="sym-99973"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1243 · function

```
void UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp(const FAudioInsightsCacheManager & CacheManager,const double TimeMarker)
```

AST · строки 1243–1491

```
1245 Объявляет — using namespace FSoundTraceProviderPrivate;
1247 Перебор — for (const auto& [AudioDeviceID, DeviceData] : DeviceDataMap)
1249   Перебор — for (const auto& [EntryType, SoundDashboardEntry] : DeviceData)
1251     Вызывает ResetDataBuffersRecursive(SoundDashboardEntry)
1255 Операция — enum class ESoundParamMessageType : uint8 { Priority = 0u, Distance, DistanceAttenuation, LPFFreq, HPFFreq, Envelope, Volume, Pitch, RelativeRenderCost, ///// MAX }
1271 Объявляет — constexpr uint32 NumMessageTypesToProcess = static_cast<uint32>(ESoundParamMessageType::MAX);
1273 Объявляет — const FAudioInsightsModule& AudioInsightsModule = UE::Audio::Insights::FAudioInsightsModule::GetChecked();
1274 Объявляет — const TRange<double> PlottingRange = AudioInsightsModule.GetTimingViewExtender().GetPlottingRange();
1277 Объявляет — const double StartTime = FMath::Max(0.0f, PlottingRange.GetLowerBoundValue() - FAudioInsightsTimingViewExtender::PlottingMarginSeconds);
1278 Объявляет — const double EndTime = FMath::Max(0.0f, PlottingRange.GetUpperBoundValue() + FAudioInsightsTimingViewExtender::PlottingMarginSeconds);
1281 Вызывает ParallelFor(NumMessageTypesToProcess, [&CacheManager, TimeMarker, StartTime, EndTime, this](const int32 Index) { switch (static_cast<ESoundParamMessageType>(Index)) { case ESoundParamMessageType::Priority: CacheManager.IterateOverRange<FSoundPriorityMessage>(SoundMessageNames::PriorityParam, StartTime, EndTime, [this, TimeMarker](const FSoundPriorityMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->PriorityDataRange.Push({ Message.Timestamp, Message.Priority }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->PriorityDataPoint = Message.Priority; } } } }); break; case ESoundParamMessageType::Distance: CacheManager.IterateOverRange<FSoundDistanceMessage>(SoundMessageNames::DistanceParam, StartTime, EndTime, [this, TimeMarker](const FSoundDistanceMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->DistanceDataRange.Push({ Message.Timestamp, Message.Distance }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->DistanceDataPoint = Message.Distance; } } } }); break; case ESoundParamMessageType::DistanceAttenuation: CacheManager.IterateOverRange<FSoundDistanceAttenuationMessage>(SoundMessageNames::DistanceAttenuationParam, StartTime, EndTime, [this, TimeMarker](const FSoundDistanceAttenuationMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->DistanceAttenuationDataRange.Push({ Message.Timestamp, Message.DistanceAttenuation }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->DistanceAttenuationDataPoint = Message.DistanceAttenuation; } } } }); break; case ESoundParamMessageType::LPFFreq: CacheManager.IterateOverRange<FSoundLPFFreqMessage>(SoundMessageNames::LPFFreqParam, StartTime, EndTime, [this, TimeMarker](const FSoundLPFFreqMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->LPFFreqDataRange.Push({ Message.Timestamp, Message.LPFFrequency }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->LPFFreqDataPoint = Message.LPFFrequency; } } } }); break; case ESoundParamMessageType::HPFFreq: CacheManager.IterateOverRange<FSoundHPFFreqMessage>(SoundMessageNames::HPFFreqParam, StartTime, EndTime, [this, TimeMarker](const FSoundHPFFreqMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->HPFFreqDataRange.Push({ Message.Timestamp, Message.HPFFrequency }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->HPFFreqDataPoint = Message.HPFFrequency; } } } }); break; case ESoundParamMessageType::Envelope: CacheManager.IterateOverRange<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, StartTime, EndTime, [this, TimeMarker](const FSoundEnvelopeMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->AmplitudeDataRange.Push({ Message.Timestamp, Message.Envelope }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->AmplitudeDataPoint = Message.Envelope; } } } }); break; case ESoundParamMessageType::Volume: CacheManager.IterateOverRange<FSoundVolumeMessage>(SoundMessageNames::VolumeParam, StartTime, EndTime, [this, TimeMarker](const FSoundVolumeMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->VolumeDataRange.Push({ Message.Timestamp, Message.Volume }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->VolumeDataPoint = Message.Volume; } } } }); break; case ESoundParamMessageType::Pitch: CacheManager.IterateOverRange<FSoundPitchMessage>(SoundMessageNames::PitchParam, StartTime, EndTime, [this, TimeMarker](const FSoundPitchMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->PitchDataRange.Push({ Message.Timestamp, Message.Pitch }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->PitchDataPoint = Message.Pitch; } } } }); break; case ESoundParamMessageType::RelativeRenderCost: CacheManager.IterateOverRange<FSoundRelativeRenderCostMessage>(SoundMessageNames::RelativeRenderCostParam, StartTime, EndTime, [this, TimeMarker](const FSoundRelativeRenderCostMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->RelativeRenderCostDataRange.Push({ Message.Timestamp, Message.RelativeRenderCost }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->RelativeRenderCostDataPoint = Message.RelativeRenderCost; } } } }); break; default: break; } })
1488 Вызывает UpdateAggregateActiveSoundData()
1490 Вызывает OnProcessPlotData.Broadcast()
```

<a id="sym-99974"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1282 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02(const int32 Index)
```

Лямбда AST · строки 1282–1486

```
1281 Захват лямбды — [&CacheManager, TimeMarker, StartTime, EndTime, this]
1283 Выбор ветви — switch (static_cast<ESoundParamMessageType>(Index))
1285   Ветка ESoundParamMessageType::Priority
1286     Вызывает CacheManager.IterateOverRange<FSoundPriorityMessage>(SoundMessageNames::PriorityParam, StartTime, EndTime, [this, TimeMarker](const FSoundPriorityMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->PriorityDataRange.Push({ Message.Timestamp, Message.Priority }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->PriorityDataPoint = Message.Priority; } } } })
1305     Выходит из ближайшего цикла или switch — break;
1307   Ветка ESoundParamMessageType::Distance
1308     Вызывает CacheManager.IterateOverRange<FSoundDistanceMessage>(SoundMessageNames::DistanceParam, StartTime, EndTime, [this, TimeMarker](const FSoundDistanceMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->DistanceDataRange.Push({ Message.Timestamp, Message.Distance }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->DistanceDataPoint = Message.Distance; } } } })
1327     Выходит из ближайшего цикла или switch — break;
1329   Ветка ESoundParamMessageType::DistanceAttenuation
1330     Вызывает CacheManager.IterateOverRange<FSoundDistanceAttenuationMessage>(SoundMessageNames::DistanceAttenuationParam, StartTime, EndTime, [this, TimeMarker](const FSoundDistanceAttenuationMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->DistanceAttenuationDataRange.Push({ Message.Timestamp, Message.DistanceAttenuation }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->DistanceAttenuationDataPoint = Message.DistanceAttenuation; } } } })
1349     Выходит из ближайшего цикла или switch — break;
1351   Ветка ESoundParamMessageType::LPFFreq
1352     Вызывает CacheManager.IterateOverRange<FSoundLPFFreqMessage>(SoundMessageNames::LPFFreqParam, StartTime, EndTime, [this, TimeMarker](const FSoundLPFFreqMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->LPFFreqDataRange.Push({ Message.Timestamp, Message.LPFFrequency }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->LPFFreqDataPoint = Message.LPFFrequency; } } } })
1371     Выходит из ближайшего цикла или switch — break;
1373   Ветка ESoundParamMessageType::HPFFreq
1374     Вызывает CacheManager.IterateOverRange<FSoundHPFFreqMessage>(SoundMessageNames::HPFFreqParam, StartTime, EndTime, [this, TimeMarker](const FSoundHPFFreqMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->HPFFreqDataRange.Push({ Message.Timestamp, Message.HPFFrequency }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->HPFFreqDataPoint = Message.HPFFrequency; } } } })
1393     Выходит из ближайшего цикла или switch — break;
1395   Ветка ESoundParamMessageType::Envelope
1396     Вызывает CacheManager.IterateOverRange<FSoundEnvelopeMessage>(SoundMessageNames::EnvelopeParam, StartTime, EndTime, [this, TimeMarker](const FSoundEnvelopeMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->AmplitudeDataRange.Push({ Message.Timestamp, Message.Envelope }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->AmplitudeDataPoint = Message.Envelope; } } } })
1415     Выходит из ближайшего цикла или switch — break;
1417   Ветка ESoundParamMessageType::Volume
1418     Вызывает CacheManager.IterateOverRange<FSoundVolumeMessage>(SoundMessageNames::VolumeParam, StartTime, EndTime, [this, TimeMarker](const FSoundVolumeMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->VolumeDataRange.Push({ Message.Timestamp, Message.Volume }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->VolumeDataPoint = Message.Volume; } } } })
1437     Выходит из ближайшего цикла или switch — break;
1439   Ветка ESoundParamMessageType::Pitch
1440     Вызывает CacheManager.IterateOverRange<FSoundPitchMessage>(SoundMessageNames::PitchParam, StartTime, EndTime, [this, TimeMarker](const FSoundPitchMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->PitchDataRange.Push({ Message.Timestamp, Message.Pitch }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->PitchDataPoint = Message.Pitch; } } } })
1459     Выходит из ближайшего цикла или switch — break;
1461   Ветка ESoundParamMessageType::RelativeRenderCost
1462     Вызывает CacheManager.IterateOverRange<FSoundRelativeRenderCostMessage>(SoundMessageNames::RelativeRenderCostParam, StartTime, EndTime, [this, TimeMarker](const FSoundRelativeRenderCostMessage& Message) { TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry; GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry); if (ActiveSoundEntry.IsValid()) { if (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry)) { SoundEntry->RelativeRenderCostDataRange.Push({ Message.Timestamp, Message.RelativeRenderCost }); SoundEntry->Timestamp = Message.Timestamp; if (Message.Timestamp <= TimeMarker) { SoundEntry->RelativeRenderCostDataPoint = Message.RelativeRenderCost; } } } })
1481     Выходит из ближайшего цикла или switch — break;
1483   Ветка default
1484     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-99975"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1287 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53002(const FSoundPriorityMessage& Message)
```

Лямбда AST · строки 1287–1304

```
1286 Захват лямбды — [this, TimeMarker]
1288 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1289 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1291 Если (ActiveSoundEntry.IsValid())
1293   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1295     Вызывает SoundEntry->PriorityDataRange.Push({ Message.Timestamp, Message.Priority })
1296     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1298     Если (Message.Timestamp <= TimeMarker)
1300       Записывает в SoundEntry->PriorityDataPoint значение Message.Priority
```

<a id="sym-99976"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1309 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53102(const FSoundDistanceMessage& Message)
```

Лямбда AST · строки 1309–1326

```
1308 Захват лямбды — [this, TimeMarker]
1310 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1311 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1313 Если (ActiveSoundEntry.IsValid())
1315   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1317     Вызывает SoundEntry->DistanceDataRange.Push({ Message.Timestamp, Message.Distance })
1318     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1320     Если (Message.Timestamp <= TimeMarker)
1322       Записывает в SoundEntry->DistanceDataPoint значение Message.Distance
```

<a id="sym-99977"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1331 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53202(const FSoundDistanceAttenuationMessage& Message)
```

Лямбда AST · строки 1331–1348

```
1330 Захват лямбды — [this, TimeMarker]
1332 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1333 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1335 Если (ActiveSoundEntry.IsValid())
1337   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1339     Вызывает SoundEntry->DistanceAttenuationDataRange.Push({ Message.Timestamp, Message.DistanceAttenuation })
1340     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1342     Если (Message.Timestamp <= TimeMarker)
1344       Записывает в SoundEntry->DistanceAttenuationDataPoint значение Message.DistanceAttenuation
```

<a id="sym-99978"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1353 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53302(const FSoundLPFFreqMessage& Message)
```

Лямбда AST · строки 1353–1370

```
1352 Захват лямбды — [this, TimeMarker]
1354 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1355 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1357 Если (ActiveSoundEntry.IsValid())
1359   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1361     Вызывает SoundEntry->LPFFreqDataRange.Push({ Message.Timestamp, Message.LPFFrequency })
1362     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1364     Если (Message.Timestamp <= TimeMarker)
1366       Записывает в SoundEntry->LPFFreqDataPoint значение Message.LPFFrequency
```

<a id="sym-99979"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1375 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53402(const FSoundHPFFreqMessage& Message)
```

Лямбда AST · строки 1375–1392

```
1374 Захват лямбды — [this, TimeMarker]
1376 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1377 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1379 Если (ActiveSoundEntry.IsValid())
1381   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1383     Вызывает SoundEntry->HPFFreqDataRange.Push({ Message.Timestamp, Message.HPFFrequency })
1384     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1386     Если (Message.Timestamp <= TimeMarker)
1388       Записывает в SoundEntry->HPFFreqDataPoint значение Message.HPFFrequency
```

<a id="sym-99980"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1397 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53502(const FSoundEnvelopeMessage& Message)
```

Лямбда AST · строки 1397–1414

```
1396 Захват лямбды — [this, TimeMarker]
1398 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1399 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1401 Если (ActiveSoundEntry.IsValid())
1403   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1405     Вызывает SoundEntry->AmplitudeDataRange.Push({ Message.Timestamp, Message.Envelope })
1406     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1408     Если (Message.Timestamp <= TimeMarker)
1410       Записывает в SoundEntry->AmplitudeDataPoint значение Message.Envelope
```

<a id="sym-99981"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1419 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53602(const FSoundVolumeMessage& Message)
```

Лямбда AST · строки 1419–1436

```
1418 Захват лямбды — [this, TimeMarker]
1420 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1421 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1423 Если (ActiveSoundEntry.IsValid())
1425   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1427     Вызывает SoundEntry->VolumeDataRange.Push({ Message.Timestamp, Message.Volume })
1428     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1430     Если (Message.Timestamp <= TimeMarker)
1432       Записывает в SoundEntry->VolumeDataPoint значение Message.Volume
```

<a id="sym-99982"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1441 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53702(const FSoundPitchMessage& Message)
```

Лямбда AST · строки 1441–1458

```
1440 Захват лямбды — [this, TimeMarker]
1442 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1443 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1445 Если (ActiveSoundEntry.IsValid())
1447   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1449     Вызывает SoundEntry->PitchDataRange.Push({ Message.Timestamp, Message.Pitch })
1450     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1452     Если (Message.Timestamp <= TimeMarker)
1454       Записывает в SoundEntry->PitchDataPoint значение Message.Pitch
```

<a id="sym-99983"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1463 · function

```
UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp::__anonc02664b52f02::__anonc02664b53802(const FSoundRelativeRenderCostMessage& Message)
```

Лямбда AST · строки 1463–1480

```
1462 Захват лямбды — [this, TimeMarker]
1464 Объявляет — TSharedPtr<FSoundDashboardEntry> ActiveSoundEntry;
1465 Вызывает GetActiveSoundEntryFromIDs(Message.ActiveSoundPlayOrder, ActiveSoundEntry)
1467 Если (ActiveSoundEntry.IsValid())
1469   Если (FSoundDashboardEntry* SoundEntry = FindWaveEntryInActiveSound(Message.WaveInstancePlayOrder, &ActiveSoundEntry))
1471     Вызывает SoundEntry->RelativeRenderCostDataRange.Push({ Message.Timestamp, Message.RelativeRenderCost })
1472     Записывает в SoundEntry->Timestamp значение Message.Timestamp
1474     Если (Message.Timestamp <= TimeMarker)
1476       Записывает в SoundEntry->RelativeRenderCostDataPoint значение Message.RelativeRenderCost
```

<a id="sym-99984"></a>

## UE::Audio::Insights::FSoundTraceProvider::CacheIsPlottingFlagRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1493 · function

```
void UE::Audio::Insights::FSoundTraceProvider::CacheIsPlottingFlagRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 1493–1520

```
1495 Объявляет — using namespace FSoundTraceProviderPrivate;
1497 Если (!Entry.IsValid())
1499   Завершает вызов без значения
1502 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1505 Если (SoundEntry.bIsPlotActive)
1507   Вызывает PlottingSoundEntries.FindOrAdd(SoundEntry.GetEntryID())
1508   Вызывает PlottingEntryColors.Emplace(SoundEntry.GetEntryID(), SoundEntry.GetEntryColor())
1510 Иначе
1510   Если (PlottingSoundEntries.Contains(SoundEntry.GetEntryID()))
1512     Вызывает PlottingSoundEntries.Remove(SoundEntry.GetEntryID())
1513     Вызывает PlottingEntryColors.Remove(SoundEntry.GetEntryID())
1516 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : SoundEntry.Children)
1518   Вызывает CacheIsPlottingFlagRecursive(Child)
```

<a id="sym-99985"></a>

## UE::Audio::Insights::FSoundTraceProvider::CachePinnedFlagRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1522 · function

```
void UE::Audio::Insights::FSoundTraceProvider::CachePinnedFlagRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 1522–1547

```
1524 Объявляет — using namespace FSoundTraceProviderPrivate;
1526 Если (!Entry.IsValid())
1528   Завершает вызов без значения
1531 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1534 Если (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry)
1536   Вызывает PinnedSoundEntries.FindOrAdd(SoundEntry.GetEntryID())
1538 Иначе
1538   Если (PinnedSoundEntries.Contains(SoundEntry.GetEntryID()))
1540     Вызывает PinnedSoundEntries.Remove(SoundEntry.GetEntryID())
1543 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : SoundEntry.Children)
1545   Вызывает CachePinnedFlagRecursive(Child)
```

<a id="sym-99986"></a>

## UE::Audio::Insights::FSoundTraceProvider::ResetDataBuffersRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1549 · function

```
void UE::Audio::Insights::FSoundTraceProvider::ResetDataBuffersRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 1549–1567

```
1551 Объявляет — using namespace FSoundTraceProviderPrivate;
1553 Если (!Entry.IsValid())
1555   Завершает вызов без значения
1558 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1560 Объявляет — constexpr uint32 DataPointsCapacity = 2048u;
1561 Вызывает SoundEntry.ResetDataBuffers(DataPointsCapacity)
1563 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : SoundEntry.Children)
1565   Вызывает ResetDataBuffersRecursive(Child)
```

<a id="sym-99987"></a>

## UE::Audio::Insights::FSoundTraceProvider::RestoreCachedStateForEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.cpp, строка 1569 · function

```
void UE::Audio::Insights::FSoundTraceProvider::RestoreCachedStateForEntry(FSoundDashboardEntry & OutEntry)
```

AST · строки 1569–1582

```
1571 Объявляет — const uint64 EntryID = OutEntry.GetEntryID();
1573 Если (const FLinearColor* const CachedColor = PlottingEntryColors.Find(EntryID))
1575   Вызывает OutEntry.SetEntryColor(*CachedColor)
1578 Если (OutEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::None && PinnedSoundEntries.Contains(EntryID))
1580   Записывает в OutEntry.PinnedEntryType значение FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry
```

<a id="sym-99988"></a>

## UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 24 · prototype

```
UE::Audio::Insights::FSoundTraceProvider::FSoundTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99912)

<a id="sym-99989"></a>

## UE::Audio::Insights::FSoundTraceProvider::~FSoundTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 25 · prototype

```
UE::Audio::Insights::FSoundTraceProvider::~FSoundTraceProvider()
```

[Разбор связанной реализации](symbols-0100.md#sym-99914)

<a id="sym-99990"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 27 · prototype

```
FName UE::Audio::Insights::FSoundTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0100.md#sym-99915)

<a id="sym-99991"></a>

## UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 29 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSoundTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0100.md#sym-99916)

<a id="sym-99992"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 31 · prototype

```
bool UE::Audio::Insights::FSoundTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0100.md#sym-99920)

<a id="sym-99993"></a>

## UE::Audio::Insights::FSoundTraceProvider::ProcessManuallyUpdatedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 32 · prototype

```
bool UE::Audio::Insights::FSoundTraceProvider::ProcessManuallyUpdatedEntries()
```

[Разбор связанной реализации](symbols-0100.md#sym-99943)

<a id="sym-99994"></a>

## UE::Audio::Insights::FSoundTraceProvider::SetDashboardTimeoutTime

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 34 · function

```
void UE::Audio::Insights::FSoundTraceProvider::SetDashboardTimeoutTime(const double InTimeOutTime)
```

Выполняет присваивание DashboardTimeoutTime из InTimeOutTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в DashboardTimeoutTime значение InTimeOutTime
```

<a id="sym-99995"></a>

## UE::Audio::Insights::FSoundTraceProvider::HasCachedPinnedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 36 · function

```
bool UE::Audio::Insights::FSoundTraceProvider::HasCachedPinnedEntries() const
```

AST · строки 36–36

```
36 Возвращает !PinnedSoundEntries.IsEmpty()
```

<a id="sym-99996"></a>

## UE::Audio::Insights::FSoundTraceProvider::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 38 · prototype

```
UE::Audio::Insights::FSoundTraceProvider::DECLARE_MULTICAST_DELEGATE(FOnProcessPlotData)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessPlotData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-99997"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 42 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::GetOrCreateActiveSoundEntry(const FSoundStartMessage & Msg,TSharedPtr<FSoundDashboardEntry> & OutReturnedSoundEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99944)

<a id="sym-99998"></a>

## UE::Audio::Insights::FSoundTraceProvider::CreateAndGetActiveSoundEntryIfNotFound

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 43 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::CreateAndGetActiveSoundEntryIfNotFound(const FSoundStartMessage & Msg,TSharedPtr<FSoundDashboardEntry> & OutReturnedSoundEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99949)

<a id="sym-99999"></a>

## UE::Audio::Insights::FSoundTraceProvider::GetActiveSoundEntryFromIDs

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 44 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::GetActiveSoundEntryFromIDs(const uint32 PlayOrderID,TSharedPtr<FSoundDashboardEntry> & OutSoundEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99950)

<a id="sym-100000"></a>

## UE::Audio::Insights::FSoundTraceProvider::RemoveActiveSoundEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 45 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::RemoveActiveSoundEntry(TSharedPtr<FSoundDashboardEntry> OutEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99951)

